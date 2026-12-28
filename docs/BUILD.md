# Build và kiểm tra

Từ thư mục SENTRIX, dùng toolchain stable theo rust-toolchain.toml, giữ Cargo.lock. Đã build bằng 1.101.0 trên cả hai hệ. Windows cần MSVC x64, Windows SDK và resource compiler. PowerShell hiện có script nạp toolchain cục bộ.

```powershell
. ./scripts/env.ps1
cargo run --locked -p sentrix-app
cargo build --release --locked -p sentrix-app
& ./scripts/quality.ps1
& ./scripts/verify-ui.ps1
& ./scripts/measure-windows.ps1
```

Script quality cần cargo-audit và cargo-deny, ghi nhật ký vào .local/qa. verify-ui cần debug executable, khởi tạo dữ liệu thử riêng và ghi ảnh thật vào docs/screenshots. Đo Windows mở bản release bằng renderer phần mềm, sau đó đóng cửa sổ của chính nó. Không trỏ các biến kiểm thử vào dữ liệu cá nhân.

Để kiểm tra xuất PDF qua hộp thoại Windows, dùng Python có pywin32 và PyMuPDF cho bước QA. Sau khi chạy verify-ui.ps1, truyền đường dẫn hồ sơ mới mà script vừa in vào `python scripts/verify-report-windows.py ĐƯỜNG_DẪN_HỒ_SƠ`. Cần có EXE trong dist, bố cục mặc định 1320 × 820 và phiên desktop đang mở. Script chỉ gửi thao tác đến tiến trình thử, đọc lại bốn nguồn trong PDF và từ chối ghi đè báo cáo cũ. Ứng dụng phát hành không dùng Python.

Ubuntu/Kali cần gcc, g++, make, pkg-config, libfontconfig-dev, libxkbcommon-x11-0, libx11-6, libwayland-client0, desktop portal và Secret Service nếu dùng vault. Dùng trình quản lý gói phù hợp với máy. WSL của phiên phát triển dùng thư viện bổ sung cục bộ. Xem [script WSL](../scripts/linux-verify.sh). Slint 1.19.1 chọn X11 trên WSL, do đó thử Wayland thực cần phiên native.

```sh
cargo fmt --all --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
cargo audit
cargo deny check
SLINT_BACKEND=winit-software ./target/release/sentrix-app --smoke
```

Với target riêng của script WSL, chạy `bash scripts/linux-verify.sh build`, sau đó `bash scripts/linux-verify.sh x11` hoặc `bash scripts/linux-verify.sh test`. Dùng [quy trình packaging](../packaging/README.md) để tạo các gói. Không tự chạy bộ cài lên máy đang phát triển.

Kiểm tra SHA-256 bằng Get-FileHash trên Windows hoặc sha256sum trên Linux, so với .sha256 kèm từng tệp được nhận từ nguồn tin cậy. Checksum không thay thế chữ ký phát hành.
