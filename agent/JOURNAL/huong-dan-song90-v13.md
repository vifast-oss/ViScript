<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Chi tiết — Vá Kiểm toán Sóng 89 (`ST-399d`) & Sóng 90 (`ST-400a..c`, `ADR-008`) trên `track/v1.3` (`VD-462`, 2026-12-01)

> **Bối cảnh**: A0 đã kiểm toán từng dòng 3 commit Sóng 89 (`8272685f..a2fe89e7`) trên `origin/track/v1.3` (174/174 test `vis-lsp` xanh cả `ps` + `psvn`, giữ nguyên `origin/main = 176926ba` và `origin/track/v1.2 = 0f920703`), bắt được **4 lỗi kỹ thuật thật (L1..L4)** cần vá ở **`ST-399d`** để khép trọn Sóng 89 (`4/4 DONE`). Đồng thời A0 ký **`ACCEPTED`** [`ADR-008`](../../docs/adr/ADR-008-stdlib-v13-time-crypto.md) mở ngay **Sóng 90 (`ST-400a..c`)** — thêm đích danh **9 hàm `std.*` thuần cộng** (`167 → 176`, `std.time` UTC + `std.crypto`, **0 phụ thuộc Cargo bên ngoài mới**, **0 `unsafe`**, chạy giống hệt trên Linux/Windows/macOS/WASI).

---

## 0. Luật Cứng Bắt buộc

1. **NHÁNH DUY NHẤT: `track/v1.3`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.3 origin/track/v1.3
   git rev-parse --short HEAD
   ```
   **CẤM TUYỆT ĐỐI** commit/push/merge lên `main` (`176926ba`) hoặc `track/v1.2` (`0f920703`). Mọi lần đẩy chỉ dùng `git push -u origin track/v1.3`.
2. **4 task = 4 commit RIÊNG BIỆT** (`[ST-399d]`, `[ST-400a]`, `[ST-400b]`, `[ST-400c]`), thông điệp commit **tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3).
3. **0 phụ thuộc Cargo bên ngoài mới**: chỉ thêm `sha2 = { workspace = true }` (đã ghim sẵn trong `Cargo.lock` và `vis-host-wasm/Cargo.lock`) vào `crates/vis-runtime/Cargo.toml`.
4. **0 `unsafe`**, **R8 giữ nguyên 39/40** (CẤM tạo tệp `.rs` cấp 1 mới trong `tests/`; test mới đặt trong `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` và `crates/vis-cli/tests/cli_it/stdlib_v13.rs` khai `#[path]` trong `cli_it.rs`).
5. **KHÔNG sửa** `docs/SPEC.md` / `agent/QUEUE.md` / `agent/SO-NO.md` / `CHANGELOG.md` (chỉ tái sinh `agent/API-STD.txt` ở `ST-400c` đúng theo `VD-462` / `ADR-008`).

---

## 1. Commit 1 — `ST-399d`: Vá 4 Lỗi Kiểm toán Sóng 89 (`L1..L4`)

### L1 — `crates/vis-lsp/src/features/code_action.rs`: targeted zero-width insert + hỗ trợ tệp chưa lưu/cache hit + dùng `vis_hir::stdlib::MODULES`
1. **Bỏ danh sách `STD_MODULES` cứng**, dùng thẳng `vis_hir::stdlib::MODULES` (nguồn duy nhất từ `vis-hir` — tự động nhận thêm `"crypto"` ở Sóng 90!).
2. **Sửa `quickfix_use_std` thành chèn đúng 1 dòng tại chỗ (`range: dong_chen:0..dong_chen:0`), KHÔNG thay toàn bộ tệp (`0:0..EOF`)**:
   - Viết helper `vi_tri_chen_use(text: &str) -> (u32, u32, bool)`:
     - Duyệt `text.split_inclusive('\n')`: đếm `dong: u32` cho mọi dòng đầu tệp có `line.trim_start_matches([' ', '\t']).starts_with('#')` (như `# SPDX-License-Identifier: ...`).
     - Nếu tệp **chỉ gồm** các dòng `#` và dòng cuối không có `\n` ⇒ trả `(dong_cuoi, col_cuoi_utf16, true)` để chèn `"\nuse std.{module}\n"`.
     - Ngược lại ⇒ trả `(dong, 0, false)` với `range = { start: {line: dong, character: 0}, end: {line: dong, character: 0} }` và `newText = format!("use std.{module}\n")`.
3. **Bổ sung nguồn HIR để `quickfix` hoạt động cả trên tệp chưa lưu (virtual URI không có trên đĩa) lẫn nhánh cache-hit của `phan_tich_module`**:
   - Ngoài quét `kq.ds` + `ctx_diags` tìm `VS0301` có `` `std.{module}` `` (hoặc `std.{module}`), khi `!matches!(mode, Mode::Command)` quét thêm `kq.hir`:
     - Duyệt đệ quy biểu thức trong mọi `HItem::Fn`/`Trait`/`Impl` (và `kq.hir.stmts` nếu có) tìm `HExpr::Field { base, .. }` (hoặc `HExpr::Call { callee, .. }`) mà `base` là `HExpr::Var { name, sym: None, .. }` với `vis_hir::stdlib::MODULES.contains(&name.as_str())`.
     - Nếu `!da_co_use(&kq.text, name)` ⇒ thêm `name` vào `BTreeSet` (giữ thứ tự chữ cái tất định, không sinh trùng, không bắt nhầm chuỗi/chú thích vì duyệt HIR!).

### L2 — `crates/vis-lsp/src/features/dinh_nghia.rs`: dùng `vis_syntax::lex`, vá phạm vi tên hàm trùng tham số & sắp `(uri, start)`
1. **Thay `text[at..].find(ten)` trong `vi_tri_trong_tep` bằng `vis_syntax::lex(text, mode)`**:
   - Signature: `fn vi_tri_trong_tep(text: &str, mode: vis_syntax::Mode, ten: &str, fn_span: Option<Span>, hir: Option<&Hir>) -> Vec<Span>`.
   - Duyệt `for t in vis_syntax::lex(text, mode).tokens` chỉ lấy `t.kind == vis_syntax::Kind::Ident && t.text == ten` ⇒ chuỗi `"cong"` và chú thích `# cong` KHÔNG BAO GIỜ bị báo nhầm là reference (khớp `ADR-007` §2.1 & `doi_ten.rs`)!
   - Truyền `mode` thật vào `tra_loi_references_ws` (bỏ `_mode`).
2. **Vá hàm `pham_vi_cuc_bo` và `bi_che_khuat_cuc_bo` không nuốt tên khai báo của chính hàm**:
   - Với mỗi `HFn` (kể cả method trong `Trait`/`Impl`), tính vị trí kết thúc tên khai báo hàm: `let sau_ten = thu_hep_ten(text, &f.name, f.span).end;` (truyền `text: &str` vào 2 hàm này và cập nhật lời gọi ở `doi_ten.rs`!).
   - Chỉ coi vị trí `byte` / `span` thuộc phạm vi cục bộ/che khuất của `f` khi `sau_ten <= byte && byte <= f.span.end` (và `sau_ten <= span.start && span.end <= f.span.end`) ⇒ `pub fn count(count: int)` đặt con trỏ tại `count` ngay sau `fn` vẫn là ký hiệu cấp tệp, KHÔNG bị biến thành biến cục bộ!
3. **Sắp `locs` tất định theo `(uri, span.start)`** trong `tra_loi_references_ws` (gom `Vec<(String, Span, ((u32, u32), (u32, u32)))>`, sắp theo `(uri, span.start)`, cắt cap `200` rồi dựng JSON).

### L3 — `crates/vis-lsp/tests/lsp_it/lsp_v2.rs`: siết test thật
- Cập nhật `code_action_quickfix_them_use_std_fs`: có header `# SPDX-License-Identifier: MIT OR Apache-2.0\n`, khẳng định `newText == "use std.fs\n"` và `start == end == {line: 1, character: 0}` (targeted insert, KHÔNG phải thay toàn tệp!).
- Cập nhật `code_action_ton_trong_context_only`: dùng `\t` thụt lề và **khẳng định rõ** `only = ["source.fixAll"]` CÓ trả `"source.fixAll"` và KHÔNG trả `"quickfix"`.
- Thêm ít nhất **3 ca mới** vào `lsp_v2.rs` (tổng `lsp_v2` ≥ **9 ca**):
  1. `code_action_quickfix_tep_chua_luu_virtual_uri`: URI ảo không tồn tại trên đĩa (`file:///khong-ton-tai-st399d.vis`) gọi `fs.read("x")` ⇒ vẫn trả `quickfix` chèn `"use std.fs\n"`.
  2. `references_bo_qua_chuoi_va_chu_thich`: tệp có `pub fn cong()`, `# cong`, `print("cong")` ⇒ `references` trả đúng số lần token `Ident`, KHÔNG gồm dòng comment hay chuỗi.
  3. `references_va_rename_ten_ham_trung_tham_so`: `pub fn dem(dem: int) -> int: return dem` + `main.vis` gọi `dem(1)` ⇒ `references`/`rename` trên tên hàm `dem` (ngay sau `fn`) vẫn thấy cả `util.vis` lẫn `main.vis` và không chạm tham số `dem` trong thân!

### L4 — `bin/vis-vscode-check`: bỏ `bash -lc`, siết kiểm manifest & 3 `.license`
- Thay `subprocess.run(["bash", "-lc", "command -v node"])` bằng `shutil.which("node")`.
- Kiểm đủ khoá bắt buộc của `package.json`: `name`, `version`, `publisher`, `main`, `engines.vscode`, `contributes.languages` (mảng không rỗng), `contributes.grammars` (mảng không rỗng).
- Kiểm tồn tại mọi đường dẫn tương đối khai trong `package.json` (`main`, `contributes.languages[*].configuration`, `contributes.grammars[*].path`) và đúng 3 tệp `.license` (`package.json.license`, `language-configuration.json.license`, `syntaxes/viscript.tmLanguage.json.license`).

**Commit 1**: `[ST-399d] vá 4 lỗi kiểm toán Sóng 89 (quickfix chèn tại chỗ & tệp chưa lưu, lex references, phạm vi tên hàm, vis-vscode-check)`

---

## 2. Commit 2 — `ST-400a`: `ADR-008` — Mở rộng `std.time` (+3 hàm UTC thuần)

### Tệp sửa
1. `crates/vis-hir/src/stdlib/registry.rs`: thêm 3 hàng ngay trong nhóm `// ----- std.time -----`:
   ```text
   TimeFormatUtc => "time.format_utc": [Ty::Int] -> Ty::ResultStrErr,
   TimeParseUtc => "time.parse_utc": [Ty::Str] -> Ty::ResultIntErr,
   TimeFromUtc => "time.from_utc": [Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int] -> Ty::ResultIntErr,
   ```
2. `crates/vis-runtime/src/stdlib.rs`: nối `StdId::TimeFormatUtc | StdId::TimeParseUtc | StdId::TimeFromUtc` vào nhánh `dispatch::time_json::goi`.
3. `crates/vis-runtime/src/stdlib/dispatch/time_json.rs`: cài 3 hàm bằng số học nguyên thuần (0 crate ngoài, 0 `unsafe`, thuật toán Howard Hinnant `civil_from_days`/`days_from_civil` dùng `i128` nội bộ tránh overflow):
   - Hằng giới hạn năm `0000..=9999`: `MIN_UTC_MS = -62_167_219_200_000_i64` (`0000-01-01T00:00:00.000Z`), `MAX_UTC_MS = 253_402_300_799_999_i64` (`9999-12-31T23:59:59.999Z`).
   - `time.format_utc(ms)`: kiểm `MIN_UTC_MS..=MAX_UTC_MS`, `days = ms.div_euclid(86_400_000)`, `rem = ms.rem_euclid(86_400_000)`, format `"{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{ms_p:03}Z"`.
   - `time.from_utc(y, mo, d, h, mi, s, ms)`: kiểm chặt `y in 0..=9999`, `mo in 1..=12`, `d in 1..=days_in_month(y, mo)`, `h in 0..=23`, `mi in 0..=59`, `s in 0..=59`, `ms in 0..=999`.
   - `time.parse_utc(s)`: phân tích ASCII chặt `YYYY-MM-DDTHH:MM:SS` (chấp nhận `T` hoặc `t`), phần thập phân `.f`..`.fffffffff` (1..9 chữ số, chuẩn hoá thành ms 3 chữ số; từ chối `.` rỗng hoặc >9 chữ số), hậu tố múi giờ bắt buộc `Z`/`z` hoặc `+HH:MM`/`-HH:MM` (`00..=23`, `00..=59`), trừ offset để quy về UTC và kiểm biên `MIN_UTC_MS..=MAX_UTC_MS`.
4. `crates/vis-conformance/tests/misc_api_it/host_parity/mod.rs`:
   - Cập nhật `HOST_66` → `HOST_69` (`"time.format_utc"`, `"time.parse_utc"`, `"time.from_utc"`), cập nhật `assert_eq!(tu_all.len(), 69, ...)`.
   - Bổ sung lời gọi thật cho cả 3 hàm trong `SRC_TIME` (`time.from_utc(2026, 12, 1, 0, 0, 0, 0)`, `time.format_utc(...)`, `time.parse_utc(...)`) và kiểm kết quả trong `time_hai_ham_parity_bat_bien` (giữ kiểm bất biến đồng hồ cũ + kiểm giá trị tuyệt đối 3 hàm UTC mới).

**Commit 2**: `[ST-400a] mở rộng std.time với format_utc, parse_utc và from_utc thuần UTC (ADR-008)`

---

## 3. Commit 3 — `ST-400b`: `ADR-008` — Thêm Module Mới `std.crypto` (+6 hàm)

### Tệp sửa
1. `crates/vis-runtime/Cargo.toml`: thêm đúng 1 dòng `sha2 = { workspace = true }` trong `[dependencies]` (0 tải crate ngoài mới). Chạy `cargo metadata` / `cargo check --manifest-path vis-host-wasm/Cargo.toml --target wasm32-wasip1` để đồng bộ `Cargo.lock` và `vis-host-wasm/Cargo.lock` nếu có thay đổi cạnh nội bộ.
2. `crates/vis-hir/src/stdlib/registry.rs`:
   - Thêm nhóm `// ----- std.crypto -----` với 6 hàm:
     ```text
     CryptoSha256 => "crypto.sha256": [Ty::Str] -> Ty::Str,
     CryptoSha256Bytes => "crypto.sha256_bytes": [Ty::List(&Ty::Int)] -> Ty::ResultStrErr,
     CryptoHmacSha256 => "crypto.hmac_sha256": [Ty::Str, Ty::Str] -> Ty::Str,
     CryptoCtEq => "crypto.ct_eq": [Ty::Str, Ty::Str] -> Ty::Bool,
     CryptoHexEncode => "crypto.hex_encode": [Ty::List(&Ty::Int)] -> Ty::ResultStrErr,
     CryptoHexDecode => "crypto.hex_decode": [Ty::Str] -> Ty::ResultListIntErr,
     ```
   - Nâng `pub const MODULES: [&str; 11]` thêm `"crypto"`.
3. `crates/vis-runtime/src/stdlib/dispatch/crypto.rs` (tệp mới, SPDX header) + đăng ký `pub(crate) mod crypto;` trong `dispatch/mod.rs` + route 6 `StdId::Crypto*` trong `crates/vis-runtime/src/stdlib.rs::call_by_id`:
   - `CryptoSha256`: `Sha256::digest(s.as_bytes())` → hex chữ thường 64 ký tự.
   - `CryptoSha256Bytes`: duyệt `&[Value]`, từng phần tử phải là `Value::Int(n)` với `(0..=255).contains(&n)` (sai khoảng ⇒ `Ok(Value::err(Value::ban_ghi_error(..., None)))`), băm SHA-256 → `Ok(Value::ok(Value::Str(hex)))`.
   - `CryptoHmacSha256`: chuẩn RFC 2104 (block 64 byte: nếu `key.len() > 64` dùng `Sha256::digest(key)`, đệm 0 tới 64; `inner = Sha256(k_ipad || msg)`; `outer = Sha256(k_opad || inner)` → hex chữ thường).
   - `CryptoCtEq`:
     ```text
     let ab = a.as_bytes();
     let bb = b.as_bytes();
     let n = ab.len().min(bb.len());
     let mut diff: u8 = if ab.len() == bb.len() { 0 } else { 1 };
     for i in 0..n {
         diff |= ab[i] ^ bb[i];
     }
     Ok(Value::Bool(diff == 0))
     ```
   - `CryptoHexEncode`: kiểm từng byte `0..=255` (ngoài khoảng ⇒ `Err(Error)`), trả `Ok(Value::ok(Value::Str(hex)))`.
   - `CryptoHexDecode`: kiểm `s.len() % 2 == 0` và từng ký tự ASCII hex `[0-9a-fA-F]` (lẻ/lạ ⇒ `Err(Error)`), trả `Ok(Value::ok(Value::list(bytes.into_iter().map(|b| Value::Int(b as i64)).collect())))`.

**Commit 3**: `[ST-400b] thêm module std.crypto với sha256, hmac_sha256, ct_eq và hex (ADR-008)`

---

## 4. Commit 4 — `ST-400c`: `ADR-008` — Đồng bộ `API-STD.txt` (`167 → 176`) & Bộ Kiểm thử E2E/WASI/Diff

### Tệp sửa
1. Chạy `VIS_FREEZE_REGEN=1 cargo test -p vis-conformance --test lib_api_it api_dong_bang` để tái sinh `agent/API-STD.txt` (xác minh `git diff agent/API-STD.txt` CHỈ cộng đúng 9 dòng mới, **0 dòng bị xoá/đổi** trong 167 hàm cũ!).
2. Cập nhật số khoá `167 → 176` (kèm chú thích `VD-462 / ADR-008`) tại:
   - `crates/vis-runtime/src/stdlib/stdid_tests.rs` (dòng 103–105)
   - `crates/vis-types/tests/types_it/stdlib_ty.rs` (dòng 58)
3. Tạo tệp con `crates/vis-cli/tests/cli_it/stdlib_v13.rs` và đăng ký `#[path = "cli_it/stdlib_v13.rs"] mod stdlib_v13;` trong `crates/vis-cli/tests/cli_it.rs` (giữ **R8 = 39/40**) với ≥ **6 ca** chạy đối chứng **cả interp lẫn `--vm` byte-identical**:
   - `time_utc_roundtrip_va_nam_nhuan`: epoch `0`, âm `-86_400_000` (`1969-12-31`), `2000-02-29`, `2024-02-29`, từ chối `1900-02-29` & `2025-02-29`, offset `+07:00` / `-05:30`, `from_utc` ngoài biên (`month=13`, `ms=1000`, `year=-1`) ⇒ `Err`.
   - `crypto_sha256_va_bytes_chuan`: `""`, `"abc"`, `sha256_bytes([97, 98, 99]) == sha256("abc")`, byte `-1` & `256` ⇒ `Err`.
   - `crypto_hmac_sha256_rfc4231`: test vector RFC 4231 Case 2 (`key="Jefe"`, `data="what do ya want for nothing?"` ⇒ `"5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"`) + key dài > 64 byte (`"k".repeat(80)`).
   - `crypto_ct_eq_va_hex_roundtrip`: `ct_eq` bằng/khác độ dài/khác byte cuối; `hex_encode`/`hex_decode` hoa/thường/rỗng; lẻ & ký tự lạ ⇒ `Err`.
   - Thêm 1 ca trong `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` (`code_action_quickfix_them_use_std_crypto`): file gọi `crypto.sha256("a")` chưa có `use std.crypto` ⇒ quickfix gợi ý `Thêm \`use std.crypto\``!

**Commit 4**: `[ST-400c] đồng bộ API-STD (176 hàm) và kiểm thử interp/VM/WASI cho std.time và std.crypto (ADR-008)`

---

## 5. Cổng Kiểm chứng Bắt buộc (`ps` Linux + WASI + `psvn` Windows)

Chạy tuần tự sau khi hoàn tất cả 4 commit trên **`track/v1.3`**:
1. `cargo build -p vis-cli --bins`
2. `cargo test -p vis-lsp -- --nocapture` (toàn bộ `lsp_it` gồm `lsp_v2` ≥ 10 ca PASS)
3. `./bin/vis-vscode-check` (exit `0`)
4. `cargo test -p vis-conformance --test lib_api_it` (gồm `api_dong_bang` + `host_parity` 69/69 PASS)
5. `cargo test -p vis-cli --test cli_it stdlib_v13 -- --nocapture` (PASS)
6. `./vis-dev gate --fast`
7. `./bin/vis-targets --wasm` (`vis-wasm-sem 390/390`, `suite 28/28`, `conformance 400×2`, kiểm `vis-host-wasm/Cargo.lock` sạch)
8. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
9. `cargo clippy --workspace --all-targets -- -D warnings`
10. `./bin/vis-dag-check && ./vis-dev rules` (R8 = 39/40, 0 `unsafe`)
11. Đẩy **CHỈ lên `origin/track/v1.3`** và xác nhận:
    ```bash
    git push -u origin track/v1.3
    git rev-parse --short origin/main origin/track/v1.2 origin/track/v1.3
    ```
    (`origin/main == 176926ba` và `origin/track/v1.2 == 0f920703` nguyên vẹn!)
12. **Kiểm chứng chéo Windows trên `psvn`**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.3`, chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st400-psvn-gate.log -- ./vis-dev gate --fast` và kiểm riêng `cargo test -p vis-lsp` + `cargo test -p vis-cli --test cli_it stdlib_v13`.
    - Đọc riêng `.exit` (`0`), rồi **restore `psvn` về đúng `0dc9207a` (`DIRTY=0`)**.
