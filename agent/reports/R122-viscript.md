<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R122 — Báo cáo ViScript (Bin-hardening đợt 1 · vá đường nuốt lỗi lặng của script cổng)

- **Round:** R122
- **HEAD:** `b116a6aa`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-502a..b` trên `plan/bin-hardening` (đợt 1 A1+1b của chuỗi A1→A3→B).
  API-STD giữ **317**/26, `API-CODES` giữ 57.

## 1. Tóm tắt

Đợt 1 của bin-hardening (`VD-586`): vá các điểm lệnh con hỏng bị nuốt lặng rồi
script cổng vẫn xanh, theo từng script và giữ nguyên `set -u` (chưa `pipefail`/`-e` —
đó là đợt 2/3):

- `vis-dag-check` (`mktemp` hỏng ⇒ exit 2), `vis-host-suite` + `vis-targets` (grep
  chẩn đoán thêm `|| true`), `vis-jobs` (đếm hỏng ⇒ exit 3 BLOCKED-ENV thay vì OK-giả),
  `vis-gate-windows` (`remote_head` thêm `|| true`), `vis-soak` (truncate log hỏng ⇒
  exit 2), `vis-linux` (`write_log` ghi hỏng ⇒ `die 1`; rsync `AGENTS.md` hụt ⇒ cảnh
  báo stderr tường minh, giữ best-effort), `vis-gc-targets` (cờ `loihong`: `du`/`rm`
  hỏng ⇒ exit 1 sau tổng kết).
- `vis-release`: đọc danh sách thư mục cũ một lần ra biến có kiểm mã trước cả hai
  guard `--force` (`ls` hỏng dừng trước vòng xoá), `rm -rf` hỏng ⇒ exit 1, thiếu/cp
  hỏng LICENSE ⇒ exit 1, host-target cả hai nhánh bắt ra biến, canon bắt ra biến tạm.
- Shim gốc `vis`/`vis-dev` bỏ phụ thuộc `dirname` ngoài (`${0%/*}`); `vis-docs-check
  --root` không tồn tại ⇒ exit 2; `install.sh` shim-sync hỏng in cảnh báo stderr.

Ba đổi exit cố ý (đường hỏng): `vis-linux` ghi log, `vis-gc-targets` xoá hỏng,
`vis-release` thiếu LICENSE.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| Baseline vô hại | `vis-remote --self-test` 5 ok, `vis-docs-check --self-test` 6 ca, `vis-soak --dry-run` 10 vòng, `vis-gate-windows --quick --dry-run`, `vis-gc-targets --dry-run` — đều RC=0 trước/sau |
| Stub mới | `mktemp` hỏng (dag-check self-test), `ls`/`rustc` hỏng (`test/release/run.sh` — sentinel nguyên vẹn, fallback chạy), shim không `dirname` (`run_fixtures.sh` ca 5b; trên Git Bash kiểm tĩnh vì symlink bash qua shebang `env` bản địa không chạy được) |
| `./vis-dev gate --fast` (`ps`) | PASS (gồm smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 |

## 3. Thay đổi

- 19 tệp (13 script `bin/`+shim+installer, 3 tệp test harness, `AGENTS.md` ghi luật
  cặp đôi Muse Ember 1.1 ở §7); `agent/DECISIONS.md` — `VD-586`;
  `QUEUE` **947**; index **575**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4369/4369, smoke 78/78).
- Conformance giữ nguyên **577/577**; không đổi mã Rust sản phẩm nên không cần `vis-diff`.

## 5. Kiểm chứng subagent

Thiết kế bin-hardening được đối chiếu độc lập hai vòng (kiểm chứng P1–P12 +
kiểm chứng checklist A1 tại HEAD, phát hiện thêm M1 `vis-linux:132` và M2
`vis-release:608,615` đã vá trong đợt này); baseline tự chạy của các lệnh vô hại
trước mọi sửa đều khớp.

## 6. Việc tiếp theo

- **Bin-hardening đợt 2 (A3)**: `pipefail` + process-sub tệp-tạm/kiểm-rc trong
  `vis-dev`/`vis-targets` theo checklist đã soạn (đợt 3 B `-e` sau cùng từng script).
- **Process-P3** sau bin-hardening (cùng neo `bin/vis-dev`), theo bản đồ v3.
