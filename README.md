<div align="center">

<img src="assets/logo.svg" width="84" height="84" alt="Logo SENTRIX">

# SENTRIX

**Điều tra mạng trên desktop, từ thay đổi của một dịch vụ đến từng byte trong gói tin.**

Rust · Qt 6 / QML · SQLite · Giao diện Việt / Anh

[Chạy ứng dụng](#build) &nbsp;·&nbsp; [Thử với hai báo cáo](#demo) &nbsp;·&nbsp; [Điều tra gói tin](#packets) &nbsp;·&nbsp; [Mã nguồn](#source)

</div>

---

Hôm qua, báo cáo ghi nhận ba cổng mở. Hôm nay, một cổng được báo cáo là đã đóng, một cổng khác biến mất khỏi danh sách. **Bạn có thể kết luận gì từ hai lần quan sát đó?**

SENTRIX đặt hai báo cáo cạnh nhau, chỉ ra trường nào đã thay đổi và giữ liên kết về nguồn. Khi có tệp capture, bạn có thể đi từ địa chỉ IP đến luồng mạng, mở đúng gói tin rồi kiểm tra trường giao thức trong khung HEX.

Ứng dụng phân tích tệp có sẵn trên máy. Bạn có thể nhập dữ liệu, so sánh, xem bằng chứng và xuất báo cáo khi tắt AI. SENTRIX không tự quét mạng.

<a id="build"></a>

## Chạy ứng dụng

Cần **Rust stable**, **Qt 6** có Qt Quick, Quick Controls 2, Effects, SVG và `qmake`, cùng bộ biên dịch C++ tương thích với Qt. Trên Windows x64, cấu hình đã kiểm tra dùng **Qt 6.8.3 MSVC 2022**, Visual Studio Build Tools với *Desktop development with C++* và Windows SDK.

```powershell
git clone https://github.com/huwcih68/SENTRIX.git
cd SENTRIX
```

Nếu `qmake` chưa có trong `PATH`, chỉnh đường dẫn dưới đây theo nơi bạn cài Qt. Chạy các lệnh trong cùng một cửa sổ PowerShell.

```powershell
$qtBin = "C:\Qt\6.8.3\msvc2022_64\bin"
$env:QMAKE = Join-Path $qtBin "qmake.exe"
$env:Path = "$qtBin;$env:Path"
& $env:QMAKE -query QT_VERSION
```

```powershell
cargo run --locked --release -p sentrix-app
```

Lần build đầu cần tải các thư viện Cargo nếu máy chưa có sẵn. Những lần sau, bạn có thể mở `target\release\sentrix-app.exe` trong môi trường đã cấu hình Qt. Khi khởi động lần đầu, workspace **Personal** sẽ trống.

<a id="demo"></a>

## Thử với hai báo cáo

Tạo một workspace riêng cho ví dụ này. Lưu hai đoạn CSV bên dưới thành hai tệp UTF-8. Các địa chỉ và dịch vụ đều là dữ liệu minh họa.

**`baseline.csv`** · Lần quan sát đầu tiên

```csv
ip,hostname,protocol,port,state,service,product,version
192.0.2.10,web.test,tcp,443,open,https,ExampleWeb,1.4
192.0.2.10,web.test,tcp,80,open,http,ExampleWeb,1.4
192.0.2.10,web.test,tcp,22,open,ssh,ExampleSSH,2.0
```

**`current.csv`** · Sau khi cập nhật dịch vụ

```csv
ip,hostname,protocol,port,state,service,product,version
192.0.2.10,web.test,tcp,443,open,https,ExampleWeb,1.5
192.0.2.10,web.test,tcp,80,closed,,,
```

1. Mở **Network Exposure → Import Data**, chọn cả hai tệp, xem trước rồi xác nhận.
2. Trong **Assets**, chọn `192.0.2.10` để xem thông tin và nguồn bằng chứng.
3. Mở **Compare Snapshots**. Chọn `baseline.csv` cho **Snapshot A**, `current.csv` cho **Snapshot B**.

| Cổng | Báo cáo A | Báo cáo B | Cách đọc kết quả |
| --- | --- | --- | --- |
| TCP 443 | ExampleWeb 1.4 | ExampleWeb 1.5 | **Modified** · Phiên bản đã thay đổi. |
| TCP 80 | Open | Closed | **Removed** · Báo cáo B xác nhận cổng đã đóng. Dòng trạng thái cũng ghi nhận thay đổi. |
| TCP 22 | Open | Không có dòng tương ứng | **Insufficient Data** · Chưa đủ dữ liệu để kết luận cổng đã đóng. |

Dùng **Baseline** để ghim mốc A cho workspace. **Export Report** xuất kết quả đang lọc thành JSON, kèm định danh nguồn để đối chiếu.

<a id="packets"></a>

## Điều tra gói tin

Nhập **PCAP** hoặc **PCAPNG**, mở **Traffic Correlation** rồi nhấp đúp vào dòng có số gói. Network Analyzer mở capture tương ứng và chọn gói tin. Khi xác định được vị trí trường giao thức, trình xem sẽ tô sáng các byte liên quan.

| Câu hỏi | Bộ lọc trong Network Analyzer |
| --- | --- |
| Gói nào đi đến hoặc đi từ địa chỉ này? | `ip.addr == 192.0.2.10` |
| Gói TCP nào có cổng nguồn hoặc đích là 443? | `tcp.port == 443` |
| Truy vấn DNS nào chứa tên miền thử nghiệm? | `dns.qry.name contains "web.test"` |

> [!IMPORTANT]
> **Observed** cho biết cổng xuất hiện trong lưu lượng. **Open** là trạng thái được ghi trong báo cáo. Chỉ riêng số cổng chưa xác nhận dịch vụ, và một cổng mở chưa đủ để kết luận có lỗ hổng.

Giữ lại tệp capture gốc. SENTRIX lưu đường dẫn và kiểm tra SHA-256 khi mở lại. Nếu đã di chuyển tệp, bạn có thể chọn lại bản gốc khi ứng dụng yêu cầu.

## Dữ liệu và báo cáo

| Nguồn | Có thể kiểm tra |
| --- | --- |
| PCAP, PCAPNG | Luồng mạng, thống kê giao thức, DNS, HTTP, TLS và nội dung từng gói |
| Nmap XML, XML tương thích Nmap từ quy trình RustScan | Host, cổng, trạng thái và thông tin dịch vụ có trong báo cáo |
| CSV, TSV, JSON, JSON Lines, danh sách IP | Kiểm kê tài sản, thông tin dịch vụ và các lần quan sát |
| Syslog, Suricata EVE JSON, Zeek `conn.log` dạng bảng có `#fields` | Địa chỉ, luồng và sự kiện theo các trường mà bộ phân tích nhận diện được |

- **Network Graph** hiển thị quan hệ giữa tài sản, dịch vụ, luồng và bằng chứng. Lọc theo IP hoặc nguồn trước khi xuất PNG hay SVG. Mỗi lần hiển thị tối đa 48 nút.
- **Findings & Evidence** cho phép xem lại nguồn, cập nhật trạng thái xử lý và kiểm tra mã băm của tệp.
- **Reports** xuất báo cáo workspace sang PDF, DOCX, HTML, CSV hoặc JSON.
- **Network Exposure Analyst** tạo bản nháp từ các dòng đã chọn. Xem lại nội dung và quyền chia sẻ trước khi gửi cho nhà cung cấp AI. Giữ chế độ ngoại tuyến khi làm việc với dữ liệu nhạy cảm.

<a id="source"></a>

## Mã nguồn

| Thành phần | Trách nhiệm |
| --- | --- |
| [sentrix-app](crates/sentrix-app) · [ui](ui) | Ứng dụng desktop, cầu nối CXX-Qt và giao diện QML |
| [sentrix-core](crates/sentrix-core) · [migrations](migrations) | Workspace, nhập tệp, SQLite, quản lý bằng chứng và so sánh snapshot |
| [sentrix-network](crates/sentrix-network) | Đọc capture và phân tích từng khung dữ liệu |
| [sentrix-analysis](crates/sentrix-analysis) | Phân tích tài liệu, nhật ký và các quy tắc phát hiện |
| [sentrix-llm](crates/sentrix-llm) | Kết nối nhà cung cấp AI và quản lý thông tin xác thực |
| [sentrix-reports](crates/sentrix-reports) | Kết xuất báo cáo |

Bản mã nguồn này không kèm bộ dữ liệu mẫu, công cụ sinh dữ liệu hay bộ cài. Hai ví dụ CSV ở trên dùng được ngay với bản build từ repository.

<details>
<summary><strong>Kiểm tra bản build trên Windows</strong></summary>

Chạy tại thư mục gốc sau khi cấu hình Qt. Lệnh cuối mở cửa sổ SENTRIX trong vài giây rồi tự đóng.

```powershell
cargo build --release --locked -p sentrix-app
.\target\release\sentrix-app.exe --smoke
```

Nếu Windows báo thiếu `Qt6Core.dll`, kiểm tra lại `$qtBin` và `$env:Path` trong chính cửa sổ PowerShell đang chạy lệnh. File EXE cần các thư viện và mô-đun QML của Qt để khởi động.

</details>
