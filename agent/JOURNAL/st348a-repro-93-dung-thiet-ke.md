<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-348a — Repro-first `#93`: `HEAD` + 302 — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st348a`, worktree `/home/ps/viswt/st348a`, HEAD
  `703e2f43a8e26fe234764524cf1077edb72c0953` (`[ST-00] VD-356: chot Song 36 … + VD-357 mo Song 37`).
  Nền giao `main` `5aa4eff49425c7aeda48c17db74a918fb7c9de02` (`[ST-00] QUEUE: them 4 hang
  ST-348a..d (VD-357)`); HEAD là **tổ tiên trực tiếp** của nền, `git merge-base main HEAD` = HEAD,
  **0 dòng mã đổi** giữa nền và HEAD. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane** (R7 — mọi nguồn/driver/log nằm **ngoài repo**): build/gate `TMPDIR`
  `/home/ps/vistmp/st348a/{build-tmp,gate-tmp}` (đĩa, không tmpfs); driver + `.vis`
  `/home/ps/vistmp/st348a/repro93/`; log `/home/ps/vislogs/st348a-{build,repro-93*,gate-*}`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng
  `agent/SO-NO.md` (`#93` giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật
  `agent/DECISIONS.md`/`QUEUE.md`/SPEC, **không** diff.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` lấy từ
  `/home/ps/.cargo/bin` (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `RUSTUP_TOOLCHAIN=1.100.0`, `cargo … --offline`.
  Đĩa **16 G → 9,6 G** sau build + 2× repro + test h2 + gate (**> ngưỡng dừng 5 G**).

## 1. Repro (binary debug dựng trong worktree)

`cargo build --jobs 2 -p vis-cli --bin vis --offline` → `BUILD_EXIT=0` (26,48 s; log
`/home/ps/vislogs/st348a-build.log`, sha256
`317953cd4cb4d131de2161014dfb7a09e811aad27cc853d3d5f493e635f90f6f`). Binary
`/home/ps/viswt/st348a/target/debug/vis`, sha256 trước gate
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** (trùng hệt baseline
ST-347b ⇒ cùng nguồn, build tái lập được). Driver Python
`/home/ps/vistmp/st348a/repro93/driver.py` dựng **server loopback thật** (mỗi kết nối một luồng,
ghi lại byte request thô), gọi `std.http.head(...)` qua `vis run` và `vis run --vm --no-cache`,
ghi stdout/stderr/exit/thời gian + sha binary vào log.

| Ca | Thiết lập server | Quan sát (interp ≡ VM) | Kết luận |
|---|---|---|---|
| **A — 302 + `Location`** | `127.0.0.1:Pa` trả `302`, `X-Mark: redir`, `Location: http://127.0.0.1:Pb/b`, `Content-Length: 2000`; **giữ thân giả 1,5 s** rồi đóng. `Pb` trả `200` + `X-Mark: target` + thân `REACH`. | stdout `302\nredir\nhttp://127.0.0.1:Pb/b\n`; exit 0; stderr rỗng; **4,6 ms** (dù server giữ thân 1,5 s). Server 302 nhận **1** request `HEAD /a`; server đích nhận **0** request. Đối chứng: cùng URL bằng `http.get` ⇒ `REACH\n` (theo redirect tới `Pb`). | **Không theo redirect**, **không đọc thân**, trả nguyên `302` + `Location` — đúng văn bản nợ. |
| **B — keep-alive 2 lần HEAD** | `Pc` trả `204`, `X-Lan: <thứ tự request>`, `Connection: keep-alive`, **không gửi thân**, giữ kết nối mở. Script gọi `http.head` **2 lần** cùng URL. | stdout `204\n1\n204\n2\n`; exit 0; stderr rỗng; **1 kết nối / 2 request** `HEAD /x HTTP/1.1` (cả hai engine). | `HEAD` **đã tái dùng kết nối** — vế "chưa keep-alive" đã hết hạn. |
| **C — cleartext / HTTP2** | `Pd` ghi byte request đầu tiên của `http.head("http://127.0.0.1:Pd/h2")`. | stdout `200\nproto\n`; request line `HEAD /h2 HTTP/1.1` (cả hai engine). | Trên `http://` (không TLS) dùng HTTP/1.1 — **đúng thiết kế**: HTTP/2 đi qua ALPN trên `https://`. |

Log chính: `/home/ps/vislogs/st348a-repro-93.log` (sha256
`e595670a6d81133217484f5cedbb1c0243d89f1e7e0a2119fc3d0b9a94fd0c64`), thô
`/home/ps/vislogs/st348a-repro-93-raw.log` (sha256
`f2b73cb3fc43831dbc194cf9f3c673c7a6a596c27bacd6432c241614a8a956cf`), driver
`/home/ps/vislogs/st348a-repro-93-driver.out`.

**Vế HTTP/2 HEAD — bằng chứng chạy thật**: `cargo test -p vis-host-native --test http2_it
--features http2 h2_get_va_head --offline` → `H2_TEST_EXIT=0`, `vs3_http2::h2_get_va_head ... ok`
(**1 passed, 0 failed**, server h2/TLS thật trong test), log
`/home/ps/vislogs/st348a-repro-93-h2.log` sha256
`1fbee3e7d27d40c0b4ff49f91e711dc4adf5fb7037cdc6ba9db5fdfb0cad7ebf`. (Lần đầu quên
`--features http2` ⇒ `exit 101` "requires the features: http2", đã chạy lại đúng; không đổi mã.)

**Ổn định sau gate**: chạy lại đủ 3 ca × 2 engine với binary sau gate sha
**`eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4`** (khác sha trước gate chỉ
vì `vis-dev` build `--workspace`, cùng nguồn) ⇒ stdout/exit/đếm kết nối **byte-bằng logic 6/6**
(`/home/ps/vislogs/st348a-repro-93-postgate.log` sha
`aa3e36727b86bd0abf6f1882c7ea538417f3570461c12355c9a515d732d02d3f`, thô
`10d9df8d3c80025ecc3c2ee483f99bed37c47d11d529d0feebc900fbdc6c0cf6`).

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#93` (`agent/SO-NO.md:180`, nguồn `R19 §5`, còn `mở`) gồm **hai vế**, cả hai đều không còn là gap:

1. **"Không theo redirect, trả 302 + Location, không đọc thân (đã chọn, ghi tài liệu)"** — là
   **hành vi được chọn và khoá bằng test**, không phải thiếu tính năng. `R19 §3b`
   (`agent/reports/R19-viscript.md:68`) ghi rõ *"`HEAD` + 302 ⇒ **302 + Location**, không theo"*;
   `R19 §5` (`:98`) ghi *"đã chọn, ghi tài liệu"*. Mã `crates/vis-http/src/client.rs:343` chốt
   *"`http.head` — một request, không đọc thân, không theo redirect"* (trong khi `http_get`
   ở `:217` mới là đường có redirect); hợp đồng `agent/HOST-BAO-DAM.md:252` lặp lại
   *"gửi `HEAD`, **không đọc thân** dù server gửi `Content-Length`/chunked"*. Test
   `crates/vis-cli/tests/net_pkg_it/http.rs:730` (`http_head_khong_theo_redirect`) kỳ vọng đúng
   `302\n/b\n` (`:744`) và `:699` (`http_head_khong_doc_than`) kỳ vọng 2 lần <1,2 s bất chấp thân
   giả. Repro ca A khớp từng chi tiết: **4,6 ms** so với 1,5 s giữ thân, server đích 0 request.
   Tự làm HEAD theo redirect là **đổi thiết kế đã chốt**, nằm ngoài thẩm quyền Builder.
2. **"Chưa `HEAD` keep-alive/HTTP2"** — **đã hết hạn**. `VD-282/ST-294` (ghi ở
   `agent/SO-NO.md:108`, mục `#21` đã `mở → đóng`) đưa TLS + keep-alive `8/8` + HTTP/2 `33/33`;
   `docs/ViScript-thiet-ke.md:1650` liệt kê keep-alive HTTP/1.1 và HTTP/2 default-on. Mã
   `client.rs:347` ghi *"dùng pool như GET; kết nối idle chết được thử lại một lần"*,
   `:332` chỉ tái dùng khi không có byte thân lọt sau header, và `:373` gọi `http2_get(..., "HEAD", ...)`
   trên `https`. Repro ca B cho **1 kết nối / 2 HEAD** (đúng test
   `crates/vis-host-native/tests/net_it.rs:217` `head_hai_lan_cung_mot_ket_noi`); test h2
   `crates/vis-host-native/tests/http2_it/vs3_http2.rs:406` (`h2_get_va_head`) chạy xanh ở §1.
   Ca C (`HEAD /h2 HTTP/1.1` trên `http://`) không mâu thuẫn: ALPN/h2 chỉ có trên TLS.

Blast radius của lát này = **0** (không đổi mã, không đụng sổ nợ/fixture/API/SPEC; gate xanh) ⇒
**không** vào diện DỪNG HOLD; cũng không có gap cần A0 vá gấp. Theo lệnh giao, Builder **giữ `#93`
nguyên trạng `mở`** và chỉ đề xuất A0 đóng.

**Caveat khi A0 đóng** (ghi để không tái tranh cãi): chỉ đóng dạng **"đúng thiết kế / hết hạn"**,
**không** viết "đã sửa HEAD redirect" (không có sửa mã); HTTP/2 HEAD chỉ trên `https://` + ALPN,
trên `http://` vẫn HTTP/1.1; keep-alive là pool **trong một lần chạy `vis`**, không qua process
(`HOST-BAO-DAM.md:243`); server gửi thân thừa sau header làm mất tái dùng kết nối
(`client.rs:332`) — là hệ quả cố ý để tránh lệch frame.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, `vis-host-linux/**`, **không** đụng
  `agent/SO-NO.md` / `DECISIONS.md` / `QUEUE.md` / SPEC, **không** merge/push/tag.
- **Không diff `vis-diff`** (0 đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài,
  không lặp 3× full gate.
- Nguồn/driver/log repro + log nằm **ngoài repo** theo R7 ⇒ không thêm tệp vào cây; R8 giữ
  **39/40** trước và sau gate. (`/home/ps/vistmp/st348a` bị dọn bởi job vệ sinh ngoài sau khi chạy
  xong; log tại `/home/ps/vislogs/` vẫn đầy đủ.)

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2, TMPDIR đĩa, 26,48 s | `/home/ps/vislogs/st348a-build.log`, sha `317953cd…`; binary `9793fe48…` |
| Repro 3 ca × 2 engine + sha binary | A `302/redir/Location`, 4,6 ms, server đích 0 request · B `204/1/204/2`, 1 kết nối/2 request · C `HEAD /h2 HTTP/1.1` | `/home/ps/vislogs/st348a-repro-93.log` sha `e595670a…` |
| Repro lặp sau gate | byte-bằng logic **6/6** | `/home/ps/vislogs/st348a-repro-93-postgate.log` sha `aa3e3672…`; binary `eec80e2e…` |
| Test HTTP/2 HEAD | `H2_TEST_EXIT=0`, `1 passed; 0 failed` | `/home/ps/vislogs/st348a-repro-93-h2.log` sha `1fbee3e7…` |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T19:07:38Z→19:11:30Z) | `/home/ps/vislogs/st348a-gate-20261128T190738Z.log`, sha256 `912c82c4978e2dd90846031d117e5289bc1f7e65145bb0d6a3b095808649e67b` |
| L0 nextest | **3965/3965 passed, 4 skipped**, 0 failed (`Summary [106.160s]`) | cùng log gate; `fmt/clippy/luật R1..R10/DAG 5 tầng + self-test/build/doc-examples/readme-examples` đều **OK** |
| Báo cáo | `report-check: PASS (37 báo cáo, 488 hàng QUEUE phủ đủ)` | cùng log gate |
| R8 (VD-290) | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = **39** trước và sau; `vis-cli/tests` cấp 1 = **8 ≤ 15**) | `VD-290` |
| `vis-diff` | **không chạy** — 0 đổi mã | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước gate; sau gate chỉ thêm journal này; 0 tệp `crates/`, 0 fixture, 0 dòng mã sản phẩm | — |

Môi trường cổng: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` (cargo/rustc 1.100.0),
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
`TMPDIR=/home/ps/vistmp/st348a/gate-tmp` (đĩa). Đĩa đầu/cuối **16 G → 9,6 G** (> 5 G).
`ST-309` vẫn `BLOCKED`, **không** tag phát hành.

## 5. Đề xuất A0 (không tự áp)

Đóng `#93` dạng **"đúng thiết kế / hết hạn"**. Gợi ý dòng thay thế trong `SO-NO.md` §4:

> …đúng thiết kế / hết hạn — vế "HEAD không theo redirect" là lựa chọn đã chốt từ
> `R19 §3b/§5` (`client.rs:343`, `HOST-BAO-DAM.md:252`, test `http_head_khong_theo_redirect`
> `http.rs:730` kỳ vọng `302\n/b\n`), repro ST-348a (binary `9793fe48…`/`eec80e2e…`, log
> `st348a-repro-93{,-postgate}.log`) cho `302`/`Location`, **4,6 ms** dù server giữ thân 1,5 s,
> server đích 0 request, interp≡VM; vế "chưa HEAD keep-alive/HTTP2" hết hạn từ `VD-282/ST-294`
> (`#21` đã đóng): keep-alive **1 kết nối/2 HEAD** (test `net_it.rs:217`), h2 HEAD test
> `vs3_http2.rs:406` xanh `1/1`, `client.rs:373` gọi `http2_get(..., "HEAD", ...)`; `http://`
> vẫn HTTP/1.1 vì h2 cần TLS/ALPN. Gate `3965/3965`, 4 skip, R8 39/40, 0 dòng mã đổi,
> không nợ mới. **Không** tuyên bố đã sửa HEAD redirect.
