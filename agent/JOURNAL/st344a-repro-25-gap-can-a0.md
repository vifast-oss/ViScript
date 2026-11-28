<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-344a — Repro-first `#25`: cap body/header + `http://`-only + ca nằm ở `net*.rs`/`http.rs` — **CÓ GAP (header 64 KiB lọt qua ở một dải kích thước)**, giữ nợ, đề xuất A0 quyết, KHÔNG sửa mã

- **Nhánh** `plan/st344a`, worktree `/home/ps/viswt/st344a`, HEAD
  `7e1434f8dc2e00e349ccc31d6e62732525b5f110` (`[ST-00] VD-348: chot Song 32 (dong #52/#64, so 36/159) + VD-349 mo Song 33`).
  Nền theo lệnh `main` `fbc775d4`; `merge-base(HEAD, main) = HEAD` ⇒ worktree đứng ở **cha** của mốc
  nền đó (cùng mẫu ST-343a/b: commit nền là `[ST-00]` docs-only). Cây sạch trước/sau. **Không** đụng
  repo chính, **không** merge/push, **không** tag.
- **Lane**: journal này + `/home/ps/vislogs/st344a-build.log`, `/home/ps/vislogs/st344a-repro-25.log`,
  `/home/ps/vislogs/st344a-repro-25-matrix.log`, `/home/ps/vislogs/st344a-repro-25-postgate.log`,
  `/home/ps/vislogs/st344a-gate-20261128T180649Z.log` — hết ngoài repo (R7).
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng `agent/SO-NO.md`
  (`#25` giữ nguyên trạng `mở`), `agent/DECISIONS.md`, `agent/QUEUE.md`, SPEC (VD-279).
- **Môi trường**: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`);
  build dùng thẳng `$TC/cargo` với `TC=/home/ps/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/bin`
  và `PATH="$TC:$PATH"` (nếu không, `rustc` PATH rơi về 1.93.1 và cargo từ chối `rust-version = 1.100.0`);
  gate dùng `PATH="$HOME/.cargo/bin:$PATH"` + `RUSTUP_TOOLCHAIN=1.100.0`.
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st344a` (build/repro)
  và `/home/ps/vistmp/st344a-gate` (gate) — **đĩa**, không tmpfs `/tmp`.
  Đĩa **17 G → 14 G** sau build, **14 G → 11 G** sau gate (> ngưỡng dừng 5 G). Gate chờ các lát
  `st344b`/`st344c` chạy xong (~2 phút) để tránh flake TMPDIR như ST-343b.

## 1. Repro (binary debug trong worktree)

`cargo build --jobs 2 -p vis-cli --bin vis` → `BUILD_EXIT=0`
(2026-11-28T18:01:59Z→18:02:28Z, 28,53 s; log `/home/ps/vislogs/st344a-build.log`, sha256
`598fa36a3bff5cde5c930dda6f76127b8380bda89c0a49839ad4917cb9cd6b8d`). Binary
`/home/ps/viswt/st344a/target/debug/vis`, sha256 **`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`**
— trùng hệt ST-341a/ST-342b/ST-343a/b (cùng nguồn, build tái lập được). Log repro đầu
`/home/ps/vislogs/st344a-repro-25.log` sha256 **`eaba3833743e0224369b64e0c4ceb9846810e717e42b051aeb230566ab0e5140`**
(là sha tệp cuối cùng; dòng `REPRO_LOG_SHA256=…` ghi bên trong log là giá trị tự tham chiếu tính
trước khi ghi dòng cuối nên lệch — không dùng).

**Ca tối thiểu** (ngoài repo, `/home/ps/vistmp/st344a/repro25/`): server loopback một lần bằng
`server.py` (đọc request, gửi response theo chế độ), chương trình `.vis` 4 dòng
`use std.http` + `match http.get("<url>"): Ok(s): print(s) / Err(e): print(e)`. Mỗi ca chạy **cả hai
đường** (`run` và `run --vm --no-cache`); stdout/stderr/exit + sha binary ghi đầy đủ vào log.

| Ca | Phản hồi server | `interp` / exit | `vm --no-cache` / exit |
|---|---|---|---|
| Baseline | `200 OK`, body `OK` | `OK` / 0 | `OK` / 0 |
| **A — body cap** | `Content-Length: 8388609` (8 MiB + 1), không gửi thân | `phản hồi vượt giới hạn 8388608 byte (8 MiB)` / 0 | cùng byte / 0 |
| **B — header cap** | một header `X-Big` ~70 000 byte + `Content-Length: 2`, body `hi` | **`hi`** / 0 | **`hi`** / 0 |
| **C — `https://`** | không có server (`127.0.0.1:1`) | `lỗi nối TLS tới \`127.0.0.1:1\`: … Connection refused (os error 111)` / 0 | cùng byte / 0 |

Ca C chứng minh `https://` **được nhận và đi vào đường TLS** (không còn thông điệp “không hỗ trợ”
của thiết kế cũ). Ca A chứng minh cap body 8 MiB chặn đúng, không OOM/không treo. Riêng ca B **lệch**:
header 70 KiB vẫn được chấp nhận, trả về body.

**Ma trận kích thước header** (server phục vụ 3 kết nối, 3 lần chạy/ô — 1 interp + 2 VM — để loại
flake; log `/home/ps/vislogs/st344a-repro-25-matrix.log` sha256
**`9ab24b89b40dfbfbd86d6a2b334610c906d21f5c9e7cca3d9ac8629e94acb89f`**):

| Kích thước `X-Big` | Kết quả (cả 3 lần/ô, interp ≡ VM) |
|---|---|
| 60 000 byte (< 64 KiB) | `hi` — đúng |
| **65 537 byte** (vượt 1 byte) | **`hi` — cap bị lọt** |
| **70 000 byte** | **`hi` — cap bị lọt** |
| 90 000 byte | `phản hồi HTTP header quá lớn (> 65536 byte)` — đúng |
| 200 000 byte | `phản hồi HTTP header quá lớn (> 65536 byte)` — đúng |
| baseline | `OK` — đúng |

Ổn định với binary **sau gate** `/home/ps/viswt/st344a/target/debug/vis` sha
`02d1feec165b85c4ab49c98bae9469b00fdcecfdf0b6efd90576d81e169f14d7`: ma trận lặp lại **byte-bằng**
logic (log `/home/ps/vislogs/st344a-repro-25-postgate.log`, sha256 cuối
`35dc688b9e26bbeefea06373b7305d90bb02aa8b6e711919302d696226167702`; phần ma trận trước khi nối
ca HTTPS sha `4dae98e2688574c80e1cb5b6c2e54c38f933924d44bd865bb3854b4a524dc322`). Không treo,
không panic, exit 0 ở mọi ca (lỗi HTTP là `Err` dữ liệu).

## 2. Kết luận: **CÓ GAP → giữ nợ, đề xuất A0 quyết**, KHÔNG tự sửa mã

Dòng `#25` (`SO-NO.md:112`, nguồn `R11 §5 + R12 §5`, còn `mở`) gồm bốn vế. Phép đo §1 + đọc mã
cho thấy **ba vế đúng thiết kế/hết hạn, một vế lệch**:

**2.1 — `Cap body 8 MiB`: đúng thiết kế.** `crates/vis-http/src/lib.rs:27` `MAX_HTTP = 8 * 1024 * 1024`;
`client.rs:156-159,169-171` chặn cả `Content-Length` lẫn số byte thật; `header.rs:148-149` và
`async_http.rs:445-498` cùng trần. Regression test `crates/vis-cli/tests/net_pkg_it/http.rs:200-230`
(`http_gioi_han`) đã khoá. Ca A tái lập `8388608 byte (8 MiB)` trên cả hai engine — không phải gap.

**2.2 — `header 64 KiB`: LỆCH (gap).** `lib.rs:30` định nghĩa `MAX_HEADER = 64 * 1024`, nhưng kiểm tra
nằm **sai nhánh**: `client.rs:152-166` chỉ báo lỗi trong `else if du.len() > MAX_HEADER` — tức là
**chỉ khi chưa thấy `\r\n\r\n`**. Server gửi trọn khối header trong một lần `sendall`; host đọc từng
đoạn 16 KiB (`net.rs:561-571`, `net.read(tay, 16 * 1024, …)`) nên sau 4 lần đọc `du.len()` đúng bằng
65 536 (**không** `>`, điều kiện không chạm), và dấu kết thúc nằm ở lần đọc thứ 5 ⇒ `tim_header`
thành công ⇒ nhánh cap bị **bỏ qua** ⇒ header 65 537…~70 000 byte được chấp nhận. Cùng mẫu ở đường
async: `async_http.rs:436-441` (`let Some(i) = tim_header(...) else { if du.len() > MAX_HEADER … }`).
`doc_header_day_du` (`header.rs:40-84`) **không** có giới hạn kích thước nào khác, nên không có hàng
rào thứ hai. Ngược lại, HTTP/2 làm đúng: `h2_core.rs:105-107` cộng tổng byte header rồi so `MAX_HEADER`
trước khi tin response — chứng tỏ ý định thiết kế là chặn, không phải chấp nhận. Dải lọt phụ thuộc
cách TCP chia gói (thường tới ~80 KiB với read 16 KiB); 90 KiB+ bị chặn đúng (xem ma trận §1).

**2.3 — `HTTP chỉ http://`: hết hạn.** `crates/vis-host-native/src/net.rs:3,9` và
`vis-http/src/lib.rs:13-18` ghi rõ **VS3-4a (VD-271)**: `https://` đi TLS mọi host qua `cap[Net]`,
`http://` vẫn chỉ loopback; `url.rs:10-16` có `GiaoThuc::Https` + cổng 443; `net.rs:369-376`
`connect_tls` thật (rustls/webpki-roots). Ca C tái lập đường TLS (`lỗi nối TLS …`), không còn
“HTTPS không được hỗ trợ” (`host/mod.rs:77` chỉ là default trait cho host không có mạng). Vế này
không còn đúng như khi lập nợ (`R11/R12`).

**2.4 — `ca net/http nằm ở net*.rs/http.rs, không trong sem`: đúng thiết kế.** Header
`crates/vis-cli/tests/net_pkg_it/http.rs:7` ghi nguyên văn *“Sem **không** đổi (VD-105 (7): ca
net/http nằm ở Rust)”*; các ca nằm ở `net_pkg_it/{http,net,net_server,vs3_registry,vs3_cookie_auth}.rs`,
`vis-host-native/tests/{net_it,http2_it,net_cookie_it}.rs`, `vis-conformance/.../net_http.rs` —
không có trong `test/sem/`. Đây là phân bổ test có chủ ý từ ST-64/65 (VD-100/105), không phải sót.

**Verdict theo lệnh giao**: có vế **lệch** (2.2) ⇒ **không** tuyên bố “đúng thiết kế/hết hạn” cho
toàn dòng nợ; **KHÔNG sửa mã**, **KHÔNG** tự đổi cap/host/SPEC, giữ `#25` nguyên trạng `mở`,
commit nhãn `[ST-344a] journal: #25 gap can A0`. Blast radius của **lát này = 0** (không đổi mã,
không đụng sổ nợ, không fixture, không diff) ⇒ **không** vào diện DỪNG HOLD. (Blast radius của
**đề xuất vá** nếu A0 chọn làm là `vis-http` sync + async — protocol dùng chung interp/VM — nên
bắt buộc A0 quyết trước, Builder không tự vá.)

**Đề xuất A0** (giữ `#25` mở, không tự cập nhật sổ):

> `#25` gồm 4 vế; 3 vế đúng/hết hạn (cap body 8 MiB chặn đúng ở `client.rs:156-171` + test
> `http_gioi_han`; `https://` đã hỗ trợ từ VS3-4a/VD-271, repro trả `lỗi nối TLS …`; ca net/http nằm
> ở `net*.rs`/`http.rs` đúng VD-105 (7)). **Vế `header 64 KiB` còn gap**: `client.rs:152-166` và
> `async_http.rs:436-441` chỉ so `du.len() > MAX_HEADER` trong nhánh **chưa thấy** `\r\n\r\n`; với
> read 16 KiB, header 65 537–~70 000 byte có dấu kết ở lần đọc thứ 5 ⇒ lọt qua, trả body `hi`;
> 90 000/200 000 byte bị chặn đúng. Interp ≡ VM byte-bằng, ổn định với binary trước/sau gate
> (sha `decdc567…` / `02d1feec…`). Đề xuất A0 **mở nợ riêng** cho gap header (ưu tiên P2/P3) hoặc
> nếu chấp nhận thì đóng `#25` kèm caveat rõ “header cap chỉ chặn khi chưa có dấu kết trong cùng
> lần đọc”; **không** đóng dạng “đúng thiết kế” trọn vẹn khi gap còn. Gợi ý hướng vá (chỉ khi A0
> duyệt): kiểm `i > MAX_HEADER` ngay sau `tim_header` thành công ở cả 2 tệp, kèm test aggregator
> (R8 39/40) + `vis-diff` 100k `lech=0` vì chạm protocol dùng chung.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật
  QUEUE/DECISIONS/SPEC, **không** merge/push/tag, **không** mở nợ mới.
- **Không diff `vis-diff`** (0 đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài,
  không lặp 3× full gate, không clippy riêng (clippy nằm trong `gate --fast`).
- Ca tối thiểu + log nằm **ngoài repo** (`/home/ps/vistmp/st344a/repro25/...`,
  `/home/ps/vislogs/st344a-*.log`) theo R7 ⇒ không thêm tệp vào cây sản phẩm.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, 28,53 s | `/home/ps/vislogs/st344a-build.log`, sha `598fa36a…`; binary sha `decdc567…` |
| Repro 4 ca + ma trận 7 mức × 3 lần | body cap đúng; **header 65 537/70 000 lọt**; 90 000/200 000 chặn đúng; `https://` đi TLS; baseline đúng | `st344a-repro-25.log` sha `eaba3833…`, `st344a-repro-25-matrix.log` sha `9ab24b89…`, `st344a-repro-25-postgate.log` sha `35dc688b…` |
| Repro lặp với binary sau gate | byte-bằng logic, ổn định | binary sha `02d1feec…`; cùng log postgate |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T18:06:49Z→18:08:54Z) | `/home/ps/vislogs/st344a-gate-20261128T180649Z.log`, sha256 `6716ea4c212537bcfddbf8a55bb7f3145f6c9598f9a0d2f5243ff9da8a94c09f` |
| L0 nextest | **3956/3956 passed, 4 skipped**, 0 failed (`Summary [63.129s]`) | cùng log gate |
| Các bước check | `fmt OK`, `clippy OK`, `luật R1..R10 OK`, `DAG 5 tầng OK`, `DAG self-test OK`, `toolchain OK`, `release OK`, `self-test case âm OK`, `build OK`, `doc-examples OK`, `readme-examples 20/20 OK`, `report-check OK` | log gate |
| R8 | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 trước **và** sau gate; 0 tệp cấp 1 mới) | `VD-290` |
| `vis-diff` | **không chạy** (0 đổi mã) | `VD-289` |
| Cây làm việc | sạch trước/sau; `git status --short` rỗng; 0 tệp `crates/`, 0 fixture, 0 dòng mã sản phẩm | — |

Môi trường gate: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0`,
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st344a-gate` (đĩa).
Đĩa đầu/cuối **14 G → 11 G** (> ngưỡng dừng 5 G). `ST-309` vẫn `BLOCKED`, `VD-289` tiếp diễn.
