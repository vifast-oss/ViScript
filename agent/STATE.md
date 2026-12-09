<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R94-viscript.md`](reports/R94-viscript.md), 92 báo cáo / 889 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-558` — HOÀN TẤT SÓNG 160 `ST-474a..b` · map.insert polish · API-STD 317/26 · `889` QUEUE `DONE` · Sóng 161 async_net try_new đang chạy)**: Sóng 160 ghép `--ff-only` từ `plan/std-map-insert-polish` @ `a35e6d24`. `map.insert` hiển thị `map[K, V], K, V` + shape table 17 chữ ký; test remove→insert/NaN/list-key/map-key/alias; docs ghi giới hạn O(n) khi `m = m.insert` (khuyến nghị `m[k]=v`). Cổng: gate --fast + clippy + workspace test + vis-diff 100k lech=0 + targets + bench (ps); psvn gate --fast __PSVN__ + smoke 48/48. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R94-viscript.md`](reports/R94-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-558`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
