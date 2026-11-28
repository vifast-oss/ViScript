<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-326a — R1 headroom: tách `async_net/conn.rs` kênh TLS sang `conn/tls.rs`

- **Ngày**: 2026-11-28 · **Vai**: Builder (Agent 2) · **Nhánh**: `plan/st326a`
- **Nền**: `main` @ `7194bbb6` (`[ST-00] VD-312: chot Song 14 ... + VD-313 mo Song 15`)
- **Worktree**: `/home/ps/viswt/st326a` — **không** chạm repo chính, **không** merge/push.
- **Nguồn**: `agent/DECISIONS.md` `VD-313` §1 (QUEUE chưa có hàng ST-326a; đây là nguồn mở),
  `/home/ps/vislogs/r1-headroom-20261126T224448Z.md` §2/§5.
- **Trạng thái**: mã + 4 cổng + test TLS/h2 **PASS**; chờ Gatekeeper (Agent 1) audit.

## 0. TL;DR

Move **nguyên văn** toàn bộ impl TLS (`moi_voi_goc_tls` .. `try_write_tls`, dòng 237–914 của
`conn.rs` gốc) sang `crates/vis-host-native/src/async_net/conn/tls.rs`, đăng ký bằng
`#[cfg(feature = "tls")] #[path = "conn/tls.rs"] mod tls;` trong `conn.rs`. Phần handle/connect/
write plain (dòng 1–235) giữ nguyên. **0 unsafe mới, 0 chữ ký đổi, 0 API ngoài đổi, 0 VBC1/cache
đổi, 0 binary test cấp 1 mới.**

| Tệp | Trước | Sau |
|---|---:|---:|
| `crates/vis-host-native/src/async_net/conn.rs` | 914 | **236** (< 900) |
| `crates/vis-host-native/src/async_net/conn/tls.rs` | — | **690** (< 900) |

## 1. Churn trước (điều kiện dừng bước 1)

```
git log --since=2026-08-30 --oneline -- crates/vis-host-native/src/async_net/conn.rs | wc -l  → 2
```

| Chỉ số | Giá trị | Ngưỡng | Kết luận |
|---|---:|---:|---|
| Churn 90 ngày (từ 2026-08-30) | **2** | > 15 ⇒ DỪNG | **2 ≤ 15 → tiếp tục** |
| 2 commit | `2dbf1104` (ST-310f), `46a3425d` (ST-310f) | — | chỉ tổ chức thư mục/dọn journal |
| Disk `/` lúc vào việc | 28 G | < 5 G ⇒ DỪNG | OK |
| R8 trước/sau | **39 / 40** | > 40 ⇒ DỪNG | OK, 0 `.rs` cấp 1 mới |

Khác `ST-325b` (churn 23 ⇒ DỪNG), tệp này là vùng **ổn định** — không có xung đột merge với
các nhánh đang mở.

## 2. Move nguyên văn & hiệu chỉnh cơ học duy nhất

Kiểm chứng bằng script so sánh từng dòng với `conn.rs` gốc (bản sao tại
`/home/ps/vislogs/st326a-conn.rs.before`):

- `conn.rs` mới = dòng 1–11 + 3 dòng `mod tls` + dòng 15–235 gốc → **byte-identical**.
- `tls.rs` = 8 dòng header/module/import + dòng 237–914 gốc → **byte-identical trừ đúng 6 token
  tầm nhìn** (xem dưới). `diff` dòng → đúng 6 dòng khác, không có dòng nào khác. Không có `unsafe`
  trong khối gốc lẫn khối mới (0 → 0).

**6 hiệu chỉnh tầm nhìn (bắt buộc do thêm 1 cấp module)** — module mới là
`crate::async_net::conn_impl::tls` (`conn_impl` vì `#[path = "conn.rs"]` trong `mod.rs`). `super`
từ `tls` giờ là `conn_impl`, không còn là `async_net` như trong `conn.rs` gốc:

| Method | Trước | Sau | Lý do |
|---|---|---|---|
| `ket_noi_tls`, `try_connect_tls`, `doc_tls`, `ghi_tls`, `try_read_tls` | `pub(super)` | `pub(in crate::async_net)` | 5 method được gọi từ `async_net/mod.rs` (`NetHost for AsyncNet`) — giữ **nguyên vùng nhìn thấy được** (`async_net` + hậu duệ), đường gọi `self.<method>(...)` không đổi |
| `try_write_tls` | `fn` (private) | `pub(super)` | được gọi từ phần plain còn lại của `conn.rs` (`try_write`, dòng 184) — `super` = `conn_impl` chính là nơi gọi |

Đường `use super::*` gốc không re-export được qua một cấp module con, nên `tls.rs` dùng
`use super::super::*;` (glob từ `async_net`) — cùng tập tên với `conn.rs` gốc, không thêm/crate
mới, không đổi DAG. Import TLS `use std::net::{SocketAddr, ToSocketAddrs};` chuyển theo khối sang
`tls.rs` (nếu để lại `conn.rs` sẽ thành import dư dưới `-D warnings`).

`#[cfg(feature = "async-h2")]` / `#[cfg(not(feature = "async-h2"))]` và nhánh Windows
(`dang_reactor_win`, `SourceFd` comment, `MioStream::connect`) giữ **nguyên văn**.

## 3. Cổng (mọi lệnh trong worktree)

`PATH=/home/ps/scripture/bin:/home/ps/.cargo/bin:$PATH` (wrapper khoá target + rustup shim chọn
**1.100.0** theo `rust-toolchain.toml`), `TMPDIR=/home/ps/vislogs/st326a-tmp` (đĩa nvme, không
tmpfs), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, **không clean**. Toolchain kiểm:
`cargo --version` = `1.100.0 (3acc79c0c 2026-11-05)`. Disk cuối 20 G > 5 G.

| Lệnh | Kết quả | Log `/home/ps/vislogs/st326a-*.log` · sha256 (16 đầu) |
|---|---|---|
| `cargo check -p vis-host-native --features async-h2` | **rc 0** | `check-async-h2.log` · `792ee314af864fbfd` |
| `cargo fmt --all -- --check` | **rc 0** (sau 1 lần `cargo fmt --all` bọc chữ ký `try_read_tls` do token visibility dài hơn) | `fmt.log` · `613d8561a8ea58d23` |
| `cargo test -p vis-host-native` | **rc 0** — 31 + 1 + 9 + 8 + 79 unit/integration, 0 failed | `test-default.log` · `72e46ece2cff420a` |
| `cargo test -p vis-host-native --features async-h2` | **rc 0** — 32 + 1 + **42** (`tls_it`, 1 ignored) + 9 + 8 + 79 + **21** (`http2_it`), 0 failed | `test-async-h2.log` · `3a52494ec0f020be` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **rc 0**, 0 warning | `clippy.log` · `06481f4f017567b6` |
| `./vis-dev gate --fast` | **PASS** — **3952/3952 passed, 4 skipped**; rules R1..R10 OK | `gate-fast.log` · `d4a7590d5bc6b009` |

Ghi chú: lần chạy `cargo test -p vis-host-native` đầu tiên fail ca
`host_posix_real::lenh_posix_that_tren_unix` vì **chưa có binary `vis`** trong target (`VIS_BIN`
chưa đặt) — lỗi môi trường, không phải mã. Đã `cargo build -p vis-cli --bins` (`build-vis-cli.log`,
rc 0) rồi chạy lại → xanh. `cargo fmt --all` chỉ đổi đúng 1 chữ ký trong `tls.rs` (4 dòng).

**Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`** theo đề bài (không chạm compiler/runtime/VM —
không có opcode, cache hay VBC1 nào đổi). R1 cứng ≤ 1500: 0 vi phạm; tệp sản phẩm lớn nhất nay
`vm_frame.rs` 958. R8 **39/40**, riêng `vis-cli/tests` **8/15**.

## 4. Phạm vi / luật

- `git diff --name-only` chỉ 2 tệp mã: `conn.rs` + `conn/tls.rs` (mới) + journal này.
- API công khai (`vis_host_native::async_net::AsyncNet::moi_voi_goc_tls` dùng bởi `tls_it`/
  `http2_it`) giữ nguyên; 5 method `pub(super)` giữ nguyên đường gọi từ `mod.rs`.
- Không đụng `agent/QUEUE.md`/`STATE.md`/`DECISIONS.md`/`ROADMAP.md` (việc của Agent 0).
- Không merge/push, không đụng repo chính `/home/ps/ViScript`.

## 5. Commit

`[ST-326a] R1 headroom: tach conn.rs TLS` — chỉ chứa 2 tệp mã + journal này.

## 6. Đề xuất cho Agent 0 / Gatekeeper

Chấp nhận move thuần tuý này (tương tự `ST-322a`/`ST-323a`/`ST-324c`), audit bytes + 6 token
visibility, rồi chốt `[ST-00]` docs-only riêng (VD-279). `ST-309` vẫn `BLOCKED`, không tag,
`VD-289` tiếp diễn (không soak/fuzz/3× full gate).
