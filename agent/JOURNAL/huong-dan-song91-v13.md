<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Chi tiết — Dọn Đĩa `ps` + Chốt Cổng Sóng 89–90 (`ST-400d`) & Sóng 91 (`ST-401a..c`, `ADR-009`) trên `track/v1.3` (`VD-463`, 2026-12-01)

> **Bối cảnh**: A0 đã kiểm toán từng dòng 4 commit trên `origin/track/v1.3` (`17ec5db2` `ST-399d`, `b2266ce2` `ST-400a`, `67e3d4d3` `ST-400b`, `9ea303ab` `ST-400c`). Mã nguồn **rất sạch** (0 `unsafe`, 0 crate ngoài mới, `API-STD.txt` +9 dòng chuẩn 176 hàm, WASI `400×2` PASS, `vis-diff 100k lech=0`), chỉ còn:
> 1. **Giải phóng đĩa trên `ps`** (hiện `/` đầy 100% — `963M` trống ⇒ chặn `gate --fast` và `vis-remote psvn`) về **≥ 15 GB trống**.
> 2. **1 commit vá nhỏ `ST-400d`**: 1 dòng biên `pham_vi_cuc_bo` ở `dinh_nghia.rs` (trả `Span::new(sau_ten, f.span.end)` để rename *tham số* `dem` trong `pub fn dem(dem: int)` không chạm tên hàm `dem`!) + bổ sung test RFC 4231 Case 2 / key > 64 byte / mốc âm `-86_400_000` / năm nhuận `1900`/`2000`/`2024` vào `stdlib_v13.rs`.
> 3. **Sóng 91 (`ST-401a..c`, `ADR-009` `ACCEPTED`)**: `vis fmt --normalize-space` (opt-in, 0 đổi mặc định) & `vis doc` thư mục / `--public-only` / `cmd` / `use ./` cross-link — **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **R8 = 39/40**.

---

## 0. Bước 0 — Giải phóng Đĩa An toàn trên `ps` (BẮT BUỘC TRƯỚC MỌI LỆNH BUILD/GATE)

**CẤM xoá tệp mã nguồn, nhánh git hoặc dữ liệu cá nhân**; chỉ dọn build artifacts cũ / log cũ ngoài repo / tmp:
```bash
df -h /
# 1) Dọn target/ của các worktree đã merge/cũ bằng công cụ chuẩn của repo:
./bin/vis-gc-targets --force --min-free-gb 15 --target-free-gb 25 --apply
# 2) Xem những thư mục lớn nhất trong /home/ps và /tmp (chỉ dọn target cũ/log cũ/tmp chết):
du -sh /home/ps/vislogs /home/ps/.cargo /tmp/vis-* 2>/dev/null || true
# 3) Dọn tệp tạm chết của test cũ trong /tmp (giữ nguyên thư mục hệ thống) và log > 3 ngày trong /home/ps/vislogs:
rm -rf /tmp/vis-* /tmp/opencode/vis-* 2>/dev/null || true
find /home/ps/vislogs -type f -mtime +2 -delete 2>/dev/null || true
# 4) Nếu vẫn < 15 GB trống: kiểm tra cargo cache hoặc worktree thừa đã merge:
git worktree list
# (Chỉ xoá target/ của worktree khác đã merge, hoặc dọn target/debug/incremental cũ)
df -h /
```
Mục tiêu: **`df -h /` còn ≥ 15 GB trống** (tối thiểu ≥ 10 GB theo `AGENTS.md` §6). Nếu sau các bước trên đĩa vẫn < 10 GB do thư mục ngoài repo chiếm dụng ⇒ **DỪNG và báo lại output `du -sh` top 10 cho A0/người dùng** thay vì xoá bừa!

---

## 1. Luật Cứng Bắt buộc

1. **NHÁNH DUY NHẤT: `track/v1.3`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.3 origin/track/v1.3
   git rev-parse --short HEAD
   ```
   **CẤM TUYỆT ĐỐI** commit/push/merge lên `main` (`176926ba`) hoặc `track/v1.2` (`0f920703`). Mọi lần đẩy chỉ dùng `git push -u origin track/v1.3`.
2. **4 task = 4 commit RIÊNG BIỆT** (`[ST-400d]`, `[ST-401a]`, `[ST-401b]`, `[ST-401c]`), thông điệp commit **tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3).
3. **0 phụ thuộc Cargo mới** (không sửa `Cargo.toml`/`Cargo.lock`), **0 `unsafe`**, **R8 giữ nguyên 39/40** (test CLI mới đặt trong `crates/vis-cli/tests/cli_it/fmt_doc_v13.rs`, khai `#[path = "cli_it/fmt_doc_v13.rs"] mod fmt_doc_v13;` trong `cli_it.rs`).
4. **KHÔNG sửa** `docs/SPEC.md` / `agent/QUEUE.md` / `agent/SO-NO.md` / `agent/API-STD.txt` / `CHANGELOG.md`.

---

## 2. Commit 1 — `ST-400d`: Vá Biên Phạm vi Tham số Trùng Tên Hàm & Bổ sung Vector Kiểm thử `stdlib_v13`

### Tệp sửa
1. `crates/vis-lsp/src/features/dinh_nghia.rs` (hàm `pham_vi_cuc_bo`):
   - Đổi `return Some(f.span);` thành **`return Some(Span::new(sau_ten, f.span.end));`**!
   - Lý do: khi đặt con trỏ trên **tham số** `dem` trong `pub fn dem(dem: int) -> int:\n    dem\n`, `fn_span` trả về KHÔNG bao gồm header `pub fn dem`, nên đổi tên tham số `dem` → `x` CHỈ đổi tham số + thân (`pub fn dem(x: int) -> int:\n    x\n`), tuyệt đối KHÔNG chạm tên hàm khai báo `dem`!
2. `crates/vis-lsp/tests/lsp_it/lsp_v2.rs`:
   - Bổ sung ca `rename_tham_so_trung_ten_ham_khong_cham_ten_ham`: đặt con trỏ trên tham số `dem` ở dòng 1 (`dem` trong thân hàm `pub fn dem(dem: int) -> int:\n    dem\n`), gọi `rename` → `x`: khẳng định kết quả đổi `dem` ở `(dem: int)` (cột ≥ 11) và dòng 1, KHÔNG chạm `dem` tại cột 7 của dòng 0 (tên hàm) và KHÔNG chạm `main.vis`!
3. `crates/vis-cli/tests/cli_it/stdlib_v13.rs`:
   - Bổ sung kiểm chứng **interp ≡ `--vm`** cho:
     - RFC 4231 Test Case 2: `crypto.hmac_sha256("Jefe", "what do ya want for nothing?") == "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"`.
     - Key dài > 64 byte (`"k"` lặp 80 lần, băm trước bằng SHA-256 theo RFC 2104) — đối chiếu bằng giá trị thật.
     - Mốc thời gian âm trước 1970: `time.format_utc(-86400000) == Ok("1969-12-31T00:00:00.000Z")`, `time.parse_utc("1969-12-31T00:00:00.000Z") == Ok(-86400000)`.
     - Năm nhuận Gregorian: `2000-02-29` (`Ok`), `2024-02-29` (`Ok`), `1900-02-29` (`Err`), `2025-02-29` (`Err`); `time.from_utc(1900, 2, 29, 0, 0, 0, 0)` (`Err`), `time.from_utc(2000, 2, 29, 0, 0, 0, 0)` (`Ok`).
     - `crypto.sha256("") == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"` và `crypto.sha256_bytes([-1])` ⇒ `Err`.

**Commit 1**: `[ST-400d] vá biên phạm vi tham số trùng tên hàm và bổ sung vector RFC 4231/năm nhuận/trước 1970`

---

## 3. Commit 2 — `ST-401a`: `ADR-009` — `vis-fmt` `FmtOptions::normalize_space` & CLI `--normalize-space`

### Tệp sửa
1. `crates/vis-fmt/src/lib.rs`:
   - Giữ nguyên 100% hành vi mặc định của `format()` và `format_mode()` (`trong_dong_giu_nguyen` và mọi test cũ giữ PASS không đổi!).
   - Thêm `pub struct FmtOptions { pub normalize_space: bool }` (`Default` = `false`) và `pub fn format_mode_opts(text: &str, mode: Mode, opts: FmtOptions) -> Result<String, FmtError>`.
   - Khi `opts.normalize_space && mode == Mode::Script`:
     - Gom dòng trống liên tiếp (`n >= 3` ký tự `\n` trong `gap` ⇒ chỉ in 2 `\n`, tức tối đa 1 dòng trống).
     - Trên cùng dòng (khi `gap` không có `\n`, token sau không phải `Comment`/`DocComment`, và token trước không phải `Comment`/`DocComment`):
       - Tính khoảng trắng chuẩn theo cặp `(prev_tok, cur_tok)`:
         - Nếu `prev_tok` là `(`, `[`, `{` ⇒ `""` (0 dấu cách).
         - Nếu `cur_tok` là `)`, `]`, `}`, `,`, `;`, `:` ⇒ `""` (0 dấu cách).
         - Nếu `prev_tok` là `,` hoặc `:` ⇒ `" "` (1 dấu cách).
         - Nếu `prev_tok` hoặc `cur_tok` thuộc toán tử rõ ràng `["=", "+=", "-=", "*=", "/=", "%=", "==", "!=", "<=", ">=", "&&", "||", "|>", "->", "=>", "??"]` ⇒ `" "` (1 dấu cách).
         - Nếu `prev_tok` là từ khoá cấu trúc (`let`, `var`, `fn`, `pub`, `cmd`, `type`, `enum`, `alias`, `const`, `trait`, `impl`, `use`, `if`, `elif`, `for`, `while`, `match`, `return`, `and`, `or`, `in`, `not`, `as`, `with`, `async`, `await`, `spawn`) và `cur_tok` không phải `(`, `)`, `,`, `:`, `;`, `]` ⇒ `" "`.
         - Ngược lại: nếu `gap` rỗng ⇒ giữ `""` (không tách `f(x)`, `a.b`, `x?`, `-1`, `list[int]`, `a..b`!); nếu `gap` không rỗng ⇒ gom thành đúng `" "` (1 dấu cách).
     - Đảm bảo **idempotent 100%** và **lossless token 100%** (thêm unit tests ngay trong `crates/vis-fmt/src/lib.rs`).
2. `crates/vis-cli/src/cli/fmt.rs`:
   - Thêm cờ `--normalize-space`, truyền `FmtOptions { normalize_space }` vào `vis_fmt::format_mode_opts` trên mọi nhánh (`Stdout`, `Write`, `Check`, `--stdin`, `--diff`, `--list`, `--stat`, `--json`).
   - Cập nhật `usage_fmt()` nêu ngắn gọn `--normalize-space`.

**Commit 2**: `[ST-401a] thêm FmtOptions::normalize_space và cờ opt-in vis fmt --normalize-space (ADR-009)`

---

## 4. Commit 3 — `ST-401b`: `ADR-009` — `vis doc` Hỗ trợ Thư mục, `--public-only`, `cmd` & Liên kết chéo `use ./`

### Tệp sửa
1. `crates/vis-cli/src/cli/doc.rs`:
   - Giữ 100% tương thích ngược cho `vis doc <file.vis> [--format md|json]` (khi đường dẫn là tệp đơn và không truyền `--public-only`, JSON giữ đúng `{"path":...,"items":[{"line":...,"signature":...,"doc":[...]}]}`; thiếu tệp vẫn in `"không đọc được"` exit `2`).
   - Thêm cờ `--public-only`: chỉ giữ item có chữ ký bắt đầu bằng `pub `, `cmd `, hoặc `extern `.
   - Trích chữ ký/header đa dòng cho `NodeKind::CmdDecl` (nếu thân header `cmd` khai cờ trên nhiều dòng trước `:`, gom gọn danh sách cờ/tham số vào phần mô tả hiển thị của `cmd`).
   - Trích các `use ./<m>` của tệp từ `NodeKind::UseDecl` trong CST (tất định, không regex thô).
   - Khi `<path>` là **thư mục**:
     - Duyệt đệ quy tất định mọi tệp `.vis`/`.vish` (bỏ `.git`, `target`, `.vis`), chuẩn hoá đường dẫn tương đối bằng `/` (portable trên Windows `psvn`!), sắp tăng dần.
     - Nếu bất kỳ tệp nào không parse được ⇒ in chẩn đoán ra stderr và thoát `2`.
     - `--format md`: in `# <dir>\n`, `## Mục lục` với anchor từng tệp, rồi phần tài liệu từng tệp (gồm liên kết `Phụ thuộc nội bộ: [./<m>](#<anchor>)` khi module đích có trong thư mục).
     - `--format json`: in một dòng JSON nén `{"dir":"...","files":[{"path":"...","uses":[...],"items":[...]}]}`.
2. `crates/vis-cli/src/main.rs`: cập nhật dòng mô tả ngắn `vis doc <path> [--format md|json] [--public-only]`.

**Commit 3**: `[ST-401b] mở rộng vis doc hỗ trợ thư mục, --public-only, trích tài liệu cmd và liên kết use (ADR-009)`

---

## 5. Commit 4 — `ST-401c`: Bộ Kiểm thử E2E `cli_it/fmt_doc_v13.rs` & Kiểm định Cross-OS

### Tệp sửa
1. Tạo `crates/vis-cli/tests/cli_it/fmt_doc_v13.rs` và đăng ký `#[path = "cli_it/fmt_doc_v13.rs"] mod fmt_doc_v13;` trong `crates/vis-cli/tests/cli_it.rs` (giữ **R8 = 39/40**!) với ≥ **6 ca**:
   1. `fmt_mac_dinh_giu_nguyen_khoang_trang_trong_dong`: xác nhận không truyền `--normalize-space` giữ byte-identical (`let x  =  1`).
   2. `fmt_normalize_space_bieu_thuc_va_idempotent`: chuẩn hoá `let  x  =  1 + 2`, `fn  f( a :  int , b : int ) -> int:`, chuỗi `"a   =   b"` và comment `# a  =  b` giữ nguyên văn, gom ≥ 3 dòng trống thành 1 dòng trống, chạy lại lần 2 trả byte-identical (`--stdin`, `--check` exit 1 rồi exit 0).
   3. `fmt_normalize_space_khong_pha_generic_va_so_am`: giữ nguyên `list[int]`, `Result[int, Error]`, `-1`, `0..10`, `f(x)`, `a.b`, `x?`.
   4. `doc_thu_muc_md_va_json_lien_ket_use`: thư mục tạm có `util.vis` (`## Tiện ích\npub fn cong(...)`, `fn noi_bo(...)`) và `main.vis` (`use ./util`, `## Lệnh chạy\ncmd run(...)`) ⇒ kiểm `vis doc <dir>` sinh `Mục lục`, liên kết `./util`, tài liệu `cmd`, và `vis doc <dir> --format json` hợp lệ chứa `"files"` + `"uses"`.
   5. `doc_public_only_an_ham_noi_bo`: kiểm `--public-only` giữ `pub fn cong` & `cmd run`, ẩn `fn noi_bo` (cả chế độ tệp đơn lẫn thư mục).
   6. `doc_thu_muc_loi_cu_phap_exit_2`: thư mục có tệp lỗi cú pháp ⇒ exit `2`.

**Commit 4**: `[ST-401c] bổ sung bộ kiểm thử E2E cli_it/fmt_doc_v13 cho vis fmt --normalize-space và vis doc (ADR-009)`

---

## 6. Cổng Kiểm chứng Bắt buộc (`ps` Linux ĐỦ ĐĨA + WASI + `psvn` Windows)

Chạy tuần tự sau khi đĩa `ps` ≥ 15 GB trống và hoàn tất 4 commit trên **`track/v1.3`**:
1. `df -h /` (xác nhận ≥ 15 GB trống)
2. `cargo build -p vis-cli --bins`
3. `cargo test -p vis-fmt`
4. `cargo test -p vis-lsp -- --nocapture` (`lsp_v2` ≥ 11 ca PASS)
5. `./bin/vis-vscode-check` (exit `0`)
6. `cargo test -p vis-conformance --test lib_api_it` (`api_dong_bang` 176 + `host_parity` 69/69 PASS)
7. `cargo test -p vis-cli --test cli_it stdlib_v13 -- --nocapture` & `cargo test -p vis-cli --test cli_it fmt_doc_v13 -- --nocapture`
8. **`./vis-dev gate --fast`** (BẮT BUỘC PASS ĐẦY ĐỦ — khép lại phần bị chặn đĩa ở Sóng 90!)
9. `./bin/vis-targets --wasm` (`vis-wasm-sem 390/390`, `suite 28/28`, `conformance 400×2`)
10. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
11. `cargo clippy --workspace --all-targets -- -D warnings`
12. `./bin/vis-dag-check && ./vis-dev rules` (R8 = 39/40, 0 `unsafe`)
13. Đẩy **CHỈ lên `origin/track/v1.3`** và xác nhận `origin/main == 176926ba` & `origin/track/v1.2 == 0f920703` nguyên vẹn.
14. **Kiểm chứng chéo Windows trên `psvn` (BẮT BUỘC khép Sóng 90 + 91)**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.3`, chạy:
      `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st401-psvn-gate.log -- ./vis-dev gate --fast`
    - Kiểm riêng `cargo test -p vis-lsp`, `cargo test -p vis-cli --test cli_it stdlib_v13`, `cargo test -p vis-cli --test cli_it fmt_doc_v13` trên `psvn`.
    - Đọc riêng `.exit` (`0`), rồi **restore `psvn` về đúng `0dc9207a` (`DIRTY=0`)**.
