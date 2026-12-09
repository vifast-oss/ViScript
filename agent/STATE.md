<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R47-viscript.md`](reports/R47-viscript.md), 45 báo cáo / 786 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-508` — HOÀN TẤT 100% SÓNG 113 `ST-425..427` · PHÁT HÀNH `v0.1.1` `Latest` 9 ASSET · MẶC ĐỊNH `vis run`/`vis test` = VM (+cache) · E2E `ps`/`psvn` PASS · `782/786` QUEUE `DONE` + 4 `READY` LỊCH SỬ · IDLE SẠCH)**: Sóng 113 ghép `--ff-only` (`1e3ae317..5b1e15b8`) sau **8/8 cổng PASS** gồm `psvn` (`GATE_EXIT=0`, `DIRTY=0`, `C:` 46G). Kết quả: `vis run`/`vis test` mặc định **VM (+cache)**; `--interp` giữ tham chiếu; `vis run -e`, tự định tuyến `vis <tệp.vis>`, shebang dòng 1; vá VM variadic `...rest` (0 đổi VBC1); tag annotated **`v0.1.1`** + **GitHub Release `Latest` 9 asset**; E2E tải thật `ps`/`psvn` PASS; **`R47`** 45 báo cáo / 786 hàng QUEUE. Giá trị người dùng: VM nhanh hơn interp **4–19×**, nay là mặc định. Bất biến: 0 `unsafe`, 0 dep mới, `VBC1 VERSION = 2`, `Value` 32B, `R8 = 37/40`, max `src/` 996 dòng; tag/Release `v0.1.0` giữ nguyên. Sóng 114 (`VD-509`, `plan/perf-v5`) đã mở; xem khối dưới. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R47-viscript.md`](reports/R47-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-508`).

> **Sóng 114 (2026-12-09, `VD-509`, `plan/perf-v5`)**: 3/4 `DONE` + 1 `READY`; A/B geomean **4,200→4,030 ms (−4,1%)**; gate `--fast` PASS, `vis-diff 100k lech=0`; chưa đổi VBC1/Value/unsafe/dep.

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
