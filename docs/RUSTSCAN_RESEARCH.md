# Đối chiếu RustScan và SENTRIX

Đã kiểm tra [README](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/README.md), [Cargo.toml](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/Cargo.toml) và [LICENSE](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/LICENSE) tại commit `eeac3b566f2cae98c78499da197131234c54717a` (4.0.1). Dùng SHA trên để đối chiếu lại.

| Chủ đề | Quan sát và quyết định |
|---|---|
| Kết quả | [PortResult](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/src/output/mod.rs) chứa IP, tên máy, cổng, giao thức, trạng thái và thời điểm. Thiếu căn cứ để gán sản phẩm hoặc phiên bản. |
| Đầu ra | [Report](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/src/report.rs) tách dòng JSON, CSV và tài liệu XML. [XML](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/src/output/xml.rs) theo cấu trúc nmaprun 1.05, scanner rustscan, gom kết quả theo host. Tham chiếu [định dạng Nmap](https://nmap.org/book/output-formats-xml-output.html) và [DTD](https://nmap.org/book/nmap-dtd.html). |
| Dịch vụ | Nmap có thể cung cấp service, method, product, version và tunnel. Phân biệt table với probed. Không tự điền dịch vụ cho RustScan XML thiếu service. |
| Cấu hình và lỗi | [Tùy chọn](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/src/input.rs) dùng cấu hình có kiểu. [Ghi báo cáo](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/src/output/file.rs) có lỗi mở/ghi. SENTRIX giữ TOML, tracing, bộ chọn tệp và ghi mới độc quyền. |
| Bất đồng bộ, hiệu năng, test | Manifest upstream khai báo Tokio, futures, log, env_logger. Có test cạnh serializer và thư mục benchmark. SENTRIX giữ hai worker nhập, kiểm tra hủy, giới hạn số khóa, tạo ground truth độc lập rồi kiểm bằng TShark. Không chạy công cụ upstream. |

## Giấy phép

RustScan khai báo GPL-3.0-only. Các điều 4–6 của [GPLv3 trong repository](https://github.com/bee-san/RustScan/blob/eeac3b566f2cae98c78499da197131234c54717a/LICENSE) quy định giữ thông báo và giấy phép khi phân phối, ghi nhận thay đổi đối với bản sửa đổi, cấp phép tác phẩm thuộc phạm vi điều chỉnh và cung cấp mã nguồn tương ứng theo phương thức hợp lệ khi phân phối mã đối tượng. Cần rà soát lại trước khi đóng gói mã GPL hoặc kết hợp thành một tác phẩm thuộc phạm vi đó.

Đợt này chỉ tham khảo cấu trúc đầu ra. Parser Rust dùng quick-xml, csv và serde_json. Không sao chép mã, fixture, liên kết, đóng gói hay gọi RustScan/Nmap. Các mẫu được tạo độc lập. Không đưa ra kết luận pháp lý cho các phụ thuộc Qt hoặc bản phân phối khác.
