use super::*;
use sentrix_core::review::Spec;

impl Controller {
    pub async fn refresh_tasks(&self, key: &str) -> Result<()> {
        let tasks = self.db.review_list().await?;
        let detail = if tasks.iter().any(|v| v["id"] == key) {
            self.db.review_details(key).await?
        } else {
            json!({})
        };
        update(&self.ui, |u| {
            u.set_tasks(tasks);
            u.set_task_info(detail)
        });
        Ok(())
    }
    pub async fn review_command(&self, c: &Command) -> Result<()> {
        let v: Value = serde_json::from_str(&c.arg)?;
        let k = v["id"].as_str().unwrap_or_default();
        let action = v["action"].as_str().context("Task action")?;
        let name = v["name"].as_str().unwrap_or_default();
        match action {
            "create" => {
                let agents: Vec<String> = serde_json::from_value(v["agents"].clone())?;
                let profiles = self.profiles().await?;
                ensure!(
                    agents.iter().all(|a| agents::ROLES.iter().any(|r| r.0 == a)
                        || profiles.iter().any(|p| p.name == *a)),
                    "Unknown reviewer"
                );
                let key = self
                    .db
                    .review_create(Spec {
                        name: name.into(),
                        description: v["description"].as_str().unwrap_or_default().into(),
                        scope: v["scope"].as_str().unwrap_or("All").into(),
                        agents,
                        terms: v["terms"].as_str().unwrap_or_default().into(),
                        documents: vec![],
                        parent: None,
                    })
                    .await?;
                return self.refresh_tasks(&key).await;
            }
            "export" => {
                let mut details = self.db.review_details(k).await?;
                details["workspace"] = json!(c.workspace);
                controller::save_as("review.json".into(), serde_json::to_vec_pretty(&details)?)
                    .await?;
            }
            "list" => {}
            _ => self.db.review_action(k, action, name).await?,
        }
        self.refresh_tasks(k).await
    }
    pub async fn ensure_capture(&mut self, record: &Record) -> Result<bool> {
        if self.packets.document() != Some(&record.id) {
            let path = if let Some(path) = self
                .db
                .source_path(&record.id)
                .await?
                .map(PathBuf::from)
                .filter(|p| p.is_file())
            {
                path
            } else {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_title("Select original capture · SHA-256 verification")
                    .pick_file()
                    .await
                else {
                    return Ok(false);
                };
                file.path().to_owned()
            };
            let cancel = self.cancel.clone();
            let (source, _, capture) = tokio::task::spawn_blocking(move || {
                packets::index(path, &cancel, &sentrix_analysis::RuleSet::default())
            })
            .await??;
            ensure!(source.sha256 == record.sha256, "SHA-256 mismatch");
            let mut cap = capture.context("No frames")?;
            cap.id = record.id.clone();
            update(&self.ui, |u| u.set_related(Self::finding_links(record)));
            self.packets.load(cap, &self.ui, &self.cancel).await?;
        }
        Ok(true)
    }
    pub async fn reopen_capture(&mut self) -> Result<()> {
        let record = self
            .records
            .iter()
            .find(|r| r.id == self.doc)
            .context("Missing record")?
            .clone();
        ensure!(
            matches!(record.category.as_str(), "Network" | "Wireless"),
            "Select a capture"
        );
        if self.ensure_capture(&record).await? {
            self.close();
            let _ = self.ui.tx.send(Event::Patch(json!({"openCapture":true})));
        }
        Ok(())
    }
    pub async fn trace_source(&mut self) -> Result<()> {
        let record = self
            .records
            .iter()
            .find(|r| r.id == self.doc)
            .context("Missing source")?
            .clone();
        let f = record
            .findings
            .iter()
            .find(|f| f.id == self.finding)
            .context("Missing finding")?;
        if matches!(record.category.as_str(), "Network" | "Wireless") {
            if let Some(link) = packets::frame_link(f) {
                if !self.ensure_capture(&record).await? {
                    return Ok(());
                }
                self.packets.trace(link, &self.ui)?;
                self.close();
            } else {
                self.modal(
                    11,
                    record.name.clone(),
                    format!("{}\n\n{}", f.evidence, record.details.join("\n")),
                )
            }
        } else {
            let n = regex::Regex::new(r"(?i)(?:dòng|line)\s+#?(\d+)")?
                .captures(&f.evidence)
                .and_then(|m| m[1].parse::<usize>().ok());
            if let Some(n) = n {
                let (excerpt, a, b) = self.db.line_context(&record.id, n).await?;
                update(&self.ui, |u| {
                    u.set_source_start(a);
                    u.set_source_end(b);
                });
                self.modal(18, format!("{} · L{n}", record.name), excerpt);
            } else {
                self.modal(
                    11,
                    record.name.clone(),
                    format!("{}\n\n{}", f.evidence, self.db.read(&record.id).await?),
                )
            }
        }
        Ok(())
    }
}
