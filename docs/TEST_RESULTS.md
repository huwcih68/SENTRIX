# Kết quả xác minh Network Exposure

Windows x64, Rust stable, Qt 6.8.3 MSVC, QML software backend. Chạy từ gốc SENTRIX. Kho ứng dụng kiểm thử nằm dưới test_example/.qa với UUID riêng. Không dùng kho cá nhân hoặc API key. Mốc chạy 29/12/2026 theo giờ máy.

**Cargo test --workspace** có 73 PASS, 0 FAIL và 3 benchmark cũ đánh dấu ignored. Kịch bản Qt có 80 kiểm tra thành công trong hai chế độ màu và hai lần khởi động lại, bao gồm 34 lần xác nhận lưu ảnh. Đây là số kiểm tra, không cộng vào số test Rust. [Kết quả theo bước](../test_example/generated_reports/verification.json).

| Test ID | Feature | Input File | Expected Result | Actual Result | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| EX01 | Manifest | manifest.json | Kiểm SHA và kích thước | 69/69 khớp | PASS | [Test Rust](../crates/sentrix-core/tests/exposure.rs) | 52 mẫu hợp lệ, 10 mẫu lỗi, 7 tệp tham chiếu |
| EX02 | Capture | pcap, pcapng, wireless | Khớp gói, lớp và interface | 19/19 khớp bằng TShark | PASS | [TShark](../test_example/generated_reports/tshark.json) | Không có checksum IP/TCP/UDP báo sai, malformed, mất đoạn hoặc retransmission theo bộ lọc |
| EX03 | Phân loại | normal_traffic.pcap | 1.000 gói, 10 IP, 100 luồng, chỉ Observed | Khớp toàn bộ | PASS | [Inventory](../test_example/screenshots/exposure-qa-dark/page-04.png) | Phân biệt luồng một chiều |
| EX04 | Truy vết | normal_traffic.pcap | Layer TLS, trường Record type và HEX | Đúng tệp, giao thức, field và bytes có dữ liệu | PASS | [TLS](../test_example/screenshots/exposure-qa-dark/page-01.png) | Không xác minh giải mã |
| EX05 | Lọc | normal_traffic.pcap | 200 dòng TCP/443 | 200/1.000, có thống kê | PASS | [Lọc](../test_example/screenshots/exposure-qa-light/page-02.png) | Dùng hàm lọc của giao diện |
| EX06 | Chuyển capture | multiple_interfaces.pcapng | 100 luồng, chọn DNS | Đúng tên capture và DNS | PASS | [DNS](../test_example/screenshots/exposure-qa-light/page-03.png) | Có 2 IDB |
| EX07 | XML | rustscan/multiple_hosts.xml | 3 Open, dịch vụ trống | Khớp | PASS | [Ports](../test_example/screenshots/exposure-qa-dark/page-05.png) | Không suy ra HTTPS |
| EX08 | Dịch vụ | nmap/services.xml | Example 1.0, 2 IP | Khớp, mở được evidence | PASS | [Service](../test_example/screenshots/exposure-qa-dark/page-07.png), [Evidence](../test_example/screenshots/exposure-qa-light/page-08.png) | Chỉ dữ liệu report |
| EX09 | Graph | normal_traffic.pcap | Node và cạnh từ quan sát | Có cạnh, ảnh Qt thật | PASS | [Graph](../test_example/screenshots/exposure-qa-dark/page-06.png) | Chưa tự động đo mọi thao tác kéo/thả |
| EX10 | So sánh | baseline và snapshot_01 | Version 1.0 → 2.0 | 18 dòng, có Modified | PASS | [Diff](../test_example/screenshots/exposure-qa-light/page-09.png) | Đã sửa mẫu baseline trùng hash với services |
| EX11 | Phạm vi | 01 → 02 → 03 | Mất quan sát chưa đủ kết luận, Closed chỉ theo báo cáo | Insufficient Data, sau đó Closed | PASS | [Ảnh 01 → 02](../test_example/screenshots/exposure-qa-dark/page-10.png), EX Rust | 02 → 03 kiểm tra bằng Rust |
| EX12 | Xuất | so sánh 00 → 01 | JSON có nguồn và diff | Đọc lại 18 dòng và đúng phiên bản | PASS | [JSON](../test_example/generated_reports/exposure-a3bfec55-4d41-4fb7-9dde-ce601285ca6c.json) | QA lưu tự động qua nhánh debug vào generated_reports |
| EX13 | Validation | invalid/ | 10 tệp lỗi từ chối, 2 trường hợp đọc được | Khớp ở Rust, 7 lỗi qua preview Qt | PASS | [Preview](../test_example/screenshots/exposure-qa-light/page-13.png) | Quá dung lượng kiểm tra bằng tệp tạm |
| EX14 | Trùng lặp | assets.csv hai lần và capture đã nhập | Chỉ thêm một CSV | 9 nguồn sau khi nhập | PASS | [Log QA](../test_example/generated_reports/verification.json) | Cả trong lô và trong DB |
| EX15 | SQLite | services.xml | Rollback, không trùng, cách ly, mở lại, xóa liên đới | Khớp, kiểm thêm backfill digest | PASS | [Test Rust](../crates/sentrix-core/tests/exposure.rs) | Migration và sao lưu cũ vẫn qua |
| EX16 | Chính sách | services.xml | Override báo Review policy, nguồn khác Allowed | Cả hai trạng thái xuất hiện | PASS | [Log QA](../test_example/generated_reports/verification.json) | Không tạo lỗ hổng tự động |
| EX17 | AI | Chọn hai dòng Service | Tạo câu hỏi khi offline, không gửi | Đúng vai trò và ngữ cảnh | PASS | [AI](../test_example/screenshots/exposure-qa-dark/page-15.png) | Không đánh giá phản hồi |
| EX18 | AI thực | Model | Trả lời kèm nguồn | Không có model được cấu hình trong workspace thử | BLOCKED | Kiểm tra ngoại tuyến | Không dùng tài khoản thật |
| EX19 | Phiên và ngày | Hai lô, 8 và 1 nguồn | Nhận diện hai phiên, một ngày UTC | Có hai nhóm và diff 8 → 1 | PASS | [Phiên](../test_example/screenshots/exposure-qa-light/page-16.png) | Chưa chạy trên hai ngày nhập thực |
| EX20 | Khởi động lại | SQLite sau import | TEST DATA còn 9 nguồn | Đúng ở cả 2 chế độ màu | PASS | [Dark](../test_example/screenshots/exposure-qa-dark-restart/page-14.png), [Light](../test_example/screenshots/exposure-qa-light-restart/page-14.png) | Debug khởi động lại trên cùng kho |
| EX21 | Windows ACL | Tệp không có quyền đọc | Báo lỗi, không ghi DB | Chưa thiết lập ACL riêng | NOT TESTED | — | Không thay quyền tệp người dùng |
| EX22 | Tương tác hệ điều hành | Dialog chọn thư mục, thả bằng chuột, lưu PNG/SVG | Chọn, lưu và mở lại | Chưa tự động hóa các hộp thoại | NOT TESTED | — | Không tính ảnh QA là kiểm thử xuất PNG |
| EX23 | Release | --smoke | Mở Qt từ QRC và thoát | Mã 0 | PASS | target/release/sentrix-app.exe | Dùng thư mục smoke riêng |

Các tệp nhập vào SQLite ở luồng Qt gồm `pcap/normal_traffic.pcap`, `pcapng/multiple_interfaces.pcapng`, `rustscan/multiple_hosts.xml`, `nmap/services.xml`, `comparison/baseline.xml`, `comparison/snapshot_01.xml`, `comparison/snapshot_02.xml`, `comparison/snapshot_03.xml` và `csv/assets.csv`. Các tệp hợp lệ còn lại được kiểm tra ở tầng parser qua manifest, không tính là đã thao tác từng tệp trong GUI.
