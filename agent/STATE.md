<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R77-viscript.md`](reports/R77-viscript.md), 75 báo cáo / 853 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-541` — HOÀN TẤT SÓNG 142–143 `ST-456a..b` + `ST-457a..b` · ví dụ ETL/log + `proc.run_with` · API-STD 297/25 · `853` QUEUE `DONE` · Sóng 144 list analytics đang chạy)**: Sóng 143 ghép `--ff-only` từ `plan/std-proc-with` @ `09b786aa` (gồm Sóng 142). Thêm 2 ví dụ end-to-end (CSV→SQLite, regex log) + smoke 24 ca; thêm `proc.run_with(cmd,args,stdin,cwd,env)` qua method host mới, API-STD 296→297, module 25 giữ nguyên. Cổng: gate --fast + clippy + workspace test + vis-diff 100k lech=0 + vis-targets --wasm + bench (ps); psvn gate --fast 4299/4299 + smoke 24/24. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R77-viscript.md`](reports/R77-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-540`, `VD-541`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
