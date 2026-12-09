<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R49-viscript.md`](reports/R49-viscript.md), 47 báo cáo / 794 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-510` — HOÀN TẤT SÓNG 115 `ST-428c` + `ST-429a..d` · `sieve` −33,9% · 10 BÀI GEOMEAN −6,2% · `gate --fast` PASS + `vis-diff 100k lech=0` · `790/794` QUEUE `DONE` + 4 `READY` LỊCH SỬ · IDLE SẠCH)**: Sóng 115 ghép `--ff-only` từ `plan/perf-v6`; `ST-429a`/`ST-428c` hợp nhất vòng marking `sieve` pc53–66 thành `FastOp::SetListStrideConstBool` (**−33,9%**), `ST-429b` băm số `mix64` trên bit `f64` (**set_ops −13,1%**), `ST-429d` `Rc::make_mut` + capacity 1024 cho `json` (−0,8…−2,4%), `ST-429c` đối chiếu `str_transform` và chốt **không vá**. Toàn bộ 10 bài A/B geomean **−6,2%**, stdout sha256 10/10 không đổi; bắt & xoá hồi quy icache `fib_rec` +11,8% bằng `#[inline(never)]`. Bất biến: 0 `unsafe`, 0 dep mới, `VBC1 VERSION = 2`, `Value` 32B, `R8 = 37/40`, max `src/` 996 dòng; tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R49-viscript.md`](reports/R49-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-510`).

> **Sóng 114 (2026-12-09, `VD-509`, `plan/perf-v5`)**: 3/4 `DONE` + 1 `READY`; A/B geomean **4,200→4,030 ms (−4,1%)**; gate `--fast` PASS, `vis-diff 100k lech=0`; `ST-428c` sieve chuyển sang Sóng 115 và đã `DONE`.

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
