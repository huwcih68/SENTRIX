# Đối chiếu ARTEX và SENTRIX

Ngày 29/12/2026. Tham chiếu [Chep-Code-lo/ARTEX tại c145855](https://github.com/Chep-Code-lo/ARTEX/tree/c145855090a43d817fc22288e8eb15a6238e8199). [LICENSE](https://github.com/Chep-Code-lo/ARTEX/blob/c145855090a43d817fc22288e8eb15a6238e8199/LICENSE) ghi GNU AGPL phiên bản 3. Chỉ đọc tĩnh cây Git, văn bản và ảnh. Không chạy mã tham khảo. Không nhập mã nguồn, logo, ảnh hay prompt vào sản phẩm.

## Kiến trúc và dữ liệu

[README](https://github.com/Chep-Code-lo/ARTEX/blob/c145855090a43d817fc22288e8eb15a6238e8199/README.md) mô tả máy chủ Go, UI Next.js và PostgreSQL. [Schema](https://github.com/Chep-Code-lo/ARTEX/blob/c145855090a43d817fc22288e8eb15a6238e8199/db/schema.sql) tách dữ liệu tài sản, đồ thị theo nhiệm vụ, phiên chính, hội thoại, phạm vi, hồ sơ mô hình, tình trạng nhà cung cấp, sự kiện và bằng chứng lưu lượng. Không mặc định workspace của hai ứng dụng có cùng ranh giới quyền. SENTRIX dùng một tệp SQLite cho mỗi UUID và bộ điều khiển Rust cho phiên hiện tại.

| ARTEX và vị trí khảo sát | SENTRIX trước nâng cấp | Ý tưởng tham khảo | Thiết kế lại bằng Rust và Qt | Ưu tiên | Trạng thái |
|---|---|---|---|---|---|
| Nhiệm vụ, quan hệ, lưu trữ trong db/tasks.go và [tài liệu archive](https://github.com/Chep-Code-lo/ARTEX/blob/c145855090a43d817fc22288e8eb15a6238e8199/docs/task-archive-storage.md) | Hàng đợi nhập tệp | Giữ phạm vi và trạng thái từng lần chạy | SQLx, worker Tokio giới hạn song song, hồ sơ rà soát dữ liệu đã nhập | P0 | Một phần, chỉ rà soát cục bộ |
| main_sessions, conversations, conversation_activities | Chat có ghim, đổi tên và xuất | Tách điều hướng hội thoại và nhật ký | QML Chat, lịch sử SQLite, duyệt ngữ cảnh trước khi gửi | P0 | Đã nối chat, chưa tách phiên con cho từng task |
| agents, agent_prompts, agent_visibility | Chín vai trò, hồ sơ riêng | Phân biệt vai trò và cấu hình chạy | Hồ sơ Rust, giữ chỉ dẫn phòng thủ, quyền chỉ đọc và 200 lượt chạy gần nhất | P0 | Một phần |
| llm_profiles, llmpool/health.go, db/llm_usage.go | Một provider hiện hành và preset | Tách endpoint, tình trạng và mức tiêu thụ | Cấu hình theo agent, giữ khóa trong vault, duyệt lại khi đổi đích | P1 | Có discovery, retry, giới hạn lượt, giá tùy chọn và chuyển đích thủ công có phê duyệt |
| db/findings.go, db/finding_traffic.go, evidence/store.go | SHA-256, bằng chứng dạng chuỗi và trạng thái | Liên kết cố định về dữ liệu gốc | Định danh bản ghi, số gói hoặc dòng có kiểm tra, digest từng gói | P0 | Một phần, phụ thuộc loại nguồn |
| db/activity_outbox.go và db/logs.go | Audit 200 sự kiện gần nhất | Nhật ký có phạm vi và mức lỗi | Cập nhật theo đợt, lọc bản hiển thị, không ghi prompt vào audit | P1 | Một phần |
| report/report.go và report/quality.go | Sáu định dạng báo cáo | Truy nguyên và trạng thái kiểm tra | Giữ bộ kết xuất Rust, tạo tệp mới, không ghi đè | P1 | Đã giữ luồng xuất, chưa có chỉ báo báo cáo cũ |
| config/config.go, [chính sách dữ liệu LLM](https://github.com/Chep-Code-lo/ARTEX/blob/c145855090a43d817fc22288e8eb15a6238e8199/docs/llm-data-retention.md) | TOML, SQLite, vault | Tách số liệu sử dụng khỏi nội dung | QSettings lưu bố cục, SQLite lưu nội dung theo workspace | P0 | Đã tách cấu hình |
| web/src/app, exploration_nodes, exploration_edges, exploration_anchors | Thống kê bằng văn bản | Tách quan hệ dữ liệu và tiến trình | Qt Quick, đồ thị theo gói đã đọc và nhiệm vụ đã lưu | P1 | Một phần |

## Đối chiếu hình ảnh

Đã xem trực tiếp 11 ảnh trong [screenshots](https://github.com/Chep-Code-lo/ARTEX/tree/c145855090a43d817fc22288e8eb15a6238e8199/screenshots). Ảnh là bằng chứng về bố cục, không chứng minh hành vi bàn phím hay quyền truy cập.

| Ảnh | Quan sát | Quyết định cho SENTRIX |
|---|---|---|
| tasks.png | Hai tập đang dùng và lưu trữ, cột tiến độ, thao tác cuối dòng | Chọn nhiệm vụ rồi dùng Inspector và thanh thao tác |
| findings.png | Lọc mức độ và trạng thái độc lập, liên kết theo tài sản và tác vụ | Giữ trạng thái thủ công, thêm đường về nguồn |
| sessions.png | Tên nhiệm vụ và model ở đầu, danh sách phiên cạnh hội thoại | Đặt hoạt động vào panel có thể tách cửa sổ |
| graph.png | Luồng có hướng, chú giải loại nút và bản đồ nhỏ | Tách biểu đồ quy trình khỏi kết nối quan sát được |
| assets_test.png | Màu theo loại đối tượng và phạm vi quan sát | Chỉ hiển thị kết nối và địa chỉ có trong tệp |
| traffic.png | Hàng HTTP có thời gian, phương thức, trạng thái và độ dài | TableView theo frame, chi tiết HTTP khi giải mã được, không thu thập chủ động |
| chat.png | Danh sách hội thoại, lịch sử và ô soạn cố định | Ô soạn co giãn, lịch sử riêng, không tự gửi tệp |
| assets.png | Chuyển loại tài sản trên cùng bảng | Tổng hợp endpoint, hội thoại và DNS cùng nguồn lọc |
| agents.png | Phân biệt hồ sơ dựng sẵn và tùy chỉnh | Cho phép sửa hồ sơ riêng, không tăng quyền |
| llm.png | Hồ sơ, trạng thái và retry tách biệt | Không hiển thị trạng thái khỏe khi chưa có kết quả kết nối |
| logs.png | Lọc mức, tạm dừng và xóa phần hiển thị | Giữ audit khi xóa phần đang xem |

## Đối chiếu nguồn tại chỗ

Đã kiểm tra văn bản của ARTEX_Manual_English.pdf (77 trang, đặc biệt trang 23–26, 33, 38), ARTEX_Cam-nang-toan-tap_Tieng-Viet_AnonyViet.pdf (86 trang, trang 26–29, 37, 42–43) và bản dịch v2.2 (36 trang, trang 12–21). Các mô tả phiên, đồ thị và bằng chứng hỗ trợ việc tách nguồn quan sát khỏi kết luận. Khác biệt phiên bản cần được ghi nhận khi so sánh. Xem [khảo sát trước](RESEARCH.md) và các bản README đã lưu của Detection Playbook, ThreatDefence, Theori và Café Security. Các nguồn này nhấn mạnh độ tin cậy, ngữ cảnh thời gian, rủi ro nhận diện nhầm và giới hạn của prompt. Không nhập quy tắc ngoài hoặc tự gán kết quả AI thành phát hiện đã xác nhận.

## Kết quả tích hợp

Xem [hướng dẫn Qt và bảng giới hạn](QT_DESKTOP.md), [ảnh giao diện](screenshots/qt/README.md), [migration](../migrations/0003_review.sql) và [kiểm thử tác vụ](../crates/sentrix-core/tests/review.rs). Quan hệ agent với task thể hiện phân công. Quan hệ giữa hai task là lần nhân bản, chưa phải quan hệ phụ thuộc thực thi. Chuỗi phát hiện theo thời gian nhập nguồn không chứng minh thứ tự sự cố trên mạng. Chỉ liên kết khi trích được số gói hoặc dòng cụ thể.
