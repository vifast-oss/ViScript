<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R93 — Báo cáo ViScript (Sóng 159 · security hardening)

- **Round:** R93
- **HEAD:** `f73053cd`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-473a..c` trên `plan/std-security-walk` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 159 vá 2 P1 an toàn/robustness và một P2 hardening:

1. **`fs.list/walk/glob` strict-cap lộ `.`/`..`**: `duyet_de_quy` gặp `.` mở lại chính thư mục
   ⇒ `fs.walk`/`fs.glob` treo vô hạn (`timeout 10` ⇒ `EXIT=124`). Nay `ds_muc` +
   `duyet_de_quy` bỏ `.`/`..` trước push/sort/đệ quy.
2. **`AsyncNet::new` panic khi cạn fd**: `Poll/Waker::new().expect` ⇒ `ulimit -n 4/5` panic
   `mio` (exit 101). Nay trả `io::Result`, `run_cmd` in lỗi user-facing + exit 1.
3. **`#![forbid(unsafe_code)]`** cho 12 crate còn thiếu + `vis-cli/src/main.rs`.

## 2. Kết quả A/B

| Ca | Trước | Sau |
|---|---|---|
| `fs.list` strict-cap trên cây file+subdir | có `.`/`..` | chỉ `a.txt`, `sub` |
| `fs.walk`/`fs.glob` cùng cây | treo `EXIT=124` (timeout 10s) | hữu hạn: `a.txt`, `sub/`, `sub/b.txt` |
| `ulimit -n 4; vis run x.vis` | panic `mio::Waker: TooManyOpenFiles`, exit 101 | `vis: không khởi tạo được mạng async: …`, exit 1 |
| `ulimit -n 6/64` | chạy bình thường | chạy bình thường (`ok`) |

## 3. Thay đổi

- **`quyen/mo.rs`**: lọc `.`/`..` ở `ds_muc` và `duyet_de_quy`; giữ sort byte, bỏ symlink,
  không đổi glob dotfile.
- **`async_net/conn.rs`**: `AsyncNet::new -> io::Result<Self>`, `host_poll` tạo trước struct;
  `conn/tls.rs` map_err `String`; `run_cmd` in lỗi + exit 1; test call sites `.expect`.
- **`lib.rs` 12 crate + `vis-cli/src/main.rs`**: thêm `#![forbid(unsafe_code)]`.
- **Test**: `vd268_fswalk` strict-cap list/walk; `cli_it/cmd_run` `ulimit 4/64`.
- **Docs**: `SPEC`/`CHEAT-SHEET` ghi `list`/`walk` không gồm `.`/`..`.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4342/4342; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **API consistency** `ses_da35147a2...`: phát hiện **P1 `fs.walk` strict-cap**.
- **Iceman fs.walk repro** `ses_da32b7379...`: tái lập `fs.list` lộ dot, `walk/glob` timeout 124;
  thiết kế `ses_da31d08e7...` xác nhận patch đúng gốc, không đổi glob dotfile.
- **Subq P0 repro** `ses_da32b737b...`: async_net `expect` **reachable** qua `ulimit`; worker/VM
  `expect` **NOT REACHABLE** (soak 80k task, 831 tệp conformance, 900 đột biến bytecode) ⇒ P2.
- **Async-net design** `ses_da31d08e7...`: xác nhận `Result` + `?` + `Ok(Self)` đúng; P2
  `new` là API `pub` ⇒ cân nhắc `try_new` giữ tương thích ở S160.
- **Subq map.insert design** `ses_da3351474...` (trả sau merge S158): **P1 hiệu năng**
  `m = map.insert(m, …)` luôn chia sẻ ⇒ O(n)/lần (8k vòng 1,03s vs `m[k]=v` 0,02s); P2 chữ ký
  `Var(0)/Var(1)` in `map[T,K]`; ghi backlog S160+.
- **Dead code** `ses_da3470a5c...`: P2 StdId hai tầng + `unreachable!`, resolver interp/VM khác
  nguồn, metadata opcode/mã lỗi nhiều nguồn.

## 6. Việc tiếp theo

- **Sóng 160 (`plan/std-map-insert-polish`)**: đổi `map.insert` sang `Var(1)/Var(2)` (hiển thị
  `map[K,V], K, V`), thêm shape table `stdlib_ty`, test alias/NaN/remove→insert, ghi rõ giới hạn
  `m = m.insert` (chia sẻ ⇒ O(n)).
- **Sóng 161**: fast path `map.insert` kiểu `list.push`/`set.add` (hoặc `tach_dich`) — A/B 2k/4k/8k.
- **Backlog**: perf `list.unique/frequency/group_by`; docs `VS0204`/mã ngoài sổ; test `VS0415`/`VS0205`.
