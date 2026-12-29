# Trình tạo test_example

Chạy từ thư mục chứa Cargo.toml của SENTRIX. Trình tạo dùng Rust stable, etherparse, SHA-256, TOML, sysinfo và serde_json. Mã nằm trong `crates/sentrix-test-generator/src`. Không có adapter, socket hay tiến trình con. Quá trình lấy dependency khi build có thể cần mạng, chương trình sinh mẫu hoạt động offline.

```powershell
. ./scripts/env.ps1
cargo run -p sentrix-test-generator -- generate --preset small
cargo run -p sentrix-test-generator -- generate --preset medium
cargo run -p sentrix-test-generator -- generate --preset large
cargo run -p sentrix-test-generator -- generate --seed 42
cargo run --release -p sentrix-test-generator -- generate --preset stress --format pcap
cargo run --release -p sentrix-test-generator -- generate --config test_example/performance/generator_config.toml
```

| Preset | IP | Gói | Luồng một chiều |
|---|---:|---:|---:|
| small | 10 | 1.000 | 100 |
| medium | 100 | 10.000 | 1.000 |
| large | 1.000 | 100.000 | 10.000 |
| stress | 10.000 | 1.000.000 | 100.000 |

Quy mô áp dụng cho từng capture hỗn hợp. Fixture đơn giao thức nhỏ hơn. Danh sách JSON/CSV có đúng số host cấu hình khi sinh reports. Chỉ nhóm small mặc định dùng trực tiếp `test_example`. Dữ liệu benchmark ở `test_example/performance/runs`, được Git bỏ qua. Trình tạo ghi lại các tên fixture đã định trong thư mục đích, không xóa dữ liệu khác. Không đặt tệp riêng trùng tên fixture.

| Tùy chọn | Ý nghĩa |
|---|---|
| --seed | Số nguyên u64. Dịch vòng phân phối giao thức và thay đổi số thứ tự TCP. Mặc định 42. |
| --hosts, --flows, --packets | Từ 2 đến 10.000 host, luồng chẵn tối đa 200.000, số gói tối đa 2 triệu chia hết cho số luồng và ít nhất 5 gói/luồng. Một cuộc hội thoại tạo 2 luồng, số host không vượt số hội thoại cộng một. |
| --start, --end | Unix giây, start nhỏ hơn end, giới hạn u32. Capture dùng khoảng này. Snapshot minh họa có thể cộng thêm 1–3 ngày. |
| --protocols | Danh sách lặp phân tách bằng dấu phẩy, ví dụ DNS,DNS,HTTP,TLS,TCP,UDP. Số lần lặp là trọng số theo hội thoại. |
| --format | all, pcap, pcapng hoặc reports. |
| --output | Tên thư mục con tương đối trong performance/runs. Từ chối đường dẫn tuyệt đối, thành phần cha và liên kết. |
| --config | Bảng TOML phẳng, các khóa giống tên tùy chọn bỏ hai dấu gạch. Đối số đứng sau có thể ghi đè. |

PCAP ghi header little endian và timestamp microsecond. PCAPNG ghi SHB, IDB, EPB, căn 4 byte và lặp độ dài cuối block. Etherparse xây dựng header và checksum mạng. Cặp DNS có cùng transaction ID. TCP có bắt tay, payload, FIN và ACK. TLS dùng record application data tổng hợp, không có khóa, chứng chỉ, bắt tay hay nội dung được giải mã. Dữ liệu Wi-Fi là beacon tổng hợp, không phát sóng.

Kỳ vọng tạo từ bộ đếm lúc ghi từng frame và kịch bản chủ động của fixture. Kiểm lại bằng `cargo test -p sentrix-core --test exposure` và `python scripts/verify-captures.py`. TShark chạy với tệp offline và tắt phân giải tên. Benchmark dùng `cargo bench --bench exposure`. Để lấy ba lần đo và tài nguyên tiến trình, chạy `python scripts/measure-exposure.py` với psutil.
