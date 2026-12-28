# SENTRIX 0.2.0 · Qt Desktop

Ứng dụng điều tra bảo mật cho dữ liệu do người dùng cung cấp. Rust chạy phân tích cục bộ, Qt Quick hiển thị bảng gói tin, cây giao thức, HEX, đồ thị, bằng chứng, tác vụ và hội thoại AI. Có thể hoàn thành luồng từ nhập đến báo cáo khi tắt AI.

**Windows x64**   [ZIP di động](dist/SENTRIX-0.2.0-windows-x64.zip) · [Trình cài cho tài khoản hiện tại](dist/SENTRIX-0.2.0-windows-x64-setup.exe). Các gói thử nghiệm tạo tại chỗ, chưa ký Authenticode. Giải nén toàn bộ ZIP rồi chạy `sentrix-app.exe`. Giữ thư mục QML và DLL cạnh EXE. Đóng ứng dụng và sao lưu kho trước khi nâng cấp.

![Bảng gói tin, cây giao thức, HEX và Inspector trên Windows](docs/screenshots/qt/page-03.png)

[Hướng dẫn Qt, giới hạn và số đo](docs/QT_DESKTOP.md) · [Phân tích nguồn ARTEX](docs/ARTEX_REFERENCE_ANALYSIS.md) · [Thư viện ảnh thực tế](docs/screenshots/qt/README.md)

Ảnh dùng PCAP và nhật ký kiểm thử trong hồ sơ riêng. Lần đầu khởi chạy bình thường kho sẽ trống. Bản Linux 0.1 trong dist thuộc thế hệ UI trước.

## Bắt đầu

1. Mở ứng dụng, giữ **Ngoại tuyến** để dùng các bộ phân tích Rust.
2. Chọn **Personal** để tạo không gian riêng cho mỗi vụ việc. Dùng **Nhập tệp** hoặc thả tệp vào cửa sổ.
3. Mở **Bằng chứng** để xem SHA-256, thống kê, văn bản hoặc chi tiết. Trong **Mối đe dọa**, mở một phát hiện để kiểm tra bằng chứng và đổi trạng thái.
4. Chọn **Báo cáo**, định dạng rồi xuất sang tên tệp mới. Ứng dụng từ chối ghi đè.
5. Nếu cần AI, xem [hướng dẫn provider và RAG](docs/USER_MANUAL.md). Không cần khóa cho phân tích cục bộ.

## Biên dịch

Cần Rust stable, Qt 6.8.3 với Qt Quick, Controls, Effects, SVG, QMake, linker C++ và SDK hệ điều hành. Trên máy phát triển hiện tại, chạy `. ./scripts/env.ps1` trong PowerShell ở thư mục SENTRIX để dùng toolchain riêng. Với Ubuntu/Kali cần build-essential, pkg-config, libfontconfig-dev cùng thư viện desktop. Xem [chi tiết build](docs/BUILD.md).

```sh
cargo run --locked -p sentrix-app
cargo build --release --locked -p sentrix-app
cargo test --locked --workspace
```

## Tài liệu

- [Sổ tay sử dụng](docs/USER_MANUAL.md) và [đóng gói](packaging/README.md)
- [Nghiên cứu](docs/RESEARCH.md), [kiến trúc](docs/ARCHITECTURE.md), [công nghệ](docs/TECH_STACK.md)
- [Mô hình bảo mật](docs/SECURITY_MODEL.md), [thông báo bảo mật](docs/SECURITY.md), [nguồn và giấy phép](docs/THIRD_PARTY_LICENSES.md)
- [Tiến độ, giới hạn và kiểm thử](docs/QT_DESKTOP.md), [benchmark](docs/BENCHMARKS.md), [lộ trình](docs/ROADMAP.md), [thay đổi](docs/CHANGELOG.md)

Dùng cho dữ liệu được phép. Cơ sở dữ liệu và báo cáo có thể chứa thông tin nhạy cảm. Kết quả AI cần người kiểm tra. Phiên bản này chưa đủ điều kiện chứng nhận an toàn hay phát hành đại trà.
