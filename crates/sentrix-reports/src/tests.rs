use crate::*;
use serde_json::json;
use std::io::{Cursor, Read};

fn record() -> Value {
    json!({
        "id":"record-1","name":"=5+2","sha256":"A".repeat(64),"category":"Nhật ký",
        "summary":"Kiểm tra đăng nhập", "created":"2026-01-01T00:00:00Z",
        "details":["<script>alert('x')</script>", "A&B"],
        "findings":[{"id":"finding-1","title":"Cảnh báo xác thực","severity":"High",
         "evidence":"Dòng 9 & \"10\"","remediation":"Kiểm tra quyền truy cập","status":"Open"}],
        "unknown_secret":"do-not-export"
    })
}

#[test]
fn exports_escaped_data_and_rejects_unknown_formats() -> Result<()> {
    let records = [record()];
    let output = |ext| -> Result<String> {
        Ok(String::from_utf8(render(
            ext,
            true,
            "Phòng thủ",
            &records,
        )?)?)
    };
    let html = output("html")?;
    assert!(html.contains("&lt;script&gt;") && !html.contains("<script>"));
    let md = output("md")?;
    assert!(md.contains("Báo cáo bảo mật") && !md.contains("<script>"));
    let csv = output("csv")?;
    assert!(csv.contains("\"'=5+2\"") && csv.contains("\"\"10\"\""));
    let json = output("json")?;
    assert!(!json.contains("do-not-export"));
    assert_eq!(
        serde_json::from_str::<Value>(&json)?["records"][0]["name"],
        "=5+2"
    );
    assert!(output("exe").is_err());
    Ok(())
}

#[test]
fn docx_is_a_well_formed_package() -> Result<()> {
    let bytes = render("docx", true, "Phòng thủ", &[record()])?;
    let mut zip = zip::ZipArchive::new(Cursor::new(&bytes))?;
    assert_eq!(zip.len(), 7);
    for i in 0..zip.len() {
        let mut part = zip.by_index(i)?;
        if part.name()? == "word/media/logo.png" {
            let mut magic = [0u8; 8];
            part.read_exact(&mut magic)?;
            assert_eq!(&magic, b"\x89PNG\r\n\x1A\n");
            continue;
        }
        let mut xml = String::new();
        part.read_to_string(&mut xml)?;
        if part.name()? == "word/document.xml" {
            assert!(xml.contains("Báo cáo bảo mật") && xml.contains("A&amp;B"));
            assert!(!xml.contains("<script>"));
        }
        let mut reader = quick_xml::Reader::from_str(&xml);
        while !matches!(reader.read_event()?, quick_xml::events::Event::Eof) {}
    }
    if let Some(path) = std::env::var_os("SENTRIX_REPORT_TEST_DIR") {
        std::fs::write(std::path::PathBuf::from(path).join("report.docx"), bytes)?;
    }
    Ok(())
}

#[test]
fn pdf_embeds_searchable_vietnamese_and_wraps_long_lines() -> Result<()> {
    let mut r = record();
    r["details"] = json!(["0123456789".repeat(900)]);
    let bytes = render("pdf", true, "Phòng thủ", &[r])?;
    let doc = lopdf::Document::load_mem(&bytes)?;
    assert!(doc.get_pages().len() >= 3);
    let text = doc.extract_text(&[1])?;
    assert!(text.contains("Báo cáo bảo mật"));
    if let Some(path) = std::env::var_os("SENTRIX_REPORT_TEST_DIR") {
        std::fs::write(std::path::PathBuf::from(path).join("report.pdf"), bytes)?;
    }
    Ok(())
}

#[test]
fn refuses_unsourced_findings_and_handles_empty_scope() -> Result<()> {
    let mut r = record();
    r["findings"][0]["evidence"] = json!(" ");
    assert!(render("pdf", false, "Scope", &[r]).is_err());
    let md = String::from_utf8(render("md", false, "Scope", &[])?)?;
    assert!(md.contains("No findings recorded"));
    Ok(())
}
