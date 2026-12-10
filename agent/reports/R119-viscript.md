<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R119 — Báo cáo ViScript (Lát G2 Pha 2 · sửa chữ `VS0501`→`VS0507` + khóa biên NaN/rỗng)

- **Round:** R119
- **HEAD:** `e83cc0a3`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-499a..b` trên `plan/phase2-g2-leftover` — 0 dòng logic.
  API-STD giữ **317**/26, `API-CODES` giữ 57.

## 1. Tóm tắt

Lát sót G2 của Pha 2 sau VD-582 (`VD-583`): overflow của `list.sum`/`product`
đã có `checked_add/mul` từ VD-270 nên không còn code để sửa; phần sót là chữ
và test:

- `docs/SPEC.md`: hàng math (873) đổi "`lcm` tràn ⇒ trap `VS0501`" thành
  "`gcd`/`lcm` tràn và `abs_int(i64::MIN)` ⇒ trap `VS0507`" + mệnh đề minNum;
  hàng base64 (874) thêm mệnh đề encode/encode_url trả `Result`; hàng list
  (865) thêm mệnh đề biên rỗng/NaN/take-drop.
- `CHEAT-SHEET-ViScript.md`: hàng 231 đổi hai mã `VS0501`→`VS0507` + ngoại
  lệ minNum; hàng 232 hiển thị `Ok("-_8")` và phủ encode trả `Result`.
- Comment một chữ ở `crates/vis-runtime/src/stdlib/dispatch/math.rs:5`.

Mọi mệnh đề mới đều kiểm chứng bằng binary tại HEAD trước khi viết (min/max
minNum, clamp/abs lan NaN, mean/median/min_float biên rỗng-NaN, list.min rỗng
trap `VS0501`).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `./vis-dev gate --fast` (`ps`) | PASS (gồm smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4364/4364 |
| Conformance corpus | 577/577 (thêm `math-nan-bien`, `min-max-nan-trap`) |
| Unit `dispatch::math` | PASS (`abs_int` siết đúng mã `VS0507`; assert NaN min/max/clamp/abs) |

## 3. Thay đổi

- 11 tệp (docs sống + 1 comment, corpus mới, unit test); `agent/DECISIONS.md` —
  `VD-583`; `QUEUE` **941**; index **572**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4364/4364, smoke 78/78).
- Conformance: **577/577**.
- Không chạy `vis-diff`: 0 dòng logic đổi (điều kiện VD-289 ghi trong VD-583).

## 5. Kiểm chứng subagent

Thiết kế G2 và nháp VD đã soạn + quét docs sống sau VD-582 (chỉ 2 hit sai
nguyên văn, cả hai đã phủ trong lát này; 18 lượt `VS0501` còn lại đều đúng).

## 6. Việc tiếp theo

- **S186 parser recovery (Đường A)** — hồ sơ mở sóng đã đóng gói
  (`/tmp/opencode/audit-fleet/review-20261210/s186-opening-pack.md`), chờ A0
  xác nhận thay VD-35 và trần chẩn đoán 20/50.
- **Web W1**: rebuild wasm từ HEAD rồi chép pack vào repo + deploy `jp` khi có
  lệnh triển khai (hồ sơ `w1-opening-pack.md` đã sẵn sàng).
