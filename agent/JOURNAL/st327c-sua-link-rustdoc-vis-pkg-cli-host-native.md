<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-327c — sửa link rustdoc hỏng trong `vis-pkg` / `vis-loader` / `vis-cli` / `vis-conformance` / `vis-host-native`

- **Ngày**: 2026-11-28 · **Vai**: Builder (Agent 2) · **Nhánh**: `plan/st327c`.
- **Worktree**: `/home/ps/viswt/st327c` — **không** đụng repo chính, **không** merge/push (VD-279).
- **Nền**: HEAD worktree `741a2935` (`[ST-00] VD-314…`); mốc `main` `52579a63` được giao là
  **con trực tiếp** của HEAD, chỉ thêm `[ST-00] QUEUE: them 4 hang ST-327a..d` (docs-only) —
  không nằm trong lane, không cherry-pick, giữ nguyên worktree như khi nhận việc.
- **Lane**: doc-comment **only** trong đúng 5 crate đề bài (+ journal này). Các crate đã sạch
  (`vis-hir`/`vis-interp`/`vis-http`/`vis-runtime`/`vis-core`/`vis-bytecode`/`vis-lsp`)
  **không đụng**. **0 dòng code/API**, **0 dep mới** (DAG 23 crate / 5 tầng), **0 `#![allow(...)]`**,
  **không** chạy `vis-diff` (doc-only).
- **Môi trường**: PATH `/home/ps/.cargo/bin` → cargo/rustc/rustdoc **1.100.0** (`/usr/bin/cargo`
  1.93.1 quá cũ, không dùng), `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/tmp/st327c` (đĩa).
  Đĩa đầu **26 G**, cuối **19 G** (> ngưỡng dừng 5 G).

## 1. Đỏ-trước (reproduce trong worktree)

Lệnh đích (chạy **trước** khi sửa):

```
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-pkg -p vis-loader -p vis-cli \
  -p vis-conformance -p vis-host-native --no-deps
```

→ **rc 101**. Rustdoc dừng ở crate đầu fail nên phải tách từng crate để thấy hết danh sách thật:

| Log đỏ | Crate | rc | Số link hỏng |
|---|---|---:|---:|
| `st327c-doc-before.log` (lệnh gộp) | `vis-host-native`, `vis-cli` | 101 | 11 |
| `st327c-doc-before-vis-pkg.log` | `vis-pkg` | 101 | **6** |
| `st327c-doc-before-vis-loader.log` | `vis-loader` | 0 | 0 |
| `st327c-doc-before-vis-cli.log` | `vis-cli` | 101 | 1 (trùng) |
| `st327c-doc-before-vis-conformance.log` | `vis-conformance` | 0 | 0 |
| `st327c-doc-before-vis-host-native.log` | `vis-host-native` | 101 | 5 (trùng, feature khác) |

**Tổng 17 link hỏng duy nhất** (cùng một link có thể đỏ ở cả 2 cấu hình feature — tính một lần).

### Hiệu ứng hợp nhất feature

`vis-cli` bật mặc định `sqlite`/`tls`/`http2`/`async-h2`, nên lệnh **gộp** kéo
`vis-host-native` vào cấu hình có `sqlite` + `h2_async`. Chạy riêng từng crate (default
`[]`) thì `sqlite`/`h2_async` tắt. Vì vậy cùng 2 dòng `db/mod.rs` đổi chiều lỗi:

- gộp: `[`sqlite`]` → *private item*, `[`disabled`]` → *unresolved*;
- riêng: `[`sqlite`]` → *unresolved*, `[`disabled`]` → *private item*.

Cả hai nhánh đều được đưa về code span nên **sạch ở cả 2 cấu hình** (xem §3).

## 2. Bảng sửa (17 link)

Quy tắc: **item private → code span**; **item public sai path → `crate::...`**.

| # | Vị trí | Link cũ | Item đích | Cách sửa |
|---|---|---|---|---|
| 1 | `vis-host-native/src/db/mod.rs:6` | `[`sqlite`]` | `mod sqlite` private (cfg `sqlite`) | code span `sqlite` |
| 2 | `vis-host-native/src/db/mod.rs:8` | `[`disabled`]` | `mod disabled` private (cfg `!sqlite`) | code span `disabled` |
| 3 | `vis-host-native/src/net/h2_async.rs:5` | `[`super::h2_core::H2Core`]` | `pub(super) struct H2Core` | code span `H2Core` |
| 4 | `vis-host-native/src/net/h2_async.rs:5` | `[`IoH2`]` | `pub(super) struct IoH2` | code span `IoH2` |
| 5 | `vis-host-native/src/net/h2_async.rs:8` | `[`H2Async::moi_cho_bap`]` | `pub(crate) fn` | code span `H2Async::moi_cho_bap` |
| 6 | `vis-host-native/src/net/h2_async.rs:9` | `[`h2_get_async`]` | `pub fn`, module-doc resolve ở `net` | `[`crate::net::h2_async::h2_get_async`]` |
| 7 | `vis-host-native/src/net/h2_async.rs:10` | `[`H2Async`]` | `pub struct`, module-doc resolve ở `net` | `[`crate::net::h2_async::H2Async`]` |
| 8 | `vis-host-native/src/ngoai.rs:557` | `[`tao_thu_muc_de_quy`]` | hàm private | code span |
| 9 | `vis-host-native/src/ngoai.rs:586` | `[`chep_tep`]` | hàm private | code span |
| 10 | `vis-host-native/src/ngoai.rs:593` | `[`doi_ten_tep`]` | hàm private | code span |
| 11 | `vis-cli/src/cli/check.rs:19` | `[`chon_chan_doan`]` | không tồn tại; đích thật `pub(crate) fn dong_chan_doan` (`cli/run_cmd/ho_tro.rs`, đã dùng ở dòng 361 của chính tệp) | code span `dong_chan_doan` |
| 12 | `vis-pkg/src/pkg/mod.rs:15` | `[`manifest`]` | `mod manifest` private | code span |
| 13 | `vis-pkg/src/pkg/mod.rs:15` | `[`goi`]` | `mod goi` private | code span |
| 14 | `vis-pkg/src/pkg/mod.rs:16` | `[`khoa`]` | `mod khoa` private | code span |
| 15 | `vis-pkg/src/pkg/mod.rs:16` | `[`nguon`]` | `mod nguon` private | code span |
| 16 | `vis-pkg/src/pkg/mod.rs:16` | `[`lenh`]` | `mod lenh` private | code span |
| 17 | `vis-pkg/src/pkg/resolver.rs:8` | `[`LoiXungDot`]` | `pub struct`, module-doc resolve ở `pkg` | `[`crate::pkg::resolver::LoiXungDot`]` |

Tổng: **14 code span + 3 đường `crate::...` = 17**.

### Link resolve thật — KHÔNG sửa (ghi nhận theo yêu cầu)

Các link cùng nhóm được kiểm tra bằng chính log đỏ trước/sau, **không đụng**:

- `vis-pkg/src/pkg/goi.rs:14` `[`resolver::LoiXungDot`]` — resolve được nhờ
  `use super::{…, resolver};` trong tệp (không xuất hiện trong log lỗi).
- `vis-pkg/src/pkg/nguon.rs:208` `[`registry_http`]` và
  `vis-pkg/src/pkg/registry_http.rs:25` `[`super::doc_tat_ca`]` — resolve được.
- `vis-host-native/src/net/h2_async.rs` link **`IoH2::co`** (dòng ~34) — resolve được
  (không có trong log đỏ dù cùng tệp có 5 link hỏng ở module-doc đầu tệp).
- Cả 7 crate đã sạch liệt kê ở phần Lane không sinh ra dòng `error:`/`warning:` nào.

## 3. Xanh-sau & cổng

| Cổng | Lệnh | Kết quả | Log |
|---|---|---|---|
| doc đích | `RUSTDOCFLAGS="-D warnings" cargo doc -p … --no-deps` | **exit 0, 0 error / 0 warning** | `st327c-doc-after.log` |
| doc 5 crate riêng (cấu hình default) | từng `cargo doc -p <crate> --no-deps` | **5/5 exit 0, 0 warning** | `st327c-doc-after-<crate>.log` |
| fmt | `cargo fmt --all -- --check` | **exit 0** | `st327c-fmt.log` |
| gate | `./vis-dev gate --fast` | **exit 0 — PASS** (`fmt: OK`, `check` sạch, `L0 test: OK`) | `st327c-gate.log` |

`sha256` log: `doc-before` `1e340e33…569121` · `doc-after` `b4dfe756…c25a82432c12` ·
`fmt` `1a670175…9d64f8a` · `gate` `8db6a230…1373880`.

**Không chạy `vis-diff`** (doc-only, không chạm compiler/runtime/VM).

## 4. Phạm vi & bàn giao

- `git diff --stat`: **6 tệp**, 17 dòng thêm / 15 dòng xoá — **toàn bộ là doc-comment**
  (xác nhận bằng `git diff`: không dòng code nào đổi, không thêm `#[allow]`, không đổi
  `Cargo.toml`/`Cargo.lock`/dep).
- R8 không đổi (0 tệp `.rs` cấp 1 mới); R1 không đổi; không sửa `QUEUE`/`DECISIONS`/`STATE`
  (việc của A0/Gatekeeper).
- Trạng thái: **xong doc + 4 cổng**, chờ Gatekeeper (Agent 1) audit; **không** merge/push.
