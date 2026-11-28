<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-330b — repro-first `#63`: `entry` chưa kiểm đuôi — **đúng thiết kế / đã chốt, không tái lập lỗi**

- **Nhánh** `plan/st330b`, worktree `/home/ps/viswt/st330b`, HEAD `2738ac7b`
  (`[ST-00] VD-320: chot Song 18 (dong 5 no, so 63/133) + VD-321 mo Song 19`; nền theo lệnh giao
  việc: `main` `5b3ab94f` = `[ST-00] QUEUE: them 4 hang ST-330a..d`, hậu duệ trực tiếp của HEAD
  này). **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md`
  (VD-279), **không** đổi dòng mã sản phẩm nào, **không** tạo test/không `.rs` cấp 1 mới
  (R8 giữ **39/40** — đếm lại `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'`
  = 39).
- **Lane**: journal + repro. `crates/vis-pkg/src/pkg/{manifest.rs,nguon.rs,goi.rs}`,
  `crates/vis-loader/src/{lock_meta.rs,modules/duong_dan.rs}` **không** bị đụng;
  `crates/vis-cli/tests/net_pkg_it/pkg.rs` giữ nguyên.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`, khớp
  `rust-toolchain.toml` — `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)`.
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st330b-tmp` (đĩa,
  không tmpfs). Đĩa đầu **24 G**, cuối **16 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** bằng `cargo build --jobs 2 -p vis-cli --bin vis`,
  `BUILD_EXIT=0` (`st330b-build.log`, sha256
  `3990c061097a5f51f599d4cdb0f327b34687e841f82f234ebdde1e5496d2b532`). Binary lúc repro:
  `target/debug/vis` sha256 `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`.
  Sau `gate --fast` binary build lại (cùng nguồn) thành
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`; repro lặp lại với binary
  cuối cho **kết quả y hệt** (§1 cuối).
- **Lưu ý về lệnh**: `vis run` **không có cờ `--entry`** (`crates/vis-cli/src/cli/run_cmd.rs`,
  `main.rs:190`); `--entry` chỉ thuộc `vis pkg add` (`vis-pkg/src/pkg/nguon.rs:73-80`). Vì `#63`
  nói về `entry` *có trong `files`*, repro dựng gói có `entry` là `.txt` rồi chạy `vis check` /
  `vis run` trên chương trình `use pkg.*` — đúng đường dẫn của finding.

## 1. Repro (ca tối thiểu, nằm ngoài repo tại `/home/ps/vislogs/st330b-repro/`)

Mọi ca ghi stdout + stderr + exit + sha binary tại
`/home/ps/vislogs/st330b-repro-20261128T142625Z.log` (sha256
`9166163e2cec410058fed0cfe4c4998ab48fb89c0e2bd5327a882bd9c6c0584a`).

| Ca | `entry` / hình thức | `vis pkg add` | `vis check` | `vis run` (interp) | `vis run --vm --no-cache` |
|---|---|---|---|---|---|
| A | manifest `entry: "src/main.txt"`, tệp `.txt` chứa Vis hợp lệ, có trong `files` | exit **0**, `vis.lock` ghi `entry:"src/main.txt"` | exit **0**, `ok 1 - app.vis` | exit **0**, stdout `42` | **byte y hệt**, stdout `42` |
| B | manifest **thiếu** `entry`, dùng `--entry src/main.txt` | exit **0**, lock ghi đúng entry `.txt` | exit **0**, `ok 1` | exit **0**, stdout `7` | — |
| C1 | `--entry ./src/main.vis` (`CurDir`) | exit **2**, `đường dẫn ... phải tương đối, không ../gốc` | — | — | — |
| C2 | `--entry ../main.vis` (`..`) | exit **2**, cùng thông điệp | — | — | — |
| C3 | `--entry src\main.vis` (`\`) | exit **2**, `đường dẫn ... không hợp lệ` | — | — | — |
| C4 | `--entry src/main.vis` (đối chứng chuẩn) | exit **0** | — | — | — |
| D | manifest `entry: "src/main.txt"` nhưng nội dung **không phải Vis** | exit **0** | exit **1**, TAP `not ok 1 - app.vis (pkg/bad/1.0.0/src/main.txt:3:6)` + `# VS0201 3:6 mong xuống dòng sau câu lệnh, thật \`is\`` | exit **2**, `pkg/bad/1.0.0/src/main.txt:3:6: error VS0201: ...` | **byte y hệt** interp (exit 2, cùng thông điệp) |

**Ca biên bổ sung** (`st330b-repro-edge-20261128T142702Z.log`, sha256
`b5e1192c5303a9c93977d9c05d7e68d9ac0115a2e34bfed5138eaaef5465281e`;
ca E1 chạy lại tại `st330b-repro-edge1fix-20261128T142716Z.log`, sha256
`62b41fdeeb99666f87c954a8812922bdf635c4ef85acad2d8f119beadeffde04`):

| Ca | Kết quả |
|---|---|
| E1 `entry: "src/main.txt"` **không có trong `files`** | `pkg add` exit **2**: `... manifest lỗi: ... \`entry\` \`src/main.txt\` không nằm trong \`files\`` |
| E2 `entry` có trong `files` nhưng **tệp không tồn tại** trên đĩa | `pkg add` exit **2**: `không thấy .../src/main.vis: No such file or directory` |
| E3 tệp `.txt` chứa **byte không UTF-8** | `pkg add` exit **2**: `tệp không phải UTF-8: invalid utf-8 sequence of 1 bytes from index 0` |
| E4 `vis run main.txt` trực tiếp (không qua gói) | exit **0**, stdout `123` — phần mở rộng không quyết định việc parse |

**Ổn định**: chạy lại A/B/D với binary sau gate
(`st330b-repro-postgate-20261128T143141Z.log`, sha256
`fc9f17c551467102396c6619773dce2351ab7ad1c374502f72e7bba3cba10972`) — A `42/42`, B `7/7`,
D `VS0201` exit `1/2/2`, **y hệt** bản đầu. Không treo, không panic; `check` và `run` cùng trỏ
đúng `pkg/bad/1.0.0/src/main.txt:3:6`; interp ≡ VM byte-equal.

**Kết luận repro**: **không tái lập lỗi**. Cả hai vế `#63` đều đã đúng thiết kế:
(1) `entry` **không bị ràng buộc đuôi `.vis`** — nhưng đây là chủ đích, không phải thiếu sót;
(2) "tồn tại đúng kiểu tệp" **đã được chặn tại đúng lớp** — path tương đối, có trong `files`,
tồn tại/UTF-8/SHA-256 lúc ingest, và diagnostic `VS0201` chính xác lúc dùng. Không có lệch
interp↔VM ⇒ **không sửa mã**.

## 2. Giải thích ngắn (đọc mã, không sửa)

- `crates/vis-loader/src/lock_meta.rs:63-79` — `kiem_path`: chỉ component `Normal`, từ chối
  rỗng/`\`/`..`/gốc. Đây là vế "chỉ kiểm đường dẫn tương đối" mà `#63` mô tả — ca C1–C3 chứng
  minh chặn đúng, exit 2.
- `crates/vis-pkg/src/pkg/manifest.rs:68-105` — `manifest_tu_gia_tri`: `entry` lấy từ manifest
  hoặc `--entry`, `kiem_path(&entry)?`, rồi bắt buộc `files` chứa đúng path (E1). `--entry` chỉ
  thay khi manifest thiếu `entry` (`:66-70`), khớp ca B.
- `crates/vis-pkg/src/pkg/nguon.rs:73-80` — cờ `--entry` đi qua `kiem_path` ngay lúc parse CLI.
- `crates/vis-loader/src/lock_meta.rs:15-36, 237-243` — khi ingest: nội dung chuẩn hoá (BOM, CRLF,
  đúng một LF cuối, bắt buộc UTF-8) rồi băm SHA-256; `entry` trong lock cũng `kiem_path`. E2/E3
  chứng minh tệp thiếu / non-UTF-8 bị từ chối trước khi ghi `.vis`.
- `crates/vis-loader/src/modules/duong_dan.rs:54-114` — `chon_tep_pkg`: lock có `entry` ⇒ dùng
  **đúng** nó (chỉ cần `co(e)` = có trong `files`); lock cũ ⇒ fallback quy ước `src/main.vis` →
  `main.vis` → tệp `.vis` đầu. Ứng viên module ở nhánh có module là `<m>.vis`, `src/<m>.vis`,
  `<m>.vish`, `src/<m>.vish` (`:86-98`) — **cả `.vis` lẫn `.vish` đều là đuôi hợp lệ**, nên "bắt
  buộc `.vis`" lại sẽ phá entry `.vish`. `doc_tep_goi` (`:117-164`) đọc, chuẩn hoá, kiểm SHA-256;
  nội dung sau đó parse như Vis source **bất kể phần mở rộng** (A/B/E4).
- `docs/SPEC.md:801-815` §8.2 chỉ quy định manifest khai `entry` + `files[{path,sha256}]`,
  **không** đặt yêu cầu đuôi; `agent/DECISIONS.md` VD-110 (`:843-848`) chốt mục đích của `entry`
  là *"lock lưu entry, bỏ quy ước dò tệp"* — không phải khoá đuôi. `docs/ViScript-thiet-ke.md`
  C.2 (`:1606-1637`) và mục hiện hành (`:1651`) cũng không yêu cầu `.vis`.
- Khi nội dung không phải Vis, lỗi `VS0201` được phát ở `use pkg.*` với đúng `tệp:dòng:cột`
  (`pkg/bad/1.0.0/src/main.txt:3:6`) qua cùng đường nạp cho interp và VM — không crash, không
  im lặng, không lệch engine (D). Đây là xử lý đúng, không phải lỗi cần vá.

Mọi thứ `#63` mô tả đã đúng tại nền này; không có lệch để vá, không có blast radius ⇒ **HOLD
không cần thiết**, không mở nợ mới.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st330b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2 | `3990c061097a5f51f599d4cdb0f327b34687e841f82f234ebdde1e5496d2b532` |
| Repro A–D (stdout/stderr/exit + sha binary) | A/B chạy `42`/`7`; C1–C3 exit 2; D `VS0201` đúng vị trí, interp ≡ VM | `9166163e2cec410058fed0cfe4c4998ab48fb89c0e2bd5327a882bd9c6c0584a` |
| Repro biên E1–E4 | E1/E2/E3 exit 2 đúng thông điệp; E4 exit 0 stdout `123` | `b5e1192c5303a9c93977d9c05d7e68d9ac0115a2e34bfed5138eaaef5465281e` · `62b41fdeeb99666f87c954a8812922bdf635c4ef85acad2d8f119beadeffde04` |
| Repro với binary sau gate | y hệt A `42` / B `7` / D `VS0201` exit `1/2/2` | `fc9f17c551467102396c6619773dce2351ab7ad1c374502f72e7bba3cba10972` |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955/3955 (4 skipped)**, `--- clippy: OK`, luật R1..R10 OK, DAG 5 tầng + self-test OK, doc-examples OK | `47dc6e05277236122891248a5b4511d94fcd0447e6be7d1777175778f30fd323` |

Clippy đã nằm trong `gate --fast` (`--- clippy: OK`) — không chạy riêng. **Không** chạy
`vis-diff`: lát không đổi dòng mã nào ở compiler/runtime/VM (điều kiện của lệnh không phát sinh);
repro chỉ dùng `vis check`/`vis run` làm quan sát, đã so byte interp ≡ VM trực tiếp ở §1.
`git status` sạch trước khi commit journal; R8 vẫn **39/40**, 0 tệp `.rs` cấp 1 mới, 0 dòng mã
sản phẩm đổi.

## 4. Đề xuất Agent 0

- Đóng nợ **`#63` dạng "đúng thiết kế / đã chốt"** trong `agent/SO-NO.md` (`SO-NO.md:150`): căn
  cứ §1 — entry `.txt` chạy được và interp ≡ VM(byte-equal) khi nội dung là Vis hợp lệ (A/B);
  path lạ (`./`, `..`, `\`) bị chặn exit 2 (C); entry không có trong `files` / tệp thiếu /
  non-UTF-8 bị chặn exit 2 (E1–E3); nội dung không phải Vis cho `VS0201` đúng
  `pkg/.../src/main.txt:3:6` ở cả `check` lẫn `run` (D). SPEC §8.2 và VD-110 không yêu cầu đuôi
  `.vis`; module resolution chấp nhận cả `.vish` ⇒ "bắt buộc `.vis`" là sai thiết kế. Vế "chưa
  kiểm đuôi" là đúng thiết kế; vế "tồn tại đúng kiểu tệp" đã chặn đúng tại lớp ingest/parse.
- Không tuyên bố gì về các nợ gói khác (`#31` thu hẹp, `#62` đã đóng, `#66`,…): lát này chỉ phủ
  `#63`.
- Không merge/push, không tag phát hành; VD-289 tiếp diễn. Không nợ mới từ lát này.
