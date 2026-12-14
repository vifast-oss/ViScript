<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R172-viscript.md`](reports/R172-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1395` hàng, cuối `ST-861` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-887`, 876 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.5.1` (đã phát hành 2026-12-14) đã đánh số lại (`VD-864`: Sóng B `v0.5.1` `ST-835`/`ST-839`/`ST-840` **DONE** → Pha 3 `ST-841..846` → Pha 4 `ST-847..855`); chỉ thị Sóng W đã xong ở [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).

> **Chế độ hiện hành (2026-12-15, `VD-601..886`: ST-835/839/840/841/841b/841c/841d + Pha 3 Async v2 `ST-842..845` + phase B2/C2/C3 `ST-844b2`/`844c2`/`844c3` + Pha 7 hiệu năng `ST-857..861` ĐÃ ĐÓNG · API-STD 420/27 · `1395` hàng QUEUE (cuối `ST-861` DONE) · SO-NO `252 = 0/246/0/5/1` · `v0.5.1` ĐÃ PHÁT HÀNH Latest 2026-12-14)**: Bản vá web/máy chủ `v0.5.1` đã phát hành (`R166`, `VD-874`). Sóng Async v2 (`R168`/`R169`/`R170`, `VD-877..882`) đã xanh cổng: `spawn d.m()` trên `dyn`, h2 async có thân, `scope:` W=1/2/4, `spawn` closure đầy đủ (capture `VS0413`, lambda inline, `--tên`), `ST-844` **DONE**. Sóng Pha 7 hiệu năng (`R171`/`R172`, `VD-883..886`): `ST-857..861` DONE — `stream_pipeline` −17,2% (1,529ms, thắng Python 0,98×), `json_roundtrip` −14,1%, `str_concat` −11,8%, `sha256` −10,8%, `fib_iter` −10,4%, `str_transform` −9,1%, `sort_records` −5,0%, `fib_rec` −2,2%, `set_ops` −1,4%; **7/12 bài thắng Python runtime**; `fast_exec.rs` 885 dòng, R1-mềm allowlist **0 mục**. **Chưa tag `v0.6.0`**, chưa mở Pha 4 (`ST-847..855`) trước khi chủ dự án duyệt; bước kế chuẩn bị phát hành `v0.6.0`. Cổng hiện hành: `./vis-dev gate --fast` + `bin/vis-web-build --apply` + `vis-docs-check` + `./bin/vis-targets --wasm`. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, R1-mềm allowlist **0 mục**, max `src/` 995 dòng (`goi.rs`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R172-viscript.md`](reports/R172-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-875..886`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
