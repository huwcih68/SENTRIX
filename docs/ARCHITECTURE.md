# Kiến trúc SENTRIX 0.2

## Ranh giới

```mermaid
flowchart LR
 U[Qt Quick / QML / CXX-Qt] -->|Command, hàng đợi 24| A[Controller / Tokio]
 A -->|Trạng thái trên event loop| U
 A --> C[sentrix-core]
 C --> N[sentrix-network]
 C --> D[sentrix-analysis]
 C --> L[sentrix-llm]
 C --> S[(SQLite mỗi workspace)]
 L --> K[Credential Manager / Secret Service]
 L --> P[Provider được chọn]
 A --> R[sentrix-reports]
 C -. Cho phép lập chỉ mục .-> E[Ollama loopback]
```

Sáu crate ở cùng cấp. UI khai báo nằm trong ui/, không truy vấn SQL. App là composition root, kết nối QObject qua CXX-Qt, bộ chọn tệp, bộ lấy mẫu CPU/RAM và các dịch vụ Rust. Controller sở hữu workspace đang mở, danh sách kết quả, hồ sơ, phiên chat và yêu cầu chờ phê duyệt. Các lệnh vào dùng struct Command cùng mã thao tác chuỗi, sự kiện agent dùng enum Status. Worker gửi các thay đổi qua hàng đợi, UI lấy tối đa 24 sự kiện mỗi nhịp. Bảng gói tin chia sẻ Arc với Rust và đọc từng ô nhìn thấy qua QAbstractTableModel. Nếu hàng đợi đầy, UI báo worker không nhận lệnh. Thao tác hủy có cờ riêng. Còn có thể siết mã lệnh thành enum và tách dịch vụ để kiểm thử dễ hơn.

## Lớp desktop

Xem [thiết kế Qt, migration và phép đo](QT_DESKTOP.md). QSettings lưu thiết lập hiển thị theo người dùng. Dịch vụ rà soát trong sentrix-core chạy trên Tokio, lưu trạng thái, danh sách tài liệu, sự kiện và liên kết theo UUID trong SQLite. Việc gán người rà soát độc lập với gửi yêu cầu LLM.

## Nhập và duyệt

1. Người dùng chọn nhiều tệp hoặc thả tệp vào cửa sổ. Giới hạn hai tác vụ đọc và phân tích đồng thời. Tạm dừng ngăn nhận tệp kế, không treo luồng đang giải mã.
2. Kiểm tra metadata, loại tệp, kích thước thực đọc và dấu hiệu thay đổi. SHA-256 lấy từ luồng đầu vào. Bản ghi giữ tên, số byte, thời gian nhập UTC, hash, thống kê, thời gian parse và finding. Bản ghi mới mang UUID riêng, không tự hợp nhất giữa hai lần phân tích.
3. PCAP dùng reader theo block. Tài liệu dùng bộ đọc giới hạn bộ nhớ đầu vào. Luật người dùng được phân tích lại theo workspace, chỉ áp dụng cho lần nhập kế. Không chạy mã trong tài liệu.
4. Điều kiện nhận finding gồm bằng chứng không rỗng và chưa trùng tiêu đề cùng bằng chứng trong bản ghi. Đây là kiểm tra cấu trúc. Người vận hành cần kiểm tra ngữ cảnh. Phát hiện mặc định Open, có thể cập nhật trạng thái và xem lịch sử.
5. Mỗi tệp được ghi bằng một transaction gồm records, chunks FTS5, vectors và audit. Khi lỗi, tệp khác đã commit vẫn có thể dùng. Xóa nguồn loại cả đoạn tìm kiếm và vector tương ứng. Không lưu bản sao capture thô. Kho chứa nội dung văn bản đã trích với che bí mật theo mẫu.

## AI và truy xuất

Orchestrator chọn vai trò từ từ khóa Việt/Anh. Đồ thị cố định là lựa chọn → chuyên viên → Review. Kết quả chuyên viên làm bản nháp cho Review. Chọn trực tiếp một vai trò chạy một lượt. Profile tùy chỉnh kế thừa vai trò, thêm hướng dẫn, ghi chú, tham số và model ID trên provider đã lưu. Áp dụng giới hạn ngân sách còn lại ở lượt sau. Chỉ stream văn bản của bước cuối, không đưa lệnh do model sinh tới OS. Chat không ghi vào bảng findings.

FTS5 dùng tối đa 16 từ, lấy 64 ứng viên, xếp lại theo hạng và cosine vector tần suất băm 256 chiều. Khi người dùng bật rõ ràng, Ollama sinh embedding qua API loopback, lưu blob f32 đã chuẩn hóa ở SQLite và kết hợp hai bảng hạng. Xử lý 8 đoạn mỗi batch có thể tiếp tục sau gián đoạn. Mô hình ngữ nghĩa được bật theo phiên. RAG dùng tối đa 3 đoạn, mỗi đoạn tối đa 420 ký tự, trích nguồn bằng UUID#thứ_tự. Phê duyệt trước khi gửi RAG hoặc gửi tới endpoint ngoài loopback.

## Giới hạn quan trọng

Danh sách nạp 1.000 bản ghi gần nhất, phân trang 25 hàng. Báo cáo dùng tập đang nạp. Lịch sử UI lấy 200 sự kiện, 500 hội thoại, 100 tin nhắn cuối của một hội thoại. Lượt AI xét tối đa 14 tin trước đó rồi giảm theo ngân sách. Trình xem tài liệu hiển thị tối đa 64 đoạn. Tìm kiếm không giới hạn ở 1.000 bản ghi gần nhất. Xem [lộ trình](ROADMAP.md).
