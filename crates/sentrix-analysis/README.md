# sentrix-analysis

Bộ phân tích chỉ đọc byte do ứng dụng cung cấp. Nó không mở đường dẫn từ dữ liệu, kết nối mạng, tải thêm luật, thực thi lệnh hay thay đổi máy. Phải gọi từ worker. Mỗi workspace cấp một `RuleSet` riêng. Đọc tài liệu chứa ví dụ luật không kích hoạt luật.

## Cách sử dụng

```rust
use sentrix_analysis::{RuleSet, analyze_with_rules};
use std::sync::atomic::AtomicBool;

let mut rules = RuleSet::default();
rules.add_ioc("192.0.2.1")?;
let result = analyze_with_rules("access.log", bytes, &AtomicBool::new(false), &rules)?;
```

Các trường bằng chứng trỏ đến dòng đánh số từ 1 trong văn bản, hoặc vị trí JSON và dòng đầu của đối tượng. Dòng PDF/DOCX là dòng trong văn bản trích xuất. PDF có mốc trang. Các chi tiết thời gian giữ thứ tự và giờ gốc của tệp. Cần xác minh đồng hồ, NAT, tài khoản, múi giờ và phạm vi trước khi kết luận từ nhiều sự kiện.

| Dữ liệu | Phạm vi kiểm tra |
| --- | --- |
| Văn bản UTF-8 hoặc UTF-16 có BOM, Markdown, CSV, YAML, JSON, TOML | Văn bản để lập chỉ mục. Không đánh giá cú pháp từng định dạng khi chỉ nhập tài liệu. |
| PDF, DOCX | Lớp văn bản PDF đọc được và phần thân `word/document.xml` của DOCX. Không OCR, không theo liên kết hoặc chạy macro. Không hỗ trợ PDF mã hóa hay đảm bảo bảo toàn bố cục, bảng và thứ tự đọc. |
| `.log`, `.log.*`, `.jsonl`, `.ndjson`, `.eve`, syslog, messages, secure, auth, eve.json | SSH/PAM, UFW, một số bản ghi DROP/REJECT, mã HTTP của access log phổ biến, từ khóa lỗi/cảnh báo, sự kiện ứng dụng JSON. Mốc năm lần xác thực thất bại theo IP trong cùng tệp. Đếm cho đến lần thành công tiếp theo, không áp dụng khoảng thời gian. |
| JSON mỗi dòng | Suricata EVE alert theo SID, mức ưu tiên và số gói nếu có. Windows xuất JSON có EventID 4624, 4625, 1102 hoặc một số cấu trúc lồng. Chưa đọc tệp EVTX nhị phân. Ghi nhận lượt gọi công cụ của agent có `event_type=tool_call`, `agent_id` dạng chuỗi và `status=blocked` hoặc `denied`. |
| `sshd_config`, `.conf`, `.cfg`, `.cnf`, `.rules`, `.config`, `.nft`, `iptables`, `iptables-save`, `ufw`, `firewall`, Compose YAML tên chuẩn | Chỉ thị SSH toàn cục đầu tiên trước Match, tên phiên bản TLS cũ được nêu tường minh, chính sách INPUT ACCEPT, trạng thái inactive, privileged và tham chiếu Docker socket. Chỉ kiểm tra tĩnh theo dòng. Không áp dụng Include, biến môi trường, kế thừa hay suy luận chính sách hiệu lực. |
| CycloneDX và SPDX JSON | Thành phần cấp đầu, phiên bản bị thiếu, đối chiếu PURL cục bộ. Các CVE khai báo trong CycloneDX là thông tin cần xác minh. Bỏ qua trạng thái VEX đã giải quyết, không ảnh hưởng hoặc báo nhầm. Không tải cơ sở dữ liệu CVE. |

## Tập quy tắc hỗ trợ

**Sigma** nhận một tài liệu YAML với một `selection`, trường JSON cấp đầu nối bằng AND, danh sách giá trị nối bằng OR. Tên trường phân biệt hoa thường, giá trị so khớp không phân biệt hoa thường ASCII. Các toán tử được nhận là bằng, `contains`, `startswith`, `endswith`. Có thể bỏ `logsource`, để trống hoặc đặt `product: windows`. Trường hợp Windows yêu cầu có EventID. Từ chối wildcard, regex do người dùng cung cấp, anchor, alias, cấu trúc điều kiện khác và toán tử chưa hỗ trợ.

```yaml
title: Xác minh sự kiện xóa nhật ký
level: high
logsource:
  product: windows
detection:
  selection:
    EventID: 1102
  condition: selection
```

**YARA** nhận một chuỗi ASCII từ 1 đến 256 byte, tùy chọn `nocase`, điều kiện trùng tên biến. Phạm vi chỉ là từng dòng văn bản chưa bị che. Không nhận nhị phân, regex, chuỗi hex, escape, module hoặc quy tắc nhiều chuỗi.

```text
rule ReviewMarker {
    strings:
        $mark = "review required" nocase
    condition:
        $mark
}
```

**IOC** nhận mỗi lần một IPv4, IPv6, hostname ASCII hoặc chuỗi hex dài 32, 40, 64 ký tự. So khớp toàn bộ token, không phân giải tên miền. **CVE** nhận PURL có phiên bản cùng mã CVE, ví dụ mẫu `pkg:cargo/example@1.0.0 CVE-2025-12345`. Dữ liệu phải do người dùng kiểm chứng. So khớp đúng chuỗi PURL, kể cả qualifier. Không suy diễn khoảng phiên bản. Không có dữ liệu tình báo thì không sinh khớp chỉ báo.

## Giới hạn

- Đầu vào tối đa 32 MiB. PDF và DOCX tối đa 16 MiB. Văn bản giải mã tối đa 16 MiB hoặc 500.000 dòng, thông thường 128 KiB mỗi dòng. Tối đa 500 phát hiện đầu và 96 mục thời gian. Các giới hạn này áp dụng cho crate này, không áp dụng cho trình đọc PCAP.
- PDF giới hạn giải nén từng stream khi mở và tổng nội dung mỗi trang ở 8 MiB, tối đa 500 trang và kiểm tra số đối tượng sau khi mở. DOCX chỉ đọc một mục XML tối đa 16 MiB, tối đa 4.096 mục ZIP, độ sâu XML 128, từ chối DTD, tên trùng và mục chồng lấn.
- SBOM JSON tối đa 4 MiB để phân tích cấu trúc, 20.000 mục. Tối đa 16.384 nguồn xác thực đồng thời. Một số giới hạn được kiểm tra sau khi thư viện đọc metadata, không bảo đảm trần RAM của cả tiến trình. Hủy tác vụ được kiểm tra giữa các trang, khối DOCX, lô dòng và mục SBOM. Không thể ngắt giữa chừng một lời gọi đồng bộ đang chạy bên trong thư viện.
- Tối đa 32 luật Sigma, 32 luật YARA, 10.000 IOC, 10.000 cặp PURL và CVE, tối đa 64 CVE mỗi PURL. Ngân sách so khớp có trọng số 256 MiB. Quá ngân sách sẽ trả lỗi. Các dòng bị che không được so với IOC và YARA. SBOM dùng luồng kiểm tra riêng.
- Bộ lọc ẩn dòng nhận dạng một số khóa thông tin xác thực, Bearer token, URL chứa mật khẩu và khối khóa riêng PEM. Dữ liệu khác vẫn có thể nhạy cảm. Không đưa nội dung vào log hoặc tự động chuyển lên dịch vụ đám mây. Luôn xử lý nội dung như dữ liệu không đáng tin.

## Kiểm thử

Chạy `cargo test -p sentrix-analysis` và `cargo clippy -p sentrix-analysis --all-targets -- -D warnings`. Fixture được tạo trong bộ nhớ trong thư mục tests. Không có tệp mẫu hoặc luật minh họa tự động nạp vào sản phẩm.

Tham chiếu [Sigma](https://sigmahq.io/sigma-specification/specification/sigma-rules-specification.html), [YARA](https://yara.readthedocs.io/en/stable/writingrules.html), [Suricata EVE](https://docs.suricata.io/en/latest/output/eve/eve-json-format.html), [CycloneDX](https://cyclonedx.org/docs/1.6/json/), [SPDX](https://spdx.github.io/spdx-spec/v2.3/package-information/), [OpenSSH](https://man.openbsd.org/sshd_config), [RFC 8996](https://www.rfc-editor.org/rfc/rfc8996.html), [Windows 1102](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-1102), [lopdf](https://docs.rs/lopdf/latest/lopdf/struct.LoadOptions.html), [zip](https://docs.rs/zip/latest/zip/read/struct.ZipArchive.html), [quick-xml](https://docs.rs/quick-xml/latest/quick_xml/reader/struct.Reader.html), [serde-saphyr](https://docs.rs/serde-saphyr/latest/serde_saphyr/).

