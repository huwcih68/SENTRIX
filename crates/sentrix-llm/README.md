# Bộ kết nối mô hình

`Provider` chỉ chứa cấu hình công khai. Gọi `Provider::preset`, kiểm tra bằng `validate`, rồi dùng `models` để thử kết nối và chọn ID. `chat` trả về số token sau khi chuyển các đoạn văn bản cho callback. Không đặt khóa vào URL hoặc tên mô hình.

| Kiểu | URL cơ sở mặc định | Giao thức |
| --- | --- | --- |
| Ollama | http://127.0.0.1:11434/v1 | [OpenAI compatibility](https://docs.ollama.com/api/openai-compatibility) |
| LM Studio | http://127.0.0.1:1234/v1 | [OpenAI compatibility](https://lmstudio.ai/docs/developer/openai-compat) |
| OpenAI | https://api.openai.com/v1 | [Chat Completions](https://developers.openai.com/api/reference/resources/chat) |
| DeepSeek | https://api.deepseek.com/v1 | [Chat Completions](https://api-docs.deepseek.com/api/create-chat-completion/) |
| Anthropic | https://api.anthropic.com/v1 | [Messages](https://platform.claude.com/docs/en/build-with-claude/streaming) |
| Gemini | https://generativelanguage.googleapis.com/v1beta | [GenerateContent](https://ai.google.dev/api/generate-content) |
| Custom, OpenAI-compatible | Người dùng nhập | Chat Completions |

## Biên bảo mật

- Chỉ dùng HTTP với IP loopback. Địa chỉ khác cần HTTPS. Tắt chuyển hướng và proxy hệ thống. Máy chủ loopback có thể tự chuyển tiếp sang dịch vụ khác. Trước khi cấp dữ liệu, cần kiểm tra cấu hình máy chủ và chính sách của workspace.
- `save_key` và `delete_key` là thao tác đồng bộ, cần gọi trên worker. Mỗi loại hỗ trợ 8 hồ sơ. Kho hệ điều hành phân biệt loại, URL cơ sở chuẩn hóa và số hồ sơ. Hồ sơ 1 giữ định danh cũ. Các workspace cùng tài khoản OS dùng chung khóa khi ba thông số này giống nhau. Xóa khóa trước khi đổi endpoint nếu muốn gỡ thông tin cũ.
- **Thử kết nối và lấy model** gọi `discover` với khóa nhập tạm hoặc khóa trong kho. Nút này chỉ gửi yêu cầu GET danh sách model khi đã tắt Ngoại tuyến. Dùng **Lưu làm mặc định** để ghi khóa, cấu hình và chế độ kết nối. Đổi model sẽ bỏ giá cũ để tránh tính nhầm chi phí. Trong **Mô hình theo tác nhân**, chọn vai trò và hồ sơ đã lưu rồi nhấn **Áp dụng**. Tác nhân tùy chỉnh chọn hồ sơ trong hộp thoại chỉnh sửa riêng.
- [Keyring](https://docs.rs/keyring/3.6.3/keyring/) dùng Windows Credential Manager. Trên Linux, [Keyring Core](https://docs.rs/keyring-core/latest/keyring_core/) kết nối [Secret Service qua D-Bus](https://docs.rs/dbus-secret-service-keyring-store/latest/dbus_secret_service_keyring_store/) với phiên mã hóa. Cần phiên người dùng có kho bí mật đã mở khóa. Thiếu kho thì không lưu khóa. Máy chủ loopback có thể nhận yêu cầu không xác thực. Bên gọi chịu trách nhiệm xóa chuỗi nhập ban đầu. Không ghi nhật ký header, thông điệp hay nội dung lỗi từ máy chủ.
- Chỉ nhận văn bản hiển thị. Không chuyển tiếp tool call hay trường suy luận riêng. Tổng phản hồi tối đa 8 MiB và từng sự kiện SSE tối đa 1 MiB. Tối đa 512 tin nhắn. Tối đa 3 lần thử lại khi không kết nối được hoặc gặp HTTP 429, 502, 503, 504. Không tự gửi lại sau khi bắt đầu nhận nội dung. Deadline bao gồm thời gian đọc khóa. Hủy yêu cầu phía máy khách không bảo đảm máy chủ dừng tính phí.
- Trước khi gửi, mỗi byte UTF-8 cộng 12 đơn vị mỗi tin nhắn được dùng để dự phòng ngân sách đầu vào. Nếu dịch vụ không trả số token, ứng dụng ước lượng 1 token cho 3 byte và gắn `estimated = true`. Số liệu này không thay thế hóa đơn nhà cung cấp. Chỉ truy vấn trang danh sách mô hình đầu tiên. Tương thích tham số còn phụ thuộc từng ID mô hình.

## Kiểm thử

Chạy `cargo test -p sentrix-llm`. Các bài kiểm thử HTTP chỉ lắng nghe tạm thời trên loopback, không đọc khóa thật và không cần Internet. Chúng kiểm tra tách SSE, Unicode, hủy, hạn giờ, xác thực endpoint, bỏ qua đầu ra ngoài văn bản, ngân sách và lỗi giữa luồng. Chưa dùng khóa thật để xác nhận từng nhà cung cấp.
