# Mô hình bảo mật

## Phạm vi tin cậy

Ứng dụng cá nhân chạy trong tài khoản OS của người dùng. Workspace dùng UUID được phân tích và so với biểu diễn chuẩn, không ghép tên hiển thị vào đường dẫn. Mỗi workspace có cơ sở dữ liệu riêng. Người có quyền đọc thư mục ứng dụng vẫn có thể đọc các tệp SQLite và WAL. Người kiểm soát tài khoản hoặc mã chạy cùng quyền nằm ngoài mô hình cách ly này.

| Nguy cơ | Biện pháp hiện hành | Rủi ro còn lại |
|---|---|---|
| Chỉ dẫn độc hại trong log | Xem trích đoạn là dữ liệu, hạn chế đầu ra AI vào văn bản, không shell hay quyền sửa máy | Mô hình có thể trả lời sai. Cần kiểm tra trích dẫn. |
| Lộ khóa | Vault Windows/Linux, không lưu khóa vào TOML hoặc SQLite, không phản chiếu lỗi HTTP thô, xóa ô khóa sau khi nhận | Widget và hệ điều hành có thể giữ bản sao tạm. Khóa dùng chung cho cùng giao thức và endpoint trong một tài khoản OS. |
| Rò dữ liệu | Mặc định offline, duyệt trước khi gửi cloud/RAG, không redirect, không proxy hệ thống. Embedding có xác nhận riêng | Loopback vẫn có thể chuyển tiếp. Nội dung chat trước đó có thể đi theo câu hỏi. Không nhập bí mật vào tên, URL, prompt hoặc ghi chú. |
| Tệp độc hại | Từ chối symlink trực tiếp, tệp đặc biệt, cap dung lượng và số lượng, không giải nén ra đĩa, không thực thi macro | Parser cùng tiến trình, không có sandbox hoặc hạn mức RSS cứng. Còn race thay thế đường dẫn, dữ liệu nén phức tạp và sai khác thứ tự văn bản PDF. |
| Ghi đè | Chỉ đọc nguồn, xuất tệp mới bằng create_new, SHA-256 và nhật ký cục bộ | Hash không chứng minh nguồn gốc. Audit có thể bị sửa bởi chủ tài khoản. Không có WORM, chữ ký hay xóa an toàn khỏi ổ đĩa. |
| Báo cáo | Xuất trường theo danh sách, xử lý ký tự HTML/XML và công thức CSV | Báo cáo chứa dữ liệu điều tra nhạy cảm. Cần duyệt trước khi chia sẻ. |

Không tự tải công cụ, chạy script, khai thác, quét chủ động hay thay đổi firewall. Không có cơ chế cho LLM yêu cầu đọc tùy ý một đường dẫn. Các tool phân tích được chọn bởi ứng dụng từ hành động người dùng. Mọi quy tắc nhập đều là dữ liệu. Vui lòng xem thêm [giới hạn parser](../crates/sentrix-analysis/README.md) và [điều kiện kết nối AI](../crates/sentrix-llm/README.md).
