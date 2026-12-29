use super::*;
use crate::controller::Controller;
#[derive(Clone)]
pub struct Item(pub String, pub String, pub String, pub String);
fn matches_finding(filter: &str, severity: &str, status: &str) -> bool {
    let (level, state) = filter.split_once('|').unwrap_or((filter, "All"));
    (level == "All" || level == severity) && (state == "All" || state == status)
}

#[test]
fn finding_filters_intersect_and_preserve_old_shortcuts() {
    assert!(matches_finding("Critical", "Critical", "Resolved"));
    assert!(matches_finding(
        "All|False Positive",
        "Low",
        "False Positive"
    ));
    assert!(!matches_finding("Low|Open", "Low", "Resolved"));
    assert!(!matches_finding("Low|Open", "High", "Open"));
}
impl Item {
    pub fn row(self) -> Row {
        Row {
            title: self.0,
            hint: self.1,
            tag: self.2,
            key: self.3,
        }
    }
}
pub fn chat_body(m: &[Message]) -> String {
    m.iter()
        .map(|m| {
            format!(
                "{}\n{}",
                if m.role == "user" {
                    "YOU"
                } else {
                    "SENTRIX · AI"
                },
                m.content
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}
impl Controller {
    pub fn modal(&self, d: i32, title: String, body: String) {
        update(&self.ui, move |u| {
            u.set_detail_title(title);
            u.set_detail(body);
            u.set_dialog(d);
        });
    }
    pub fn close(&self) {
        update(&self.ui, |u| u.set_dialog(0));
    }
    pub fn notice(&self, text: impl Into<String>) {
        let s = text.into();
        update(&self.ui, move |u| u.set_notice(s));
    }
    pub async fn render_chat(&self) -> Result<()> {
        let threads = self.db.chats().await?;
        let mut title = String::new();
        let list = threads
            .into_iter()
            .map(|(k, name, pin)| {
                if k == self.chat {
                    title.clone_from(&name);
                }
                Item(
                    name,
                    if k == self.chat {
                        "Current".into()
                    } else {
                        String::new()
                    },
                    if pin { "Pin".into() } else { String::new() },
                    k,
                )
            })
            .collect::<Vec<_>>();
        let body = chat_body(&self.db.messages(&self.chat).await?);
        update(&self.ui, move |u| {
            u.set_chat_title(title);
            u.set_conversation(body);
            u.set_threads(model(list.into_iter().map(Item::row).collect()));
        });
        Ok(())
    }
    pub async fn render(
        &mut self,
        page: i32,
        filter: &str,
        query: &str,
        offset: usize,
    ) -> Result<()> {
        if page == 15 {
            return self.exposure_view(&Default::default(), false).await;
        }
        let records = &self.records;
        if page == 13 {
            let mut budget = 48;
            let mut graph = Vec::new();
            for r in records.iter().take(48) {
                let findings = r
                    .findings
                    .iter()
                    .take(budget)
                    .map(|f| {
                        json!({
                            "id": f.id, "title": f.title, "severity": f.severity, "status": f.status
                        })
                    })
                    .collect::<Vec<_>>();
                budget -= findings.len();
                graph.push(json!({"id":r.id, "name":r.name, "hash":r.sha256, "created":r.created, "findings":findings}));
            }
            graph.sort_by(|a, b| a["created"].as_str().cmp(&b["created"].as_str()));
            update(&self.ui, |u| u.set_relations(graph));
        }
        let mut counts = [0u64; 10];
        counts[0] = records.len() as u64;
        counts[3] = self.db.usage().await? as u64;
        let mut rows = vec![];
        let events = self.db.events().await?;
        for r in records {
            for f in &r.findings {
                counts[1] += 1;
                let i = match f.severity.as_str() {
                    "Critical" => 4,
                    "High" => 5,
                    "Medium" => 6,
                    "Low" => 7,
                    _ => 8,
                };
                counts[i] += 1;
                if page == 5 && matches_finding(filter, &f.severity, &f.status) {
                    rows.push(Item(
                        f.title.clone(),
                        format!("{}  ·  {}  ·  {}", r.name, f.agent, f.status),
                        f.severity.clone(),
                        format!("f:{}", f.id),
                    ));
                }
            }
            let show = match page {
                0 | 7 | 8 | 9 | 10 => true,
                3 => matches!(r.category.as_str(), "Network" | "Wireless"),
                4 => r.category == "Wireless",
                6 => r.category == "Audit",
                _ => false,
            };
            if show {
                rows.push(Item(
                    r.name.clone(),
                    if page == 7 {
                        format!("{} B  ·  SHA-256  {}", r.bytes, r.sha256)
                    } else {
                        format!(
                            "{}  ·  {}",
                            r.created.chars().take(10).collect::<String>(),
                            r.summary
                        )
                    },
                    r.category.clone(),
                    format!("r:{}", r.id),
                ));
            }
        }
        counts[2] = counts[4];
        if page == 0 {
            rows.truncate(8);
        }
        if page == 2 {
            for (i, (name, hint)) in agents::ROLES.iter().enumerate() {
                rows.push(Item(
                    (*name).into(),
                    (*hint).into(),
                    if i == 0 { "DAG".into() } else { "AI".into() },
                    format!("a:{i}"),
                ));
            }
        }
        if page == 2 {
            rows.extend(self.profile_rows().await?);
        }
        if page == 11 {
            for (i, e) in events.iter().enumerate() {
                rows.push(Item(
                    traffic::mask(e),
                    "UTC".into(),
                    String::new(),
                    format!("e:{i}"),
                ));
            }
        }
        if page == 8 && !query.trim().is_empty() {
            rows.clear();
            self.results = self.retrieve(query).await?;
            for (i, (key, s)) in self.results.iter().enumerate() {
                let doc = key.split('#').next().unwrap_or_default();
                let name = records
                    .iter()
                    .find(|r| r.id == doc)
                    .map_or(doc, |r| &r.name);
                rows.push(Item(
                    name.into(),
                    s.replace(['\n', '\r'], " "),
                    format!("#{}", key.split('#').next_back().unwrap_or("")),
                    format!("s:{i}"),
                ));
            }
        }
        if page != 8 && !query.trim().is_empty() {
            let term = query.trim().to_lowercase();
            rows.retain(|i| {
                [&i.0, &i.1, &i.2]
                    .iter()
                    .any(|s| s.to_lowercase().contains(&term))
            });
        }
        let total = rows.len();
        let offset = if offset >= total { 0 } else { offset };
        let activity_log = events.iter().map(|e| traffic::mask(e)).collect::<Vec<_>>();
        let log = events
            .iter()
            .take(10)
            .map(|s| {
                s.split_whitespace()
                    .map(|w| {
                        if w.len() == 36 && w.matches('-').count() == 4 {
                            w.chars().take(8).collect::<String>()
                        } else {
                            w.to_owned()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
                    .replacen('T', " ", 1)
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let vis = rows.into_iter().skip(offset).take(25).collect::<Vec<_>>();
        update(&self.ui, move |u| {
            u.set_counts(model(counts.into_iter().map(|v| v.to_string()).collect()));
            u.set_log(traffic::mask(&log));
            u.set_activity_log(activity_log);
            {
                u.set_for_page(page);
                u.set_rows(model(vis.into_iter().map(Item::row).collect()));
                u.set_total(total as i32);
                u.set_offset(offset as i32);
            }
        });
        if page == 1 {
            self.render_chat().await?;
        }
        Ok(())
    }
    pub async fn open(&mut self, key: &str) -> Result<()> {
        let (kind, k) = key.split_once(':').context("Invalid selection")?;
        match kind {
            "p" => return self.open_profile(k).await,
            "a" => {
                let (name, desc) = agents::ROLES.get(k.parse::<usize>()?).context("Role")?;
                let provider = self.builtin_provider(name).await?;
                self.modal(
                    11,
                    name.to_string(),
                    format!(
                        "{desc}\n\n{} · {}\n{} tokens   /   {} s\n\n{}\n\n{}",
                        provider.route(),
                        provider.model,
                        provider.token_budget,
                        provider.timeout_secs,
                        if k == "0" {
                            "Question → Specialist → Review → Answer"
                        } else {
                            "Question → Specialist → Answer"
                        },
                        "Read-only context · No shell · No autonomous tool calls"
                    ),
                );
            }
            "r" => {
                let r = self.records.iter().find(|r| r.id == k).context("Record")?;
                self.doc = r.id.clone();
                let mut body = format!(
                    "{}\n{}\n\nSHA-256\n{}\n\n{} B   ·   {} ms\n{}\n\n{}",
                    r.created,
                    r.id,
                    r.sha256,
                    r.bytes,
                    r.elapsed_ms,
                    r.summary,
                    r.details.join("\n")
                );
                for f in &r.findings {
                    body.push_str(&format!(
                        "\n\n{} · {} · {}\n{}\n{}",
                        f.severity, f.title, f.status, f.evidence, f.remediation
                    ));
                }
                update(&self.ui, |u| {
                    u.set_capture_record(matches!(r.category.as_str(), "Network" | "Wireless"))
                });
                self.modal(4, r.name.clone(), body);
            }
            "f" => {
                let (r, f) = self
                    .records
                    .iter()
                    .find_map(|r| r.findings.iter().find(|f| f.id == k).map(|f| (r, f)))
                    .context("Finding")?;
                self.doc = r.id.clone();
                self.finding = f.id.clone();
                let status = f.status.clone();
                let history = self.db.finding_history(&f.id).await?;
                let mut review = String::new();
                if !history.is_empty() {
                    review.push_str("\n\nReview history · UTC · latest 50");
                    for (ts, state) in history {
                        review.push_str(&format!("\n{ts}  ·  {state}"));
                    }
                }
                update(&self.ui, move |u| u.set_current_status(status));
                self.modal(
                    5,
                    f.title.clone(),
                    format!(
                        "{}   ·   {}   ·   {}\n{}   ·   {}\n\n{}\n{}\n\n{}\n\n{}\n\nSHA-256\n{}\n\nID  {}{}",
                        f.severity,
                        f.agent,
                        f.confidence,
                        r.created,
                        r.category,
                        r.name,
                        r.id,
                        f.evidence,
                        f.remediation,
                        r.sha256,
                        f.id,
                        review
                    ),
                );
            }
            "s" => {
                let (key, body) = self
                    .results
                    .get(k.parse::<usize>()?)
                    .context("Search result")?;
                self.modal(11, key.clone(), body.clone());
            }
            "e" => {
                let events = self.db.events().await?;
                self.modal(
                    11,
                    "History".into(),
                    traffic::mask(events.get(k.parse::<usize>()?).context("Event")?),
                );
            }
            _ => anyhow::bail!("Unknown selection"),
        }
        Ok(())
    }
}
