<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-345a — FIX THẬT `#25`: gap cap header 64 KiB trong HTTP/1.1 sync + async (VD-351)

- **Nhánh** `plan/st345a`, worktree `/home/ps/viswt/st345a`, HEAD nền `15aad3a8`
  (`[ST-00] VD-350` chốt Sóng 33; `main` `83ee57a8` là tổ tiên, `merge-base = HEAD`).
  **Không** đụng repo chính, **không** merge/push/tag.
- **Phạm vi**: 3 tệp đổi (2 mã nguồn `vis-http` + 1 aggregator test), **0 đổi SPEC**, **0 đổi
  `SO-NO.md`/`DECISIONS.md`/`QUEUE.md`** (VD-279), **0 đổi HTTP/2** (`h2_core.rs` đã đúng),
  **0 đổi cap body 8 MiB**, **0 đổi chữ ký công khai**, **0 `.rs` cấp 1 mới** (R8 **39/40**).
- **Môi trường**: toolchain ghim **1.100.0** (`rustc 1.100.0 (0ef1bc386)`); build/repro dùng thẳng
  `$TC/cargo` với `TC=/home/ps/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/bin` +
  `PATH="$TC:$PATH"` (nếu không, `rustc` PATH rơi về 1.93.1 và cargo từ chối `rust-version`);
  gate dùng `PATH="$HOME/.cargo/bin:$PATH"` + `RUSTUP_TOOLCHAIN=1.100.0`.
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st345a-build`
  (build/repro) và `/home/ps/vistmp/st345a-gate` (gate/diff/clippy) — **đĩa**, không tmpfs `/tmp`.
  Đĩa **17 G → 11 G** (> ngưỡng dừng 5 G). Log + script nằm ngoài repo (R7).

## 1. Repro TRƯỚC — gap tái lập (`/home/ps/vislogs/st345a-repro-before.log`)

Binary dựng trong worktree (`cargo build --jobs 2 -p vis-cli --bin vis`, `BUILD_EXIT=0`,
log `/home/ps/vislogs/st345a-build-before.log` sha `8a2e741e…`), sha256
**`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`** — trùng hệt ST-341a/
342b/343a/b/344a (cùng nguồn, build tái lập được). Server loopback một lần (Python, ngoài repo)
gửi `HTTP/1.1 200 OK\r\nX-Big: <n>\r\nContent-Length: 2\r\n\r\nhi`; chương trình `.vis` 4 dòng
`use std.http` + `match http.get(…): Ok(s): print(s) / Err(e): print(e)`. Mỗi ô chạy **3 lần**
(1 interp + 2 `--vm --no-cache`); log repro sha256
**`3297fb1c6e96861872031d43f2deb7a9c4a78ac5977c7aaefbe5c3904fae35ad`**.

| Ca | Kết quả trước (cả 3 lần/ô, interp ≡ VM) |
|---|---|
| Body cap (`Content-Length: 8388609`) | `phản hồi vượt giới hạn 8388608 byte (8 MiB)` — đúng |
| `X-Big` 60 000 byte | `hi` — đúng |
| **`X-Big` 65 537 byte** | **`hi` — cap lọt** |
| **`X-Big` 70 000 byte** | **`hi` — cap lọt** |
| `X-Big` 90 000 / 200 000 byte | `phản hồi HTTP header quá lớn (> 65536 byte)` — đúng |
| Baseline | `OK` — đúng |

**Root cause** (đọc mã, khớp ST-344a §2.2): `client.rs:152-166` và `async_http.rs:436-441` chỉ so
`du.len() > MAX_HEADER` trong nhánh **chưa thấy** `\r\n\r\n`; host đọc từng đoạn 16 KiB ⇒ sau 4 lần
`du.len()` **đúng bằng** 65 536 (không `>`), dấu kết nằm ở lần đọc thứ 5 ⇒ `tim_header` thành công ⇒
nhánh cap bị bỏ qua ⇒ dải ~65 537–80 000 byte lọt qua, trả body `hi`. `doc_header_day_du` không có
hàng rào thứ hai. HTTP/2 (`h2_core.rs:105-107`) cộng tổng byte header rồi so `MAX_HEADER` **trước**
khi tin response — đã đúng, không đụng.

## 2. Vá tối thiểu (3 vị trí `tim_header`-success trong 2 tệp)

- `crates/vis-http/src/client.rs` — `doc_http_mot` (GET): ngay sau `if let Some(i) = tim_header(&du)`
  thêm `if i > MAX_HEADER { Err("phản hồi HTTP header quá lớn (> {MAX_HEADER} byte)") }`, **cùng
  thông điệp với nhánh `else if du.len() > MAX_HEADER` cũ**. Đặt trước `h = i + 4` /
  `doc_header_day_du` ⇒ không parse header vượt cap.
- `crates/vis-http/src/client.rs` — `head_mot` (HEAD): cùng một check (đường HEAD sync có cùng dạng
  `tim_header` + cap sai nhánh; async HEAD đi chung `kiem_tra` nên đã được phủ).
- `crates/vis-http/src/async_http.rs` — `kiem_tra`: cùng check sau `let Some(i) = tim_header(&st.du)`,
  trả `Err(String)` giữ nguyên cơ chế `loi_http` ⇒ interp ≡ VM byte-bằng.
- Chỉ so **vị trí dấu kết** `i`, không đổi ngữ nghĩa cap (vẫn `> 65536`, header đúng 64 KiB vẫn nhận),
  không đổi HTTP/2, không đổi `MAX_HTTP` 8 MiB, không đổi API.

## 3. Test trong aggregator có sẵn (R8 **39/40**)

`crates/vis-cli/tests/net_pkg_it/http.rs` (đã khai `#[path]` trong `net_pkg_it.rs`, 0 tệp cấp 1 mới):

- helper `dap_ung_header_co_dung(tong)` dựng khối header **đúng `tong` byte** (debug-assert vị trí
  `tim_header == tong`) nên test sát biên 65 536/65 537 không phụ thuộc độ dài chuỗi.
- `http_header_cap_64kib`: 60 000 và **đúng 64 KiB** vẫn trả `hi`; **65 537 (vượt 1 byte)** và
  70 000 bị chặn với thông điệp cap; `ca()` so interp ≡ VM byte-bằng ở mọi ô.
- `http_head_header_cap_64kib`: HEAD đúng cap trả `200`, HEAD vượt 1 byte trả cap; `ca()` byte-bằng.
- **Đối chứng âm**: hoàn nguyên 2 tệp `vis-http` về HEAD (giữ nguyên test mới) ⇒ cả 2 test **FAIL**
  (`/home/ps/vislogs/st345a-tests-negative-control.log`, sha `6e1a47a1…`) rồi khôi phục bản vá ⇒
  2/2 **PASS** (`st345a-targeted-tests.log`, sha `a5a8202d…`). Chứng minh test khoá đúng gap.
- Body cap vẫn do `http_gioi_han` (có sẵn, 5a/5b) khoá + repro AFTER; HTTP/2 parity do
  `crates/vis-host-native/tests/http2_it/vs3_http2.rs::h2_header_sat_cap_va_vuot` (có sẵn) khoá —
  đều xanh trong gate, không sửa.

## 4. Repro SAU — byte-xanh (`/home/ps/vislogs/st345a-repro-after.log`)

Cùng script + cùng thứ tự ô, binary sau vá sha256
**`d14f85d64afff14ea6416969323404b4e8348fbdb51b4823964964d4a0f531f8`** (log build
`st345a-build-after.log` sha `ec7d24e1…`), log sha256
**`4d552fe76f0189351f114b712adee2f601fa77c437c047e9b07a891007e45451`**. Diff CASE trước/sau:
**chỉ 6 dòng đổi** — `HEADER_65537`/`HEADER_70000` (3engine × 2 kích thước) từ `hi` thành
`phản hồi HTTP header quá lớn (> 65536 byte)`; mọi ô khác (body cap, 60 000, 90 000, 200 000,
baseline) **byte-y hệt**, exit 0 và interp ≡ VM ở toàn bộ 21 lượt.

## 5. Cổng (log `/home/ps/vislogs/st345a-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary trước (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, binary `decdc567…` | `8a2e741ebe928bed2e4ba4a1488576307fe15c955839674f40261a55eabf98a4` |
| Repro trước — ma trận 7 mức × 3 lượt | header 65 537/70 000 lọt `hi`; 90 000/200 000 chặn đúng; body cap + baseline đúng | `3297fb1c6e96861872031d43f2deb7a9c4a78ac5977c7aaefbe5c3904fae35ad` |
| Test mới, bản vá / đối chứng âm | 2/2 PASS / 2/2 FAIL (khoá đúng gap) | `a5a8202dca4b356e1aada76a0f26942d60457864becce45218ff0184a5e252e2` / `6e1a47a160f32a9ed5d322421808c65a48ebe640ac4438aebc97f7082cf20688` |
| Build binary sau | `BUILD_EXIT=0`, binary `d14f85d6…` | `ec7d24e1b1b9c0f5650c5fd116bb029ef93429a70371518cd206fb870dbdb371` |
| Repro sau — cùng ma trận | **byte-xanh**; chỉ 6 dòng 65 537/70 000 đổi thành cap | `4d552fe76f0189351f114b712adee2f601fa77c437c047e9b07a891007e45451` |
| `./vis-dev gate --fast` | **PASS `GATE_EXIT=0`** (18:19:18Z→18:21:59Z) — fmt/clippy/R1..R10/DAG/self-test/build/doc-examples OK; L0 nextest **3958/3958 passed, 4 skipped** (trước 3956, **+2 ca mới**) | `913f16af9c86575d2317f9e5a78a2cea0218d8b18b05cd024d9e3218c8b1f647` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **`lech=0` BẮT BUỘC** — `tong=100000`, `chay=94425`, `loi_tinh=5575`, 102,2 s, seed `3523158054`; 7/7 test ok | `2da60db379b44b34cb5837dd7f095a5c4848fb4f83473a67288777881c27f460` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **OK exit 0**, 0 warning (đã `touch` 3 tệp để force recheck; log có `Checking vis-http … vis-cli`) | `245025eb85c40f12da71460dce3f0877bd4807be43656cbf62e8bb53203e1dc1` |
| R8 | **39/40** trước và sau (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l`) | `VD-290` |

Gate chạy lần đầu **FAIL ở fmt** (2 chỗ `rustfmt` trong test mới) → `cargo fmt --all` → chạy lại
**PASS**; log trên là log lần chạy lại thành công. Binary `target/debug/vis` sau gate sha
`f8ccb713…` khác `d14f85d6…` lúc repro AFTER chỉ do `CARGO_PROFILE_DEV_DEBUG` của gate khác lần build
repro (cùng nguồn; logic repro byte-bằng, như mẫu ST-344a `decdc567…`/`02d1feec…`).

## 6. Không làm (đúng phạm vi / VD-279, VD-289)

- **Không** đổi SPEC, HTTP/2, cap body 8 MiB, chữ ký công khai; **không** đụng `agent/SO-NO.md`
  (`#25` do A0 đóng ở `[ST-00]` sau khi merge), `DECISIONS.md`, `QUEUE.md`.
- **Không** merge/push/tag, không soak 4h/24h, không fuzz 8h, không lặp 3× full gate (VD-289).
- Blast radius chỉ `vis-http` sync + async (protocol dùng chung interp/VM) ⇒ đã chạy `vis-diff`
  100k `lech=0` theo bắt buộc. **Không** đụng nhiều tầng lõi ⇒ **không** DỪNG HOLD.
- Script/repro nằm ngoài repo (`/home/ps/vistmp/st345a/repro/`, bị dọn bởi vệ sinh TMPDIR của gate;
  log `/home/ps/vislogs/` vẫn giữ đầy đủ). Cây làm việc sạch trước khi commit (chỉ 3 tệp đã sửa).
