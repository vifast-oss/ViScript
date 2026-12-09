<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Thư mục điều khiển dự án (agent)

Đây là “bộ não” của quá trình phát triển: quyết định, hàng đợi việc, bằng chứng đo, báo cáo.

| Tệp / thư mục | Nội dung | Ai ghi |
|---|---|---|
| [`ACTIVE.md`](ACTIVE.md) | Bảng điều khiển nhanh ≤ 100 dòng: tag, luồng, việc kế | Agent 2/W3 |
| [`QUEUE.md`](QUEUE.md) | Danh sách task `ST-##` + trạng thái `READY/BLOCKED/REVIEW/DONE` + dòng `APPROVED` | Agent 0 (qua người điều phối) |
| [`DECISIONS.md`](DECISIONS.md) | Quyết định thiết kế `VD-##` (nguồn sự thật về “vì sao”) | Agent 0 |
| [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) | Chỉ mục 1 dòng/`VD` + trạng thái, sinh tự động từ `DECISIONS.md` | ST-296d (sinh máy) |
| [`BLOCKED.md`](BLOCKED.md) | Việc phải chờ Agent 0 quyết (kèm bằng chứng, phương án) | Agent 2 |
| [`STATE.md`](STATE.md) | Trạng thái hiện hành ở đầu tệp; các khối lịch sử bên dưới đánh dấu rõ (tra `archive/state/`, `DECISIONS.md`) | Agent 2 |
| [`ROADMAP.md`](ROADMAP.md) | 8 hạng mục × mức độ thật (đã có / thiết kế có / chưa có) | Agent 0/1 |
| [`SO-NO.md`](SO-NO.md) | Sổ theo dõi nợ kỹ thuật toàn dự án (0 mở / 211 đóng tại `v0.1.1`) | Agent 0/2 |
| [`API-STD.txt`](API-STD.txt), [`API-CODES.txt`](API-CODES.txt), [`API-VBC1.txt`](API-VBC1.txt) | Sổ đóng băng máy đọc cho `std.*` (176 hàm), mã lỗi (57 mã) và bytecode VBC1 (55 thẻ) | Agent 0 |
| [`HOST-BAO-DAM.md`](HOST-BAO-DAM.md) | Bảo đảm theo nền tảng (Linux/Windows/macOS/WASI) + giới hạn đã biết | Agent 2 |
| [`JOURNAL/`](JOURNAL/) | Nhật ký từng task: log đo, báo cáo, quyết định dán nguyên văn | Agent 2 |
| [`reports/`](reports/) | Báo cáo từng đợt `R##-viscript.{json,md}` (máy kiểm bằng `test/report/check_report.py`) | Agent 2 |
| [`archive/`](archive/README.md) | Lịch sử bất biến: báo cáo/handoff/snapshot/đề xuất cũ + `STATE` cũ; tra `archive/INDEX.md` | Agent 0/2 |

**Người mới**: đọc `ACTIVE.md` → `ROADMAP.md` → báo cáo mới nhất trong `reports/` (`R47-viscript.md`) → `QUEUE.md`;
lịch sử cũ tra `archive/INDEX.md` (không sửa tệp archive — `VD-142`).
