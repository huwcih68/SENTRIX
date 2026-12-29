#![forbid(unsafe_code)]
pub mod agents;
mod backup;
pub mod db;
pub mod exposure;
pub mod ingest;
pub mod review;
mod semantic;
pub use db::Store;
use serde::{Deserialize, Serialize};
pub fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}
pub fn now() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<sentrix_network::FrameLink>,
    pub id: String,
    pub title: String,
    pub severity: String,
    pub evidence: String,
    pub remediation: String,
    pub status: String,
    pub agent: String,
    pub confidence: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub name: String,
    pub sha256: String,
    pub bytes: u64,
    pub category: String,
    pub summary: String,
    pub created: String,
    pub details: Vec<String>,
    pub findings: Vec<Finding>,
    pub elapsed_ms: u64,
}
pub const STATES: [&str; 5] = [
    "Open",
    "Investigating",
    "Confirmed",
    "False Positive",
    "Resolved",
];
#[derive(thiserror::Error, Debug)]
pub enum InputError {
    #[error("Đã hủy tác vụ")]
    Cancelled,
    #[error("Chỉ nhận tệp thường, không dùng liên kết")]
    Path,
    #[error("Tệp vượt giới hạn dung lượng")]
    Limit,
}
