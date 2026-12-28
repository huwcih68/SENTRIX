# Công nghệ

| Thành phần | Lý do và nguồn |
|---|---|
| Rust stable 1.101.0, edition 2024, resolver 3 | Cùng workspace và lockfile cho Windows và Linux. |
| [Qt 6.8.3](https://doc.qt.io/qt-6/qtquick-index.html), Qt Quick Controls, QML, Qt Quick Effects | TableView và TreeView tạo delegate cho viewport. QSB được biên dịch sẵn. Đồ thị Qt Quick và Canvas. |
| [CXX-Qt 0.10](https://github.com/KDAB/cxx-qt) | QObject chuyển lệnh sang Rust. C++ cung cấp QAbstractTableModel, QStandardItemModel và cầu nối cửa sổ. |
| [Tokio](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html), Serde, TOML, tracing, thiserror, anyhow, UUID, time | Tách xử lý nền và event loop, cấu hình cục bộ và lỗi có ngữ cảnh. |
| [SQLx 0.9.1](https://docs.rs/sqlx/0.9.1/sqlx/), [FTS5](https://sqlite.org/fts5.html) | SQLite bundled, WAL, migration nhúng lúc build, kết nối tách theo tệp. Không cần server SQL. |
| [pcap-parser](https://docs.rs/pcap-parser/0.17.0/pcap_parser/), [etherparse](https://docs.rs/etherparse/0.21.0/etherparse/) | Đọc offline, không cần driver libpcap/Npcap, không mở adapter. |
| [Reqwest](https://docs.rs/reqwest/0.12/reqwest/), Rustls, [Keyring](https://docs.rs/keyring/3.6.3/keyring/), secrecy, zeroize | Adapter cho API tương thích OpenAI, Claude, Gemini. Kho khóa tùy hệ điều hành. |
| [Ollama Embed](https://docs.ollama.com/api/embed) | Embedding tùy chọn trên 127.0.0.1, cosine và hợp nhất thứ hạng trong Rust. |
| lopdf, ZIP, quick-xml, Skrifa | Đọc PDF/DOCX và xuất báo cáo native. Không phụ thuộc trình duyệt hoặc Office. |
| sysinfo, rfd, winresource | CPU/RAM toàn máy, hộp thoại tệp và icon Windows. |

Xem [danh mục Cargo](DEPENDENCIES.md) để biết phiên bản của các dependency trực tiếp và gián tiếp. Không dùng web server làm UI, Python chỉ được dùng trong quá trình nghiên cứu hoặc kiểm định độc lập.
