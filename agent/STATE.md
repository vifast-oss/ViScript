<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R54-viscript.md`](reports/R54-viscript.md), 52 báo cáo / 806 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-517` — HOÀN TẤT SÓNG 120 `ST-434a..b` · `std.rand` 8 HÀM · API-STD 235 · 8/8 CỔNG `ps`+`psvn` · `806` QUEUE `DONE` · IDLE SẠCH)**: Sóng 120 ghép `--ff-only` từ `plan/std-rand`. `RandHost` (SplitMix64 → Xoshiro256**, seed time/pid/counter) + `std.rand`: `seeded int float bool bytes uuid choice shuffle`; `int(min,max)` khoảng đóng rejection sampling (cả dải i64), `float` `[0,1)`, `bytes(n)` ≤ 1 MiB, `uuid` v4 hình thức **không CSPRNG**, `choice([])` trap `VS0501`; thiếu host/worker async ⇒ `VS0604`. API-STD 227→235; unit + CLI parity interp≡VM cùng seed PASS. Cổng: gate --fast, clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, bench self-test, psvn gate PASS lượt 1. Bất biến: VBC1=2, Value 32B, 0 unsafe, 0 dep mới, R8=37/40, max src 996 dòng; tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R54-viscript.md`](reports/R54-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-517`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
