<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R137-viscript.md`](reports/R137-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1042` hàng, cuối `ST-522b` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-12, `VD-601..615` — ST-522 ĐÃ ĐÓNG · API-STD 323/26 · `1042` hàng QUEUE (cuối `ST-522b` DONE) · SO-NO `250 = 11/234/0/4/1` · tag/release PAUSED theo `VD-615`, không tag mới đợt này; cổng `VD-289` phát triển kiến trúc)**: ST-521 sửa `char_count`, sổ tay 54 phương thức lõi, `bytes.from_list` (API 323); ST-522 thêm fast-path ASCII cho `str.slice`/`char_at` (release hậu tố ~16×, worst +4,6%); tip `29f14ba0` (R137). Cổng hiện hành: `./vis-dev gate --fast` bắt buộc mỗi lát + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM; không soak dài/fuzz dài. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, `PHIEN_BAN` bản `…-unk1-2026-12-11` (ghim `6ff4ad08…`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R137-viscript.md`](reports/R137-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-601..615`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
