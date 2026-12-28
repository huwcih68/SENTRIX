use crate::{Block, Report, Style};

pub(super) fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '\n' | '\r' | '\t' => out.push(' '),
            '\u{fffe}' | '\u{ffff}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {
                out.push('�')
            }
            _ if c.is_control() => out.push('�'),
            _ => out.push(c),
        }
    }
    out
}

pub(super) fn html(blocks: &[Block], language: &str) -> Vec<u8> {
    let mut out = format!(
        r#"<!doctype html><html lang="{language}"><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'"><title>SENTRIX</title>"#
    );
    out.push_str(r#"<style>@page{size:A4;margin:20mm}body{font:11pt/1.54 'Be Vietnam Pro',Arial,sans-serif;max-width:760px;color:#17232e;margin:3em auto;padding:0 2em;overflow-wrap:anywhere}header svg{width:23px;height:23px;margin-right:.65em;vertical-align:middle}header{font-weight:700;color:#08714c;letter-spacing:3px;border-bottom:2px solid #08714c;padding-bottom:1em}h1,h2,h3{break-after:avoid}h2{font-size:15pt;color:#08714c;border-top:1px solid #cee1db;padding-top:12pt}h3{font-size:11pt;margin-bottom:0}p{margin:.3em 0 .8em}small{color:#415960;display:block}div{display:grid;grid-template-columns:12em auto;align-items:center}i{height:8px;background:#078557}</style></head><body><header>"#);
    out.push_str(include_str!("../../../assets/logo.svg"));
    out.push_str("SENTRIX</header>");
    for Block(style, s) in blocks {
        let clean = escaped(s);
        let tag = match style {
            Style::Title => "h1",
            Style::Heading => "h2",
            Style::Label => "h3",
            Style::Metadata => "small",
            Style::Body => "p",
            Style::Bar(percent) => {
                out.push_str(&format!(
                    r#"<div><b>{clean}</b><i style="width:{percent}%"></i></div>"#
                ));
                continue;
            }
        };
        out.push_str(&format!("<{tag}>{clean}</{tag}>"));
    }
    out.push_str("</body></html>");
    out.into_bytes()
}

pub(super) fn markdown(blocks: &[Block]) -> Vec<u8> {
    let mut out = String::from("**SENTRIX**\n\n");
    for Block(style, s) in blocks {
        let (prefix, suffix) = match style {
            Style::Title => ("# ", ""),
            Style::Heading => ("## ", ""),
            Style::Label => ("**", "**"),
            _ => ("", ""),
        };
        out.push_str(prefix);
        for c in s.trim().chars() {
            if c.is_ascii_punctuation() {
                out.push('\\');
            }
            out.push(if c.is_control() { ' ' } else { c });
        }
        out.push_str(suffix);
        out.push_str("\n\n");
    }
    out.into_bytes()
}

fn csv_row(out: &mut String, values: &[&str]) {
    for (i, value) in values.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        let first = value
            .trim_start_matches(|c: char| c.is_whitespace() || c.is_control() || c == '\u{feff}');
        if first.starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠'])
            || value.starts_with(['\r', '\n', '\t'])
        {
            out.push('\'');
        }
        out.push_str(&value.replace('"', "\"\""));
        out.push('"');
    }
    out.push_str("\r\n");
}

pub(super) fn csv(report: &Report<'_>) -> Vec<u8> {
    let mut out = String::from("\u{feff}");
    let fields = if report.language == "vi" {
        [
            "Không gian",
            "ID nguồn",
            "Tên nguồn",
            "SHA-256",
            "Danh mục",
            "Thời gian",
            "Tóm tắt",
            "ID phát hiện",
            "Tiêu đề",
            "Mức độ",
            "Trạng thái",
            "Bằng chứng",
            "Khuyến nghị",
            "Tác nhân",
            "Độ tin cậy",
        ]
    } else {
        [
            "Workspace",
            "Source ID",
            "Source",
            "SHA-256",
            "Category",
            "Timestamp",
            "Summary",
            "Finding ID",
            "Title",
            "Severity",
            "Status",
            "Evidence",
            "Remediation",
            "Agent",
            "Confidence",
        ]
    };
    csv_row(&mut out, &fields);
    for r in &report.records {
        for i in 0..r.findings.len().max(1) {
            let mut row = vec![
                report.workspace,
                r.id,
                r.name,
                r.sha256,
                r.category,
                r.created,
                r.summary,
            ];
            if let Some(f) = r.findings.get(i) {
                row.extend([
                    f.id,
                    f.title,
                    f.severity,
                    f.status,
                    f.evidence,
                    f.remediation,
                    f.agent,
                    f.confidence,
                ]);
            } else {
                row.extend([""; 8]);
            }
            csv_row(&mut out, &row);
        }
    }
    out.into_bytes()
}
