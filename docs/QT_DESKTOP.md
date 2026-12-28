# SENTRIX Qt Desktop 0.2

[Build](BUILD.md) · [Ảnh kiểm thử](screenshots/qt/README.md) · [Nghiên cứu ARTEX](ARTEX_REFERENCE_ANALYSIS.md) · [Mô hình bảo mật](SECURITY_MODEL.md)

## Chuyển đổi từ 0.1

1. Giữ Cargo workspace, controller, SQLx, thư mục dữ liệu, cấu hình TOML, vault, luồng nhập, báo cáo và các bộ phân tích. Bỏ Slint, winit hook và bước biên dịch .slint. Dùng CXX-Qt 0.10 tạo Backend, Qt 6.8.3 dựng cửa sổ và model. Không có web runtime.
2. Đóng mọi phiên trước khi nâng cấp. Sao lưu thư mục dữ liệu gồm settings.toml, SQLite và WAL. Khi mở một workspace, SQLx chạy các migration còn thiếu. 0003 thêm bảng review_tasks, review_items và review_log. Hồ sơ cũ đọc được với giá trị mặc định của các trường mới. Muốn quay lại 0.1, dùng bản sao trước nâng cấp. Không dùng chung một kho giữa hai tiến trình.
3. QSettings giữ tùy chọn hiển thị, bố cục và bộ lọc đã lưu. Bố cục dùng chung cho tài khoản. Bộ lọc chia theo tên workspace, không chứa khóa API. Đóng cửa sổ để lưu các tùy chọn và kích thước. Thư mục .local và gói dist không nằm trong Git.

## Làm việc với giao diện

- **Ctrl+K** tìm gần đúng trang, lệnh, layout, workspace, agent, bản ghi có trong danh sách đang nạp hoặc bộ lọc đã lưu. Gõ `#42` để lọc gói 42. Dùng phím mũi tên và Enter. Ctrl+B thu thanh bên, Ctrl+J mở log, Ctrl+W đóng tab, Ctrl+S lưu bố cục.
- Mở menu bố cục trên thanh tiêu đề. Sáu cấu hình dựng sẵn và một vị trí Custom Layout. Kéo đường chia, nhấp đúp tiêu đề Inspector hoặc log để tách và ghép lại. Có thể kéo tiêu đề ra, phóng to và đóng hai panel. Tab kéo ngang để đổi vị trí. Không hỗ trợ thả bất kỳ panel nào vào mọi cạnh, nhiều cửa sổ trung tâm hoặc khôi phục tọa độ cửa sổ nổi.
- GlassSurface lấy mẫu nền nội bộ bằng ShaderEffectSource, MultiEffect và shader QSB. Ultra Glass thêm khúc xạ và phản sáng theo con trỏ. Balanced giảm hiệu ứng. Performance hoặc renderer phần mềm dùng nền đặc. Bỏ hiệu ứng khi thu nhỏ hoặc CPU hệ thống vượt ngưỡng 86%. Không phụ thuộc blur xuyên cửa sổ của hệ điều hành. Hiệu ứng kính không chạy riêng cho từng hàng.
- Nhập PCAP/PCAPNG bằng Ctrl+O hoặc kéo tệp. Có một capture hoạt động. Khi nhập nhiều capture, bảng hiển thị tệp xử lý xong cuối cùng. Mở lại một bản ghi từ Bằng chứng bằng **Xem gói tin**, chỉ định tệp gốc nếu cần. Kiểm tra SHA-256 trước khi gắn lại. Dữ liệu HEX và ASCII là byte gốc, có thể chứa bí mật.
- Nhấp header để sắp xếp, Shift+nhấp để thêm khóa. Kéo biên hoặc tiêu đề để đổi kích thước và thứ tự. Mở nút cột để chọn một cột ghim, ẩn cột, chọn thời gian tương đối, UTC hoặc delta so với gói trước trong tệp. Lưu vào Analyst, Triage hoặc Custom. Chọn bằng Shift, Ctrl, checkbox, Ctrl+A, Ctrl+C hoặc menu chuột phải. Clipboard giới hạn khoảng 8 MiB, xuất TSV khoảng 256 MiB. Đánh dấu và bình luận có hiệu lực trong phiên capture.
- Chọn một trường để đồng bộ HEX. Chọn byte để tìm trường có phạm vi nhỏ nhất. Tìm chuỗi như `00 11 22` hoặc đi đến `@0x24`. Ở cửa sổ rất thấp, nhấp đúp hàng hoặc mở nút chi tiết để chuyển sang chế độ đọc. Nút HTTP hiển thị bản xem trước HTTP/1 trong một segment, tối đa 128 KiB. Chế độ JSON mở cây có giới hạn 1.000 dòng và 32 cấp. Ghim bản A để so từng dòng với B. Raw HTTP che theo mẫu. Không giải mã TLS hoặc ráp lại TCP. Các chế độ HEX và sao chép byte không che.
- Từ Mối đe dọa, chọn **Nguồn**. Nếu bằng chứng có mốc hợp lệ, ứng dụng tìm gói hoặc chọn dòng văn bản đã lập chỉ mục theo vị trí UTF-16. Nếu thiếu mốc, hiển thị ngữ cảnh sẵn có. Việc gán tự động chính xác đến trường/byte cho mọi phát hiện chưa có. Bản ghi đã che có thể khác văn bản đầu vào.
- Đồ thị dùng tập gói sau lọc. Kéo nền hoặc nút, cuộn để phóng, Ctrl+nhấp để chọn nhiều nút, nhấp đúp để căn giữa. Nhấp một cặp địa chỉ để lọc chiều kết nối, chuột phải để thêm tóm tắt vào bản nháp. Nút PNG xuất vùng biểu đồ. Giới hạn tổng hợp 8.192 địa chỉ, 16.384 cặp và 4.096 tên DNS, trả tối đa 48 nút, 128 cạnh và 80 tên. Biểu đồ dùng 90 khoảng thời gian. Kênh Wi-Fi chỉ tính khi có trường tần số Radiotap đọc được. MAC là địa chỉ quan sát trên liên kết, không xác minh danh tính máy ở xa.
- **Tác vụ** chốt danh sách UUID nguồn khi tạo. Tối đa ba worker rà soát cục bộ, đối chiếu từ khóa với văn bản đã lập chỉ mục và liên kết phát hiện đã có. Có tạo, nhân bản, đổi tên, tạm dừng, tiếp tục, hủy, thử lại, lưu trữ, xóa và xuất JSON. Danh sách lấy 300 nhiệm vụ mới nhất. Agent được gán là người rà soát, thao tác này không tự chạy mô hình nên token và chi phí tác vụ bằng 0. Đồ thị phân công, quan hệ nhân bản, bằng chứng và thời điểm nhập không phải lịch thực thi mô hình hay thời điểm tấn công.
- Lưu endpoint trong Cài đặt, dùng **Lấy danh sách model** để thử kết nối, hoặc nhập ID. Một cấu hình mỗi loại provider trong workspace. Giá tùy chọn bằng USD trên một triệu token vào và ra. Chỉ nhập số lượt/phút nếu chưa có giá. Giá bị bỏ qua nếu agent ghi đè model khác. Giới hạn áp dụng cho từng lần HTTP kể cả retry trong cùng tiến trình. Lịch sử hiển thị tối đa 200 lượt AI đã ghi gần đây. Do dùng số liệu mô hình trả về hoặc ước lượng, đây không phải hóa đơn.
- **Điều phối** tạo hồ sơ chỉ đọc với chỉ dẫn bổ sung, vai trò, ghi chú và cấu hình riêng. Chọn agent trong chat. Chuyển sang provider khác từ menu thử lại luôn qua duyệt ngữ cảnh. Không tự động gửi gói hoặc tệp lên cloud. Không có bộ công cụ AI thực thi lệnh. Chuỗi Orchestrator dùng cùng cấu hình trong một lượt và bản nháp qua bước Review. Chưa có định tuyến từng bước tới các model khác nhau.

## Bộ lọc đóng

Tên trường và giao thức dạng chữ thường. Biểu thức trống trả toàn bộ gói. Độ ưu tiên từ cao đến thấp là ngoặc tròn, `!`, `&&`, `||`. Không có lệnh, phép gán, gọi hàm, CIDR, macro hoặc eval.

| Nhóm | Trường |
|---|---|
| Kiểm tra có giao thức | tcp, udp, dns, arp, icmp, icmpv6, tls, http, ip, ipv6, 802.11 |
| Số nguyên u32 | frame.len, frame.number, ip.ttl, tcp.port, tcp.srcport, tcp.dstport, udp.port, udp.srcport, udp.dstport |
| Địa chỉ IP | ip.addr, ip.src, ip.dst |
| Chuỗi | frame.protocol, tcp.flags, dns.qry.name, info |

So sánh bằng `== != > < >= <=`. Văn bản phân biệt hoa thường và so theo thứ tự từ điển, IP theo giá trị địa chỉ. Chuỗi và IP còn hỗ trợ `contains` và `matches` với regex Rust. Dùng dấu nháy kép cho chuỗi có khoảng trắng. Không hỗ trợ escape dấu nháy bên trong. Với addr/port, một trong hai đầu khớp là đủ, riêng != yêu cầu cả hai đầu khác. Trường không tồn tại không thỏa phép so sánh. Tối đa 2.048 byte, 128 token. Giới hạn regex biên dịch 256 KiB và DFA 512 KiB. Vị trí lỗi tính theo byte từ 1. Đỏ báo sai cú pháp, vàng báo trường chưa hỗ trợ, xanh khi hợp lệ. Nhấn Tab để nhận gợi ý. Ví dụ dùng được trong ô lọc.

```text
tcp && ip.src == 192.168.1.10
tcp.port == 443
frame.len > 1000
dns && dns.qry.name matches "example[.]org$"
!(arp || icmp) && frame.protocol == TLS
```

## Đo hiệu năng

Windows x64, Intel Iris Xe, PCAP Ethernet tổng hợp bằng scripts/qt-fixtures.py. Mỗi phép đo là một lượt tại máy phát triển. Không dùng kết quả này làm cam kết cấu hình tối thiểu.

| Số gói | Lập chỉ mục và tạo thứ tự (ms) | Thống kê (ms) | Lọc (ms) | Sắp xếp (ms) | RSS (MiB) | CPU tích lũy (ms) | Đọc 480 ô (µs) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 100.000 | 304 | 63 | 10 | 112 | 35 | 500 | 336 |
| 500.000 | 1.481 | 273 | 43 | 675 | 124 | 2.438 | 128 |
| 1.000.000 | 2.489 | 548 | 67 | 1.769 | 236 | 4.531 | 269 |

Rust release chỉ đo dữ liệu, với `tcp && tcp.port == 443` rồi sắp xếp toàn bộ theo Length giảm và Source tăng. RSS lấy mẫu cuối lúc vẫn còn nhiều vector thứ tự, không phải mức đỉnh. Đọc ô chưa gồm dựng hình. TableView tái sử dụng delegate. Chỉ mục metadata đầy đủ được tạo trước khi công bố bảng. Byte được đọc lại theo gói và so dấu vân tay. Chưa hiển thị tăng dần trong lúc lập chỉ mục.

### Thử giao diện thật

Bản debug ở 1280×720 với Qt Quick, nhảy qua 130 vùng của bảng, bỏ 10 khoảng đầu. Số ms bên dưới bao gồm xử lý nền và cập nhật hiển thị. Thời gian mở có cả khởi tạo giao diện. Hai cột cuối là khoảng giữa các nhịp FrameAnimation, không phải thời gian GPU riêng.

| Gói | Mở (ms) | Lọc (ms) | Sắp xếp (ms) | p50 (ms) | p95 (ms) |
|---:|---:|---:|---:|---:|---:|
| 100.000 | 2.352 | 420 | 898 | 16,94 | 32,04 |
| 500.000 | 12.182 | 905 | 3.481 | 17,10 | 32,61 |
| 1.000.000 | 24.974 | 1.571 | 6.965 | 18,08 | 33,09 |

Ở một triệu hàng, timer 20 ms tiếp tục chạy khi lọc và sắp xếp, khoảng dài nhất lần lượt là 72 và 71 ms. Chưa giữ được 60 FPS trong phép thử nhảy xa. Đã lưu ảnh của từng mức tải. Chưa đo rò rỉ bằng profiler hoặc độ trễ kéo panel trên máy ảo.

### Phạm vi QA và phần còn lại

Đã chụp 15 trang chính, chế độ sáng, bảng lệnh, Inspector và log nổi, chi tiết HTTP và truy vết bằng chứng. Ma trận phần mềm gồm năm kích thước vật lý từ 1280×720 đến 2560×1440, mỗi kích thước ở 100%, 125%, 150%, 200%. Chụp năm trang mỗi cấu hình. Qt làm tròn chiều rộng tăng một pixel ở 1366, 1600 và 2560 khi đặt 150%. [Ảnh và nhật ký](screenshots/qt/README.md).

Bài QtTest gửi Ctrl+K, Esc, Ctrl+B, Ctrl+J, nhấp hàng, Home, Shift+Down vào chính cửa sổ thử và kiểm tra kết quả. Thay đổi kích thước về 1050×670 rồi mở phát hiện HTTP cho kết quả một hàng duy nhất, gói số 3. Một số thao tác QA khác gọi trực tiếp phương thức QML. Chưa kiểm tra hết bằng chuột, bàn phím vật lý, kéo tệp từ Explorer, nhiều màn hình, VMware, Linux hoặc nhà cung cấp cloud thật. Test AI dùng dịch vụ loopback giả lập. Một số nhãn kỹ thuật còn bằng tiếng Anh. Chưa có đầy đủ luật màu tự định nghĩa, danh sách dạng streaming, theo dõi từng TCP stream, đồ thị phụ thuộc tác vụ thực thi, trình so sánh HTTP đã ráp luồng, quản lý tài nguyên theo từng agent hoặc tự động sinh báo cáo theo lịch. Tính năng cũ thuộc bản Linux và ảnh Slint trong tài liệu trước không thay thế kiểm thử Qt.

### Kiểm tra bản dựng Windows

Ngày 29/12/2026, 50 bài kiểm thử tự động đạt, 3 bài đánh dấu ignored trong lượt mặc định. Đã tạo một cơ sở dữ liệu ở migration 0002 với tài liệu, đoạn văn bản, hội thoại tiếng Việt và tùy chọn. Hai lần mở qua Store sau nâng cấp đều đọc lại được các dữ liệu này. Bài thử AI dùng hai endpoint giả lập trên máy, xác nhận agent chọn đúng model riêng, nhận phản hồi SSE và chỉ đổi đích sau khi duyệt. Benchmark PCAP được chạy riêng. Clippy kiểm tra mọi target trong workspace với -D warnings. Bộ kiểm thử tương tác xác nhận byte 36 thuộc Destination port dài 2 byte và nguồn test.eve chọn 145 đơn vị UTF-16. Từ tab Báo cáo của bản debug, kiểm thử riêng dùng cửa sổ Save As, mở PDF 7 trang và tìm được đủ bốn tên nguồn. ZIP đã giải nén và khởi chạy riêng ở cả hai renderer. 7-Zip đọc được bộ cài, EXE bên trong có cùng SHA-256 với bản release. Chưa cài và gỡ trên máy sạch. Các gói nội bộ chưa ký.
