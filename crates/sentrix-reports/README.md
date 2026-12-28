# Xuất báo cáo

`render(format, vietnamese, workspace, records)` tạo dữ liệu trong bộ nhớ cho một snapshot. Bên gọi chọn workspace, lấy bản ghi, chạy bộ xuất trên worker và kiểm tra quyền ghi tệp đích. Không dùng dịch vụ đám mây hay công cụ chuyển đổi cài ngoài.

| Định dạng | Nội dung |
| --- | --- |
| `pdf` | A4 dọc, logo, số trang, biểu đồ mức độ, nhúng Be Vietnam Pro và bảng ánh xạ Unicode |
| `docx` | A4 dọc, biểu đồ bằng bảng Word, logo PNG, tiêu đề, số trang động, phông Arial của máy đọc |
| `html` | Báo cáo độc lập, logo SVG và biểu đồ tại chỗ, chặn tải tài nguyên ngoài |
| `md`, `markdown` | Mười mục văn bản và thống kê |
| `csv` | UTF-8 BOM, mỗi phát hiện một hàng, giữ nguồn không có phát hiện và thêm dấu nháy đơn trước ô có nguy cơ thành công thức |
| `json` | Tên workspace, mã ngôn ngữ và trường dữ liệu đã cho phép, gồm chi tiết và mã định danh gốc |

Mục lục là danh sách tĩnh. Văn bản gốc, tên tác nhân và trích dẫn được giữ theo ngôn ngữ đầu vào. Đồ thị chỉ tính phát hiện chưa xử lý và loại cảnh báo nhầm. Tất cả định dạng từ chối bản ghi phát hiện không có bằng chứng. Việc kiểm tra nguồn gốc và độ chính xác của bằng chứng thuộc tầng phân tích. Cần rà soát nội dung nhạy cảm trước khi chia sẻ, vì chi tiết kỹ thuật được giữ trong báo cáo.

Một bản PDF giới hạn 2.000 trang để kiểm soát bộ nhớ. Số lần tạo báo cáo không bị giới hạn. PDF thay ký tự ngoài bộ glyph của phông bằng dấu hỏi. Dùng JSON khi cần giữ chính xác chuỗi và khoảng trắng. DOCX tuân theo [cấu trúc WordprocessingML](https://learn.microsoft.com/en-us/office/open-xml/word/structure-of-a-wordprocessingml-document). PDF dùng [lopdf](https://docs.rs/lopdf/0.48.0/lopdf/) và [Skrifa](https://docs.rs/skrifa/0.50.0/skrifa/).

Chạy `cargo test -p sentrix-reports` để kiểm tra Unicode, phân trang, XML, dữ liệu không tin cậy và từ chối thiếu bằng chứng. Có thể đặt `SENTRIX_REPORT_TEST_DIR` trỏ đến thư mục kiểm thử trống để ghi hai mẫu kiểm tra `report.pdf` và `report.docx`.
