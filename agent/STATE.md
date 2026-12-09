<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R62-viscript.md`](reports/R62-viscript.md), 60 báo cáo / 822 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-525` — HOÀN TẤT SÓNG 128 `ST-442a..b` · SHA-512/HMAC · API-STD 258 · 8/8 CỔNG `ps`+`psvn` · `822` QUEUE `DONE` · IDLE SẠCH)**: Sóng 128 ghép `--ff-only` từ `plan/std-crypto512`. `crypto.sha512`/`sha512_bytes`/`hmac_sha512` dùng `sha2` sẵn có, hex thường, HMAC RFC 2104 block 128. API-STD 255→258; unit vector + CLI parity PASS. Cổng: gate --fast, clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, bench self-test, psvn gate PASS. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R62-viscript.md`](reports/R62-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-525`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
