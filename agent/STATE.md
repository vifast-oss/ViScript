<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R51-viscript.md`](reports/R51-viscript.md), 49 báo cáo / 800 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-514` — HOÀN TẤT SÓNG 117 `ST-431a..b` · `std.math` 26 HÀM + `std.base64` 6 HÀM · API-STD 208 · 8/8 CỔNG `ps`+`psvn` · `800` QUEUE `DONE` · IDLE SẠCH)**: Sóng 117 ghép `--ff-only` từ `plan/std-math`. `ST-431a` thêm 26 hàm `std.math` thuần f64/i64 (abs/abs_int/min/max/clamp/floor/ceil/round/trunc/sqrt/pow/exp/ln/log10/log2/sin/cos/tan/asin/acos/atan2/hypot/is_nan/is_inf/pi/e), `abs_int(i64::MIN)` trap, `clamp` không panic. `ST-431b` thêm 6 hàm `std.base64` (encode/encode_url/decode/decode_url/encode_str/decode_str) + `Ty::ListInt`; decode sai trả `Err`. API-STD 176→208, `stdid_tests`/`api_dong_bang` PASS, CLI parity interp≡VM 4 ca. Cổng: gate --fast, clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, psvn gate PASS. Bất biến: VBC1=2, Value 32B, 0 unsafe, 0 dep mới, R8=37/40, max src 996 dòng; tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R51-viscript.md`](reports/R51-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-514`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
