<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nghiệm thu cuối — gói bằng chứng chờ lệnh tag (A0 ghi nhận, 2026-11-30)

> Trạng thái: **GIỮ NGUYÊN, CHỜ LỆNH TAG** (quyết định của người dùng/A0). Không tự tạo tag `v0.6.0`/`v1.0.0-rc1`, không tự chuyển `ST-309` khỏi `BLOCKED`, không mở sóng ROI thấp (VD-419). HEAD lấy bằng `git rev-parse --short HEAD` — không gõ hash cứng.

## 1. Trạng thái repo (snapshot 2026-11-30 ~00:37 UTC / 09:37 JST)

- `main` sạch, `origin/main` ahead 0 / behind 0, 1 worktree (đã dọn `st385a..d` theo VD-288).
- `git tag --list` cuối vẫn **v0.5.5** — **không có tag mới**.
- `ST-309` = **BLOCKED**.
- Sổ §8 `SO-NO.md`: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng**.
- Baseline gate **3989 passed / 4 skipped**; R8 **39/40**; report-check **38 báo cáo / 640 hàng QUEUE**; rules OK.
- 4/4 tiêu chí thoát `VD-289` đã đạt tại `VD-431` (VD-433 chốt hồ sơ Go, chờ A0/người dùng quyết).

## 2. Gói bằng chứng nghiệm thu cuối (chạy lại trên HEAD hiện hành)

| Kiểm | Kết quả | Log · SHA256 |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `--- rustdoc: OK`, `--- release: OK`, **3989 passed / 4 skipped**, `GATE_RC=0` | `/home/ps/vislogs/final-hold/gate.log` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **`lech=0`** (100.000 tổng, 94.425 chạy, seed 3523158054, 60,0 s), `DIFF_RC=0`, 7/7 test | `/home/ps/vislogs/final-accept/diff-100k.log` · `124ae6663c04ac4537716c743f13dd056fac6f06a043c6e6774371f451d09d79` |
| `./bin/vis-targets` | exit 0 — core 47/0/0, wasm32 17 PASS + `vis-cli EXPECTED_RED`, sqlite 45 PASS/2 RED/0 FAIL | `/home/ps/vislogs/final-accept/targets.log` · `308e89772165359673f64a1f6f246300d3f3f5c2adf0a2f1e7b0a82c7c8512b0` |
| `./bin/vis-targets --wasm` | exit 0 — sem 390/390 (eligible 390, excluded 135, cov 100%), suite 28/28, conformance 400×2 (373 `.out` + 27 `.trap`), 0 hỏng | `/home/ps/vislogs/final-accept/wasm.log` · `6a8a81c3ffdbe1da6e986a2b0c5f06352528a299bfbb88d5d22585871244aa40` |

Toolchain 1.100.0 (`/home/ps/scripture/bin/cargo`), `TMPDIR=/tmp/opencode`, jobs=2. Không soak/fuzz/3× full gate (VD-289). Đĩa 16 G (> ngưỡng 5 G).

## 2b. Kiểm chứng Gatekeeper bổ sung (2026-11-30): nợ `#195` không phải nợ mở

- `SO-NO.md:285` mục `#195` (DoS `O(n²)` VM) ghi rõ **"đóng ở ST-311a/H4"** — không phải nợ mở. Fix có thật trên `main`: `crates/vis-vm/src/vm.rs` có `MAX_ITER_DEPTH = 1_024` (dòng 59), `loop_ends: HashMap` (dòng 95), `deadline` monotonic + `set_deadline()` (dòng 107/235).
- Log watchdog được trích dẫn có thật: `/home/ps/vislogs/v060/watchdog2h-h4.log` sha256 **`df24613e802793a63…`** (khớp `df24613e…` trong sổ), nội dung `tong=74.811.821 … vi_pham=0 max_case_ms=23355 giay=7200.2`.
- Dòng *"Đề nghị nợ mới #195 (chưa thêm vào SO-NO.md, chờ A0 duyệt)"* trong `st309-qa.md:195` là **văn bản lịch sử** viết trước khi `ST-311a` đóng nợ; không được hiểu là nợ còn mở. Kết luận: claim **"0 mở / 4/4" trung thực**, không có nợ ẩn cần xử lý trước khi tag.
- Nhánh `origin/plan/st309-qa` **chưa merge** (chỉ có journal QA + 4 tệp test fuzz; `#195` đã đóng trên `main`) ⇒ giữ nguyên theo VD-288, **không xóa nhầm** cũng không merge làm đổi `H_code` khi đang HOLD.

## 3. Điểm dừng & điều kiện tiếp tục

- Mọi tiêu chí kỹ thuật đã xanh và có bằng chứng lặp lại được; quyết định phát hành thuộc **A0/người dùng** (phiếu Q1–Q6 tại `agent/JOURNAL/st385c-phieu-quyet-dinh.md`).
- Khi nhận lệnh tag: tạo tag annotated `v0.6.0` từ HEAD do A0 chốt, ghi rõ 4/4 bằng chứng + caveat ranh giới `v1.0`/`v1.1+`; `v1.0.0-rc1` chỉ sau xác nhận riêng. Cho tới lúc đó: giữ nguyên, chỉ chạy cổng định kỳ & vệ sinh worktree theo VD-289/VD-288.
