<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R82-viscript.md`](reports/R82-viscript.md), 80 báo cáo / 863 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-546` — HOÀN TẤT SÓNG 148 `ST-462a..b` · ví dụ SemVer + báo cáo số · API-STD 307/26 · `863` QUEUE `DONE` · Sóng 149 sort_desc đang chạy)**: Sóng 148 ghép `--ff-only` từ `plan/vi-du-version-math` @ `a5eb73c9`. Thêm 2 ví dụ end-to-end và smoke 36 ca; không đổi API. Cổng: gate --fast + clippy + workspace test (lần đầu SIGBUS do `/tmp` đầy cache `vs3-*`, dọn rồi PASS) + vis-diff 100k lech=0 + vis-targets --wasm + bench (ps); psvn gate --fast 4322/4322 + smoke 36/36. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R82-viscript.md`](reports/R82-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-546`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
