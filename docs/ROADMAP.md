> Tài liệu lịch sử của 0.1. Xem [bản Qt 0.2](QT_DESKTOP.md) và [đối chiếu ARTEX](ARTEX_REFERENCE_ANALYSIS.md) cho tình trạng hiện tại.

# Lộ trình sau 0.1

| Ưu tiên | Phần còn thiếu | Điều kiện nghiệm thu |
|---|---|---|
| P0 | Cô lập tiến trình parser, hủy cưỡng chế an toàn, quản lý tệp lớn và dữ liệu nhạy cảm | Fuzz corpus hỏng, giới hạn thời gian và bộ nhớ, kiểm thử mất điện, chống thay đổi đường dẫn, xác minh xóa và khôi phục. |
| P0 | Điều phối tổng quát | DAG động có kiểm tra chu trình, checkpoint qua khởi động lại, quota theo agent, schema công cụ, từ chối quyền theo workspace, kết quả có cấu trúc và kiểm chứng trích dẫn. |
| P0 | Xác nhận tương thích thực tế | Thử Kali, Ubuntu Wayland thuần, Windows 10, VMware 4 GB và AR9271. Xác minh cài/gỡ trên VM sạch, ký gói và thử cập nhật. |
| P1 | Chat và provider | Markdown native, tô cú pháp, chỉnh tin, nén ngữ cảnh, quản trị nhiều cấu hình cùng loại, header an toàn, giá, fallback có duyệt, kiểm tra tài khoản thật từng dịch vụ. |
| P1 | Phát hiện và kiểm tra | EVTX nhị phân, engine đầy đủ Sigma và YARA, feed CVE có phiên bản, ATT&CK, tương quan nhiều nguồn, cấu hình thực có include, chuẩn hóa confidence và sai dương. |
| P1 | Dữ liệu và giám sát | Versioning và reindex tài liệu, xuất kho, sửa/xóa memory chi tiết, search findings theo nhiều trường, dashboard mạng/giao thức và timeline agent, bỏ trần snapshot báo cáo. |
| P2 | Trải nghiệm | Tùy chỉnh phím và panel, command palette, system theme, low-resource riêng, dịch hết thông báo, xuất/nhập/reset cấu hình, thử trình đọc màn hình. |
| P2 | Báo cáo | Thử bố cục DOCX trên Word, mục lục động, logo tùy chỉnh, mẫu điều hành riêng, thông tin môi trường, bảng và đánh số trang nhất quán. |

Không thêm cơ chế thực thi lệnh tùy ý. Chức năng thu thập trực tiếp nếu triển khai sẽ cần lựa chọn nguồn, phạm vi cho phép và phân quyền riêng.
