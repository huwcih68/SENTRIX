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
impl Controller {
    pub async fn resolve_profile(&self, p: &Profile) -> Result<Provider> {
        let o = &p.options;
        ensure!(
            o.description.len() <= 2048 && o.memory.len() <= 4096 && o.permissions == "Read-only",
            "Read-only profiles only"
        );
        let mut base = if o.provider.is_empty() || o.provider == self.provider.kind {
            self.provider.clone()
        } else {
            let text = self
                .db
                .pref(&format!("provider:{}", o.provider))
                .await?
                .context("Save this provider in Settings first")?;
            serde_json::from_str::<Provider>(&text)?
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
        Ok(self
            .db
            .pref("profiles")
            .await?
            .map(|v| serde_json::from_str(&v))
            .transpose()?
            .unwrap_or_default())
    }
    pub async fn sync_profiles(&self) -> Result<()> {
        let mut names = agents::ROLES
            .iter()
            .map(|r| r.0.to_owned())
            .collect::<Vec<_>>();
        let profiles = self.profiles().await?;
        // Only publish saved routing decisions, never unsaved Settings fields or keys.
        let mut meta = json!({"":{"model":self.provider.model,"provider":self.provider.kind,"budget":self.provider.token_budget}});
        for p in profiles {
            let mut route = json!({"avatar":p.options.avatar,"key":format!("p:{}",p.id),"orchestrator":p.role==0});
            match self.resolve_profile(&p).await {
                Ok(provider) => {
                    route["model"] = json!(provider.model);
                    route["provider"] = json!(provider.kind);
                    route["budget"] = json!(provider.token_budget);
                }
                Err(_) => route["provider"] = json!("Unavailable"),
            }
            meta[&p.name] = route;
            names.push(p.name)
        }
        update(&self.ui, move |u| {
            u.set_agent_meta(meta);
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
