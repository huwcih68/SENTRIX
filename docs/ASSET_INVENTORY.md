# Asset Inventory

Khóa là IP chuẩn hóa trong workspace. IPv4 và IPv6 lưu riêng. Không ghép hai IP thành một thiết bị nếu chỉ có cùng hostname. DHCP hoặc NAT có thể khiến một IP đại diện cho nhiều máy theo thời gian. Kiểm tra timeline và từng nguồn.

| Cột | Cách đọc |
|---|---|
| Asset ID, IP, IPv4, IPv6 | ID theo địa chỉ trong workspace, không phải định danh phần cứng. |
| MAC, Vendor, OS, Device, Segment | Đọc từ dữ liệu khai báo, ARP hoặc osmatch có accuracy 100. Không suy đoán từ OUI, TTL hay cổng. OS vẫn là thông tin trong báo cáo. |
| First, Last | Mốc UTC sớm nhất và muộn nhất có bằng chứng, độ phân giải giây. Nếu tệp không có mốc, hiển thị Unknown. |
| Ports, Services | Hợp các quan sát có nguồn. Mở Ports để phân biệt Closed, Filtered, Open or Filtered, Open, Observed và Unknown. |
| Basis, Confidence | Report, Reported probe, Port hint, Traffic, Protocol + endpoint hoặc Log. Đây là nguồn nhận định, không phải xác suất. Cổng trần không tự có tên dịch vụ. |
| Review, Status | Allowed hoặc Review policy khi có danh sách và tên dịch vụ có căn cứ. Cổng đóng, gợi ý theo số cổng và dịch vụ thiếu thông tin không kích hoạt sai lệch. Review policy cần người đánh giá, không tự tạo lỗ hổng. |

Chọn Assets, tìm IP hoặc tên, lọc nhiều điều kiện như `Protocol=TCP State=Observed` trong Ports. Nhấp tiêu đề để sắp xếp, giữ Shift để thêm cột và nhấp phải để chuyển cột sang trái. Nút danh sách bật/tắt cột. Group by nhóm các dòng cùng giá trị. Ctrl chọn nhiều, phím lên/xuống di chuyển, Enter truy gói khi có.

Inspector hiển thị nguồn, thông tin tài sản và liên kết tệp theo thời gian. Điền Tags, Notes và danh sách dịch vụ phân tách bằng dấu phẩy rồi Save. Trường Asset override để trống sẽ kế thừa Workspace. Các giá trị lưu trong preferences của từng SQLite. Review phản ánh chính sách hiện tại, không thay đổi báo cáo gốc. Related Traffic và Findings lọc theo chuỗi IP trong dữ liệu nguồn, cần kiểm tra ngữ cảnh trước khi quy kết.
