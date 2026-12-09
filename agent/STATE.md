<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R80-viscript.md`](reports/R80-viscript.md), 78 báo cáo / 859 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-544` — HOÀN TẤT SÓNG 146 `ST-460a..b` · module `std.semver` · API-STD 304/26 · `859` QUEUE `DONE` · Sóng 147 math int đang chạy)**: Sóng 146 ghép `--ff-only` từ `plan/std-semver` @ `117ff01f`. Thêm `semver.is_valid`/`semver.compare` (SemVer 2.0.0, prerelease §11, bỏ qua build, lỗi dữ liệu), API-STD 302→304, module 25→26. Cổng: gate --fast + clippy + workspace test + vis-diff 100k lech=0 + vis-targets --wasm + bench (ps); psvn gate --fast 4315/4315 + smoke 24/24. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R80-viscript.md`](reports/R80-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-544`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
