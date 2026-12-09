<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R85-viscript.md`](reports/R85-viscript.md), 83 báo cáo / 869 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-549` — HOÀN TẤT SÓNG 151 `ST-465a..b` · `str.chars/from_chars` · API-STD 313/26 · `869` QUEUE `DONE` · Sóng 152 ví dụ JSON/Unicode đang chạy)**: Sóng 151 ghép `--ff-only` từ `plan/std-str-chars` @ `5d9457ca`. Thêm tách/ghép scalar Unicode, API-STD 311→313, module 26 giữ nguyên. Cổng: gate --fast + clippy + workspace test + vis-diff 100k lech=0 + vis-targets --wasm + bench (ps); psvn gate --fast 4330/4330 + smoke 36/36 (lần đầu treo sau rustdoc, chạy lại PASS). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R85-viscript.md`](reports/R85-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-549`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
