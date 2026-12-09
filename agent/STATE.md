<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R83-viscript.md`](reports/R83-viscript.md), 81 báo cáo / 865 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-547` — HOÀN TẤT SÓNG 149 `ST-463a..b` · `list.sort_desc/sort_by_desc` · API-STD 309/26 · `865` QUEUE `DONE` · Sóng 150 fs JSON đang chạy)**: Sóng 149 ghép `--ff-only` từ `plan/std-list-sort-desc` @ `474683e8`. Thêm sort giảm dần ổn định (đảo comparator, tái dùng lõi `sap_xep_theo_khoa(desc=true)`), API-STD 307→309, module 26 giữ nguyên. Cổng: gate --fast + clippy + workspace test + vis-diff 100k lech=0 + vis-targets --wasm + bench (ps); psvn gate --fast 4324/4324 + smoke 36/36. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R83-viscript.md`](reports/R83-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-547`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
