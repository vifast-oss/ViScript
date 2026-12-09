<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R63-viscript.md`](reports/R63-viscript.md), 61 báo cáo / 824 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-526` — HOÀN TẤT SÓNG 129 `ST-443a..b` · bump `v0.2.0` · API-STD 258 · 8/8 CỔNG `ps`+`psvn` · `824` QUEUE `DONE` · IDLE SẠCH)**: Sóng 129 ghép `--ff-only` từ `plan/release-v020`. Workspace + `vis-host-wasm` + VS Code + `Cargo.lock` (24 crate) lên `0.2.0`; `PHIEN_BAN = 0.2.0+v020-2026-12-09`, ghim khoá cache `42f748a5…`; `CHANGELOG` mốc thư viện thực dụng 176→258 hàm. Cổng: gate --fast (ps+psvn), clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, bench self-test, psvn gate PASS. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chưa tag `v0.2.0` — Sóng 130 lo Release. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R63-viscript.md`](reports/R63-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-526`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
