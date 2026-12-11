<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R135-viscript.md`](reports/R135-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1034` hàng, cuối `ST-520b` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-12, `VD-601..613` — ST-520 ĐÃ ĐÓNG · API-STD 322/26 · `1034` hàng QUEUE (cuối `ST-520b` DONE) · SO-NO `250 = 11/234/0/4/1` · tag/release PAUSED theo `VD-613`, không tag mới đợt này; cổng `VD-289` phát triển kiến trúc)**: ST-519 thêm `regex.escape`/`json.decode_lines` cùng tài liệu CLI/web 322; ST-520 tối ưu `str.slice` một lượt `chars()` (tiền tố ~2×, hậu tố ~18%); tip `615bdc37` (R135). Cổng hiện hành: `./vis-dev gate --fast` bắt buộc mỗi lát + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM; không soak dài/fuzz dài. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, `PHIEN_BAN` bản `…-unk1-2026-12-11` (ghim `6ff4ad08…`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R135-viscript.md`](reports/R135-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-601..613`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
