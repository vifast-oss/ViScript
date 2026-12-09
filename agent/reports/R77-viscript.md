<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R77 — Báo cáo ViScript (Sóng 143 · `proc.run_with`)

- **Round:** R77
- **HEAD:** `09b786aa`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-457a..b` trên `plan/std-proc-with` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 143 thêm **`proc.run_with`**: như `proc.run` nhưng đặt thêm **cwd** và biến môi trường
cho tiến trình con. API-STD 296 → **297**, module 25 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM (tệp dấu hiệu đọc bằng đường dẫn tương đối, kiểm
cả `cwd` và env, cộng map env rỗng); vis-diff 100k lech=0.

## 3. Thay đổi

- **`vis-core`**: `Ngoai::chay_day_du_with` mặc định trap `VS0604` rõ; `Host::ngoai_day_du_with`
  mặc định `None`; interp/VM chuyển tiếp.
- **`vis-host-native`**: `Runner::chay_raw_full` dùng `Command::current_dir` + `env`; `run_with`
  vẫn argv-only, cùng timeout/allowlist/cap stdin.
- **`dispatch/proc.rs`**: nhánh `ProcRunWith` (5 đối số; `cwd=""` ⇒ kế thừa; env bổ sung/ghi đè).
- Registry/router/counts 297; `agent/API-STD.txt` regen 297/25.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4299/4299** @ `09b786aa`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 297; `stdlib_ty` 297; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **24/24 PASS** (ps + psvn).

## 5. Ghi chú

- `run_with` **không** tự lọc/whitelist env: người dùng chịu trách nhiệm; host vẫn áp
  `cap[Proc]`/allowlist đường dẫn và timeout như `run`.
- Hai lỗi cổng đã sửa: liên kết rustdoc không phân giải (đổi sang ticks thường) và test parity
  so chuỗi đường dẫn `cwd` (Windows khác dấu `\`); test mới đọc tệp dấu hiệu tương đối, chỉ
  đúng khi `current_dir` thật sự được đặt — chạy xanh cả Linux và Windows.

## 6. Việc tiếp theo

- **Sóng 144 (`plan/std-list-analytics`)**: `list.frequency`/`group_by`/`partition`,
  API-STD 300/25.
