# Đóng gói SENTRIX

Chạy các lệnh từ thư mục gốc `SENTRIX`. Dùng bản build mới nhất từ cùng một revision với mã UI và tài sản. Các gói chỉ chứa sản phẩm và thông báo bản quyền, không đóng gói dữ liệu điều tra hay khóa API.

## Windows x64

Cần trình biên dịch [NSIS 3](https://nsis.sourceforge.io/Download) trong PATH hoặc chỉ rõ đường dẫn đến `makensis.exe` qua tham số `-MakeNsis`. Bản di động 3.13 trong `.local/nsis/nsis-3.13` được nhận diện tự động.

```powershell
. ./scripts/env.ps1
cargo build --release --locked -p sentrix-app
& ./packaging/windows/build.ps1
# Tùy chọn, cần 7-Zip để kiểm tra payload mà không chạy trình cài
& ./packaging/windows/verify.ps1 -Installer ./dist/SENTRIX-0.2.0-windows-x64-setup.exe
```

ZIP, tệp cài đặt và SHA-256 nằm trong `dist`. Bản cài dùng tài khoản hiện tại, tạo shortcut trên Desktop và Start Menu. Gỡ qua Settings trong Windows sau khi đóng ứng dụng. Không yêu cầu cài Rust trên máy sử dụng. Script không ký Authenticode.

Tệp EXE liên kết động với `VCRUNTIME140.dll`. Nếu máy thiếu thư viện này, cài [Microsoft Visual C++ Redistributable x64](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170) từ Microsoft. Trình cài SENTRIX không tự tải mã thực thi bên ngoài.

Script dùng windeployqt, đóng gói thư viện động, plugin SVG, QML, CRT x64 và thông báo. Dùng `-CrtDir` nếu CRT nằm ngoài thư mục Redist mặc định. Chỉ tạo ZIP bằng `-PortableOnly`. Kiểm tra ở thư mục giải nén riêng bằng `python scripts/verify-portable.py dist/SENTRIX-0.2.0-windows-x64.zip`.

## Linux

Bản Qt cần thư viện và các module QML tương ứng cài trên máy. Các gói Linux 0.1 và kết quả WSLg cũ không xác nhận bản Qt. Chưa kiểm thử đóng gói lại trên Linux.


Dùng máy Linux có kiến trúc và phiên bản glibc tương thích hệ điều hành đích. Có thể đặt `SENTRIX_BIN` trỏ tới tệp ELF do Cargo build trong target riêng. Script cần Bash, GNU coreutils và binutils. Để tạo DEB cần dpkg-dev, dpkg-deb và fakeroot khi filesystem không lưu quyền tệp Linux. Để tạo AppImage cần [appimagetool](https://github.com/AppImage/appimagetool). Dùng `SENTRIX_APPIMAGETOOL` để chỉ đường dẫn tool và `SENTRIX_RUNTIME` để cung cấp runtime đã xác minh khi đóng gói ngoại tuyến.

```sh
cargo build --release --locked -p sentrix-app
bash packaging/linux/build.sh archive
bash packaging/linux/build.sh deb
bash packaging/linux/build.sh appimage
bash packaging/linux/verify.sh dist/*.tar.gz dist/*.deb dist/*.AppImage
```

Lệnh kiểm tra đối chiếu SHA-256 của từng gói và tệp nhị phân bên trong với bản build gốc. Cần `unsquashfs` để đọc AppImage. Các gói dùng thư viện hệ thống cho phiên đồ họa, glibc và dịch vụ desktop. AppImage này không kèm toàn bộ thư viện của bản phân phối. Cần desktop portal hoạt động cho hộp thoại chọn tệp và Secret Service cho khóa API. Trên VMware có thể thử `QT_QUICK_BACKEND=software`.

- **TAR.GZ**. Giải nén rồi chạy `./sentrix` hoặc `bash install.sh` trong thư mục vừa giải nén. Bản cài cá nhân dùng `~/.local`. Gỡ bằng `bash ~/.local/share/doc/sentrix/uninstall.sh`. Nếu đường dẫn đích đã tồn tại, script dừng để tránh ghi đè.
- **DEB**. Dùng trình cài gói của hệ điều hành. Ứng dụng chạy với quyền người dùng sau cài đặt.
- **AppImage**. Cấp quyền thực thi cho tệp, mở trực tiếp. Máy không có FUSE có thể thử tham số `--appimage-extract-and-run`.

Cơ chế gỡ giữ lại dữ liệu cá nhân và thông tin đăng nhập. Kiểm tra giấy phép dependency và ký các bản phát hành trước khi phân phối công khai.
