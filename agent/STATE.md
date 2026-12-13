<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R159-viscript.md`](reports/R159-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1361` hàng, cuối `ST-826` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-845`) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — kế hoạch bàn giao Agent 2 thực thi `ST-811..ST-826` (`v0.5.0`) và hậu-`v0.5.0` (`VD-845`); kế hoạch nền trước đó ở [`KE-HOACH-v0.5-v1.0.md`](KE-HOACH-v0.5-v1.0.md) (`VD-764`).

> **Chế độ hiện hành (2026-12-13, `VD-601..845` — ST-557..810 ĐÃ ĐÓNG · API-STD 419/27 · `1361` hàng QUEUE (cuối `ST-826` DONE) · SO-NO `252 = 4/243/0/4/1` · tag/release PAUSED theo `VD-640`)**: hoàn tất Pha 1 Core Soundness (`ST-806..810`: tách R1-mềm `lower/expr/khoi.rs` & `vm_frame/vong_pt.rs`, chẩn đoán `xs.enumerate()` + `VS0303` kiểu dựng sẵn thiếu tham số, định kiểu `self` thật mọi `ImplMethod` + kiểm kiểu phép gán trong phương thức, đóng `#235` + vá `#225` xuyên module, đóng `#249` ràng buộc generic trait bounds `[T: Trait + ...]`) và bàn giao lộ trình `ST-811..ST-826` (`v0.5.0`) cho Agent 2 tại [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md). Cổng hiện hành: `./vis-dev gate --fast` trên `ps` bắt buộc mỗi lát + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM + `./bin/vis-parity-sem --with-conformance` (1074/0); `psvn`/3-OS chỉ khi Pha Phát hành (`VD-618`); không soak dài/fuzz dài. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, `PHIEN_BAN` bản `…-unk1-2026-12-11` (ghim `6ff4ad08…`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R159-viscript.md`](reports/R159-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-840..845`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
