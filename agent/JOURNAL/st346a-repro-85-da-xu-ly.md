<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-346a — Repro-first `#85`: chunk trailer **đã được đọc và kiểm tra** ⇒ **không tái lập lỗi**

- **Nhánh** `plan/st346a`, worktree `/home/ps/viswt/st346a`, HEAD `91aa7023dd213c45087db54c4495a0db0e0b494d` (= merge-base với `origin/main`; cũng là HEAD mà `ST-346d` ghi nhận). Nền theo lệnh giao `9b090999` (`[ST-00] QUEUE: them 4 hang ST-346a..d`) là commit **docs-only** anh em, không phải ancestor của HEAD này — chỉ khác `agent/QUEUE.md`, **không** khác mã HTTP. Cây sạch trước/sau. **Không** đụng repo chính, **không** merge/push.
- **Lane**: journal này + `/home/ps/vislogs/st346a-repro-85.log`, `/home/ps/vislogs/st346a-repro-85.stdout`, `/home/ps/vislogs/st346a-repro-driver.py`, `/home/ps/vislogs/st346a-build.log`, `/home/ps/vislogs/st346a-gate-20261128T1835Z.log` (tất cả ngoài repo — R7). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng sổ nợ (`agent/SO-NO.md` giữ `#85` nguyên trạng `mở` để A0 đóng), **không** cập nhật QUEUE, **không** diff `vis-diff` (không đổi mã).

## 1. Repro (binary debug trong worktree)

Build: `cargo build -p vis-cli --bin vis` → `BUILD_EXIT=0` (2026-11-28T18:33:48Z→18:34:13Z, 24,40 s). Binary `/home/ps/viswt/st346a/target/debug/vis`, sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** (đầu/cuối phép đo trùng nhau).

Môi trường: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st346a-tmp` (**đĩa**, không phải tmpfs `/tmp`). Đĩa **17 G → 16 G** sau build, **15 G → 11 G** sau gate (> ngưỡng dừng 5 G).

**Ca tối thiểu** — server loopback thật (Python, driver ngoài repo) gửi phản hồi `HTTP/1.1 200` với `Transfer-Encoding: chunked`, `Trailer: X-Sum`, thân `3\r\nabc\r\n`, rồi chunk `0`. Chạy chương trình ViScript `use std.http` + `match http.get(...)` in `Ok(s)`/`Err(e)` trên **cả hai đường** `vis run` (interp) và `vis run --vm --no-cache` (VM). Log tổng hợp (sha binary + từng ca stdout/stderr/exit): `/home/ps/vislogs/st346a-repro-85.log`, sha256
**`629e48f24776331e6d7b10aa201b2a46013e193a1eca15c4184cfd1c00c89fc3`**.

| Ca | Phản hồi sau chunk `0` | interp (exit/out) | VM (exit/out) | Ý nghĩa |
|---|---|---|---|---|
| `TRAILER_OK` | `X-Sum: 616263\r\n\r\n` (hợp lệ) | `0` / `abc` | `0` / `abc` | Body được ghép đầy đủ **qua** chunk `0`; không dừng sớm |
| `TRAILER_UNTERMINATED` | `X-Sum: 616263\r\n` **thiếu dòng trống**, server đóng kết nối | `0` / `chunked: kết nối đóng khi chưa đủ chunk` | `0` / `chunked: kết nối đóng khi chưa đủ chunk` | **Trailer được đọc**: nếu bỏ qua trailer ở chunk `0` thì đã trả `abc`; thực tế chờ dòng kết thúc → EOF ⇒ lỗi |
| `TRAILER_OVERSIZE` | `X-Sum: ` + 65 537 byte `a` + `\r\n\r\n` | `0` / `chunk trailer quá lớn (> 65536 byte)` | `0` / `chunk trailer quá lớn (> 65536 byte)` | **Trailer được kiểm** (cap `MAX_HEADER` = 64 KiB); nếu bỏ qua thì đã trả `abc` |
| `BASELINE` | `0\r\n\r\n` (không trailer, đối chứng) | `0` / `abc` | `0` / `abc` | Đối chứng sạch; interp ≡ VM byte-bằng ở mọi ca |

- `stderr` rỗng ở cả 8 lần chạy; `exit = 0` cả 8 lần (lỗi HTTP là `Err` in ra stdout theo hợp đồng `http.get`); **interp ≡ VM byte-bằng** trên stdout/stderr/exit.
- Phép đo loại trừ giả thuyết “dừng ở chunk `0`, không đọc/không kiểm trailer”: hai ca âm (`UNTERMINATED`, `OVERSIZE`) chỉ có thể xảy ra khi parser **đi vào vòng trailer** sau chunk `0`.

## 2. Đối chiếu nguồn (giải thích phép đo)

- `crates/vis-http/src/header.rs:107-152` — `ghep_chunked()`: khi gặp chunk `0` không `return` ngay mà vào vòng lặp trailer “*0+ dòng header rồi dòng trống; bỏ nội dung, nhưng phải đọc hết*”; thiếu dòng trống ⇒ `Ok(None)`, quá `MAX_HEADER` ⇒ `Err("chunk trailer quá lớn (> 65536 byte)")`, trả `(body, số byte đã dùng)` đúng.
- `crates/vis-http/src/client.rs:76-82` — `doc_http_mot()` chỉ trả kết quả khi `ghep_chunked` trả `Some`; byte lạ sau trailer ⇒ không tái dùng kết nối (`h + dung == du.len()`); `client.rs:118-126` — EOF mà trailer chưa đóng ⇒ `Err("chunked: kết nối đóng khi chưa đủ chunk")`.
- `crates/vis-http/src/async_http.rs:490-521` — đường async/VM gọi cùng `ghep_chunked`, cùng thông điệp EOF.
- `crates/vis-http/src/tests.rs:169-181` — test `chunked_doc_trailer_va_byte_da_dung` (ghi “**VS3-4b**: đọc hết trailer để kết nối chunked có thể tái dùng; trả đúng số byte đã dùng”) khoá hành vi từ **VD-271**.
- `crates/vis-http/src/lib.rs:10` — “**Chunk trailer được đọc hết nhưng bỏ nội dung**”.

Nói cách khác: #85 mô tả đúng hành vi **cũ** (trước VS3-4b/VD-271). Hiện tại trailer đã được **đọc (consume) + kiểm khung** (CRLF, dòng trống, cap 64 KiB, đếm byte cho keep-alive); chỉ **giá trị** trailer (vd. `X-Sum`) bị bỏ qua **có chủ đích** — không phải một phần của tuyên bố “không đọc/không kiểm”, và không có API ngôn ngữ nào để trích trailer. Không có gap cần vá.

## 3. Kết luận: **đã xử lý — KHÔNG tái lập lỗi**

Theo đúng quy tắc lệnh giao — *“Nếu đã đọc/kiểm trailer ⇒ không tái lập, KHÔNG sửa mã … đề xuất A0 đóng dạng hết hạn”* — verdict là **đã xử lý / hết hạn**. Blast radius = **0** (không đổi mã, không đụng sổ nợ, không đụng QUEUE) ⇒ **không** vào diện DỪNG HOLD. **Không mở nợ mới**, **không tự đổi HTTP protocol**.

**Đề xuất A0**: đóng `#85` dạng **“hết hạn / đã xử lý”** tại `ST-346a`. Gợi ý dòng thay thế cho `agent/SO-NO.md` (`#85`, nguồn `R18 §5`, hiện `mở`): *“…đã xử lý/hết hạn — `ghep_chunked` (`vis-http/src/header.rs:107`) đọc hết trailer sau chunk `0` và kiểm khung (dòng trống, cap 64 KiB, trả byte đã dùng cho keep-alive) từ VS3-4b/VD-271; repro ST-346a: `TRAILER_OK` ⇒ `abc`, `TRAILER_UNTERMINATED` ⇒ `chunked: kết nối đóng khi chưa đủ chunk`, `TRAILER_OVERSIZE` ⇒ `chunk trailer quá lớn (> 65536 byte)`, cả hai engine byte-bằng, binary sha `9793fe48…`; chỉ bỏ giá trị trailer có chủ đích (`lib.rs:10`). KHÔNG mở nợ mới.”* Theo phân vai Builder/A0, giữ nợ nguyên trạng `mở` để A0 chốt bằng commit `[ST-00]` riêng.

## 4. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/vis-http/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật QUEUE, **không** merge/push.
- **Không chạy `vis-diff`** (không đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài, không lặp 3× full gate.

## 5. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T18:34:59Z→18:39:28Z) | `/home/ps/vislogs/st346a-gate-20261128T1835Z.log`, sha256 `027d61ac08431632a032f09e1c93222f46d2aa7229b46f1a407cca26a056941a` |
| L0 nextest | **3965/3965 passed, 4 skipped** (150,835 s, 0 failed) | dòng `Summary` của log gate |
| `check` + luật R1..R10 | **PASS** (`--- luật R1..R10: OK`, `vis-dev check: PASS`, `report-check: PASS` 37 báo cáo / 480 hàng QUEUE) | cùng log gate |
| R8 | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 trước và sau gate; 0 tệp cấp 1 mới) | `VD-290` |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước/sau (`git status --short` rỗng trước gate; `GIT_STATUS=0` trong log sau gate) | 0 dòng mã sản phẩm |

Môi trường cổng: `PATH=/home/ps/.cargo/bin` (cargo/rustc 1.100.0), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st346a-tmp-gate` (đĩa). Đĩa **15 G → 11 G** (> ngưỡng dừng 5 G).
