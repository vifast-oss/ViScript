<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Thư mục điều khiển dự án (agent)

Bộ não điều khiển ViScript theo mô hình tinh gọn **Agent 0 + Agent 2** (Agent 1 đã nghỉ). Luật gốc nằm ở [`../AGENTS.md`](../AGENTS.md).

| Tệp / thư mục | Nội dung | Ai ghi |
|---|---|---|
| [`ACTIVE.md`](ACTIVE.md) | Bảng trạng thái nhanh ≤ 80 dòng: bản phát hành, quy trình, việc kế | Agent 2 |
| [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md) | Gói bối cảnh tự chứa một lần cho **Agent 0 chat-only** (dán vào chat, không cần đọc repo) | Agent 2 |
| [`MAU-BAN-GIAO-A0.md`](MAU-BAN-GIAO-A0.md) | Mẫu bàn giao tự chứa cho một đợt việc cần Agent 0 quyết | Agent 2 |
| [`STATE.md`](STATE.md) | Chỉ mục trạng thái + trỏ tới báo cáo/quyết định | Agent 2 |
| [`ROADMAP.md`](ROADMAP.md) | Hạng mục, việc kế tới `1.0.0`, bất biến | Agent 0/2 |
| [`QUEUE.md`](QUEUE.md) | Sổ task `ST-##` (rất lớn; chỉ đọc phần đuôi/ID liên quan, không nạp toàn tệp) | Agent 0/2 |
| [`DECISIONS.md`](DECISIONS.md) | Quyết định thiết kế `VD-##` (nguồn “vì sao”; chỉ đọc phần đuôi/ID liên quan) | Agent 0 |
| [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) | Chỉ mục 1 dòng/`VD` do máy sinh | ST-296d (sinh máy) |
| [`BLOCKED.md`](BLOCKED.md) | Hồ sơ chặn/câu hỏi cũ (máy kiểm báo cáo đọc YC ID); trạng thái mở hiện hành ghi ở `ACTIVE.md` | Agent 2 |
| [`SO-NO.md`](SO-NO.md) | Sổ nợ kỹ thuật lịch sử (máy kiểm §8; không nạp toàn bộ) | Agent 0/2 |
| [`API-STD.txt`](API-STD.txt), [`API-CODES.txt`](API-CODES.txt), [`API-VBC1.txt`](API-VBC1.txt) | Sổ đóng băng máy đọc cho `std.*` (461/29), mã lỗi (59) và bytecode VBC1 (55 thẻ) | Agent 0 |
| [`HOST-BAO-DAM.md`](HOST-BAO-DAM.md) | Bảo đảm theo nền tảng (Linux/Windows/macOS/WASI) + giới hạn đã biết | Agent 2 |
| [`JOURNAL/`](JOURNAL/) | Nhật ký từng đợt: log đo, quyết định, bằng chứng | Agent 2 |
| [`reports/`](reports/) | Báo cáo từng vòng `R##-viscript.{json,md}` (máy kiểm bằng `test/report/check_report.py`) | Agent 2 |
| [`archive/`](archive/README.md) | Lịch sử bất biến: handoff/ACTIVE/ROADMAP/STATE cũ, đề xuất, báo cáo lịch sử; tra [`archive/INDEX.md`](archive/INDEX.md) | Agent 0/2 |

**Người mới / agent yếu:** đọc `ACTIVE.md` → `BOI-CANH-NHANH.md` → `ROADMAP.md` → báo cáo mới nhất trong `reports/`. Không đọc toàn bộ `QUEUE.md`/`DECISIONS.md`/`SO-NO.md`; không sửa `archive/**` (`VD-142`).

**Tài liệu cũ đã archive:** bàn giao 2026-12-11/2026-12-18, bảng `ACTIVE`/`ROADMAP` dài, chỉ thị web v0.5, kế hoạch v0.5, tiến độ/thiết kế VS3 và audit đường dẫn cũ nằm trong `archive/` theo bảng ở `archive/INDEX.md`.
