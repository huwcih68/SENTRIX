> Tài liệu lịch sử của 0.1. Xem [bản Qt 0.2](QT_DESKTOP.md) và [đối chiếu ARTEX](ARTEX_REFERENCE_ANALYSIS.md) cho tình trạng hiện tại.

# Kết quả đo ngày 28/12/2026

Máy chủ Windows 11 Pro, Intel Core i7-1365U, 12 luồng logic, Ubuntu 24.04 qua WSLg. Các lần đo có tải biên dịch khác trên máy. Dùng bản release x64, workspace trống và renderer phần mềm khi đo idle. Không chạy LLM.

| Phép đo | Windows 11 | Ubuntu qua WSLg X11 |
|---|---:|---:|
| Thời gian đến cửa sổ đầu tiên | 242 ms | 325 ms |
| Bộ nhớ tiến trình đầu và cuối khoảng đo | 42,6 → 42,6 MiB working set | 31,16 → 31,16 MiB RSS |
| CPU, tỷ lệ trên một luồng logic | 0,52% | 0,20% |
| Khoảng đo CPU | 12 s | 10,01 s |

Windows lấy MainWindowHandle sau mỗi 25 ms, đợi 3 giây rồi đo CPU bằng TotalProcessorTime. Tỷ lệ quy đổi toàn máy khoảng 0,04%. Có thể chạy lại bằng [measure-windows.ps1](../scripts/measure-windows.ps1). Hai lượt trên các build trước đo 1.593 ms và 52,8 MiB, sau đó 1.325 ms và 44,4 MiB. Lượt trước trên Ubuntu là 468 ms và 31,30 MiB. Bảng ghi riêng lượt cuối trên hai bản phát hành, không phải số trung bình. Linux đo theo cửa sổ sở hữu bởi PID, chờ 2,5 giây rồi lấy 10 mẫu RSS cách nhau 1 giây trong môi trường cache ấm. Cửa sổ xuất hiện có thể sớm hơn lần hiển thị dữ liệu đầu tiên. Hai cách lấy bộ nhớ không hoàn toàn tương đương. Những lần chạy ngắn này không chứng minh không rò bộ nhớ, đạt SLA, frame rate hoặc phù hợp VMware 4 GB.

## Parser

- Benchmark độc lập trên 250.000 gói cùng luồng HTTP, 27.750.024 byte PCAP có sẵn trong RAM. Trung vị 5 lượt release trên Windows là 302,00 ms (87,6 MiB/s), WSL là 30,57 ms (865,7 MiB/s). Chênh lệch lớn cần đo lại với tải được kiểm soát. Không ngoại suy ra ổ đĩa hay lưu lượng thực.
- Workflow Linux release với dữ liệu kiểm thử gồm migration 92,05 ms, PCAP 10.000 gói 580.024 byte 28,70 ms, log 5.000 dòng 275.000 byte 28,43 ms, lập chỉ mục 88,85 ms, truy vấn trung bình 2,68 ms cho 20 lượt. Trên Windows ở profile test, hai lượt cho khoảng tương ứng 26–59, 96–177, 146–271, 153–390 và 7,49–8,24 ms.
- Đọc ba tài liệu thực bằng Rust release trong WSL, trung vị 3 lượt không tính đọc đĩa. Bản AnonyViet 86 trang 147 ms, bản tiếng Anh 77 trang 92 ms, bản dịch 36 trang 131 ms. Đủ 199 trang có lớp chữ. Không đo độ chính xác OCR.

```sh
cargo test --release --locked -p sentrix-network --test offline -- --ignored --nocapture
cargo test --release --locked -p sentrix-core --test workspaces benchmark_ingest_and_workspace_search -- --ignored --nocapture
cargo run --release --locked -p sentrix-analysis --example measure -- ../*.pdf
```

Nhật ký benchmark và kiểm thử được lưu trong [verification](verification/).
