# Lộ trình SENTRIX sau checkpoint Qt

Mốc đã kiểm chứng nằm ở [PROGRESS](PROGRESS.md). Đây là các phần còn mở, không phải tính năng đã phát hành.

|Ưu tiên|Phạm vi|Điều kiện nghiệm thu tiếp|
|---|---|---|
|P0|Bảo toàn dữ liệu|Khôi phục snapshot trên bản sao bị gián đoạn, kiểm dung lượng thấp và quyền thư mục. Hạn chế hai tiến trình cùng ghi, không xóa bản sao tự động.|
|P0|Quyền và tài nguyên|Lịch phụ thuộc không chu trình, quota token/thời gian cho từng bước, không tự chuyển endpoint, test hủy trong mọi trạng thái. Không có công cụ gọi shell.|
|P0|Bằng chứng|Tách bảng finding, liên kết nguồn và review có định danh, migration từ JSON giữ mọi UUID, digest và lịch sử. Duy trì thứ tự nhập và thời gian nguồn riêng.|
|P1|Lưu lượng|Kiểm nhiều capture thực được phép, TLS/DNS và reassembly có trần, lưu bookmark theo hash, tự động kiểm field/byte cho mọi loại cảnh báo hỗ trợ.|
|P1|Provider và trí nhớ|Nén có trích dẫn, giới hạn theo agent, theo dõi lỗi theo route, kiểm Ollama và LM Studio thật khi có máy chủ, phân tách khóa giữa workspace theo lựa chọn.|
|P1|Dữ liệu lớn|Phân trang theo cursor ngoài 1.000 nguồn và 300 task. Báo cáo nhất quán theo transaction. Đo nhiều lượt, bao gồm chi phí ghi index và bộ nhớ đỉnh.|
|P2|Graph và UI|Cạnh phụ thuộc thực, timeline theo đồng hồ nguồn, lưu tọa độ theo workspace, keyboard navigation, HiDPI, đánh giá đọc nhãn trên đồ thị dày.|
|P2|Phát hành|VM Windows sạch, ký và xác minh cập nhật, Linux, kiểm kê license plugin Qt và CRT trước phân phối.|
|P3|Trải nghiệm|Hoàn thiện Việt hóa và phím tắt. Tách Command thành kiểu có test khi mở rộng nghiệp vụ.|