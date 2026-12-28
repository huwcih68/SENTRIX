# Build và kiểm tra Qt Desktop 0.2

Từ gốc SENTRIX, dùng Rust stable x64 theo rust-toolchain.toml, MSVC x64, Windows SDK, Qt 6.8.3 msvc2022_64. Cần qtbase, qtdeclarative, qtsvg, qttools, qtshadertools, QML QtCore, QtQuick, Controls Basic, Effects và Layouts. Đưa bin của Qt vào PATH và đặt QMAKE trỏ đến qmake.exe cùng bộ. scripts/env.ps1 tự nhận diện .local/Qt/6.8.3/msvc2022_64 và Rust riêng của dự án. Không trộn MinGW với Rust MSVC.

```powershell
. ./scripts/env.ps1
qmake -query QT_VERSION
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --locked -p sentrix-app
cargo run --locked -p sentrix-app
cargo build --release --locked -p sentrix-app
```

QML, phông chữ, biểu tượng và shader QSB được nhúng bằng build.rs. Khi sửa shader, tạo lại bằng `qsb --qt6 -o ui/shaders/glass.frag.qsb ui/shaders/glass.frag` trước khi build. Bản thường nạp qrc. Bản debug chỉ đọc ui/Main.qml trên đĩa khi bật biến chụp ảnh. Không chạy chế độ QA từ thư mục mã nguồn không tin cậy.

## Kiểm thử độc lập trên Windows

Python 3 và Pillow chỉ dùng khi kiểm thử. Chạy trong PowerShell riêng để không giữ biến kiểm thử cho lần mở thường. Các script tạo hồ sơ và dữ liệu tổng hợp trong .local. Mỗi bước chụp dùng QQuickWindow::grabWindow của cửa sổ thật. QT_SCALE_FACTOR được điều chỉnh theo DPI màn hình chính trong bài ma trận. Cần desktop đang mở.

```powershell
. ./scripts/env.ps1
./scripts/verify-ui.ps1 -Matrix
python scripts/qt-interactions.py
python scripts/verify-qt-ai.py
python scripts/qt-stress.py
$env:SENTRIX_BENCH_DIR="$PWD/.local/bench-qt"
cargo test --release --locked -p sentrix-app bench_packets -- --ignored --nocapture
./packaging/windows/build.ps1
python scripts/verify-portable.py dist/SENTRIX-0.2.0-windows-x64.zip
./packaging/windows/verify.ps1 -Installer dist/SENTRIX-0.2.0-windows-x64-setup.exe -SevenZip .local/nsis/win7zip/7z.exe
```

Với pywin32 và PyMuPDF, chạy `python scripts/verify-report-windows.py <đường_dẫn_uitest>` trong phiên PowerShell đã nạp env.ps1 để chọn Báo cáo và xuất PDF qua cửa sổ Save As của tiến trình thử. Dùng hồ sơ mới do verify-ui.ps1 in ra.

verify-ui.ps1 kiểm tra 39 ảnh với dữ liệu thử riêng. -Matrix chụp thêm 100 ảnh tại .local/qt-matrix và tạo matrix.json. qt-stress.py tạo ba PCAP rồi chạy cửa sổ 1280×720, lọc, sắp xếp và nhảy giữa các hàng. Để chỉ tạo dữ liệu benchmark, chạy `python scripts/qt-fixtures.py .local/bench-qt/100000 100000` và lặp lại cho 500000, 1000000. Không so trực tiếp thời gian debug và release.

[Quy trình đóng gói](../packaging/README.md) sử dụng [windeployqt](https://doc.qt.io/qt-6/windows-deployment.html). Không phân phối EXE rời. Script verify-portable kiểm tra ZIP, so khớp EXE với bản release và chạy từ thư mục giải nén bằng renderer phần mềm rồi mặc định, không dựa vào PATH Qt của máy dev. SHA-256 không thay thế chữ ký số.

## Linux

Cần C++17, pkg-config, thư viện phát triển Qt 6.8 tương thích cùng module QML nêu trên, SVG, platform plugin xcb hoặc Wayland, fontconfig, desktop portal và Secret Service nếu dùng vault. Đặt QMAKE tới qmake6. scripts/linux-verify.sh dùng target riêng. Chưa xác nhận bản Qt trên Linux, WSLg hay VMware. Với driver hạn chế, có thể đặt QT_QUICK_BACKEND=software trước khi khởi chạy.
