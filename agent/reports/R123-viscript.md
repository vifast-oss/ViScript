<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R123 — Báo cáo ViScript (Bin-hardening đợt 2 · `pipefail` + kiểm-mã process-substitution)

- **Round:** R123
- **HEAD:** `8ebb8e56`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-503a..b` trên `plan/bin-hardening` (đợt 2 A3 của chuỗi A1→A3→B).
  API-STD giữ **317**/26, `API-CODES` giữ 57.

## 1. Tóm tắt

Đợt 2 của bin-hardening (`VD-587`): lật `set -uo pipefail` cho từng script cổng sau
khi điểm A1 của chính nó đã đứng, và vá các điểm `< <(…)` mà `pipefail` không cứu
được bằng khuôn tệp-tạm + kiểm-mã tường minh:

- `pipefail` cho `vis-dag-check`, `vis-host-suite`, `vis-gate-windows`, `vis-jobs`,
  `bin/vis`, `vis-linux` (chỉ thân ngoài), `vis-release`, `vis-remote` (chỉ thân
  ngoài — thân sinh giữ nguyên từng ký tự), `vis-targets`.
- `vis-targets`: hai phép gán `comm` thêm kiểm-mã `exit 2` (đúng mã của hàm phủ).
- `bin/vis-dev` (cuối cùng, vì là cổng tự kiểm): 9 điểm đổi sang tệp-tạm — R6 quét
  docs, R7 quét log, R9 quét crates, gom danh sách của `run_rules` (hỏng ⇒ dừng ngay),
  `wc` gom của R1 (hỏng ⇒ lùi về đếm từng tệp như cũ), awk R2/R3 (hỏng ⇒ báo không
  quét được + found=1, giữ nguyên thứ tự báo R3), vòng tròn fmt (`find` vào tệp trong
  thư mục tạm sẵn có); R8 hai phép đếm thêm kiểm-mã sau phép gán. Cuối commit mới
  lật `pipefail` ở dòng 7 — nhờ đó `vis explain` chết sau khi in mã cũng thành FAIL.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| Baseline vô hại | `vis-dag-check` OK 24 crate, `vis-remote --self-test` 5 ok, `vis-soak --dry-run`, `vis-gate-windows --quick --dry-run` RC=0, `vis-jobs --check` đúng hợp đồng |
| Stub mới (`run_fixtures.sh`) | `find` hỏng ⇒ rules đỏ có thông điệp; `awk` hỏng ⇒ R2/R3 báo không quét được; `comm` hỏng ⇒ `vis-targets` exit 2 không in phủ-100% giả |
| Pipeline explain chết sau in mã | `pipefail` bắt rc=1 (kiểm tay) |
| `./vis-dev gate --fast` (`ps`) | PASS (gồm smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 |

## 3. Thay đổi

- 14 tệp (10 script cổng + fixtures + sổ sách); `agent/DECISIONS.md` — `VD-587`;
  `QUEUE` **949**; index **576**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4369/4369, smoke 78/78).
- Conformance giữ nguyên **577/577**; không cần `vis-diff` (không chạm compiler/VM).

## 5. Kiểm chứng subagent

Checklist A3 được lập từ đọc trực tiếp từng script tại HEAD; chuỗi thực thi
A1→A3→B hợp nhất đã trọng tài thứ tự theo script (mỗi script một pipeline riêng,
`vis-dev` chốt cuối vì là cổng tự kiểm).

## 6. Việc tiếp theo

- **Bin-hardening đợt 3 (B)**: bật `-e` từng script sau cùng (`vis-targets` chốt cuối
  kèm fail-injection), cấm `-e` ở `vis-dev`/`vis-remote`/`_vis-toolchain.sh`.
- **Web W1 đang triển khai** theo lệnh chủ dự án: rebuild wasm từ HEAD đã đạt E2
  24/24 hai lần trong `/tmp` (wasm 4.913.455 B, gzip 1.476.339 B); chép pack vào
  repo và deploy `jp` tiếp theo.
