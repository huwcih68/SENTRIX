# SENTRIX · TEST DATA

Tất cả tệp ở đây là dữ liệu tổng hợp. Chạy từ gốc SENTRIX, mở **Network Exposure → Open Example Dataset**. Chờ nhãn **TEST DATA** trước khi nhập thêm mẫu. Chọn Import Data hoặc thả tệp lên trang, kiểm tra preview và chọn Import validated files. Không đặt dữ liệu thật vào thư mục này.

| Tệp hoặc thư mục | Thử nghiệm và kết quả mong đợi |
|---|---|
| pcap/normal_traffic.pcap, mixed_protocols.pcap | 1.000 gói, 10 IP, 100 luồng một chiều. Phân loại lớp cao nhất gồm 320 TCP, 200 UDP, 200 DNS, 140 HTTP, 140 TLS. Lọc `tcp && tcp.port == 443` được 200 gói. |
| pcap/tcp_traffic, udp_traffic, dns_queries, http_traffic, tls_traffic | Mỗi tệp .pcap có 40 gói. Truy luồng đến frame, xem header và HEX. |
| pcap/arp_traffic, icmp_traffic, ipv6_traffic | Mỗi tệp .pcap có 16 gói. ARP chỉ ghi nhận địa chỉ bên gửi. |
| pcapng/ | normal_traffic, mixed_protocols, multiple_interfaces có 1.000 gói. multiple_interfaces có 2 IDB. network_session có 40 gói, ipv4_ipv6 có 16 gói. |
| wireless/ | wifi_metadata, wifi_beacon, radiotap_sample, channel_activity có 16 beacon mỗi tệp. Không suy ra IP từ BSSID. |
| rustscan/ | single_host.xml có 1 IP, multiple_hosts.xml có 3 IP, empty_result.xml có 0 IP. sample_report.txt có một dòng Open. TCP 443 không tự chứng minh HTTPS. |
| nmap/ | single_host, multiple_hosts, services, ipv6_hosts, empty_result lần lượt có 1, 3, 2, 2, 0 IP. services.xml có http qua tunnel ssl, Example 1.0. |
| json/, csv/ | assets gồm 10 IP. ports.csv có 2 cổng. services, network_flows, findings, eve và devices.tsv kiểm tra trường dữ liệu, IPv4, trích dẫn CSV và tiếng Việt. |
| logs/ | Syslog, xác thực, firewall, nginx, DNS, ứng dụng, Zeek conn và danh sách IP có khoảng trắng trong tên tệp. |
| comparison/ | baseline → 01 có thêm 10.42.0.3 và đổi 1.0 thành 2.0. 01 → 02 đổi hostname, hai IP thiếu chỉ là Insufficient Data. 02 → 03 có báo cáo Closed rõ ràng. |
| invalid/ | Mười mẫu bị từ chối. duplicate.csv gộp về một IP, wrong extension.bin nhận diện được CSV. Test tạo tệp quá giới hạn tạm thời. |
| expected/, manifest.json | Mốc kỳ vọng độc lập, kích thước, SHA-256, seed và phiên bản cho từng fixture. Một số capture cùng nội dung để thử khử trùng lặp. |
| screenshots/, generated_reports/ | Ảnh Qt thật và kết quả kiểm tra. Không nhập lại như dữ liệu mạng. |

```powershell
. ./scripts/env.ps1
cargo run -p sentrix-test-generator -- generate --preset small
cargo test --workspace
cargo build -p sentrix-app
python scripts/verify-exposure.py
python scripts/verify-captures.py
cargo bench --bench exposure
```

[Cấu hình và preset](../docs/TEST_DATA_GENERATOR.md) · [Kết quả kiểm thử](../docs/TEST_RESULTS.md) · [Đo hiệu năng](../docs/BENCHMARK_RESULTS.md).

Giới hạn gồm dữ liệu mô phỏng, TLS dạng record, không tái tạo phiên, log chỉ hỗ trợ trường tương thích. Mốc kiểm thử không chứng minh độ chính xác trên mọi tệp ngoài thực tế. Lệnh QA dùng bản debug và SQLite riêng dưới .qa. Tệp lớn chỉ sinh theo yêu cầu.
