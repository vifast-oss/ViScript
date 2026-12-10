<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R113 — Báo cáo ViScript (Sóng 180 · bắt đầu nhanh + smoke vào cổng nhanh)

- **Round:** R113
- **HEAD:** `5745c2ca`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-493a..b` trên `plan/std-getting-started` — MASTER-PLAN Pha 0.3+0.4.
  API-STD giữ **317**/26, không đổi hành vi runtime/CLI.

## 1. Tóm tắt

1. **`docs/getting-started.md`** mới: cài đặt (Linux/Windows; macOS ghi rõ chưa có asset),
   chương trình đầu tiên, ví dụ có sẵn đã kiểm chứng, bảng lệnh + mã thoát, giới hạn thật
   (strict-caps mặc định bật, parser báo lỗi đầu). README liên kết ngay đầu chương cài đặt.
2. **`gate --fast` nay gồm smoke:** `do_gate_fast` chạy `test/vi-du-smoke.sh` (78 ca × 2 engine)
   sau L0 test — hỏng end-to-end là cổng đỏ ngay ở xâu thường, không chờ tới lúc chốt sóng.
3. **Test khóa mới** `cli_it/getting_started`: trang đủ mốc dùng-ngay, README liên kết,
   `bin/vis-dev` gọi smoke.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `vis run vi-du/xin-chao.vis` | exit 0, `Xin chào, ViScript!` |
| `vis run vi-du/ham.vis` | exit 0, `Chào Minh, hẹn gặp lại!` + `49` |
| `gate --fast` gồm smoke (ps) | `vi-du-smoke: 78/78 PASS` trong cổng |
| `getting_started` (mới) | PASS |
| `check_report.py --all` | PASS (110 báo cáo sau chốt, 929 QUEUE) |

## 3. Thay đổi

- `docs/getting-started.md`, `README.md` (liên kết), `bin/vis-dev` (smoke trong cổng).
- `crates/vis-cli/tests/cli_it/getting_started.rs` + đăng ký aggregator.
- `agent/DECISIONS.md` — `VD-577`; `QUEUE` **929**; index **566**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** (gồm cả bước smoke mới).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- psvn `./vis-dev gate --fast`: **PASS** 4359/4359 (smoke chạy trong chính cổng).

## 5. Kiểm chứng subagent

Thiết kế docs (`ses_da2396088...`) + đối chiếu (adversarial): nối smoke vào cổng nhanh được
giữ vì bằng chứng lịch sử bắt lỗi thật (WASM/differential); không cắt độ sâu psvn về nightly.

## 6. Việc tiếp theo (MASTER-PLAN Pha 1)

- **S181 diag-thật:** `chan[T]()` thiếu đối số phát chẩn đoán ở lower; trap không-Sendable
  phát đúng `VS0508`.
- **S182:** `VisMap`/`VisSet::remove` tăng dần (`HashIndex::xoa`) + `frame::index_of` ủy quyền.
