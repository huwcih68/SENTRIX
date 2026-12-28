# SENTRIX · checkpoint 29/12/2026

Gốc `5dad5ec31fca71373cab1f45d7a321e4e7943688`. Làm việc cục bộ, không commit. [BaaRai/ARTEX main](https://github.com/BaaRai/ARTEX/tree/e00a06995206627e522ac590de05cb75c20880d2), SHA `e00a06995206627e522ac590de05cb75c20880d2`. Bốn luồng làm việc gồm điều phối và kiến trúc, AI và quyền riêng tư, tác vụ và DB, traffic và bằng chứng. Bản ghi này thay cho việc suy ra tiến độ từ tài liệu Slint cũ.

|Phase|Phạm vi đọc, vấn đề, thay đổi và kiểm tra|Trạng thái và bước tiếp|
|---|---|---|
|01|[Audit](docs/research/RESEARCH_FINDINGS.md), Git sạch ban đầu, 6 crate, Qt 6.8.3, baseline fmt và release đạt, 50 pass.|Đã xác lập mốc Windows.|
|02|[Inventory](docs/research/ARTEX_SOURCE_INVENTORY.md) 2.848 tệp, 224 thư mục. 1.878 chỉ index, 43 Reviewed, 32 Analyzed, 895 Excluded.|Đủ danh mục tại SHA này, chưa đọc hết.|
|03|[Kiến trúc](docs/research/ARTEX_ARCHITECTURE.md), 285 commit gần nhất được dùng tra lịch sử theo path, 11 ảnh tham khảo.|Đọc sâu theo chức năng. Bổ sung các luồng chưa đọc theo NEXT_STEPS.|
|04|[So sánh](docs/research/ARTEX_SENTRIX_COMPARISON.md) chỉ ra khoảng cách về profile, recovery, lịch sử và đồ thị.|Đã phân loại cho phạm vi đã đọc.|
|05|[Truy vết](docs/research/IMPLEMENTATION_TRACEABILITY.md) tách snapshot, route và FrameLink khỏi QML. Giữ queue, Qt và Rust.|Còn lệnh chuỗi, snapshot bị giới hạn.|
|06|[Providers](docs/research/PROVIDERS.md) và [orchestration](docs/research/ORCHESTRATION.md). 8 profile mỗi loại, vai trò Evidence, kiểm tra lịch sử, telemetry và QA loopback đạt.|Một phần. Chưa thử tài khoản thật, quota riêng hoặc nén context.|
|07|`review.rs` khôi phục checkpoint và lọc task. Test gián đoạn, nguồn bị xóa và task cũ đạt.|Một phần. Chưa có scheduler DAG.|
|08|Migration 0004–5, sao lưu và kiểm FK, lịch sử theo finding. Test nâng cấp và ba PDF thật qua restart đạt.|Một phần. Chưa có kho bằng chứng bất biến.|
|09|[Traffic](docs/research/TRAFFIC.md) truy mốc có kiểu, đánh dấu field và byte, preview HTTP. QtTest 15/15.|Một phần. Chưa thử PCAP nghiệp vụ hoặc ghép TCP.|
|10|Graph theo ID, minimap, fit, nhóm nguồn, bộ lọc, Settings và Tasks. [Ảnh 15 trang](docs/research/screenshots/pages.jpg).|39 ảnh Qt đạt kiểm tra. Chưa lặp toàn bộ ma trận DPI.|
|11|[Đo trước/sau](docs/research/BENCHMARK_RESULTS.md) SQLite, bảng, graph, SSE loopback và Windows.|Đủ 4 mức tải trên UI. Thiếu 10k release trước, cần đo lại khi máy rảnh.|
|12|63 test + 3 benchmark đạt, fmt/check/Clippy/audit/deny đạt. [ZIP](dist/research-20261229/SENTRIX-0.2.0-windows-x64.zip) và [NSIS](dist/research-20261229/SENTRIX-0.2.0-windows-x64-setup.exe) được kiểm tra.|Bản thử nghiệm Windows chưa ký. Chưa kiểm cài/gỡ thực hoặc Linux.|

[Danh sách file](docs/research/changed-files.txt) · [Lộ trình](ROADMAP.md) · [Tiếp tục](NEXT_STEPS.md). Theo .gitignore sẵn có, docs/research chỉ nằm trên máy. Có thêm bản ZIP nghiên cứu tại dist/research-20261229. Không đóng gói tài liệu nghiên cứu vào ứng dụng.