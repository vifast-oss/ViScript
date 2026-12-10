<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R104-viscript.md`](reports/R104-viscript.md), 102 báo cáo / 911 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-568` — HOÀN TẤT SÓNG 170 `ST-484a..b` · list_entries openat · API-STD 317/26 · `911` QUEUE `DONE` · CAO ĐIỂM 08:00–11:00 ICT CHẠY NẶNG 0-LLM)**: Sóng 170 ghép `--ff-only` từ `plan/std-list-entries` @ `803d5b44`. `list_entries` đi `ds_muc_chi_tiet` (openat + `statat SYMLINK_NOFOLLOW`); symlink không bị đọc. Cổng: gate --fast + clippy + workspace test + vis-diff 100k lech=0 + targets + bench (ps); psvn gate --fast __PSVN__ + smoke 48/48. Cao điểm: 5×diff 0, WASM 0 (373 ca), fuzz verify 0 (5M); fuzz mutate đang chạy tới ~09:35. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R104-viscript.md`](reports/R104-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-568`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
