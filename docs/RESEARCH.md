# Nghiên cứu kiến trúc phòng thủ

Ngày khảo sát 28/12/2026. Kiểm kê ban đầu có thư mục SENTRIX trống và ba PDF ở thư mục cha. Đã trích văn bản 199 trang bằng PyMuPDF cục bộ, rà mục lục, tìm và đối chiếu các phần kiến trúc. Không có source, DOCX, ảnh hay cấu hình dự án sẵn có. Không chạy script, plugin hay ví dụ trong tài liệu.

| Tài liệu | Nội dung dùng để thiết kế |
|---|---|
| ARTEX_Manual_English.pdf, 77 trang, chương 4–7, phần Dual Graph Memory | Người lập kế hoạch phân công qua hàng đợi, worker báo sự kiện. Phân biệt mục tiêu, việc, dữ kiện và tài sản. Mỗi kết luận cần liên kết tới hiện vật và kiểm tra thủ công. |
| ARTEX_Cam-nang-toan-tap_Tieng-Viet_AnonyViet.pdf, 86 trang, chương 5–8, 10 và 15 | Bối cảnh theo phiên, điều phối theo thay đổi, điểm nối giữa đồ thị, giới hạn tài nguyên và ranh giới tin cậy công cụ. |
| Hướng Dẫn ARTEX v2.2 - Bản Dịch Tiếng Việt.pdf, 36 trang, phần Đồ thị Khám phá và Phát hiện & Bằng chứng | Tách kết quả kỹ thuật khỏi tóm tắt và giữ dấu vết để kiểm tra. Bản dịch có thể mô tả phiên bản khác. |

### Đối chiếu nguồn

Đọc README, cây tệp và giấy phép qua GitHub. SHA dưới đây là mã cây Git của HEAD tại lúc đọc. Không nhập bộ quy tắc bên ngoài vào bản chạy.

* [Detection Playbook](https://github.com/pjcampbe11/ARTEX-Detection-Playbook) — dc4cf0c6. Các mục 3–6, 8–11 và 13 nối nguồn log, đường cơ sở, làm giàu IOC, triage và ATT&CK. Tốc độ tăng chỉ có nghĩa khi biết cửa sổ và đường cơ sở. Không chuyển truy vấn Splunk thành luật phổ quát.
* [ThreatDefence](https://github.com/ThreatDefence/agentic-attack-detections) — 19e7f5e9. Phân loại chỉ dấu hạ tầng và dịch vụ, bộ quy tắc đa định dạng, nguồn và độ tin cậy. Dịch vụ hợp lệ có thể khớp. Cần quản lý phiên bản và hạn dùng feed, tránh chặn tự động.
* [Theori](https://github.com/theori-io/aipt-detections) — 9e4653db. Phân lớp theo vị trí quan sát và tín hiệu nhiễu. Chữ ký tĩnh có thể biến mất sau thay đổi phiên bản. Một fingerprint không xác định chủ thể hay ý định.
* [Café Security Research 1.8](https://github.com/cafesecurity/research/tree/main/studies/artex-2026-11) — 72c030ac. Phân tích tĩnh có sổ claim, phương pháp và sửa sai. Các mục C081–83, C093, C106 cho thấy giới hạn của scope bằng prompt, nội dung không tin cậy và nguy cơ lộ bí mật. Kết luận phụ thuộc phiên bản được nghiên cứu.

### Quyết định

Giữ vai trò chuyên biệt, đầu ra có nguồn và bước duyệt. Thay đồ thị mở bằng các cạnh phụ thuộc có kiểu cho luồng nhập, phân tích, kiểm tra, lưu. SQLite phù hợp cho một người, không cần dịch vụ nền riêng. Tách workspace vật lý. Mô hình chỉ trả văn bản tư vấn, không có shell. Chỉ người dùng mới khởi tạo gửi ngữ cảnh. Xử lý cục bộ tiếp tục khi không có mô hình. Xem [giấy phép](THIRD_PARTY_LICENSES.md) và [kiến trúc](ARCHITECTURE.md).
