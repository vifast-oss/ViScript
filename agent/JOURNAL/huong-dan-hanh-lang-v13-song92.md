<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hành lang Tự trị Dài hạn — Hoàn tất 100% Track `v1.3.0` (`ST-401d` + Sóng 92 `ST-402a..d`, `VD-464`, 2026-12-01)

> **Ủy quyền tự trị (`VD-464`)**: Người dùng và Agent 0 giao Agent 2 **hành lang tự trị 5 bước liên tục (`ST-401d` → `ST-402a` → `ST-402b` → `ST-402c` → `ST-402d`)** trên nhánh cách ly **`origin/track/v1.3`** để khép 100% phạm vi tính năng, kiểm thử, đóng gói `.vsix` và tài liệu của Track `v1.3.0` mà không cần dừng hỏi giữa các bước!
> - **Sóng 89 (`ST-399a..d`) = `DONE` 4/4**, **Sóng 90 (`ST-400a..d`) = `DONE` 4/4**, **Sóng 91 (`ST-401a`, `ST-401c`) = `DONE`**.
> - Sau khi hoàn tất đủ 5 commit + cổng xanh trên **`ps` (Linux) + WASI `400×2` + `psvn` (Windows `gate --fast` exit 0 trọn vẹn)**, DỪNG báo cáo tổng hợp cho A0 kiểm toán và đồng bộ `docs/SPEC.md`.

---

## 0. Luật Cứng & Tự bảo vệ Tài nguyên (Áp suốt Hành lang)

1. **NHÁNH DUY NHẤT: `track/v1.3`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.3 origin/track/v1.3
   git rev-parse --short HEAD
   ```
   - **CẤM TUYỆT ĐỐI** commit/push/merge lên `main` (`176926ba`) hoặc `track/v1.2` (`0f920703`). Mọi lần đẩy chỉ dùng `git push -u origin track/v1.3`.
2. **Quản trị đĩa chủ động (`AGENTS.md` §6)**: trước khi chạy cổng cuối (và nếu `df -h /` tụt xuống < 12 GB), dọn `/tmp/vis-*` và log cũ > 2 ngày trong `/home/ps/vislogs/` (**CẨN THẬN**: KHÔNG xoá các tệp baseline WASI mới tạo hoặc tái sinh nếu thiếu).
3. **5 task = 5 commit RIÊNG BIỆT** (`[ST-401d]`, `[ST-402a]`, `[ST-402b]`, `[ST-402c]`, `[ST-402d]`), thông điệp commit **tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3).
4. **Bất biến tuyệt đối**:
   - **0 phụ thuộc Cargo mới** (không sửa `Cargo.toml`/`Cargo.lock`).
   - **0 `unsafe`** (R2).
   - **R8 giữ nguyên 39/40**: CẤM tạo tệp `.rs` cấp 1 mới trong `tests/`; mọi test mới của hành lang này đặt vào `crates/vis-cli/tests/cli_it/v13_e2e.rs` (`#[path = "cli_it/v13_e2e.rs"] mod v13_e2e;` trong `cli_it.rs`) và `fmt_doc_v13.rs`.
   - **KHÔNG sửa** `docs/SPEC.md`, `agent/QUEUE.md`, `agent/SO-NO.md`, `agent/API-STD.txt`, `agent/API-CODES.txt`, `CHANGELOG.md`.
   - **Bảo toàn `BLOCK_COUNT = 31`**: trong `docs/MIGRATION-v1-to-v13.md`, dùng ` ```text ` / ` ```bash `, **TUYỆT ĐỐI KHÔNG** dùng khối ` ```vis `!
5. **Điểm tự kiểm sau mỗi commit**: sau từng commit trong 5 commit, chạy ngay `cargo test` cục bộ cho crate vừa sửa + `cargo clippy --workspace --all-targets -- -D warnings` (chỉ đi tiếp commit sau khi commit hiện tại 0 lỗi, 0 warning!).

---

## 1. Commit 1 — `ST-401d`: Vá CST `chu_ky_cmd` (`doc.rs`) & Gỡ chặn Windows `psvn` (`bin/vis-release`, `bin/vis-vscode-check`)

### 1.1 Vá `crates/vis-cli/src/cli/doc.rs` (`chu_ky_cmd`)
- **Lỗi A0 phát hiện ở `77453ecd`**: `chu_ky_cmd` tiếp tục đọc các dòng thụt lề sau `:` và chỉ dừng với một danh sách từ khoá (`let`/`var`/`print(`...), nên trên `cmd build():\n    echo "building"\n` nó nuốt nhầm câu lệnh thân `echo "building"` vào chữ ký!
- **Cách sửa chuẩn CST** (theo `crates/vis-syntax/src/parse/khai_bao.rs:157-175`, `NodeKind::CmdDecl` có các phần tử header kết thúc bằng `:` rồi đến con `Elem::Node(suite)` với `suite.kind == NodeKind::Suite`):
  - Tìm `suite_start = n.elems.iter().find_map(|e| match e { Elem::Node(c) if c.kind == NodeKind::Suite => Some(c.span.start), _ => None }).unwrap_or(n.span.end);`
  - Lấy `let header = text.get(n.span.start..suite_start).unwrap_or("");`
  - Gộp gọn các dòng không rỗng (`header.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")`) rồi qua `mot_dong(...)`.
  - Kết quả: giữ trọn chữ ký `cmd` cả 1 dòng lẫn đa dòng (nhiều tham số/cờ trước `:`), **TUYỆT ĐỐI KHÔNG BAO GIỜ** nuốt 1 ký tự nào của thân `Suite`!
- Thêm test hồi quy trong `crates/vis-cli/tests/cli_it/fmt_doc_v13.rs`: `doc_cmd_khong_nuot_than_lenh` (kiểm `cmd build(--release: bool = false):\n    echo "hello"\n` ⇒ chữ ký chứa `cmd build(--release: bool = false):` và **KHÔNG** chứa `echo`).

### 1.2 Vá `bin/vis-release` (`vis_release_canon`) & `bin/vis-vscode-check` cho Windows/MINGW `psvn`
- **Nguyên nhân `psvn` lỗi `release: FAIL` ở báo cáo Sóng 91**: trên `psvn`, `python3` không có trong PATH (chỉ có `python` hoặc `py` hoặc MSYS2 `realpath`), nên `vis_release_canon` giữ nguyên đường dẫn tương đối (`./staging...`) rồi bị guard `case "$out_abs" in /*)` từ chối!
- **Sửa `bin/vis-release` (`vis_release_canon`, dòng 98–115)**:
  - Dò trình thông dịch Python theo thứ tự `python3`, `python`, `py -3`; nếu có thì dùng `os.path.realpath(sys.argv[1])`.
  - Nếu không có Python: thử `realpath -m "$1"` (có sẵn trên MSYS2/Linux); nếu vẫn không có và `[ -d "$1" ]` ⇒ `(cd "$1" && pwd -P)`; nếu là đường dẫn chưa tồn tại nhưng cha tồn tại (`[ -d "$(dirname "$1")" ]`) ⇒ `"$(cd "$(dirname "$1")" && pwd -P)/$(basename "$1")"`.
  - Giữ nguyên bước chuẩn hoá drive `C:\...` / `C:/...` → `/c/...` và giữ nguyên toàn bộ guard bảo vệ gốc repo / `$HOME` / `/`.
- **Sửa `bin/vis-vscode-check`**: dò `PYTHON` theo thứ tự `python3.12 python3.11 python3 python` (cùng mẫu `bin/vis-dag-check`) thay vì hardcode `python3`, để chạy được cả trên `psvn` Windows!
- Tự kiểm ngay: `./test/release/run.sh` và `./bin/vis-vscode-check` PASS trên `ps`.

**Commit 1**: `[ST-401d] vá trích chữ ký cmd theo CST Suite trong vis doc và bổ sung fallback canonical hoá trên Windows cho vis-release và vis-vscode-check`

---

## 2. Commit 2 — `ST-402a`: `ADR-010` — Bộ Tư vấn Di trú `vis check --v2-compat`

### Tệp tạo/sửa
1. Tạo `crates/vis-cli/src/cli/v2_compat.rs` (SPDX header, < 200 dòng):
   - `pub(crate) struct CanhBaoV2 { pub file: String, pub line: u32, pub col: u32, pub rule: &'static str, pub message: String }`
   - `pub(crate) fn quet_nguon(file: &str, text: &str, mode: vis_syntax::Mode) -> Vec<CanhBaoV2>`:
     - Dùng `vis_syntax::lex(text, mode)` (bỏ qua `Comment`/`DocComment`/`Str`/`RawStr` — không regex thô!).
     - Cài đủ 4 quy tắc của `ADR-010` §2.1:
       1. `V2-CAPS`: kiểm xem tệp có token `cap` đứng trước `[` hay không; nếu **không**, và gặp `use std.{fs|net|http|sqlite}` hoặc `extern cmd`, phát đúng 1 cảnh báo `V2-CAPS` tại vị trí đầu tiên.
       2. `V2-CHAN0`: gặp `Ident("chan")` + `Punct("(")` + `Int("0")` + `Punct(")")` ⇒ phát `V2-CHAN0`.
       3. `V2-ERRSPAN`: gặp `Punct(".")` + `Ident("span")` ⇒ phát `V2-ERRSPAN`.
       4. `V2-SET`: gặp `(Ident("set") | Kw("set"))` + `Punct("{")` ⇒ phát `V2-SET`.
     - Tính `(line, col)` 1-based chính xác từ byte offset trên `lexed.text`, sắp theo `(line, col, rule)`.
2. Sửa `crates/vis-cli/src/cli/check.rs` & `crates/vis-cli/src/main.rs`:
   - Thêm `mod v2_compat;` (hoặc khai trong `cli/mod.rs` tùy cấu trúc hiện có — kiểm tra `crates/vis-cli/src/cli/mod.rs`!).
   - Thêm cờ `--v2-compat` vào `run_check`, `run_check_stdin`, `run_check_json` và `usage_check()`.
   - Khi `!v2_compat`: 0 đổi byte nào!
   - Khi `v2_compat`:
     - Đường TAP / `--stdin` TAP: in `[v2-compat] {file}:{line}:{col} {rule}: {message}` ra `stderr`, giữ TAP stdout và exit code (`0` nếu sạch `1.x`).
     - Đường `--json` / `--stdin --json`: nối `"v2_compat":[...]` vào cuối JSON object (trước `}`), giữ `stderr` rỗng và exit code không đổi.
3. Tạo `crates/vis-cli/tests/cli_it/v13_e2e.rs` và đăng ký `#[path = "cli_it/v13_e2e.rs"] mod v13_e2e;` trong `crates/vis-cli/tests/cli_it.rs` (R8 = 39/40):
   - Thêm ≥ 3 ca cho `--v2-compat` (TAP `stderr` + exit `0`, `--json` có `"v2_compat"` + `stderr` rỗng, `--stdin --v2-compat`, và khẳng định không truyền `--v2-compat` thì không có `"v2_compat"` và không in `[v2-compat]`).

**Commit 2**: `[ST-402a] thêm cờ opt-in vis check --v2-compat tư vấn di trú sang v2.0.0 (ADR-010)`

---

## 3. Commit 3 — `ST-402b`: `ADR-010` — Dogfooding E2E Dự án Đa Module Toàn diện (`v1.1 + v1.2 + v1.3`)

### Tệp sửa
- Mở rộng `crates/vis-cli/tests/cli_it/v13_e2e.rs` thêm ≥ 2 ca E2E liên chuỗi quy mô dự án thật (tất cả chạy bằng `env!("CARGO_BIN_EXE_vis")`, dọn thư mục tạm sạch sau test):
  1. `dogfood_du_an_da_module_v13_toan_chuoi`:
     - Tạo dự án 3 tệp:
       - `lib/auth.vis`: `use std.crypto`, `## Ký thông điệp\npub fn ky(khoa: str, msg: str) -> str:` (dùng `crypto.hmac_sha256`), `pub fn khop(a: str, b: str) -> bool:` (dùng `crypto.ct_eq`), `fn bi_mat() -> int:` (nội bộ).
       - `lib/clock.vis`: `use std.time`, `## Định dạng mốc UTC\npub fn moc_chuan() -> str:` (dùng `time.from_utc` + `time.format_utc` + `time.parse_utc`).
       - `main.vis`: `use ./lib/auth`, `use ./lib/clock`, `## Ký payload\ncmd sign(--msg: str = "hi"):` + `fn main():` gọi cả `ky`, `khop`, `moc_chuan` và in kết quả (cố tình để khoảng trắng lộn xộn `let  m  =  moc_chuan()` trước bước fmt).
     - Chạy nối tiếp trên chính dự án đó:
       1. `vis fmt --normalize-space --check main.vis` ⇒ exit `1` → `vis fmt --normalize-space --write main.vis` ⇒ exit `0` → `--check` lại ⇒ exit `0`.
       2. `vis doc <dir> --public-only` ⇒ exit `0`, chứa `Mục lục`, `pub fn ky`, `pub fn moc_chuan`, `cmd sign`, liên kết `./lib/auth` & `./lib/clock`, **KHÔNG** lộ `bi_mat`.
       3. `vis doc <dir> --format json --public-only` ⇒ exit `0`, chứa `"files"`, `"uses"`, `"./lib/auth"`.
       4. `vis check --v2-compat main.vis` ⇒ exit `0`.
       5. `vis run main.vis` và `vis run --vm main.vis` ⇒ exit `0`, stdout **byte-identical** và khớp đúng HMAC + `"2026-12-01T00:00:00.000Z"`.
  2. `dogfood_lsp_tren_du_an_v13`:
     - Mở phiên `vis lsp --stdio` trên dự án 2 tệp trên, kiểm `textDocument/references` cho `ky` tìm thấy cả `lib/auth.vis` và `main.vis`, và `textDocument/rename` đổi `ky` → `ky_moi` trả `changes` chứa cả 2 URI!

**Commit 3**: `[ST-402b] bổ sung kịch bản dogfooding E2E dự án đa module nối liền toàn bộ tính năng Track v1.3.0 (ADR-010)`

---

## 4. Commit 4 — `ST-402c`: `ADR-010` — Script Đóng gói `.vsix` Ngoại tuyến Tái lập (`bin/vis-vscode-pack`)

### Tệp tạo/sửa
1. Tạo `bin/vis-vscode-pack` (`#!/usr/bin/env bash`, `# SPDX-License-Identifier: MIT OR Apache-2.0`, `chmod +x`):
   - Dò `PYTHON` (`python3.12 python3.11 python3 python`).
   - Hỗ trợ `--out <path.vsix>`, `--verify`, `-h|--help`.
   - Bước 1: chạy `"$root/bin/vis-vscode-check"` (lỗi ⇒ thoát `2`).
   - Bước 2: dùng Python stdlib `zipfile` + `hashlib` + `xml.sax.saxutils` tạo gói `.vsix` chuẩn OPC với:
     - Timestamp cố định `(1980, 1, 1, 0, 0, 0)`, `compress_type = zipfile.ZIP_DEFLATED`, `external_attr = 0o644 << 16`, thứ tự file sắp theo đường dẫn POSIX `/` tăng dần.
     - 3 phần bắt buộc: `[Content_Types].xml`, `extension.vsixmanifest` (tạo từ `package.json`: `name`, `version`, `publisher`, `displayName`, `description`), và toàn bộ tệp dưới `editors/vscode/` gắn tiền tố `extension/` (bỏ qua `.DS_Store` hay tệp rác nếu có).
   - Bước 3: nếu có `--verify`, mở lại tệp `.vsix` bằng `zipfile.ZipFile`, kiểm đủ các entry bắt buộc + JSON parse hợp lệ cho `extension/package.json` & `extension/syntaxes/viscript.tmLanguage.json`.
   - In `vis-vscode-pack: OK <out> sha256=<hex>` và thoát `0`.
2. Thêm ca test `vscode_pack_tai_lap_sha256` trong `crates/vis-cli/tests/cli_it/v13_e2e.rs` (gọi `bash bin/vis-vscode-pack --out <tmp1.vsix> --verify` và lần 2 vào `<tmp2.vsix>`, khẳng định exit `0` và **nội dung/SHA-256 2 tệp `.vsix` giống hệt từng byte**; dùng `#[cfg(unix)]` hoặc chạy qua `sh`/`bash` an toàn trên Windows MINGW — trên Windows nếu không có `bash` trong `PATH` thì bỏ qua sạch thay vì flake, hoặc kiểm `shutil`/Python).

**Commit 4**: `[ST-402c] thêm script đóng gói .vsix ngoại tuyến tái lập bin/vis-vscode-pack và kiểm thử SHA-256 (ADR-010)`

---

## 5. Commit 5 — `ST-402d`: Tài liệu Nâng cấp `docs/MIGRATION-v1-to-v13.md` & Cập nhật `docs/README.md`

### Tệp tạo/sửa
1. Tạo `docs/MIGRATION-v1-to-v13.md` (`<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->`, **TUYỆT ĐỐI KHÔNG dùng khối ` ```vis `** — chỉ dùng ` ```text ` / ` ```bash ` để giữ `BLOCK_COUNT = 31`!):
   - Tóm lược đầy đủ, thực tế, khớp 100% mã nguồn:
     - Cam kết SemVer `1.x` additive-only (`v1.0 → v1.1 → v1.2 → v1.3`, 0 breaking change).
     - `v1.1.0`: `#31` `vis.lock` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps`.
     - `v1.2.0`: HTTP `gzip` & async keep-alive (`#83`), Landlock `ABI::V5` (`#127`), `--strict-caps` trên `--sandbox-check`/`--dry`/`vis test` (`#43`/`#120`), `--audit-caps` (`#33` pha 1), cache `source_hash` (`#114`), `yanked` + `vis pkg tree`/`verify` (`#118`).
     - `v1.3.0`: LSP v2 (`references`/`rename` scope+workspace, `quickfix` `use std.*`), `std.time` UTC + `std.crypto` (`API-STD` `167 → 176`), `vis fmt --normalize-space`, `vis doc <dir>`/`--public-only`/`cmd`, `vis check --v2-compat`, `bin/vis-vscode-check` & `bin/vis-vscode-pack`.
     - Hướng dẫn chuẩn bị nâng lên `v2.0.0` (chạy `vis check --v2-compat` + `vis run --audit-caps`).
2. Thêm 1 dòng vào bảng `docs/README.md` trỏ tới `MIGRATION-v1-to-v13.md`.

**Commit 5**: `[ST-402d] biên soạn tài liệu nâng cấp docs/MIGRATION-v1-to-v13.md và cập nhật chỉ mục docs/README.md (ADR-010)`

---

## 6. Cổng Nghiệm thu Cuối Hành lang (BẮT BUỘC XANH 100% TRÊN `ps` + WASI + `psvn` WINDOWS)

Chạy tuần tự sau khi hoàn tất đủ 5 commit trên **`track/v1.3`**:
1. `df -h /` (đảm bảo ≥ 12 GB trống; dọn `/tmp/vis-*` nếu cần trước khi chạy cổng)
2. `cargo build -p vis-cli --bins`
3. `./test/release/run.sh` (PASS)
4. `./bin/vis-vscode-check` và `./bin/vis-vscode-pack --out /tmp/vis-v13-check.vsix --verify && rm -f /tmp/vis-v13-check.vsix` (PASS)
5. `cargo test -p vis-fmt` & `cargo test -p vis-lsp -- --nocapture` (`lsp_v2` 11/11)
6. `cargo test -p vis-conformance --test lib_api_it` (`api_dong_bang` 176, `host_parity` 69/69)
7. `cargo test -p vis-cli --test cli_it stdlib_v13 && cargo test -p vis-cli --test cli_it fmt_doc_v13 && cargo test -p vis-cli --test cli_it v13_e2e`
8. **`./vis-dev gate --fast`** (PASS trọn vẹn, gồm `doc-examples` `BLOCK_COUNT = 31` + `rules` R1..R10 R8 = `39/40` + L0!)
9. `./bin/vis-targets --wasm` (`vis-wasm-sem 390/390`, `suite 28/28`, `conformance 400×2`)
10. `./test/csv-join-smoke.sh` (`22/22`)
11. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
12. `cargo clippy --workspace --all-targets -- -D warnings`
13. `./bin/vis-dag-check && ./vis-dev rules`
14. Đẩy **CHỈ lên `origin/track/v1.3`** và xác nhận:
    ```bash
    git push -u origin track/v1.3
    git rev-parse --short origin/main origin/track/v1.2 origin/track/v1.3
    ```
    (`origin/main == 176926ba` và `origin/track/v1.2 == 0f920703` nguyên vẹn!)
15. **Kiểm chứng chéo Windows trên `psvn` (BẮT BUỘC `gate --fast` EXIT `0` TRỌN VẸN nhờ vá `ST-401d`!)**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.3`.
    - Chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st402-psvn-gate.log -- ./vis-dev gate --fast` (xác nhận `.exit == 0`, KỂ CẢ `release`!).
    - Chạy riêng `cargo test -p vis-lsp`, `cargo test -p vis-cli --test cli_it stdlib_v13`, `cargo test -p vis-cli --test cli_it fmt_doc_v13`, `cargo test -p vis-cli --test cli_it v13_e2e` trên `psvn`.
    - **Restore `psvn` về đúng `0dc9207a` (`DIRTY=0`)**.

Hoàn tất toàn bộ 5 commit + 15 bước cổng thì báo cáo tổng hợp cho A0 (5 SHA commit + bảng bằng chứng `ps`/WASI/`psvn` + `df -h /`), rồi **DỪNG trình A0 kiểm toán & đồng bộ `docs/SPEC.md` khép trọn Track `v1.3.0`!**
