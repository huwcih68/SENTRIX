use crate::{Analysis, RuleSet, checkpoint, rules::is_cve};
use anyhow::{Result, anyhow, ensure};
use serde::Deserialize;
use serde_json::{Value, value::RawValue};
use std::{collections::HashSet, sync::atomic::AtomicBool};

pub(super) struct Audit {
    config: bool,
    docker: bool,
    sbom: bool,
    seen: HashSet<String>,
    in_match: bool,
}

impl Audit {
    pub(super) fn new(file: &str, ext: &str) -> Self {
        Self {
            config: matches!(ext, "conf" | "cfg" | "cnf" | "rules" | "config" | "nft")
                || matches!(
                    file,
                    "sshd_config" | "iptables" | "iptables-save" | "nftables" | "ufw" | "firewall"
                ),
            docker: matches!(
                file,
                "docker-compose.yaml" | "docker-compose.yml" | "compose.yaml" | "compose.yml"
            ),
            sbom: false,
            seen: HashSet::new(),
            in_match: false,
        }
    }
    pub(super) fn active(&self) -> bool {
        self.config || self.docker || self.sbom
    }
    pub(super) fn is_sbom(&self) -> bool {
        self.sbom
    }
    pub(super) fn finish(&self, out: &mut Analysis) {
        if !self.sbom {
            out.detail("Kiểm tra tĩnh. Cần xác minh hiệu lực theo vị trí, phạm vi và cấu hình được nạp kèm.".into());
        }
    }

    pub(super) fn check(&mut self, n: usize, line: &str, out: &mut Analysis) {
        if !(self.config || self.docker) {
            return;
        }
        let line = line
            .split('#')
            .next()
            .unwrap_or_default()
            .trim()
            .trim_end_matches(';')
            .to_ascii_lowercase();
        if line.is_empty() {
            return;
        }
        if self.docker {
            let Some((key, value)) = line.split_once(':') else {
                return;
            };
            if key.trim() == "privileged" && value.trim().trim_matches(['"', '\'']) == "true" {
                out.add("High", "Container yêu cầu đặc quyền", format!("Dòng {n} · privileged: true"),
                    "Xác nhận nhu cầu cấp quyền, ưu tiên từng capability tối thiểu và rà soát thiết bị được gắn.");
            }
            if line.contains("/var/run/docker.sock:") || line.ends_with("/var/run/docker.sock") {
                out.add("High", "Tham chiếu Docker socket", format!("Dòng {n} · docker.sock"),
                    "Kiểm tra volume và quyền điều khiển Docker daemon. Loại bỏ quyền truy cập không cần thiết.");
            }
            return;
        }
        let mut parts = line
            .split(|c: char| c.is_ascii_whitespace() || c == '=')
            .filter(|p| !p.is_empty());
        let Some(key) = parts.next() else { return };
        let Some(value) = parts.next().map(|s| s.trim_matches('"')) else {
            return;
        };
        if key == "match" {
            self.in_match = true;
            return;
        }
        let ssh = matches!(
            key,
            "permitrootlogin" | "passwordauthentication" | "permitemptypasswords"
        );
        if ssh && (self.in_match || !self.seen.insert(key.to_owned())) {
            return;
        }
        let (severity, title, evidence, fix) = match (key, value) {
            ("permitrootlogin", "yes") => (
                "High",
                "SSH cho phép đăng nhập root trực tiếp",
                "PermitRootLogin yes",
                "Kiểm tra tài khoản quản trị thay thế và đặt PermitRootLogin no khi phù hợp.",
            ),
            ("passwordauthentication", "yes") => (
                "Low",
                "SSH bật xác thực bằng mật khẩu",
                "PasswordAuthentication yes",
                "Xác minh cơ chế xác thực khác đã sẵn sàng trước khi tắt đăng nhập bằng mật khẩu.",
            ),
            ("permitemptypasswords", "yes") => (
                "High",
                "SSH cho phép mật khẩu rỗng trong cấu hình",
                "PermitEmptyPasswords yes",
                "Đặt PermitEmptyPasswords no và rà soát chính sách xác thực thực tế.",
            ),
            ("ssl_protocols" | "sslprotocol", _)
                if std::iter::once(value).chain(parts.clone()).any(|p| {
                    matches!(
                        p.trim_start_matches('+'),
                        "sslv2" | "sslv3" | "tlsv1" | "tlsv1.0" | "tlsv1.1"
                    )
                }) =>
            {
                (
                    "Medium",
                    "Khai báo phiên bản SSL/TLS cũ",
                    "SSLProtocol / ssl_protocols · SSL hoặc TLS < 1.2",
                    "Kiểm tra cấu hình hiệu lực, chỉ cho phép TLS 1.2 và 1.3 nếu hệ thống tương thích.",
                )
            }
            (":input", "accept") | ("-p", "input")
                if key == ":input" || line.split_whitespace().nth(2) == Some("accept") =>
            {
                (
                    "Low",
                    "Chính sách mặc định INPUT là ACCEPT",
                    "INPUT ACCEPT",
                    "Xem thứ tự các luật và đặc biệt các luật chặn trước khi đánh giá khả năng truy cập.",
                )
            }
            ("status:", "inactive") => (
                "Medium",
                "Trạng thái tường lửa được báo là tắt",
                "Status: inactive",
                "Xác nhận nguồn báo cáo và kiểm tra lớp tường lửa khác của máy.",
            ),
            _ => return,
        };
        out.add(severity, title, format!("Dòng {n} · {evidence}"), fix);
    }

    pub(super) fn sbom(
        &mut self,
        text: &str,
        out: &mut Analysis,
        rules: &RuleSet,
        cancelled: &AtomicBool,
    ) -> Result<()> {
        if !text.contains("\"bomFormat\"") && !text.contains("\"spdxVersion\"") {
            return Ok(());
        }
        let Ok(bom) = serde_json::from_str::<Bom<'_>>(text) else {
            out.detail("Không đọc được cấu trúc SBOM, chỉ lập chỉ mục văn bản.".into());
            return Ok(());
        };
        let (kind, path, components) = if bom.bom_format.as_deref() == Some("CycloneDX") {
            ("CycloneDX", "components", bom.components)
        } else if bom
            .spdx_version
            .as_deref()
            .is_some_and(|v| v.starts_with("SPDX-"))
        {
            ("SPDX", "packages", bom.packages)
        } else {
            return Ok(());
        };
        ensure!(
            components.len() + bom.vulnerabilities.len() <= 20_000,
            "SBOM vượt quá 20.000 mục"
        );
        self.sbom = true;
        let newlines: Vec<_> = text.match_indices('\n').map(|(i, _)| i).collect();
        let line_of = |raw: &RawValue| {
            let pos = (raw.get().as_ptr() as usize).saturating_sub(text.as_ptr() as usize);
            newlines.partition_point(|&i| i < pos) + 1
        };
        let mut missing = 0;
        let mut purls = 0;
        for (i, item) in components.iter().enumerate() {
            checkpoint(cancelled)?;
            let component: Value = serde_json::from_str(item.get())
                .map_err(|_| anyhow!("Thành phần SBOM không hợp lệ"))?;
            let line = line_of(item);
            if !component["version"]
                .as_str()
                .or_else(|| component["versionInfo"].as_str())
                .is_some_and(|v| !v.trim().is_empty())
            {
                missing += 1;
                out.add(
                    "Informational",
                    "Thành phần thiếu phiên bản",
                    format!("Dòng {line} · /{path}/{i}"),
                    "Bổ sung phiên bản để xác minh phạm vi ảnh hưởng.",
                );
            }
            let purl = component["purl"].as_str().or_else(|| {
                component["externalRefs"]
                    .as_array()?
                    .iter()
                    .find(|r| r["referenceType"] == "purl")?["referenceLocator"]
                    .as_str()
            });
            if let Some(id) = purl {
                purls += 1;
                for cve in rules.cves(id) {
                    out.add("Medium", &format!("Khớp danh mục nội bộ · {cve}"), format!("Dòng {line} · /{path}/{i} · PURL khớp chính xác"),
                        "Kiểm tra thông báo nhà cung cấp, bản vá backport và phiên bản thực tế trước khi xác nhận.");
                }
            }
        }
        let mut declared = 0;
        for (i, item) in bom.vulnerabilities.iter().enumerate() {
            checkpoint(cancelled)?;
            let v: Value = serde_json::from_str(item.get())
                .map_err(|_| anyhow!("Mục lỗ hổng SBOM không hợp lệ"))?;
            let Some(cve) = v["id"].as_str().filter(|s| is_cve(s)) else {
                continue;
            };
            declared += 1;
            let status = v["analysis"]["state"].as_str().unwrap_or_default();
            if matches!(
                status,
                "resolved" | "resolved_with_pedigree" | "false_positive" | "not_affected"
            ) {
                continue;
            }
            out.add(
                "Informational",
                &format!("SBOM khai báo {cve}"),
                format!("Dòng {} · /vulnerabilities/{i}/id", line_of(item)),
                "Kiểm tra mục affects và trạng thái VEX trước khi kết luận tài sản bị ảnh hưởng.",
            );
        }
        out.detail(format!("{kind} · {} thành phần cấp đầu · {missing} thiếu phiên bản · {purls} PURL · {declared} CVE khai báo", components.len()));
        out.detail(format!(
            "Danh mục cục bộ có {} PURL. Không tra cứu mạng.",
            rules.cve_count()
        ));
        Ok(())
    }
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Bom<'a> {
    bom_format: Option<String>,
    spdx_version: Option<String>,
    #[serde(borrow)]
    components: Vec<&'a RawValue>,
    #[serde(borrow)]
    packages: Vec<&'a RawValue>,
    #[serde(borrow)]
    vulnerabilities: Vec<&'a RawValue>,
}
