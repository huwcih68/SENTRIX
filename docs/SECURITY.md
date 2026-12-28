# Sử dụng an toàn

SENTRIX 0.2 là bản thử nghiệm cá nhân. Chỉ phân tích dữ liệu được phép. Giữ bản gốc riêng ở nơi chỉ đọc. Không chạy toàn ứng dụng bằng root hoặc Administrator. Với tài liệu nghi độc hại, dùng VM cô lập và bản sao. Không mở dịch vụ AI nếu chưa kiểm tra cách nó xử lý dữ liệu.

API key được lưu vào kho thông tin xác thực hệ điều hành. Chỉ điền key vào đúng ô, kiểm tra endpoint trước khi lưu. Chat, ghi chú, bằng chứng, chỉ mục và báo cáo không mã hóa riêng. Bảo vệ thư mục dữ liệu và sao lưu bằng cơ chế của OS. Khi đổi endpoint, có thể cần xóa khóa cũ trước. Gỡ ứng dụng giữ dữ liệu.

Nếu nghi có sự cố, ngắt kết nối nhà cung cấp, thu hồi khóa tại nhà cung cấp, giữ bản sao dữ liệu để kiểm tra. Khi thông báo lỗi, cung cấp phiên bản và bước tái hiện đã lược thông tin riêng. Không gửi khóa hoặc tài liệu điều tra qua kênh công khai. Chưa có địa chỉ liên hệ bảo mật do chủ dự án công bố.

Xem [mô hình bảo mật](docs/SECURITY_MODEL.md), [phạm vi kiểm thử](PROGRESS.md) và [quy tắc dependency](deny.toml).

HEX, ASCII và tệp gốc có thể chứa giá trị xác thực. Lớp che theo mẫu ở HTTP và log không bảo đảm nhận diện mọi bí mật. Bộ lọc đã lưu có thể chứa IP hoặc tên miền và nằm trong QSettings của tài khoản. Chỉ sao chép, xuất hoặc gửi ngữ cảnh đã tự kiểm tra.
