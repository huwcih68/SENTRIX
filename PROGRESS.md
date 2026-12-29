# SENTRIX · 29/12/2026

Đã mở rộng workspace hiện có với Network Exposure, inventory, liên kết lưu lượng, chính sách dịch vụ, so sánh snapshot, ngày nhập UTC và phiên nhập. Giữ kiến trúc Rust, Tokio, SQLx/SQLite, CXX-Qt và Qt Quick. Không thay đổi gói 0.2.0 sẵn có trong dist.

- [Nghiên cứu RustScan](docs/RUSTSCAN_RESEARCH.md), [chức năng và giới hạn](docs/NETWORK_EXPOSURE.md), [quản lý tài sản](docs/ASSET_INVENTORY.md).
- [Dữ liệu tổng hợp](test_example/README.md) có 69 mục trong manifest. Các bộ lớn được bỏ qua trong Git.
- [Xác minh](docs/TEST_RESULTS.md) có 73 test Rust qua, 0 lỗi, 3 benchmark cũ bỏ qua mặc định. Đã thử Qt sáng/tối, nhập và mở lại 9 nguồn trong kho riêng. 34 ảnh cửa sổ thật, 19 capture được TShark kiểm tra.
- [Hiệu năng](docs/BENCHMARK_RESULTS.md) đã đo đến 1 triệu gói.

Còn cần xác minh model thật với quyền được cấp, kiểm tra ACL, tương tác hệ điều hành và khảo sát bộ nhớ GUI trên kho nhiều capture lớn. Giới hạn đồ thị 48 node, tập con log, định danh tài sản theo IP và chưa tái lắp TCP được ghi riêng trong tài liệu. Không xác nhận sẵn sàng phát hành.
