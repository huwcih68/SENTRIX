# Bằng chứng kiểm thử

Các tệp log là trích xuất từ lần kiểm tra tại máy phát triển. Đường dẫn tuyệt đối tới dự án được rút gọn. Nhật ký deny liệt kê tóm tắt để tránh lặp cây dependency hàng nghìn dòng. Xem scripts/quality.ps1 để chạy lại. Hai bộ benchmark chạy riêng ngoài test mặc định. Không dùng các đầu vào này để đánh giá khả năng phát hiện trong môi trường thực.

**ui-report.pdf** là báo cáo bài kiểm tra thật trên 4 nguồn của profile thử. Tệp sshd_config, test.pcap và test.eve là fixture được tạo bởi scripts/verify-ui.ps1. RESEARCH.md là tài liệu dự án. Ba phát hiện này không mô tả tình trạng máy của người dùng. Bản production không khởi tạo những bản ghi này.

Kiểm tra UI dùng cửa sổ Slint và software renderer. Việc tạo ảnh trong debug build cần đặt SENTRIX_SCREENSHOTS, chỉ dùng cùng SENTRIX_DATA_DIR riêng cho kiểm thử. Không chụp workspace thật chứa dữ liệu riêng tư.

Lượt cuối của [kiểm thử xuất báo cáo](../../scripts/verify-report-windows.py) dùng bản EXE di động, hồ sơ thử mở lại và hộp thoại Save As. Lần đầu script chờ cố định một giây và không tìm thấy hộp thoại. Sau khi thay bằng chờ có giới hạn theo trạng thái cửa sổ, lần chạy lại đã mở PDF thành công. [Nhật ký](windows-report.log) ghi số trang, số ký tự, sự hiện diện của từng tên nguồn và mã thoát.
