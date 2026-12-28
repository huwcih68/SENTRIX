use super::*;
use crate::view::Item;
#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub role: usize,
    pub model: String,
    pub instructions: String,
}
impl Controller {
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
        names.extend(self.profiles().await?.into_iter().map(|p| p.name));
        update(&self.ui, move |u| {
            u.set_roles(model(names.into_iter().map(Into::into).collect()));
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
                        "{}  ·  {}",
                        agents::ROLES.get(p.role).map_or("?", |r| r.0),
                        p.model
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
            profiles.push(Profile {
                id: if c.profile_id.is_empty() {
                    id()
                } else {
                    c.profile_id.clone()
                },
                name: name.into(),
                role,
                model: c.custom_model.trim().into(),
                instructions: c.prompt.trim().into(),
            });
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
            u.set_profile_id(p.id.into());
            u.set_draft(p.name.into());
            u.set_prompt(p.instructions.into());
            u.set_base_role(role.into());
            u.set_custom_model(p.model.into());
            u.set_dialog(12);
        });
        Ok(())
    }
}
