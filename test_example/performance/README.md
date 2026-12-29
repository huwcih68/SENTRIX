# Performance fixtures

Từ gốc SENTRIX chạy `cargo run --release -p sentrix-test-generator -- generate --config test_example/performance/generator_config.toml`. Thư mục riêng nằm tại `runs/custom`. Dùng `--preset medium`, `--preset large` hoặc `--preset stress --format pcap` thay cho `--config …` để đo các mức chuẩn. Tất cả thư mục `runs` được Git bỏ qua. Chạy `cargo bench --bench exposure` sau khi tạo dữ liệu. Mỗi mức dùng một tệp normal_traffic.pcap.
