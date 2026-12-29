# SENTRIX 0.2.0 · Qt Desktop

**Bản mã nguồn đang phát triển** có [Network Exposure](docs/NETWORK_EXPOSURE.md), [Asset Inventory](docs/ASSET_INVENTORY.md) và [bộ mẫu ngoại tuyến](test_example/README.md). Chạy từ gốc dự án bằng `cargo run -p sentrix-app`, rồi chọn **Network Exposure → Open Example Dataset**. Các gói 0.2.0 bên dưới chưa chứa tính năng mới. Xem [kết quả kiểm thử](docs/TEST_RESULTS.md) và [benchmark](docs/BENCHMARK_RESULTS.md).

Ứng dụng điều tra bảo mật cho dữ liệu do người dùng cung cấp. Rust chạy phân tích cục bộ, Qt Quick hiển thị bảng gói tin, cây giao thức, HEX, đồ thị, bằng chứng, tác vụ và hội thoại AI. Có thể hoàn thành luồng từ nhập đến báo cáo khi tắt AI.

**Windows x64**   [ZIP di động](dist/SENTRIX-0.2.0-windows-x64.zip) · [Trình cài cho tài khoản hiện tại](dist/SENTRIX-0.2.0-windows-x64-setup.exe). Các gói thử nghiệm tạo tại chỗ, chưa ký Authenticode. Giải nén toàn bộ ZIP rồi chạy `sentrix-app.exe`. Giữ thư mục QML và DLL cạnh EXE. Đóng ứng dụng và sao lưu kho trước khi nâng cấp.

Lần đầu khởi chạy, kho dữ liệu sẽ trống.

## Bắt đầu

1. Mở ứng dụng, giữ **Ngoại tuyến** để dùng các bộ phân tích Rust.
2. Chọn **Personal** để tạo không gian riêng cho mỗi vụ việc. Dùng **Nhập tệp** hoặc thả tệp vào cửa sổ.
3. Mở **Bằng chứng** để xem SHA-256, thống kê, văn bản hoặc chi tiết. Trong **Mối đe dọa**, mở một phát hiện để kiểm tra bằng chứng và đổi trạng thái.
4. Chọn **Báo cáo**, định dạng rồi xuất sang tên tệp mới. Ứng dụng từ chối ghi đè.
5. Nếu cần AI, chọn nhà cung cấp và model trong **Cài đặt**. Không cần khóa cho phân tích cục bộ.

## Biên dịch

Cần Rust stable, Qt 6.8.3 với Qt Quick, Controls, Effects, SVG, QMake, linker C++ và SDK hệ điều hành. Trên máy phát triển hiện tại, chạy `. ./scripts/env.ps1` trong PowerShell ở thư mục SENTRIX để dùng toolchain riêng. Với Ubuntu/Kali cần build-essential, pkg-config, libfontconfig-dev cùng thư viện desktop.

```sh
cargo run --locked -p sentrix-app
cargo build --release --locked -p sentrix-app
cargo test --locked --workspace
```

[Hướng dẫn đóng gói](packaging/README.md)

Dùng cho dữ liệu được phép. Cơ sở dữ liệu và báo cáo có thể chứa thông tin nhạy cảm. Kết quả AI cần người kiểm tra. Phiên bản này chưa đủ điều kiện chứng nhận an toàn hay phát hành đại trà.
