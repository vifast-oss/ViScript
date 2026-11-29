<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-376c — Audit docs-only script cổng Sóng 64 (VD-414) — **ĐÃ SẠCH, KHÔNG SỬA**

Agent 2 (Builder) · **2026-11-29** · Sóng 65 / `VD-414` · lane **W3**, disjoint với
`ST-376a/b/d` · worktree `/home/ps/viswt/st376c`, nhánh `plan/st376c`, nền `c90c85eb`
(`main` `71820f2b` = đúng +1 commit QUEUE thêm 4 hàng `ST-376a..d`, lane docs-only nên không ảnh
hưởng). **Không** đụng repo chính `/home/ps/ViScript`, **không** merge/push/tag, **không** đổi sổ
(`QUEUE.md`, `DECISIONS.md`, `SO-NO.md`), **không** đụng `docs/SPEC*`, **không tự đóng nợ** (A0-owned).

## 1. Kết luận

**Đã sạch.** Không phát hiện lỗi doc/link hỏng thật ⇒ **không sửa gì** ngoài journal này.
Không `#![allow(...)]`, không đổi code/API/dep, không tệp `.rs` cấp 1 mới, không `vis-diff`
(docs-only).

## 2. Phần 1 — "kiểu đúng" của 2 script cổng sau Sóng 64 (ST-375a/b)

| Kiểm chứng | Kết quả |
|---|---|
| `bash -n bin/vis-host-suite` | **OK** (exit 0) |
| `bash -n bin/vis-gate-windows` | **OK** (exit 0) |
| `shellcheck` | **vắng mặt** trong PATH (`command -v shellcheck` → rỗng) ⇒ bỏ qua theo đúng lệnh đề bài |

Cả 2 script mang shebang `#!/usr/bin/env bash` + header SPDX `# SPDX-License-Identifier: MIT OR Apache-2.0`
đúng quy ước `bin/README.md:28`. Kiểu/sửa Sóng 64 đã landed đúng:

- `bin/vis-host-suite:33` — `cp "$LOG" "${TMPDIR:-/tmp}/vis-host-suite-last.$$.log"` (ST-375a: PID
  vào tên snapshot, hết cảnh A bị B đè). Các tên log khác (`LOG`, `LOG_POSIX`) vốn đã có `$$` từ trước.
- `bin/vis-gate-windows:36-38` — comment giải thích ST-375b (VD-412) + default log
  `/tmp/vis-gate-windows-${MODE#--}-<ts>-$$.log`; env override `VIS_GATE_WINDOWS_LOG` vẫn thắng nguyên vẹn.

Không có dấu vết tên log cũ (`vis-host-suite-last.log`, `<ts>.log` không `$$`) trong tài liệu hiện hành.

## 3. Phần 2 — doc-comment crate/module liên quan script cổng

Quét toàn `crates/**/*.rs` + `bin/*.md` + `test/*.md` (loại `agent/archive/`):

| Vị trí | Nội dung | Đánh giá |
|---|---|---|
| `crates/vis-host-native/tests/host_posix_real.rs:13` (`//!`) | "`bin/vis-host-suite` gọi tường minh trên Unix" | **đúng** — khớp `bin/vis-host-suite:59` (gọi `--test host_posix_real` trên Unix, bỏ qua trên Windows) |
| `crates/vis-cli/tests/cli_it/soak_script.rs:84` (`///`) | stub `bin/vis-diff`/`bin/vis-host-suite` trong cây giả | **đúng** — khớp dòng 109 (`viet(&d.join("bin/vis-host-suite"), "exit 0")`) |
| `bin/README.md:17,24,28,32` | bảng công cụ + HEAD guard `vis-gate-windows` (exit 6, override) | **đúng**, không link hỏng |
| `test/README.md:32-35` | `host_posix_real.rs` + `bin/vis-host-suite` gọi tường minh trên Unix | **đúng**, nhất quán |
| `bin/vis-jobs:4,51-52`, `bin/vis-soak:162-163`, `infra/windows/measure.sh:81` | tên script trong danh sách job / lời gọi | **đúng** (tham chiếu thực thi, không phải doc-comment) |

Mọi tài liệu lịch sử (`agent/JOURNAL/*`, `agent/QUEUE.md`, `CHANGELOG.md`, `agent/HOST-BAO-DAM.md`,
`agent/archive/**`) chỉ ghi số/HEAD cũ theo mốc — đúng bản chất lịch sử, **không** phải link hỏng cần sửa
(chúng thuộc lane `ST-376d`, và luật giữ số lịch sử VD-142). Không có đường dẫn crate/module nào trỏ tới
tệp không tồn tại.

## 4. Cổng (ghi số thực)

```
TMPDIR=/home/ps/vislogs/st376c-tmp  CARGO_BUILD_JOBS=2  RUSTUP_TOOLCHAIN=1.100.0 \
  ./vis-dev gate --fast
```

- Toolchain: `rustc 1.100.0` (`rust-toolchain.toml` pin 1.100.0; `$HOME/.cargo/bin/cargo` = 1.100.0).
- Kết quả: **3973 tests run: 3973 passed, 4 skipped** — khớp baseline Sóng 64; `--- L0 test: OK`;
  `vis-dev gate --fast: PASS`; **GATE_RC=0**.
- Log: `/home/ps/vislogs/st376c-gate-fast.log` — sha256
  `180eecf025eeab8ca835fd6ed54bc691b682c1aadb180a37136c6a3394099fc4`.
- Log audit: `/home/ps/vislogs/st376c-audit.log`.
- Không chạy `vis-diff` (docs-only). Đĩa sau gate **8,4 GB** (> 5 GB, không dừng).
