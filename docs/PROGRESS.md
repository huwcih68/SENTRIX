> Tài liệu lịch sử của 0.1. Xem [bản Qt 0.2](QT_DESKTOP.md) và [đối chiếu ARTEX](ARTEX_REFERENCE_ANALYSIS.md) cho tình trạng hiện tại.

# SENTRIX · Trạng thái 0.1.0 ngày 28/12/2026

Đã có bản thử nghiệm native chạy được trên Windows và Ubuntu qua WSLg. Mười phase đều có phần đã triển khai. Phần còn thiếu của đặc tả được giữ ở đây và [ROADMAP](ROADMAP.md). Mọi dữ liệu QA nằm trong hồ sơ riêng. Ba PDF gốc ở thư mục cha được giữ nguyên.

| Phase | Đã triển khai và bằng chứng | Chưa hoàn thiện |
|---|---|---|
| 01 · Nghiên cứu | [Nghiên cứu 4 repository và 3 PDF](docs/RESEARCH.md), kiểm kê license, Rust stable 1.101.0 riêng. Parser Rust đọc đủ 199 trang. | Không kiểm chứng độc lập mọi tuyên bố trong tài liệu tham khảo. |
| 02 · Nền tảng | Sáu crate edition 2024, Tokio, TOML, SQLite WAL, hai migration, FTS5, UUID, kiểm thử mở lại và rollback. | Chưa mã hóa riêng SQLite, chưa có backup tự động. |
| 03 · Desktop | Slint, font Việt, SVG, 13 trang, 2 theme, phím tắt, thu gọn, panel, dữ liệu CPU/RAM. Đã sửa lỗi co layout, xác minh ở 1320×820 và 920×640. | Chưa đủ điều khiển resize panel, tooltip, tùy chỉnh shortcut, animation, system theme và kiểm thử bàn phím. |
| 04 · AI | Ba giao thức, preset local/cloud, API key qua vault, streaming, timeout, thử lại, ngân sách, chat nhiều phiên và lưu tự động. Kiểm thử loopback. | Chưa thử cloud hoặc model thật, header tùy chỉnh, fallback, tính phí, xóa provider, Markdown native, edit message, tóm tắt ngữ cảnh. |
| 05 · Điều phối | Chín vai trò, tùy chỉnh profile, định tuyến Việt/Anh, bước Review, bản nháp riêng, luồng có duyệt, hai worker nhập tệp, tạm dừng hàng đợi, hủy. Đã thử thêm agent, điều phối và hủy. | Đồ thị cố định, chưa có scheduler DAG động, tool calling theo schema, checkpoint toàn phiên, theo dõi từng node và phát hiện mâu thuẫn tổng quát. |
| 06 · Phân tích | PCAP/PCAPNG, Radiotap/802.11, logs, Suricata, SSH, TLS, firewall, Docker, CycloneDX/SPDX và luật cục bộ. 8 kiểm thử mạng và 11 kiểm thử parser. | Chưa hỗ trợ đầy đủ Sigma/YARA, EVTX, feed CVE trực tuyến, ATT&CK đầy đủ, capture trực tiếp hoặc phần cứng AR9271. |
| 07 · Tri thức và bằng chứng | Hash, trạng thái finding, trích đoạn có nguồn, embedding Ollama có duyệt, cosine + FTS, RAG, note, phân trang và xóa. Cả hai SQLite kiểm thử đạt integrity_check. | Chưa có quản lý phiên bản đầy đủ, reindex nguồn trong UI, tìm/lọc nâng cao và phân tầng memory. |
| 08 · Báo cáo | PDF, DOCX, HTML, Markdown, JSON, CSV. 4 kiểm thử report. [PDF thật 3 trang](docs/verification/ui-report.pdf) xuất qua hộp thoại Windows sau khi mở lại workspace thử, đọc lại đủ 4 nguồn. | Chưa thử Word thực, mục lục động, mẫu tùy chỉnh và dữ liệu ngoài 1.000 bản ghi gần nhất. |
| 09 · Chất lượng | [Benchmark](docs/BENCHMARKS.md), sửa phụ thuộc SQLite, RSA, D-Bus, thay hai dependency trực tiếp ngừng bảo trì. RustSec không còn lỗ hổng đã biết ở thời điểm quét. | Còn 7 cảnh báo bảo trì gián tiếp, 50 cảnh báo nhiều phiên bản. Chưa stress dài hạn, fuzz toàn diện hoặc thử VMware. |
| 10 · Build | EXE, NSIS, AppImage, TAR.GZ, DEB, ZIP mã nguồn và SHA-256 trong dist. Đối chiếu payload với EXE/ELF. Chạy Windows 11 và Ubuntu 24.04 WSLg X11, cả AppImage sau giải nén. | dpkg-shlibdeps cảnh báo chuyển hướng đường dẫn dynamic loader trên máy build. Chưa ký, chưa cài/gỡ thực trên máy sạch, thử FUSE, Windows 10, Kali, Wayland thuần. |

## Kết quả kiểm tra

- Windows. cargo fmt --all --check, cargo check --workspace --locked, cargo clippy --workspace --all-targets --locked -- -D warnings, cargo test --workspace --locked, cargo build --release --locked, cargo audit và cargo deny check đều trả mã 0. 43 test đạt. Hai benchmark bỏ qua mặc định đã chạy riêng.
- Ubuntu 24.04 WSL. cargo test --workspace --release --locked đạt 44 test, khác biệt là kiểm thử symlink Unix. Hai benchmark riêng đạt. X11 software chạy và đóng bình thường. Slint 1.19.1 chọn X11 khi nhận diện WSL nên chưa kiểm chứng Wayland thuần.
- Audit quét 715 dependency và 1.695 advisory. Các cảnh báo unmaintained gồm bincode, chrono, pin-utils, ttf-parser, zbus_names, zvariant, zvariant_derive. Không tắt advisory để lấy kết quả đạt.
- Kiểm thử UI thật bằng debug build, dữ liệu giới hạn trong thư mục QA. [22 ảnh Windows và 1 ảnh Ubuntu](docs/screenshots/) đã kiểm tra định dạng. Ảnh 00–12 là 13 trang, 13 giao diện sáng, 14 điều phối, 15 màn nhỏ, 16 chi tiết, 17 tạo thêm profile, 18 workspace mới trống, 19 chuyển lại dữ liệu, 20 truy vấn có kết quả, 21 hộp thoại Giới thiệu có widget AboutSlint. Test dùng callback trực tiếp ở một số bước. Chưa bấm thủ công mọi nút. Bản release đã mở lại hồ sơ cũ, chọn Báo cáo và xuất PDF qua Save As của hệ điều hành.
- API thật, lưu/xóa khóa thật, khả năng ngăn rò bí mật trong mọi định dạng, lỗi driver GPU và cài trên máy chưa có runtime vẫn cần xác minh. Không dùng khóa người dùng trong kiểm thử.

Tài liệu liên quan gồm [hướng dẫn build](docs/BUILD.md), [sổ tay](docs/USER_MANUAL.md) và [nhật ký kiểm tra](docs/verification/).
