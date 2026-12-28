use super::*;
use crate::view::Item;
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub provider: String,
    pub description: String,
    pub avatar: String,
    pub memory: String,
    pub parameters: String,
    pub permissions: String,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            provider: String::new(),
            description: String::new(),
            avatar: "workflow".into(),
            memory: String::new(),
            parameters: String::new(),
            permissions: "Read-only".into(),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub options: Options,
    pub id: String,
    pub name: String,
    pub role: usize,
    pub model: String,
    pub instructions: String,
}
// A new built-in (such as Evidence) may reuse a name from an older workspace.
// Preserve the custom profile's ID and make both routes selectable.
fn separate_builtin_names(profiles: &mut [Profile]) {
    let mut names = profiles
        .iter()
        .map(|p| p.name.clone())
        .collect::<std::collections::HashSet<_>>();
    for profile in profiles {
        if agents::ROLES.iter().any(|r| r.0 == profile.name) {
            for index in 2.. {
                let alias = format!("{} ({index})", profile.name);
                if names.insert(alias.clone()) {
                    profile.name = alias;
                    break;
                }
            }
        }
    }
}

#[test]
fn legacy_agent_does_not_shadow_builtin_or_reuse_an_existing_alias() {
    let mut profiles = ["Evidence", "Evidence (2)"].map(|name| Profile {
        name: name.into(),
        id: name.into(),
        role: 1,
        options: Options::default(),
        model: "preserved".into(),
        instructions: String::new(),
    });
    separate_builtin_names(&mut profiles);
    assert_eq!(profiles[0].name, "Evidence (3)");
    assert_eq!(profiles[0].id, "Evidence");
    assert_eq!(profiles[1].name, "Evidence (2)");
}

impl Controller {
    async fn assignments(&self) -> Result<std::collections::BTreeMap<String, String>> {
        Ok(self
            .db
            .pref("role_routes")
            .await?
            .map(|v| serde_json::from_str(&v))
            .transpose()?
            .unwrap_or_default())
    }
    pub async fn saved_provider(&self, route: &str) -> Result<Provider> {
        let text = self
            .db
            .pref(&format!("provider:{route}"))
            .await?
            .context("Save this profile in Settings first")?;
        let p: Provider = serde_json::from_str(&text)?;
        p.validate()?;
        ensure!(p.route() == route, "Provider profile mismatch");
        Ok(p)
    }
    pub async fn builtin_provider(&self, role: &str) -> Result<Provider> {
        match self.assignments().await?.get(role) {
            Some(route) => self.saved_provider(route).await,
            None => Ok(self.provider.clone()),
        }
    }
    pub async fn assign_provider(&self, c: &Command) -> Result<()> {
        let [role, route]: [String; 2] = serde_json::from_str(&c.arg)?;
        ensure!(agents::ROLES.iter().any(|r| r.0 == role), "Unknown role");
        let mut routes = self.assignments().await?;
        if route.is_empty() {
            routes.remove(&role);
        } else {
            let p = self.saved_provider(&route).await?;
            ensure!(!p.model.is_empty(), "Select a model in Settings");
            routes.insert(role, route);
        }
        self.db
            .set("role_routes", &serde_json::to_string(&routes)?)
            .await?;
        self.db.log("Agent provider assignment updated").await?;
        self.sync_profiles().await?;
        update(&self.ui, |u| {
            u.set_role(c.role.clone());
            u.set_notice(
                if c.vi {
                    "Đã cập nhật mô hình cho tác nhân"
                } else {
                    "Agent model updated"
                }
                .into(),
            );
        });
        Ok(())
    }
    pub async fn resolve_profile(&self, p: &Profile) -> Result<Provider> {
        let o = &p.options;
        ensure!(
            o.description.len() <= 2048 && o.memory.len() <= 4096 && o.permissions == "Read-only",
            "Read-only profiles only"
        );
        let mut base = if o.provider.is_empty() {
            self.provider.clone()
        } else {
            self.saved_provider(&o.provider).await?
        };
        if !o.parameters.trim().is_empty() {
            let opts = o.parameters.split('/').map(str::trim).collect::<Vec<_>>();
            ensure!(opts.len() == 4, "Temperature / context / budget / timeout");
            base.temperature = opts[0].parse()?;
            base.context_window = opts[1].parse()?;
            base.token_budget = opts[2].parse()?;
            base.timeout_secs = opts[3].parse()?;
        }
        if !p.model.is_empty() {
            if p.model != base.model {
                base.usd_per_million = None;
            }
            base.model = p.model.clone();
        }
        base.validate()?;
        Ok(base)
    }
    pub async fn profiles(&self) -> Result<Vec<Profile>> {
        let mut profiles: Vec<Profile> = self
            .db
            .pref("profiles")
            .await?
            .map(|v| serde_json::from_str(&v))
            .transpose()?
            .unwrap_or_default();
        separate_builtin_names(&mut profiles);
        Ok(profiles)
    }
    pub async fn sync_profiles(&self) -> Result<()> {
        let mut names = agents::ROLES
            .iter()
            .map(|r| r.0.to_owned())
            .collect::<Vec<_>>();
        let profiles = self.profiles().await?;
        // Only publish saved routing decisions, never unsaved Settings fields or keys.
        let routes = self.db.provider_routes().await?;
        let builtin = names.clone();
        let mut meta = json!({"":{"model":self.provider.model,"provider":self.provider.route(),"budget":self.provider.token_budget}});
        for (role, route) in self.assignments().await? {
            if builtin.contains(&role) {
                meta[role] = match self.saved_provider(&route).await {
                    Ok(p) => json!({"model":p.model,"provider":p.route(),"budget":p.token_budget}),
                    Err(_) => json!({"provider":"Unavailable"}),
                };
            }
        }
        for p in profiles {
            let mut route = json!({"avatar":p.options.avatar,"key":format!("p:{}",p.id),"orchestrator":p.role==0});
            match self.resolve_profile(&p).await {
                Ok(provider) => {
                    route["model"] = json!(provider.model);
                    route["provider"] = json!(provider.route());
                    route["budget"] = json!(provider.token_budget);
                }
                Err(_) => route["provider"] = json!("Unavailable"),
            }
            meta[&p.name] = route;
            names.push(p.name)
        }
        update(&self.ui, move |u| {
            u.set_agent_meta(meta);
            u.set_provider_routes(routes);
            u.set_builtin_roles(builtin);
            u.set_roles(names);
            u.set_role("Orchestrator".into());
        });
        Ok(())
    }
    pub async fn profile_rows(&self) -> Result<Vec<Item>> {
        Ok(self
            .profiles()
            .await?
            .into_iter()
            .map(|p| {
                Item(
                    p.name,
                    format!(
                        "{}  ·  {}  ·  {}  ·  {}",
                        agents::ROLES.get(p.role).map_or("?", |r| r.0),
                        p.options.provider,
                        p.model,
                        p.options.description
                    ),
                    "Custom".into(),
                    format!("p:{}", p.id),
                )
            })
            .collect())
    }
    pub async fn edit_profile(&self, c: &Command) -> Result<()> {
        let mut profiles = self.profiles().await?;
        profiles.retain(|p| p.id != c.profile_id);
        if c.op == "profile" {
            let name = c.arg.trim();
            ensure!(
                !name.is_empty()
                    && name.chars().count() <= 32
                    && !name.chars().any(char::is_control)
                    && !agents::ROLES.iter().any(|r| r.0 == name)
                    && !profiles.iter().any(|p| p.name == name),
                "Choose a unique name, 1–32 characters"
            );
            let role = agents::ROLES
                .iter()
                .position(|r| r.0 == c.base_role)
                .context("Unknown role")?;
            ensure!(
                profiles.len() < 32
                    && c.prompt.len() <= 2048
                    && c.custom_model.len() <= 256
                    && !c.custom_model.chars().any(char::is_control),
                "Invalid agent parameters"
            );
            let profile = Profile {
                options: c.agent_config.clone(),
                id: if c.profile_id.is_empty() {
                    id()
                } else {
                    c.profile_id.clone()
                },
                name: name.into(),
                role,
                model: c.custom_model.trim().into(),
                instructions: c.prompt.trim().into(),
            };
            self.resolve_profile(&profile).await?;
            profiles.push(profile);
        }
        self.db
            .set("profiles", &serde_json::to_string(&profiles)?)
            .await?;
        self.db.log("Agent registry updated").await?;
        self.sync_profiles().await?;
        self.close();
        Ok(())
    }
    pub async fn open_profile(&self, key: &str) -> Result<()> {
        let p = self
            .profiles()
            .await?
            .into_iter()
            .find(|p| p.id == key)
            .context("Agent")?;
        let role = agents::ROLES.get(p.role).context("Role")?.0;
        update(&self.ui, move |u| {
            u.set_agent_config(json!(p.options));
            u.set_profile_id(p.id);
            u.set_draft(p.name);
            u.set_prompt(p.instructions);
            u.set_base_role(role.into());
            u.set_custom_model(p.model);
            u.set_dialog(12);
        });
        Ok(())
    }
}
