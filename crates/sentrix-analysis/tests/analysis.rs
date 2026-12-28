use anyhow::Result;
use sentrix_analysis::{RuleSet, analyze, analyze_with_rules};
use std::{
    io::{Cursor, Write},
    sync::atomic::AtomicBool,
};

static RUN: AtomicBool = AtomicBool::new(false);

#[test]
fn log_correlation_requires_same_ip_and_restarts_after_success() -> Result<()> {
    let mut text =
        "Dec 26 22:09:18 host sshd[31]: Failed password for user from 192.0.2.1 port 7 ssh2\n"
            .repeat(5);
    text += "sshd: Accepted publickey for other from 192.0.2.2 port 1\n";
    text += "sshd: Accepted publickey for user from 192.0.2.1 port 7\n";
    text += "sshd: Accepted password for user from 192.0.2.1 port 7\n";
    let output = analyze("auth.log", text.as_bytes(), &RUN)?;
    assert_eq!(output.category, "Logs");
    assert_eq!(output.findings.len(), 2);
    assert!(output.findings[0].evidence.contains("1–5"));
    assert!(output.findings[1].evidence.contains("1–7"));
    assert!(output.details.join("\n").contains("Dec 26 22:09:18"));
    Ok(())
}

#[test]
fn eve_and_windows_export_preserve_line_and_packet_numbers() -> Result<()> {
    let input = br#"{"event_type":"flow","flow_id":28}
{"event_type":"alert","src_ip":"192.0.2.1","pcap_cnt":42,"alert":{"signature_id":921,"severity":1,"signature":"NOT EXPORTED"}}
{"Event":{"System":{"EventID":"1102"}}}
{"event_type":"tool_call","agent_id":"a","status":"denied"}
{invalid"#;
    let output = analyze("eve.json", input, &RUN)?;
    assert_eq!(output.category, "Threat");
    assert_eq!(output.findings.len(), 3);
    assert!(output.findings[0].title.contains("921"));
    assert_eq!(output.findings[0].severity, "High");
    assert!(output.findings[0].evidence.starts_with("Dòng 2"));
    assert!(output.findings[0].evidence.contains("42"));
    assert!(output.findings[1].evidence.contains("T1070.001"));
    assert!(!format!("{:?}", output.findings).contains("NOT EXPORTED"));
    assert!(output.details.join("\n").contains("Bỏ qua 1"));
    Ok(())
}

#[test]
fn http_firewall_and_application_metrics() -> Result<()> {
    let data =
        br#"192.0.2.5 - - [04/Mar/2025:22:10:00 +0000] "GET /notfound HTTP/1.1" 404 24 "-" "-"
kernel: [UFW BLOCK] SRC=192.0.2.10 DST=192.0.2.1
service: ERROR database offline
{"level":"warn","timestamp":"2026-01-01T12:00:00Z"}"#;
    let result = analyze("access.log", data, &RUN)?;
    let details = result.details.join("\n");
    assert!(details.contains("4xx 1"));
    assert!(details.contains("chặn 1"));
    assert!(details.contains("Cảnh báo 1"));
    assert!(details.contains("Lỗi 1"));
    assert!(result.findings.is_empty());
    Ok(())
}

#[test]
fn config_checks_respect_file_type_comments_and_first_global_ssh_value() -> Result<()> {
    let data = b"# PermitRootLogin yes\nPermitRootLogin no\nPermitRootLogin yes\nPasswordAuthentication yes # reviewed\nMatch User somebody\nPermitEmptyPasswords yes\n";
    let result = analyze("sshd_config", data, &RUN)?;
    assert_eq!(result.category, "Audit");
    assert_eq!(result.findings.len(), 1);
    assert!(result.findings[0].evidence.starts_with("Dòng 4"));
    assert!(analyze("notes.md", data, &RUN)?.findings.is_empty());
    let tls = b"ssl_protocols TLSv1.2 TLSv1.3;\nSSLProtocol all -SSLv3 -TLSv1 -TLSv1.1\nssl_protocols TLSv1 TLSv1.2;\n";
    assert_eq!(analyze("nginx.conf", tls, &RUN)?.findings.len(), 1);
    assert_eq!(
        analyze(
            "compose.yml",
            b"services:\n  svc:\n    privileged: true\n",
            &RUN
        )?
        .findings
        .len(),
        1
    );
    assert_eq!(
        analyze("iptables.rules", b"-P INPUT ACCEPT\n-P OUTPUT ACCEPT", &RUN)?
            .findings
            .len(),
        1
    );
    Ok(())
}

#[test]
fn sbom_matches_exact_purl_and_excludes_resolved_vex() -> Result<()> {
    let input = br#"{
 "bomFormat":"CycloneDX",
 "components":[
 {"name":"p","purl":"pkg:cargo/p@2","version":"2"},
 {"name":"p","purl":"pkg:cargo/p@3","version":"3"}],
 "vulnerabilities":[{"id":"CVE-2024-1234","analysis":{"state":"resolved"}},
 {"id":"CVE-2025-12345"}]
}"#;
    let mut rules = RuleSet::default();
    rules.add_cve("pkg:cargo/p@2", "CVE-2023-1000")?;
    let result = analyze_with_rules("bom.json", input, &RUN, &rules)?;
    assert_eq!(result.category, "Audit");
    assert_eq!(result.findings.len(), 2);
    assert!(
        result.findings[0]
            .evidence
            .contains("Dòng 4 · /components/0")
    );
    assert!(
        result.findings[1]
            .evidence
            .contains("Dòng 7 · /vulnerabilities/1/id")
    );
    assert!(rules.add_cve("pkg:cargo/p", "CVE-2024-1234").is_err());
    assert!(rules.add_cve("pkg:cargo/p@2", "not-cve").is_err());
    let spdx = br#"{"spdxVersion":"SPDX-2.3","packages":[{"versionInfo":"2","externalRefs":[{"referenceType":"purl","referenceLocator":"pkg:cargo/p@2"}]}]}"#;
    assert_eq!(
        analyze_with_rules("deps.json", spdx, &RUN, &rules)?
            .findings
            .len(),
        1
    );
    Ok(())
}

#[test]
fn sigma_selection_is_conjunctive_and_rejects_unsupported_expressions() -> Result<()> {
    let source = "title: Blocked tool\nlevel: high\ndetection:\n  selection:\n    event_type: tool_call\n    status|startswith: [den, block]\n  condition: selection\n";
    let mut rules = RuleSet::default();
    rules.add_sigma(source)?;
    assert!(
        rules
            .add_sigma(&source.replace("startswith", "re"))
            .is_err()
    );
    assert!(
        rules
            .add_sigma(&source.replace("condition: selection", "condition: not selection"))
            .is_err()
    );
    assert!(rules.add_sigma(&source.replace("tool_call", "*")).is_err());
    let input = br#"{"event_type":"other","status":"denied"}
{"event_type":"tool_call","status":"ALLOWED"}
{"event_type":"tool_call","status":"BLOCKED"}"#;
    let output = analyze_with_rules("events.ndjson", input, &RUN, &rules)?;
    assert_eq!(output.findings.len(), 1);
    assert_eq!(output.findings[0].severity, "High");
    assert!(output.findings[0].evidence.starts_with("Dòng 3"));
    assert!(analyze("events.ndjson", input, &RUN)?.findings.is_empty());
    Ok(())
}

#[test]
fn yara_requires_literal_and_ioc_requires_exact_token() -> Result<()> {
    let mut rules = RuleSet::default();
    rules.add_yara(r#"rule Note { strings: $x = "example mark" nocase condition: $x }"#)?;
    assert!(
        rules
            .add_yara(r#"rule Bad { strings: $a = "x" condition: $b }"#)
            .is_err()
    );
    assert!(
        rules
            .add_yara(r#"rule Bad { strings: $a = /abc/ condition: $a }"#)
            .is_err()
    );
    rules.add_ioc("192.0.2.1")?;
    rules.add_ioc("example.org")?;
    rules.add_ioc("2001:db8::1")?;
    assert!(rules.add_ioc("bad value").is_err());
    let data = b"192.0.2.10 sub.example.org\n192.0.2.1:443\nEXAMPLE MARK\nhttps://EXAMPLE.org/path\n[2001:db8::1]:443";
    let result = analyze_with_rules("notes.txt", data, &RUN, &rules)?;
    assert_eq!(result.findings.len(), 4);
    assert!(result.findings[1].evidence.contains("Dòng 3"));
    Ok(())
}

#[test]
fn text_masks_secrets_and_accepts_utf16_with_bom() -> Result<()> {
    let input = "\u{feff}Chào bạn\napi_key = test-key\nAuthorization: Bearer test\n-----BEGIN RSA PRIVATE KEY-----\nprivate contents\n-----END RSA PRIVATE KEY-----\n{\"password\":\"a b c\"}";
    let data = input
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    let result = analyze("docs.txt", &data, &RUN)?;
    assert!(result.text.starts_with("Chào bạn\n"));
    assert_eq!(result.text.matches("[Đã ẩn]").count(), 6);
    assert!(!result.text.contains("test-key"));
    assert!(!result.text.contains("private contents"));
    Ok(())
}

fn docx(xml: &str) -> Result<Vec<u8>> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    writer.start_file(
        "word/document.xml",
        zip::write::SimpleFileOptions::default(),
    )?;
    writer.write_all(xml.as_bytes())?;
    writer.start_file("../untrusted.txt", zip::write::SimpleFileOptions::default())?;
    writer.write_all(b"not body text")?;
    Ok(writer.finish()?.into_inner())
}

#[test]
fn docx_preserves_unicode_runs_entities_and_ignores_unrelated_zip_entries() -> Result<()> {
    let data = docx(
        r#"<w:document xmlns:w="urn:example"><w:p><w:r><w:t>Việt </w:t><w:t>Nam &amp; &#x41;</w:t></w:r></w:p></w:document>"#,
    )?;
    assert_eq!(analyze("A.DOCX", &data, &RUN)?.text, "Việt Nam & A\n");
    let dtd = docx(r#"<!DOCTYPE a [<!ENTITY b "bad">]><t>&b;</t>"#)?;
    assert!(analyze("a.docx", &dtd, &RUN).is_err());
    let truncated = docx("<t>abc")?;
    assert!(analyze("a.docx", &truncated, &RUN).is_err());
    Ok(())
}

#[test]
fn pdf_reads_text_and_has_a_page_anchor() -> Result<()> {
    use lopdf::{Document, Stream, dictionary};
    let mut pdf = Document::with_version("1.5");
    let pages = pdf.new_object_id();
    let font = pdf.add_object(
        dictionary! {"Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica"},
    );
    let content = pdf.add_object(Stream::new(
        dictionary! {},
        b"BT /F1 12 Tf 72 720 Td (Hello PDF) Tj ET".to_vec(),
    ));
    let page = pdf.add_object(dictionary! {
        "Type" => "Page", "Parent" => pages, "Contents" => content,
        "MediaBox" => vec![0.into(),0.into(),595.into(),842.into()],
        "Resources" => dictionary! {"Font" => dictionary! {"F1" => font}}
    });
    pdf.objects.insert(
        pages,
        dictionary! {"Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1}.into(),
    );
    let catalog = pdf.add_object(dictionary! {"Type" => "Catalog", "Pages" => pages});
    pdf.trailer.set("Root", catalog);
    let mut data = Vec::new();
    pdf.save_to(&mut data)?;
    let result = analyze("reference.pdf", &data, &RUN)?;
    assert!(result.text.contains("[Trang 1]"));
    assert!(result.text.contains("Hello PDF"));
    Ok(())
}

#[test]
fn malformed_and_over_limit_inputs_are_rejected_without_exposing_contents() -> Result<()> {
    for (name, input) in [
        ("a.log", &b""[..]),
        ("bad.pdf", b"%PDF-invalid"),
        ("a.docx", b"not zip"),
        ("a.log", b"abc\0"),
        ("a.txt", b"\xff\xfeU"),
    ] {
        assert!(analyze(name, input, &RUN).is_err());
    }
    assert!(analyze("x.txt", b"ok", &AtomicBool::new(true)).is_err());
    assert!(analyze("x.txt", &vec![b'x'; 131073], &RUN).is_err());
    let output = analyze(
        "eve.json",
        "{\"event_type\":\"alert\",\"alert\":{\"severity\":1}}\n"
            .repeat(600)
            .as_bytes(),
        &RUN,
    )?;
    assert_eq!(output.findings.len(), 500);
    assert!(output.details[0].contains("500"));
    Ok(())
}
