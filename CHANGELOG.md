# Changelog

## Chưa phát hành · 29/12/2026

- Thêm Network Exposure gồm 11 chế độ xem, preview nhiều tệp, nhập thư mục, phân biệt dữ liệu quan sát với trạng thái báo cáo và mở lại frame theo SHA-256.
- Thêm inventory theo workspace, ghi chú, nhãn, allowlist, JSON export, đồ thị dùng component Qt hiện có, so sánh theo tệp, UTC và phiên nhập. Thêm vai trò Network Exposure Analyst vào cuối danh sách để giữ chỉ số cũ.
- Thêm migration 0006, giữ dữ liệu records hiện có và hỗ trợ bổ sung snapshot khi nhập lại nguồn đã xác minh.
- Nhận diện capture theo magic. Thêm parser nmaprun độc lập, JSON/JSONL, CSV/TSV, danh sách thiết bị và log tương thích. Tái sử dụng quick-xml, etherparse, thêm csv và csv-core vào lockfile.
- Thêm sentrix-test-generator, test_example, kiểm thử Rust, kịch bản Qt, TShark và benchmark. Đã sửa trùng hash giữa mẫu baseline và dịch vụ, xử lý timestamp EVE ±HHMM, tránh giải mã header lặp trong lệnh nhập của desktop, kiểm tra đóng SQLite sau benchmark.
- Bản chạy mới nằm ở target/release. Các gói ZIP và bộ cài cũ không chứa thay đổi này.
