# Benchmark Network Exposure · Windows x64

Ngày 29/12/2026, Rust stable 1.101.0, release opt-level 2. Dùng `cargo bench`, sau đó chạy `python scripts/measure-exposure.py` để thực thi harness tối ưu hóa ba lần, không tính thời gian biên dịch. [Dữ liệu gốc](../test_example/generated_reports/benchmark.json) và [kiểm tra Qt](../test_example/generated_reports/verification.json).

| Preset | Gói | Phân tích ms | Gói/s | MiB/s | Ghi DB ms | Tổng ms | Lọc µs | Sắp xếp µs |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Small | 1.000 | 10,107 | 98.939 | 7,87 | 7,403 | 17,316 | 0,38 | 37,90 |
| Medium | 10.000 | 83,432 | 119.858 | 9,53 | 15,908 | 97,325 | 5,78 | 91,10 |
| Large | 100.000 | 883,750 | 113.154 | 9,00 | 105,375 | 989,125 | 68,65 | 810,10 |
| Stress | 1.000.000 | 8.291,483 | 120.606 | 9,59 | 953,708 | 9.245,191 | 3.283,19 | 19.045,20 |

Mỗi cột là trung vị riêng của ba lần. Tổng thời gian có thể khác tổng hai trung vị. Phân tích gồm đọc tệp, SHA-256, engine mạng, giải mã header và tổng hợp snapshot. Ghi DB gồm tuần tự hóa, record, chỉ mục, audit và commit SQLite. Tổng loại trừ khởi tạo DB, tạo fixture, dựng bảng Qt và xuất báo cáo. Harness xác nhận số gói, IP và luồng cho từng preset. Lần chạy riêng bằng `cargo bench` đo tổng 19,268 / 105,246 / 1.153,157 / 10.456,427 ms, có tiến trình build chạy đồng thời.

**Lọc và sắp xếp** đo trên danh sách luồng Rust. Lọc đếm luồng có nhãn TLS 100 lần và lấy thời gian trung bình, sắp xếp một lần theo cổng đích rồi cổng nguồn. Đây không phải độ trễ từ bàn phím đến màn hình.

**Tài nguyên** được lấy mẫu bằng psutil khoảng 20 ms/lần cho toàn bộ tiến trình tuần tự chạy bốn mức. Peak working set cao nhất 227,77 MiB. CPU trung vị 10,42 giây, tương đương 91,73% một lõi. Số đo chưa bao gồm bộ nhớ của Qt và bảng frame trong desktop.

**Qt Quick** chạy debug, software backend, cửa sổ 1510 × 930 đơn vị logic. Với normal_traffic.pcap, thời gian từ yêu cầu tới frame đầu có dữ liệu đồ thị là 177 ms ở Dark và 209 ms ở Light. Khoảng thời gian frame trung vị 16,01 / 16,02 ms, p95 là 16,54 / 16,57 ms, lần lượt 80 và 81 mẫu sau khi bỏ ba frame đầu. Phép đo gộp thời gian truy vấn, cập nhật QML và chờ vòng render. Chưa phân tách thời gian GPU, chưa đo kéo đồ thị hoặc UI trên capture một triệu gói.

## Chạy lại

Tạo các preset theo [hướng dẫn](TEST_DATA_GENERATOR.md), sau đó chạy `cargo bench --bench exposure` và `python scripts/measure-exposure.py`. Mức thiếu tệp được bỏ qua. Kịch bản `python scripts/verify-exposure.py` ghi thời gian Qt vào test_example/.qa. HDD, tải đồng thời, cache hệ điều hành và số lượng địa chỉ khác nhau có thể làm thay đổi kết quả.
