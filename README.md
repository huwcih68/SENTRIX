# SENTRIX 0.1.0

Ứng dụng desktop Rust và Slint hỗ trợ điều tra bảo mật cá nhân. Bản thử nghiệm này đọc dữ liệu được người dùng cung cấp, tạo chỉ mục cục bộ, lưu bằng chứng theo workspace và xuất báo cáo. Có thể làm toàn bộ luồng nhập → phân tích → duyệt → báo cáo khi tắt AI.

**Mở nhanh trên Windows 11 x64** bằng [EXE di động](dist/SENTRIX-0.1.0-windows-x64.exe) hoặc [bộ cài cho tài khoản cá nhân](dist/SENTRIX-0.1.0-windows-x64-setup.exe). Gói chưa ký Authenticode. Nếu thiếu VCRUNTIME140.dll, xem [hướng dẫn cài](packaging/README.md).

**Linux x86_64** có [AppImage](dist/SENTRIX-0.1.0-linux-x86_64.AppImage), [DEB](dist/sentrix_0.1.0_amd64.deb) và [TAR.GZ có script cài và gỡ](dist/SENTRIX-0.1.0-linux-x86_64.tar.gz). Build trên Ubuntu 24.04, cần glibc 2.39 trở lên và thư viện desktop tương thích. Đã thử X11 qua WSLg. Chưa xác nhận trên Kali, Wayland thuần hay VMware.

![Giao diện tổng quan với dữ liệu kiểm thử riêng](docs/screenshots/page-00.png)

Ảnh chụp từ cửa sổ Slint với bộ dữ liệu kiểm thử tách riêng. Bản chạy thường khởi tạo kho trống. Ảnh [Ubuntu X11](docs/screenshots/ubuntu-x11.png) và [giao diện sáng](docs/screenshots/page-13.png) nằm cùng thư mục.

## Bắt đầu

1. Mở ứng dụng, giữ **Ngoại tuyến** để dùng các bộ phân tích Rust.
2. Chọn **Personal** để tạo không gian riêng cho mỗi vụ việc. Dùng **Nhập tệp** hoặc thả tệp vào cửa sổ.
3. Mở **Bằng chứng** để xem SHA-256, thống kê, văn bản hoặc chi tiết. Trong **Mối đe dọa**, mở một phát hiện để kiểm tra bằng chứng và đổi trạng thái.
4. Chọn **Báo cáo**, định dạng rồi xuất sang tên tệp mới. Ứng dụng từ chối ghi đè.
5. Nếu cần AI, xem [hướng dẫn provider và RAG](docs/USER_MANUAL.md). Không cần khóa cho phân tích cục bộ.

## Biên dịch

Cần Rust stable, linker C/C++ và SDK của hệ điều hành. Trên máy phát triển hiện tại, chạy `. ./scripts/env.ps1` trong PowerShell ở thư mục SENTRIX để dùng toolchain riêng. Với Ubuntu/Kali cần build-essential, pkg-config, libfontconfig-dev cùng thư viện desktop. Xem [chi tiết build](docs/BUILD.md).

```sh
cargo run --locked -p sentrix-app
cargo build --release --locked -p sentrix-app
cargo test --locked --workspace
```

## Tài liệu

- [Sổ tay sử dụng](docs/USER_MANUAL.md) và [đóng gói](packaging/README.md)
- [Nghiên cứu](docs/RESEARCH.md), [kiến trúc](docs/ARCHITECTURE.md), [công nghệ](docs/TECH_STACK.md)
- [Mô hình bảo mật](docs/SECURITY_MODEL.md), [thông báo bảo mật](SECURITY.md), [nguồn và giấy phép](docs/THIRD_PARTY_LICENSES.md)
- [Tiến độ, giới hạn và kiểm thử](PROGRESS.md), [benchmark](docs/BENCHMARKS.md), [lộ trình](docs/ROADMAP.md), [thay đổi](CHANGELOG.md)

Dùng cho dữ liệu được phép. Cơ sở dữ liệu và báo cáo có thể chứa thông tin nhạy cảm. Kết quả AI cần người kiểm tra. Phiên bản này chưa đủ điều kiện chứng nhận an toàn hay phát hành đại trà.
