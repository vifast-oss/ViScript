<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R50-viscript.md`](reports/R50-viscript.md), 48 báo cáo / 798 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-513` — HOÀN TẤT SÓNG 116 `ST-430a..d` · `str_concat` −98,8% · `set_ops` −7,9% · `json` −2,3% · 10 BÀI CŨ GEOMEAN −0,6% · 8/8 CỔNG `ps`+`psvn` · `798` QUEUE `DONE` · IDLE SẠCH)**: Sóng 116 ghép `--ff-only` từ `plan/perf-v7`. `ST-430d` thêm `FastOp::StrAppendConstLocal` + tái dùng buffer trái, đưa `str_concat` từ 129,0→1,485 ms (−98,8%), bỏ O(n²); `ST-430a` bỏ `mix64` trùng trong `bam_so` (`set_ops` −7,9%); `ST-430c` dùng `EnumArgs::One/Zero` cho `Json` (`json_roundtrip` −2,3%); `ST-430b` không vá vì đo in-process gần Python. 10 bài cũ geomean −0,6%, stdout sha 11/11 không đổi. Cổng 8/8 gồm `psvn` gate PASS lần 2 (`vis-remote-exit=0`; lần đầu flake worker budget 4745≠5000, test đơn 3/3 PASS). Bất biến: 0 `unsafe`, 0 dep mới, `VBC1 VERSION = 2`, `Value` 32B, `R8 = 37/40`, max `src/` 996 dòng; tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R50-viscript.md`](reports/R50-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-513`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
