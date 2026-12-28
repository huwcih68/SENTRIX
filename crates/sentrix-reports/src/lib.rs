//! Workspace report exporters.
#![forbid(unsafe_code)]

mod docx;
mod pdf;
mod text;

use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// Project the input onto an allowlist. New fields (e.g. chat history or provider
// configuration) cannot silently appear in an exported report.
#[derive(Deserialize, Serialize)]
struct Record<'a> {
    id: &'a str,
    name: &'a str,
    sha256: &'a str,
    category: &'a str,
    summary: &'a str,
    created: &'a str,
    #[serde(default)]
    bytes: Option<u64>,
    #[serde(default)]
    elapsed_ms: Option<u64>,
    details: Vec<&'a str>,
    findings: Vec<Finding<'a>>,
}

#[derive(Deserialize, Serialize)]
struct Finding<'a> {
    id: &'a str,
    title: &'a str,
    severity: &'a str,
    status: &'a str,
    evidence: &'a str,
    remediation: &'a str,
    #[serde(default)]
    agent: &'a str,
    #[serde(default)]
    confidence: &'a str,
}

#[derive(Serialize)]
struct Report<'a> {
    workspace: &'a str,
    language: &'static str,
    records: Vec<Record<'a>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Title,
    Heading,
    Label,
    Body,
    Metadata,
    Bar(u8),
}

struct Block(Style, String);

fn label(value: &str, vi: bool) -> &str {
    if !vi {
        return value;
    }
    match value {
        "Critical" => "Nghiêm trọng",
        "High" => "Cao",
        "Medium" => "Trung bình",
        "Low" => "Thấp",
        "Informational" => "Thông tin",
        "Open" => "Mới ghi nhận",
        "Investigating" => "Đang xác minh",
        "Confirmed" => "Đã xác nhận",
        "False Positive" => "Cảnh báo nhầm",
        "Resolved" => "Đã xử lý",
        _ => value,
    }
}

/// Render a snapshot. No filesystem access, network requests or external converters.
pub fn render(
    format: &str,
    vietnamese: bool,
    workspace: &str,
    records: &[Value],
) -> Result<Vec<u8>> {
    let report = Report {
        workspace,
        language: if vietnamese { "vi" } else { "en" },
        records: records
            .iter()
            .map(Record::deserialize)
            .collect::<Result<_, _>>()?,
    };
    ensure!(
        report
            .records
            .iter()
            .all(|r| r.findings.iter().all(|f| !f.evidence.trim().is_empty())),
        "Finding missing evidence"
    );
    match format {
        "json" => Ok(serde_json::to_vec_pretty(&report)?),
        "csv" => Ok(text::csv(&report)),
        "pdf" => pdf::render(&report.blocks()),
        "docx" => docx::render(&report.blocks()),
        "md" | "markdown" => Ok(text::markdown(&report.blocks())),
        "html" => Ok(text::html(&report.blocks(), report.language)),
        _ => bail!("Unsupported report format"),
    }
}

impl Report<'_> {
    fn blocks(&self) -> Vec<Block> {
        use Style::*;
        let vi = self.language == "vi";
        let tr = |en: &'static str, vn: &'static str| if vi { vn } else { en };
        let sections = [
            tr("Executive summary", "Tóm tắt điều hành"),
            tr("Scope", "Phạm vi"),
            tr("Methodology", "Phương pháp"),
            tr("Environment", "Môi trường"),
            tr("Security findings", "Phát hiện bảo mật"),
            tr("Technical evidence", "Bằng chứng kỹ thuật"),
            tr("Risk assessment", "Đánh giá rủi ro"),
            tr("Recommended remediation", "Khuyến nghị xử lý"),
            tr("Conclusion", "Kết luận"),
            tr("Appendix", "Phụ lục"),
        ];
        let count = self.records.len();
        let findings: Vec<_> = self
            .records
            .iter()
            .flat_map(|r| r.findings.iter().map(move |f| (r, f)))
            .collect();
        let total = findings.len();
        let active: Vec<_> = findings
            .iter()
            .filter(|(_, f)| !matches!(f.status, "Resolved" | "False Positive"))
            .collect();
        let pending = active.len();
        let urgent = active
            .iter()
            .filter(|(_, f)| matches!(f.severity, "High" | "Critical"))
            .count();
        let heading =
            |index: usize| Block(Heading, format!("{:02}   {}", index + 1, sections[index]));
        let mut b = vec![
            Block(Title, tr("Security assessment", "Báo cáo bảo mật").into()),
            Block(Label, self.workspace.to_owned()),
            Block(Metadata, tr("Contents", "Mục lục").into()),
            Block(
                Body,
                sections
                    .iter()
                    .enumerate()
                    .map(|(i, s)| format!("{:02}  {s}", i + 1))
                    .collect::<Vec<_>>()
                    .join("   /   "),
            ),
            heading(0),
            Block(
                Label,
                if vi {
                    format!("{count} nguồn   /   {total} phát hiện   /   {pending} cần xử lý")
                } else {
                    format!("{count} sources   /   {total} findings   /   {pending} active")
                },
            ),
            Block(
                Body,
                if vi {
                    format!("{urgent} phát hiện mức cao hoặc nghiêm trọng cần ưu tiên xác minh.")
                } else {
                    format!("{urgent} active high or critical findings warrant priority review.")
                },
            ),
            heading(1),
        ];
        for (i, r) in self.records.iter().enumerate() {
            b.push(Block(
                Label,
                format!("[{}]  {}  /  {}", i + 1, r.name, r.category),
            ));
            b.push(Block(Body, r.summary.into()));
        }
        b.extend([
            heading(2),
            Block(Body,tr("Review the recorded observations against each source and its SHA-256 digest. Verify rule matches before drawing conclusions about compromise.",
                "Đối chiếu từng quan sát với nguồn và mã SHA-256 tương ứng. Cần kiểm tra thêm trước khi kết luận có xâm nhập.").into()),
            heading(3),
            Block(Body,format!("SENTRIX {}   /   {} {}   /   {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS,std::env::consts::ARCH, tr("Report host only","Máy tạo báo cáo"))),
            heading(4),
        ]);
        if total == 0 {
            b.push(Block(
                Body,
                tr("No findings recorded.", "Chưa ghi nhận phát hiện.").into(),
            ));
        }
        for (i, (r, f)) in findings.iter().enumerate() {
            b.push(Block(
                Label,
                format!(
                    "F{:03}   {}   /   {}",
                    i + 1,
                    label(f.severity, vi),
                    f.title
                ),
            ));
            b.push(Block(
                Body,
                [
                    r.name,
                    label(f.status, vi),
                    f.agent,
                    label(f.confidence, vi),
                ]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("   /   "),
            ));
            b.push(Block(Metadata, format!("ID   {}", f.id)));
        }
        b.push(heading(5));
        for (i, (_, f)) in findings.iter().enumerate() {
            b.push(Block(Body, format!("F{:03}   {}", i + 1, f.evidence)));
        }
        if total == 0 {
            b.push(Block(
                Body,
                tr(
                    "See the source inventory in the appendix.",
                    "Danh sách nguồn nằm trong phụ lục.",
                )
                .into(),
            ));
        }
        b.push(heading(6));
        b.push(Block(
            Metadata,
            tr(
                "Active findings by severity",
                "Phát hiện đang xử lý theo mức độ",
            )
            .into(),
        ));
        let mut known = 0;
        for name in ["Critical", "High", "Medium", "Low", "Informational"] {
            let n = active.iter().filter(|(_, f)| f.severity == name).count();
            known += n;
            b.push(Block(
                Bar((100 * n / pending.max(1)) as u8),
                format!("{}    {n}", label(name, vi)),
            ));
        }
        if known < pending {
            b.push(Block(
                Body,
                format!(
                    "{}   {}",
                    tr("Unclassified", "Chưa phân loại"),
                    pending - known
                ),
            ));
        }
        b.push(heading(7));
        for (i, (_, f)) in findings.iter().enumerate() {
            b.push(Block(Body, format!("F{:03}   {}", i + 1, f.remediation)));
        }
        if total == 0 {
            b.push(Block(
                Body,
                tr(
                    "Retain the source inventory for later comparison.",
                    "Giữ danh sách nguồn để đối chiếu về sau.",
                )
                .into(),
            ));
        }
        b.extend([
            heading(8),
            Block(Body,tr("Validate open items with the source owner. This review covers only the recorded material and cannot rule out other incidents.",
                "Xác minh các mục còn mở với người quản lý nguồn. Phạm vi chỉ gồm dữ liệu đã ghi nhận, do đó chưa thể loại trừ các sự cố khác.").into()),
            heading(9),
        ]);
        for (i, r) in self.records.iter().enumerate() {
            b.push(Block(Label, format!("[{}]   {}", i + 1, r.name)));
            b.push(Block(
                Metadata,
                format!("ID   {}   /   {}", r.id, r.created),
            ));
            b.push(Block(Metadata, format!("SHA-256   {}", r.sha256)));
            b.extend(r.details.iter().map(|s| Block(Body, (*s).into())));
        }
        b
    }
}

#[cfg(test)]
mod tests;
