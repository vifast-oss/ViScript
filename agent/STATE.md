<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R112-viscript.md`](reports/R112-viscript.md), 110 báo cáo / 927 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-576` — HOÀN TẤT SÓNG 179 `ST-492a..b` · installer stable hết 404 + `--help` stdout exit 0 · API-STD 317/26 · `927` QUEUE `DONE` · S180 getting-started đang chạy theo MASTER-PLAN (không GitHub Actions, hạn chế soak, song song ps+psvn, mps bỏ qua))**: Sóng 179 ghép `--ff-only` từ `plan/std-help-install` @ `9dba0977`. Installer phân giải kênh qua `releases/latest/download/SHA256SUMS`; `tro_giup` đưa `--help` về stdout exit 0; 6 ca vistest chuyển hợp đồng mới. Cổng: gate --fast + clippy + workspace test + vis-diff 100k lech=0 + targets + bench (ps) song song psvn gate --fast 4357/4357 + smoke 78/78. Fuzz mutate 120m EXIT=0 (39,1M ca, sha `19b458e0…`). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R112-viscript.md`](reports/R112-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-576`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
