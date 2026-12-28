# Ảnh từ cửa sổ SENTRIX Qt trên Windows

Dữ liệu tổng hợp trong hồ sơ QA, Qt 6.8.3, Direct3D 11 trên Intel Iris Xe. Ảnh chụp bằng QQuickWindow::grabWindow, không dùng hình dựng. Xem [phạm vi và cách tái hiện](../../QT_DESKTOP.md).

![Đồng bộ byte với trường giao thức](page-36.png)

| Ảnh | Nội dung |
|---|---|
| [00](page-00.png) | Tổng quan |
| [01](page-01.png) | Hội thoại AI và nhật ký |
| [02](page-02.png) | Điều phối agent |
| [03](page-03.png) | Bảng gói, cây giao thức, HEX |
| [04](page-04.png) | Wi-Fi khi chưa có bản ghi vô tuyến |
| [05](page-05.png) | Phát hiện |
| [06](page-06.png) | Kiểm tra cấu hình |
| [07](page-07.png) | Điều tra số |
| [08](page-08.png) | Kho tri thức |
| [09](page-09.png) | Bằng chứng |
| [10](page-10.png) | Báo cáo |
| [11](page-11.png) | Lịch sử |
| [12](page-12.png) | Cài đặt |
| [13](page-13.png) | Đồ thị kết nối |
| [14](page-14.png) | Tác vụ và chi tiết |
| [15](page-15.png) | Tổng quan sáng |
| [16](page-16.png) | Gói tin sáng |
| [17](page-17.png) | AI sáng |
| [18](page-18.png) | Cài đặt sáng |
| [19](page-19.png) | Bảng lệnh |
| [20](page-20.png) | Lọc TCP và cổng 443 |
| [21](page-21.png) | HTTP và sắp xếp hai khóa |
| [22](page-22.png) | Inspector tách khỏi cửa sổ chính |
| [23](page-23.png) | Tách nhật ký |
| [24](page-24.png) | Tạo hồ sơ agent |
| [25](page-25.png) | Workspace mới |
| [26](page-26.png) | Quay lại workspace |
| [27](page-27.png) | Chọn nguồn phát hiện |
| [28](page-28.png) | Chi tiết phát hiện |
| [29](page-29.png) | Dòng nguồn |
| [30](page-30.png) | Đoạn nhật ký được tô sáng |
| [31](page-31.png) | Nạp lại capture |
| [32](page-32.png) | Bố cục Network Analyst |
| [33](page-33.png) | Khôi phục mặc định |
| [34](page-34.png) | Phân công agent |
| [35](page-35.png) | Liên kết bằng chứng |
| [36](page-36.png) | Chọn byte 36 và trường cổng đích |
| [70](page-70.png) | Cửa sổ Inspector |
| [71](page-71.png) | Cửa sổ nhật ký |

## Bảng lớn và ma trận DPI

- [Bảng 100,000 hàng](rows-100000.png)
- [Bảng 500,000 hàng](rows-500000.png)
- [Bảng 1,000,000 hàng](rows-1000000.png)

[Kết quả 20 cấu hình](matrix.json) · [Nhật ký QA](qa.log) · [Benchmark](benchmark.log)

- [Tổng quan ở 20 cấu hình](sheet-0.jpg)
- [Bảng gói ở 20 cấu hình](sheet-1.jpg)
- [Đồ thị ở 20 cấu hình](sheet-2.jpg)
- [Hội thoại ở 20 cấu hình](sheet-3.jpg)
- [Cài đặt ở 20 cấu hình](sheet-4.jpg)

## Kiểm tra thao tác

- [Chọn nhiều gói bằng Shift và thay đổi kích thước cửa sổ](selection.png)
- [Mở phát hiện và truy ngược đến gói HTTP số 3](finding-packet.png)
- [Kết quả streaming và model của agent](ai-stream.png) qua máy chủ SSE giả lập trên máy thử
- [Duyệt lại ngữ cảnh trước khi chuyển provider](ai-approval.png) với hai endpoint giả lập
- [Nhật ký QtTest, PDF và kiểm tra bộ cài](checks.log)
