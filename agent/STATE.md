<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R60-viscript.md`](reports/R60-viscript.md), 58 báo cáo / 818 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-523` — HOÀN TẤT SÓNG 126 `ST-440a..b` · `std.proc.run` · API-STD 253 · 8/8 CỔNG `ps`+`psvn` · `818` QUEUE `DONE` · IDLE SẠCH)**: Sóng 126 ghép `--ff-only` từ `plan/std-proc`. `proc.run(cmd,args,stdin)` qua `Host::ngoai_day_du`, map `{stdout,stderr,code,ok}` (code/ok chuỗi), exit≠0 vẫn `Ok`, frame async ⇒ `Err`; `co_ngoai` mọi chế độ trừ `--no-extern`, strict-caps/`cap[Proc]` vẫn cưỡng chế. API-STD 252→253, MODULES 20; unit + CLI parity + strict-caps PASS. Audit Beam bắt lỗi thiếu guard frame (đã vá); Iceman xác nhận docs/Ty khớp và nêu 3 nợ cổng. Cổng: gate --fast, clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, bench self-test, psvn gate PASS (lượt 2). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R60-viscript.md`](reports/R60-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-523`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
