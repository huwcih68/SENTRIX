# Sổ tay SENTRIX 0.2

## Không gian và dữ liệu

Mở bộ chọn cạnh logo. Chọn **Tạo không gian**, nhập tên duy nhất từ 1 đến 40 ký tự rồi lưu. Mỗi không gian có cơ sở dữ liệu riêng, gồm lịch sử, hồ sơ tác nhân, cấu hình AI, ghi chú, luật và tài liệu. Giao diện dùng chung cho một người dùng. Chuyển không gian xóa ngữ cảnh chờ gửi. Dữ liệu mặc định ở thư mục local data của hệ điều hành do ProjectDirs chọn. Trên Windows thường là %LOCALAPPDATA%\Sentrix\SENTRIX\data, trên Linux thường là ~/.local/share/sentrix. Có thể chỉ định SENTRIX_DATA_DIR trước khi chạy. Sao lưu cả thư mục sau khi đóng ứng dụng.

## Phân tích

**Nhập tệp** cho phép chọn nhiều nguồn cùng lúc. Có thể kéo thả tệp vào cửa sổ. Tạm dừng áp dụng cho tệp chờ, tác vụ đang đọc tiếp tục tới khi xong hoặc hủy. Khi hủy, những tệp đã lưu vẫn còn. Nếu không thấy dữ liệu ở trang hiện tại, xem **Bằng chứng** hoặc **Lịch sử**. Không có phát hiện không đồng nghĩa với an toàn.

- **Phân tích mạng** nhận .pcap, .pcapng và .cap. Chọn gói để xem các lớp và HEX. Mở Đồ thị mạng để xem kết nối và biểu đồ theo tập đã lọc. [Cú pháp và thao tác bảng](QT_DESKTOP.md). **Wi-Fi** hiển thị capture có metadata tương thích. Xem [phạm vi bộ đọc](../crates/sentrix-network/README.md).
- **Mối đe dọa** hiển thị phát hiện của các nguồn. Lọc mức độ rồi mở hàng để đọc dấu vết, nguồn và đề xuất. Trạng thái có Open, Investigating, Confirmed, False Positive, Resolved. Dùng nút **Quy tắc** để nhập từng tệp quy tắc hoặc gỡ quy tắc cuối. Phải nhập lại nguồn để áp dụng luật mới. [Cú pháp và giới hạn thực tế](../crates/sentrix-analysis/README.md).
- **Kiểm tra cấu hình** dùng tên tệp và hậu tố, chẳng hạn sshd_config, .conf, iptables, compose.yaml và SBOM JSON. Không tự sửa hệ thống. **Điều tra số** có hash và kích thước. **Bằng chứng** hiển thị bản ghi đã lưu và cho phép xóa sau xác nhận, giữ nguyên tệp gốc.
- **Kho tri thức** lập chỉ mục văn bản gồm PDF có lớp chữ, DOCX và tài liệu text. Nhấn Ctrl+F, nhập từ khóa rồi Enter. Tìm theo từ và xếp hạng cục bộ mặc định. Số sau # là số đoạn đã chia. Cùng nội dung nhập lại tạo ID mới, giữ cùng hash nếu byte giống nhau.

## AI tùy chọn

1. Trong **Cài đặt**, chọn Ollama, LM Studio, OpenAI, Anthropic, Gemini, DeepSeek hoặc cấu hình tương thích. Kiểm tra URL cơ sở và ID model. Chỉ dùng local server mà bạn kiểm soát. Nếu cần, nhập khóa vào ô API key. Lưu sẽ chuyển khóa vào OS vault. Ô trống giữ khóa đã lưu. Xóa khóa là thao tác riêng theo loại và URL, ảnh hưởng mọi workspace dùng cùng khóa.
2. Điền sáu giá trị phân cách bằng dấu / theo thứ tự nhiệt độ, token đầu ra, cửa sổ ngữ cảnh, thời gian chờ tính bằng giây, số lần thử lại và ngân sách. Ví dụ `0.2 / 1024 / 8192 / 90 / 1 / 8192`. Tắt **Ngoại tuyến** và chọn **Lưu cài đặt**. Kiểm tra và lấy model cũng lưu cấu hình hiện tại. Chép ID từ danh sách nếu cần, sau đó lưu lại. Xem [quy ước API](../crates/sentrix-llm/README.md).
3. Vào **Điều phối** để xem vai trò và tạo agent tùy chỉnh. Chọn vai trò nền, tên, model ID và hướng dẫn bổ sung. Không đặt khóa vào prompt. Chọn hồ sơ đó trong **Hội thoại AI**. Chọn Orchestrator để chạy hai lượt chuyên viên rồi kiểm tra. Hai lượt có thể đều tính phí.
4. Có thể bật **RAG** riêng cho câu hỏi. Xem trước các trích đoạn và lịch sử trước khi cho phép gửi. Với endpoint ngoài loopback, ứng dụng cũng hiển thị xác nhận khi không bật RAG. Câu hỏi gửi trực tiếp tới loopback khi RAG tắt. Máy chủ local có thể chuyển tiếp dữ liệu. Không dùng endpoint không tin cậy.
5. Tính năng **Tìm kiếm ngữ nghĩa** cần Ollama đang chạy ở 127.0.0.1 cổng 11434 và mô hình embedding đã cài. Nhập model ID, chọn **Lập chỉ mục** rồi phê duyệt gửi văn bản tới Ollama. Phiên đó có thể gửi truy vấn tìm kiếm và RAG tới dịch vụ này. Tắt tính năng để trở lại FTS. Nhập thêm dữ liệu cần lập chỉ mục lại. Không có tải model tự động.
6. Chọn **Lịch sử chat** để chuyển, ghim, đổi tên hoặc xóa chat hiện tại. Có thể tạo lại câu trả lời bằng cách gửi lại câu hỏi, chọn văn bản để sao chép, xuất phần trò chuyện đã nạp ra TXT. Nút Dừng hủy yêu cầu phía ứng dụng. Phía server có thể tiếp tục xử lý. Ghi chú cục bộ được quản lý trong Cài đặt, không tự gửi.

## Xuất và lưu

Trang **Báo cáo** sử dụng tối đa 1.000 bản ghi gần nhất của workspace. Đổi ngôn ngữ giao diện để chọn ngôn ngữ tiêu đề báo cáo. Chọn tên tệp chưa có. PDF, DOCX, HTML, Markdown là bản trình bày. JSON và CSV dành cho xử lý dữ liệu. Xem [giới hạn PDF, DOCX, CSV](../crates/sentrix-reports/README.md).

Cuối trang **Cài đặt** có phiên bản và loại renderer.

## Phím tắt có trong mã

| Phím | Tác vụ |
|---|---|
| Ctrl+N, Ctrl+Shift+N | Hội thoại mới, không gian mới |
| Ctrl+K | Bảng lệnh, gõ # và số gói để đi đến gói |
| Ctrl+F | Tìm ở kho tri thức hoặc đặt con trỏ vào bộ lọc khi xem gói |
| Ctrl+W | Đóng tab đang mở |
| Ctrl+B, Ctrl+J | Đổi sidebar, nhật ký dưới |
| Ctrl+L, Ctrl+Enter | Mở ô chat, gửi |
| Ctrl+O, Ctrl+, | Chọn tệp, cài đặt |
| Ctrl+S | Lưu tùy chọn giao diện |
| Esc, F11 | Đóng hộp thoại hoặc hủy, toàn màn hình |

Một số widget có thể giữ sự kiện bàn phím khi đang nhập. Phím tắt chưa cho tùy chỉnh. Với máy ảo, đặt QT_QUICK_BACKEND=software trước khi mở nếu trình điều khiển đồ họa gặp vấn đề.
