# sentrix-network

Bộ phân tích thụ động nhận dữ liệu đã được người dùng chọn. `analyze_reader(BufReader<File>, &cancelled)` đọc tuần tự. `analyze(&bytes, &cancelled)` dùng chung cơ chế. Thư viện không mở adapter, không phát gói, không phân giải tên, không sử dụng khóa giải mã và không ghi nội dung payload vào kết quả.

## Phạm vi

- PCAP 2.4 hai thứ tự byte và PCAPNG 1.x nhiều section/interface, Enhanced Packet Block và Simple Packet Block. Dữ liệu không có timestamp như Simple Packet Block không được đưa vào biểu đồ thời gian hay phép đo số gói mỗi giây.
- Ethernet, Linux cooked v1/v2, raw IP, IPv4/IPv6, TCP/UDP, ICMPv4/v6, IGMP, ARP. Luồng TCP/UDP có hướng dùng địa chỉ, cổng và giao thức. Kích thước là số byte bắt được tại tầng liên kết. Hàng giao thức chồng lấp do một gói có thể mang nhiều lớp.
- DNS dựa trên cổng 53 và header, TLS dựa trên header bản ghi, HTTP/1.x dựa trên dòng đầu. Đây là dấu hiệu trong từng gói. Chưa ghép mảnh IP, tái tạo luồng TCP hay phân tích toàn bộ phiên TLS. Không suy ra phiên TLS yếu từ phiên bản của record.
- IEEE 802.11 thuần và Radiotap v0. Đọc beacon, probe response, BSSID, SSID, kênh DS hoặc tần số, RSSI dBm nếu adapter cung cấp, RSN AKM và WPA. SSID có thể bị giả mạo. Không khẳng định đã kiểm thử phần cứng AR9271.
- Cảnh báo kèm số thứ tự gói tính từ 1. HTTP có header Authorization được đánh dấu mức cao mà không lưu giá trị. ARP đổi MAC cần kiểm tra DHCP và dự phòng gateway. Hai BSSID cùng SSID nhưng khác trạng thái mở cần đối chiếu danh mục AP. Từ 20 khung deauthentication trên cùng BSSID trong cùng một giây Unix là tín hiệu cần kiểm tra. Các khung gửi lại hoặc AP khởi động lại có thể gây cảnh báo nhầm.

## Truy về gói gốc

`Finding::source` chứa một `FrameLink`. `number` là gói tạo cảnh báo, `previous` là mốc đối chiếu nếu có. Cả hai tính từ 1 theo thứ tự trong cùng tệp, độc lập với cách sắp xếp bảng. `field` định danh trường cần xem. Vị trí byte chỉ được tính khi giải mã lại gói đã kiểm tra. Cờ riêng tư Wi-Fi trỏ đến byte chứa bit 0x10. Với HTTP Authorization, vùng chọn chỉ gồm tên header. Giá trị vẫn có thể đọc được trong HEX gốc.

Từ màn hình **Mối đe dọa**, chọn phát hiện rồi mở **Nguồn**. Nếu có hai mốc, bảng giữ cả hai gói và chọn mốc mới hơn. Chọn hàng còn lại để đối chiếu. Khi ứng dụng yêu cầu tệp gốc, chỉ dùng bản khớp SHA-256 của bản ghi.

## Giới hạn

Giới hạn 4 MiB mỗi bản ghi hoặc block, 256 interface trên section, 2 triệu gói, 4 triệu block, 16.384 khóa mỗi bảng tổng hợp và 128 phát hiện. Kết quả liệt kê các IP, luồng có số gói lớn nhất, tối đa 64 BSSID và 24 giây đầu có quan sát. Khi hết chỗ cho khóa hoặc phát hiện, dòng cảnh báo nêu dữ liệu bị giới hạn. Container hỏng trả về lỗi. Gói không giải mã được vẫn được tính và có ví dụ số thứ tự. Lệnh hủy được kiểm tra giữa các block.

## Kiểm tra

```sh
cargo test -p sentrix-network
cargo clippy -p sentrix-network --all-targets -- -D warnings
cargo test --release --locked -p sentrix-network --test offline -- --ignored --nocapture
```

Dữ liệu tổng hợp nằm trong test, không được nạp vào ứng dụng. Tài liệu thư viện [pcap-parser](https://docs.rs/pcap-parser/0.17.0/pcap_parser/) và [etherparse](https://docs.rs/etherparse/0.21.2/etherparse/struct.SlicedPacket.html).

### Kết quả đo ngày 28/12/2026

Windows 11 Pro, Intel Core i7-1365U, Rust stable 1.101.0, cấu hình release của workspace. Bài đo tách thời gian tạo dữ liệu khỏi thời gian phân tích 250.000 gói Ethernet/IPv4/TCP/HTTP cùng một luồng trong PCAP 27.750.024 byte lưu sẵn trong RAM. Năm lần đo được 277,29 / 277,71 / 302,00 / 304,04 / 344,82 ms sau khi sắp xếp. Trung vị **302,00 ms, 87,6 MiB/s**. Kết quả chỉ phản ánh parser trên đầu vào lặp, chưa bao gồm đọc đĩa, hash, SQLite, UI hay lưu lượng có nhiều luồng. Máy có tác vụ biên dịch đồng thời.
