<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R64-viscript.md`](reports/R64-viscript.md), 62 báo cáo / 826 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-527` — HOÀN TẤT SÓNG 130 `ST-444a..b` · PHÁT HÀNH `v0.2.0` · 9 ASSET · E2E `ps`+`psvn` · API-STD 258 · `826` QUEUE `DONE` · IDLE SẠCH)**: Sóng 130 ghép `--ff-only` từ `plan/release-v020-tag`. Tag annotated `v0.2.0` @ `215610b7`; GitHub Release `Latest` 9 asset (vis/visup Linux+Windows, VSIX, install.sh/ps1, channel-stable 2 target, SHA256SUMS 8/8). E2E cài thật `ps`+`psvn` PASS: `visup update stable` → `0.2.0`, `vis --version` = `vis 0.2.0`, file/`-e`/shebang/`--interp` parity. Quy tắc: `visup` phát hành phải build `--features net-sig`. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R64-viscript.md`](reports/R64-viscript.md), [`JOURNAL/release-v020-e2e.md`](JOURNAL/release-v020-e2e.md), [`DECISIONS.md`](DECISIONS.md) (`VD-527`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
