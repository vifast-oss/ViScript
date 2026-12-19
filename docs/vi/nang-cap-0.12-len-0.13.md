<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `0.12` lên `0.13.0` — bản đang phát triển (chưa phát hành)

> **Trạng thái:** `0.13.0` **chưa phát hành**. Bản phát hành công khai hiện hành vẫn là `v0.12.0`
> (2026-12-19, `VD-1000`); nhánh `main` đã hợp nhất một phần kế hoạch `0.13.0` (`VD-1006`/`VD-1007`;
> `ADR-035`..`ADR-041` đã chốt `ACCEPTED`). Tài liệu này chỉ liệt kê những thay đổi **đã hợp nhất trên `main`**
> tính tới commit `f02bba95f` (`ST-1369`..`ST-1390`, gồm `ST-1384` plugin ABI v3, `ST-1385` IANA
> timezone/DST cho `std/time`, `ST-1386` stream adapter lười, `ST-1387` cưỡng chế `cap[Env]`/`cap[Term]`,
> `ST-1388` derives `Default`/`Ord`/`Hash` và `ST-1390` `vis run --profile`); các phần còn lại của kế
> hoạch chưa hợp nhất không được
> mô tả như tính năng đã có và sẽ được cập nhật khi `0.13.0` phát hành.
>
> Dòng `0.x` không có `vis migrate`; `0.13.0` dự kiến là bản **phá vỡ tương thích có kiểm soát** theo
> kế hoạch (`docs/COMPATIBILITY.md`, [`../../agent/KE-HOACH-0.13.0.md`](../../agent/KE-HOACH-0.13.0.md)),
> nên hãy đọc lại tài liệu này khi bản phát hành chính thức được chốt.
>
> **Bất biến tại mốc `main` này:** `API-STD = 502` hàm / **34 module** (`502 = 216 Result + 64 Option + 222 không kênh`), `API-CODES = 59`
> (`VS0508` đã có sẵn trong sổ), `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4
> (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, không thêm dependency Cargo ngoài workspace.
> Chưa phát hành `0.13.0`, chưa tag `1.0.0`.

## 1. Thay đổi đã hợp nhất trên `main`

### 1.1 `ref[T]` / `weak[T]` thật (`ST-1369`, `0.13-1a`)

- `ref[T]` là **ô nhớ heap** (runtime `Value::Ref(Rc<RefCell<Value>>)`), `weak[T]` là tham chiếu yếu
  (`Value::Weak`); `size_of::<Value>() == 32` giữ nguyên.
- `ref(expr)` tạo **ô nhớ mới** chứa giá trị `expr` — thay cho hành vi cũ hạ `ref(expr)` thành chính `expr`
  (identity). Đây là **thay đổi phá vỡ tương thích** với mã dựa vào identity cũ.
- Kiểu `ref[T]`/`weak[T]` được hỗ trợ thật (không còn `VS0303`); sai số lượng đối số kiểu (vd viết `weak`
  thiếu tham số kiểu) báo `VS0401`.
- Phương thức lõi:
  - `ref[T]`: `get() -> T`, `set(v: T)`, `replace(v: T) -> T`, `weak() -> weak[T]`, `is_alive() -> bool`
    (`is_alive` trên `ref` luôn `true` vì chính nó giữ ô nhớ sống).
  - `weak[T]`: `upgrade() -> ref[T]?` (`Some` khi ô nhớ còn sống, `None` sau khi `ref` cuối bị huỷ),
    `is_alive() -> bool`.
- Tạo `weak[T]` bằng `r.weak()` hoặc `weak(r)` (builtin `weak` chỉ nhận `ref[T]`; truyền kiểu khác ⇒
  `VS0412`/runtime rõ).
- So sánh `==`/`!=` của `ref`/`weak` theo **danh tính ô nhớ** (`Rc::ptr_eq`/`Weak::ptr_eq`), không đọc nội
  dung; `Show`/`str` in `<ref>`/`<weak>`.
- Mượn động xung đột (borrow conflict) trả trap `VS0501` (mẫu catalog `t0626`: `` `ref` đang bị mượn — không
  thể {0} ``) ở cả interp lẫn VM, **không panic Rust**.
- Worker/`Send`: `ref`/`weak` là ô nhớ một luồng, **không `Sendable`** — gửi sang worker bị từ chối bằng
  `VS0508` (cả interp lẫn VM); mã gợi ý chia sẻ qua kênh hoặc `sync.Mutex[T]` (chưa có `std/sync` trên `main`).
- **Giới hạn chu trình:** `weak` phá được vòng tham chiếu; `CycleTracker` hiện chỉ phủ `Env <-> Closure`
  và `Chan` tự giữ — **chưa tích hợp** truy hồi chu trình cho `ref` (nên tránh vòng `ref` thuần hoặc chủ động
  dùng `weak`). Không có GC dừng toàn cục.
- **Trước** (0.12, chỉ có ý nghĩa identity — không tạo ô nhớ):

  ```text
  let x = 1
  let r = ref(x)      # 0.12: r chỉ là 1 (identity)
  ```

  **Sau** (trên `main`):

  ```python
  fn main():
      var r = ref(1)
      let r2 = r
      r2.set(2)
      print(r.get())       # 2 — chia sẻ ô nhớ
      print(r.replace(9))  # 2 — trả giá trị cũ
      let w = r.weak()
      print(w.is_alive())  # true
      r = ref(0)           # bỏ ref cuối tới ô cũ
      print(w.is_alive())  # false
      print(w.upgrade() == None)  # true
  ```

### 1.2 `defer` (`ST-1370`, `0.13-1c`)

- `defer <expr>` là **từ khoá mềm ở đầu câu lệnh**; ở chỗ khác (`defer` làm biến, tham số, tên trường,
  `defer(...)`, `defer.x`) vẫn là định danh.
- Ngữ nghĩa: biểu thức được **chụp snapshot** giá trị biến tại thời điểm gặp `defer` (như closure 0 tham số)
  rồi chạy **LIFO** khi rời **phạm vi lexical** (khối `if`/`for`/`while`/`loop`, thân hàm, hoặc cấp tệp khi
  chương trình kết thúc).
- Chạy trên **mọi đường thoát thông thường**: hết khối, `return`, `break`, `continue`, `?` với `Err`/`None`;
  parity interp ↔ VM ↔ frame evaluator.
- Từ chối tĩnh `return`/`break`/`continue`/`?` **trong biểu thức `defer`** bằng `VS0412` (lambda lồng là
  hàm riêng nên không bị cấm; `if`/`match` trong biểu thức `defer` được phép).
- `fmt`/`check`/`run` hỗ trợ `defer`.
- **Giới hạn:** trap runtime/`panic` và tác vụ bị huỷ (`Pending`/cancel) **chưa chạy** `defer`; không có
  `defer` dạng khối nhiều câu lệnh (chỉ một biểu thức, có thể là `if`/`match`/gọi hàm).

  ```python
  fn f() -> str:
      defer print("dọn")
      let x = 1
      return "xong-{x}"

  fn main():
      print(f())   # dọn\nxong-1
  ```

### 1.3 Bộ thư viện chuẩn mới — `API-STD = 502/34` (`ST-1373`, `ST-1375`, `ST-1376`, `ST-1379`, `ST-1380`, `ST-1382`, `ST-1385`)

- `API-STD` tăng `461/29` (tại `v0.12.0`) lên **`502` hàm / `34` module** trên `main` (vẫn
  `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4, `Value` 32B). Không thêm
  dependency Cargo ngoài workspace (`unicode-normalization`, `flate2` đã có; BLAKE3, TZif và shell viết thuần Rust).
- **Mô hình lỗi `API-STD`:** `502 = 216 Result[_, Error] + 64 Option/T? + 222 không kênh lỗi`
  (tại `v0.12.0`: `461 = 181 + 64 + 216`).
- `use std/text` — 4 hàm:
  - `text.normalize(s, form) -> Result[str, Error]`: NFC/NFD/NFKC/NFKD; `form` lạ trả `Err(Error)`.
  - `text.casefold(s) -> str`: **xấp xỉ** full casefold (lowercase Unicode + `ß`/`ẞ` → `ss`, `ς` → `σ`);
    không phải Unicode CaseFolding đầy đủ (chưa gộp ligature `ﬁ`/`ﬀ`, một số lớp hiếm).
  - `text.graphemes(s) -> list[str]`: **xấp xỉ** UAX #29 (combining mark, variation selector, emoji
    modifier/tag, ZWJ, cặp regional indicator, CRLF); giới hạn đã biết: không đủ Hangul jamo, Indic
    conjunct viết lại, keycap tổ hợp lạ, GB9c — có thể tách nhiều cụm hơn chuẩn.
  - `text.word_count(s) -> int`: đếm từ theo khoảng trắng Unicode, không dùng từ điển/word-break.
- `use std/compress` — 4 hàm trên `bytes`: `compress.gzip_encode`, `compress.gzip_decode`,
  `compress.zlib_encode`, `compress.zlib_decode`. Gzip decode dùng `MultiGzDecoder` (nhận nhiều member nối
  tiếp), zlib RFC 1950; trần giải nén **64 MiB** (`COMPRESS_MAX_OUTPUT_BYTES`) chống zip-bomb; dữ liệu
  hỏng/vượt trần trả `Err(Error)`, không panic.
- `use std/coll` — 5 hàm:
  - `coll.sorted_insert(xs, item)`, `coll.sorted_remove(xs, item)`, `coll.merge_sorted(a, b)` trả
    `Result[list[T], Error]`; danh sách không sắp tăng, phần tử/giá trị `NaN` hoặc không so được ⇒
    `Err(Error)` (kiểm trước khi dựng kết quả); `merge_sorted` ổn định (bằng nhau lấy từ `a` trước);
    `sorted_insert` chèn tại biên dưới; `sorted_remove` xoá một lần xuất hiện đầu (không có ⇒ trả list y hệt).
  - `coll.rotate_left(xs, n)` / `coll.rotate_right(xs, n)` trả `list[T]`: xoay vòng theo modulo độ dài,
    `n` âm đảo chiều, list rỗng ⇒ `[]`, không panic kể cả `n = i64::MIN`.
- `use std/testing` — 6 hàm: `testing.assert_eq(a, b)`, `assert_ne`, `assert_true`, `assert_false`,
  `assert_ok(r)`, `assert_err(r)` trả `Result[(), Error]` (đạt ⇒ `Ok(())`; sai ⇒ `Err(Error)` dữ liệu,
  **không panic/trap**); thông điệp định dạng giá trị gọn có trần an toàn (độ sâu 6, ~240 ký tự).
- `use std/time` thêm 6 hàm RFC3339/số học: `time.parse_rfc3339`, `format_rfc3339`,
  `format_rfc3339_offset`, `add_ms`, `start_of_day`, `now_rfc3339`. Offset bắt buộc `Z`/`z` hoặc `±HH:MM`
  tới `±23:59`; phân số giây 1–9 chữ số lấy 3 chữ số đầu (cắt ms, không làm tròn); năm `0000..=9999`;
  `format_rfc3339` in `...Z`, `format_rfc3339_offset` in `±HH:MM` (offset 0 ⇒ `+00:00`); `add_ms`/
  `start_of_day` kiểm tràn/dải; `now_rfc3339()` ghép `now_ms()` + `format_rfc3339`.
- `use std/toml`: decode/encode nhận **offset date-time RFC 3339** dưới dạng chuỗi chuẩn hoá
  (`YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)`); encode chuỗi RFC 3339 hợp lệ thành date-time không quote;
  **chưa hỗ trợ** local date/local time/local date-time (không có offset) — trả `Err`.
- `use std/net` thêm 6 hàm UDP/DNS: `net.udp_bind(addr) -> Result[str, Error]` (handle UDP mờ `U<n>`),
  `udp_local_addr(h)`, `udp_send_to(h, addr, data)`, `udp_recv_from(h, max_bytes, timeout_ms)` trả
  `Result[map[str, str], Error]` với 3 khoá `data`/`from`/`bytes` (đều `str`), `udp_close(h)`,
  `resolve(host) -> Result[list[str], Error]` (IP literal ⇒ 1 phần tử; tên miền qua resolver hệ điều
  hành, lọc trùng và sắp ổn định IPv4 trước; **không** nhận `host:port`). `max_bytes` trong `1..=65507`;
  `timeout_ms = 0` nghĩa là chặn; dữ liệu UDP non-UTF8 ⇒ `Err`; payload gửi ≤ 65507 byte. `cap[Net]` áp cho
  `udp_bind`, `udp_send_to` (đích) và `resolve` (host); `net.close` cũng đóng được handle `U<n>`.
  UDP/DNS dùng host native (WASI ⇒ `VS0604`); frame async trả `Err` rõ thay vì chặn scheduler.
- `use std/shell` — 6 hàm **thuần** (không chạy shell): `shell.quote_posix`, `quote_windows`,
  `join_posix`, `join_windows`, `split_posix`, `split_windows`, tất cả trả `Result[..., Error]`; gặp NUL
  ⇒ `Err`. `quote_posix` dùng tập an toàn `[A-Za-z0-9_@%+=:,./-]`, rỗng ⇒ `''`, envelope nháy đơn;
  `quote_windows` theo `CommandLineToArgvW`/MSVCRT (không phải escaping của `cmd.exe`); `split_posix`
  tokenize nhẹ `'...'`/`"..."`/backslash, khoảng trắng space/tab/newline/CR, **không** expansion/command
  substitution (giữ nguyên `$x`, backtick, `;|&`), không xử lý line-continuation/glob/`~`; `split_windows`
  chỉ tách space/tab như `CommandLineToArgvW`.
- `use std/crypto` thêm 2 hàm BLAKE3 thuần Rust: `crypto.blake3(str) -> str` và
  `crypto.blake3_bytes(list[int]) -> Result[str, Error]` (hash 32 byte dạng hex thường; byte ngoài `0..=255`
  hoặc không phải `int` ⇒ `Err(Error)`). Chưa có keyed/derive/XOF/SIMD.
- `use std/time` (`ST-1385`) thêm 2 hàm IANA/DST: `time.zone_offset(ms, tz)` và
  `time.format_rfc3339_zone(ms, tz)` — chi tiết ở §1.11; đây là 2 `Result` đưa mô hình lỗi lên
  `502 = 216 Result + 64 Option + 222 không kênh`.
- **Tổng `API-STD`:** thay `461/29` bằng **`502/34`** trong tài liệu, `vis doc --std`, REPL `:doc std.` và
  `docs/en/stdlib-overview.md` / `docs/ja|zh|ko` tương ứng.
- **Chưa hợp nhất** (không được xem là đã có): `std/sync` (`sync.Mutex[T]`…), `std/stream`, `std/fmt`,
  keyed/derive BLAKE3, `net` TLS như module riêng/NTP, kiểu hạng nhất `instant`/`datetime`/`timezone`/
  `PlainDate`/`ZonedDateTime`, TOML local date/time/local date-time.

### 1.4 `vis lint` — lint tĩnh mới (`ST-1371`, `0.13-6a`)

- Lệnh mới `vis lint [--json] [--format text|json|sarif] [--allow <rule>] [--deny <rule>] [--fix] [--lang vi|en|ja|zh|ko] <tệp|thư-mục>...`.
- Rule ổn định `L001`..`L005`:
  - `L001 unused-var`: biến ràng buộc bởi `let`/`var` không dùng (**chỉ** `let`/`var`, kể cả destructuring
    trong `let`; không kiểm tham số hàm/lambda, biến `for`, mẫu `match`/`if let`; tên bắt đầu `_` bỏ qua).
  - `L002 unreachable-code`: câu lệnh sau `return`/`break`/`continue`/`panic` hoặc sau nhánh `if`/`match`
    luôn thoát.
  - `L003 unused-import`: mục `use`/`from ... use` không dùng (bỏ qua `pub use`/`pub(pkg) use`).
  - `L004 trailing-whitespace`: khoảng trắng/tab cuối dòng — rule duy nhất có gợi ý sửa, nên `--fix` hiện
    chỉ sửa `L004`.
  - `L005 must-use`: bỏ giá trị trả về của lời gọi/phương thức thuần — lấy trực tiếp từ chẩn đoán
    `VS0417` của bộ kiểm kiểu (không có phân tích must-use riêng).
- `--json` (= `--format json`, `schema_version: 1`), `--format sarif` (SARIF 2.1.0 một dòng, driver
  `vis-lint`); text có dạng `tệp:dòng:cột: mức[mã tên-rule]: thông điệp`.
- `--allow`/`--deny` nhận mã `L001`..`L005`, tên rule hoặc `all` (hỗ trợ danh sách phân tách bằng dấu
  phẩy); lặp lại thì cờ sau thắng; cờ CLI thắng `[lint] allow/deny` trong `vis.toml` gần đường dẫn đầu vào.
- `--fix` áp sửa an toàn rồi lint lại, in số lỗi đã sửa ra stderr; không đi với `--json`/`--format json|sarif`.
- `--lang` theo thứ tự `--lang` > `VIS_LANG` > `[diagnostics] lang` > `vi`; thông điệp rule có vi/en
  (ngôn ngữ khác rơi về vi), chẩn đoán trình biên dịch đủ 5 ngữ. Tệp có lỗi cú pháp/kiểu báo `VSxxxx`
  (rule `compile`, mức `error`) và không chạy rule HIR.
- Thư mục được duyệt đệ quy `.vis`/`.vish` (bỏ thư mục ẩn, `vendor`, `target`, `node_modules`; không đi
  symlink). Mã thoát: `0` sạch, `1` có chẩn đoán, `2` dùng sai/rule lạ/không đọc được tệp hoặc
  `vis.toml`/thư mục không có tệp `.vis`/`.vish`.

### 1.5 `vis test`: JUnit XML, snapshot `.snap` và các cờ mới (`ST-1377`, `ST-1383`, `0.13-6d`)

- `--reporter tap|json|junit` mở rộng nhận `junit`; thêm bí danh `--junit` và cờ `--junit-out <tệp>`
  (`--junit-out=<tệp>`).
- JUnit XML gồm một `<testsuite name="viscript" tests="N" failures="F" errors="0" skipped="0" time="…">`,
  mỗi ca một `<testcase name="…" time="…">` (giây, 3 chữ số lẻ), ca đỏ có
  `<failure message="…">…</failure>`; exit vẫn `0`/`1`/`2`.
- `--junit-out` ghi XML ra tệp độc lập với reporter stdout (mặc định stdout vẫn TAP; kết hợp được với
  `--reporter`/`--json-out`). `--junit`/`--junit-out` không đi với `--list`; `--reporter` lặp/giá trị lạ,
  `--junit` hoặc `--reporter junit` đi với `--json`, và `--junit-out` rỗng/lặp đều exit `2`.
- **Snapshot test `.snap`:** fixture `<tên>.snap` so **stdout thô byte-chính-xác** (không bỏ dòng SPDX,
  kể cả newline cuối) và **ưu tiên hơn** `<tên>.out` khi cả hai tồn tại; `.err`/`.trap`/`.out_prefix` giữ
  hành vi cũ và không dùng `.snap`. Lệch ⇒ ca đỏ kèm gợi ý dùng `--update-snapshots`.
- `--update-snapshots` (bí danh `--snapshot-update`): ghi đè `.snap` đã có bằng stdout thô (chỉ khi exit
  khớp) hoặc **tạo `.snap` mới** cho fixture chưa có `.out/.snap/.err/.trap/.out_prefix`; ghi nguyên tử,
  từ chối symlink/đích ngoài gốc test; báo `# snapshots: đã ghi N tệp .snap` ra stderr; **không đi với
  `--list` hoặc `--jobs > 1`** (exit 2); fixture chỉ có `.out` không tự đổi sang `.snap`.
- **Giới hạn:** stdout được đọc theo UTF-8 lossy trước khi so/ghi snapshot, nên byte không hợp lệ UTF-8
  có thể bị thay bằng ký tự thay thế — không dùng `.snap` để khoá output nhị phân thô.

### 1.6 `vis check --format text|json|sarif` (`ST-1378`, `0.13-6d`)

- `--format text` (mặc định, TAP 13), `--format json` (tương đương `--json`, schema v2), `--format sarif`
  xuất **SARIF 2.1.0 một dòng JSON** (`$schema` sarif-2.1.0, `runs[0].tool.driver.name = "vis"`, `rules`
  có `shortDescription`, `results` có `ruleId`/`level`/`message`/`locations`, kèm `fixes` khi chẩn đoán có
  `suggestion`). Hỗ trợ cả đường tệp lẫn `--stdin` (artifact `uri` là `-`), giữ quy ước exit/`--lang`.
- Từ chối bằng exit `2` (stdout rỗng): giá trị `--format` lạ, `--format` lặp lại, `--json` đi với
  `--format text|sarif`, `--with-help` ngoài JSON, `--fix` đi với `--json`/`--format sarif`.

### 1.7 REPL: trạng thái, `:load`, `fn main` và `await` cấp tệp (`ST-1372`)

- REPL giữ trạng thái cấp tệp qua lượt, kể cả đột biến trong `if`/`for`/biểu thức/gọi hàm; initializer
  `let`/`var` không chạy lại.
- `:load <tệp>` nạp cả tệp như một khối nguyên tử vào cùng phiên; lỗi kiểu/runtime không phá biến đã có
  và đột biến của lượt lỗi không được commit.
- `fn main` chỉ là hàm thường, không tự chạy mỗi lượt (gọi `main()` thủ công nếu cần).
- Top-level `await` chạy được trong REPL, kể cả task tạo ở lượt trước.

### 1.8 LSP auto-import `use std/<module>` (`ST-1374`)

- Completion gợi ý tên module chuẩn trần và hàm sau `<module>.`, kèm `additionalTextEdits` chèn
  `use std/<module>` vào sau pragma/comment `#` đầu tệp; không thêm trùng nếu đã `use`, tên module lạ
  không gợi ý (quy ước `use std/<module>` + `<module>.<fn>`).
- `codeAction` quick-fix dùng chung helper, phủ HIR và chẩn đoán `VS0301`; `goi_y.rs` được tách thành
  module nhỏ hơn (hành vi/API cũ giữ nguyên, không cần cấu hình client mới).

### 1.9 Plugin ABI v3 (`ST-1384`, `ADR-040`, `0.13-6`)

- `VIS_PLUGIN_ABI_V3 = 3` trong `crates/vis-plugin-abi`; host vẫn nhận plugin khai báo v1/v2
  (`abi_duoc_ho_tro(1|2|3)`), `VIS_PLUGIN_ABI_V1 = 1`/`VIS_PLUGIN_ABI_V2 = 2` giữ nguyên nghĩa cũ.
- **ABI tĩnh**: `PluginValue`, `Error`, `FuncDef` và chữ ký macro `#[vis::module]`/`#[vis::func]`
  **không đổi** so với v2 (plugin v2 tương thích nguồn); v3 bổ sung `CAP_KINDS` gồm
  `Dir|File|Net|Proc|Env|Term` (hàm `cap_kind_hop_le`) và thương lượng ABI ba lớp cho plugin WASI.
- **Thương lượng ABI ba lớp** (plugin động WASI): plugin phải export đúng **một** marker
  `vis_plugin_abi_v1` / `vis_plugin_abi_v2` / `vis_plugin_abi_v3`; host kiểm magic/version wasm và marker
  trước khi chạy, gọi chế độ `abi` để đọc đúng một dòng handshake `VIS_PLUGIN_ABI_V1=1` /
  `VIS_PLUGIN_ABI_V2=2` / `VIS_PLUGIN_ABI_V3=3`, rồi chế độ `manifest` (`abi=1|2|3`). Export, handshake và
  manifest phải khớp nhau và thuộc `{1,2,3}`; thiếu/đa marker, lệch nhau, phiên bản lạ ⇒ `VS0501` rõ ràng.
- **Manifest ABI v3** thêm 3 khoá tuỳ chọn, **chỉ hợp lệ khi `abi=3`** (manifest v1/v2 dùng khoá v3 ⇒
  `VS0501`):
  - `timeout_ms=1..=120000` (ms): hạn thực thi **thật** cho mỗi lượt `call` trong runner (không khai ⇒
    mặc định 20 000 ms; hết hạn ⇒ kill tiến trình con và báo `VS0501`).
  - `memory_max=1..=4294967296` (byte, tối đa 4 GiB): **kiểm tĩnh** trên section 5 của wasm — memory
    tối thiểu hoặc max khai báo (trang 64 KiB) vượt trần ⇒ `VS0501`; **không** giới hạn bộ nhớ động lúc
    chạy (non-goal).
  - `fuel=1..=1000000000000`: chỉ **parse/kiểm cấu trúc** và ghi nhận trong manifest; **chưa cưỡng chế
    runtime** (non-goal ghi rõ).
  Khoá lạ, khoá khai trùng, giá trị ngoài miền hoặc thiếu `ok`/`module=`/`abi=` ⇒ `VS0501`.
- Manifest chỉ nhận `cap=<Kind>;ro|rw` (hoặc `read`/`write`) với `Kind` ∈
  `Dir|File|Net|Proc|Env|Term`; kind lạ hoặc khai trùng ⇒ `VS0501`.
- `vis plugin check` in `abi: <1|2|3>`, và in thêm `timeout_ms:`, `memory_max:`, `fuel:` khi manifest v3
  khai các khoá tương ứng; `vis plugin run`/`check` vẫn tắt cứng khi `--strict-caps`/`--sandbox` (`VS0604`).
- **Giới hạn/non-goal:** bytes vẫn truyền trọn giá trị qua codec văn bản — **bytes streaming chưa làm**;
  sandbox WASI **vẫn chỉ trao `cap[Dir]`** tại `/cap0`, `/cap1`, … (không cấp net/proc/env/term/sqlite;
  các kind khác chỉ được kiểm cấu trúc trong manifest); chưa có test 3-OS đầy đủ cho mọi host plugin; bản
  `vis` phát hành vẫn không đăng ký sẵn plugin tĩnh.

```text
# Ví dụ manifest ABI v3 (stdout chế độ `manifest`)
module=calculator
abi=3
func=add;i64,i64;i64
cap=Dir;ro
timeout_ms=5000
memory_max=16777216
fuel=1000000000
ok
```

### 1.10 Cưỡng chế `cap[Env]` / `cap[Term]` (`ST-1387`, `ADR-039`, `0.13-5c`)

- **Khai báo:** `cap[Env]` trần hoặc `cap[Env] @ "*"` cho phép **mọi** biến; `cap[Env] @ "NAME"` cho phép
  **đúng tên** `NAME` (khớp chính xác); nhiều tham số `cap[Env]` hợp thành allowlist. `@` trên `cap[Env]`
  chỉ nhận **str literal** (`cap[Env] @ p"…"` ⇒ `VS0412`, mẫu `t0627`). `cap[Term]` **không** nhận `@`
  (`cap[Term] @ "x"` ⇒ `VS0412`, mẫu `t0044`); `(write)` chỉ dành cho `Dir`/`File`.
- **`std/env`** dưới chế độ quyền:
  - `env.get`/`env.has`/`env.get_or`/`env.require` kiểm theo **đúng tên biến**; thiếu quyền ⇒ trap
    `VS0604` (exit 2), thông điệp chỉ nêu **tên biến**, không bao giờ in giá trị bí mật.
  - `env.vars` cần ít nhất một `cap[Env]`; dưới allowlist chỉ trả các biến được phép (lọc trong `EnvGuard`,
    không rò biến khác); `cap[Env]` trần/`"*"` trả toàn bộ.
  - `env.os`/`env.arch` cần một `cap[Env]` bất kỳ (allowlist cũng đủ — không đọc giá trị biến nào).
  - `env.home_dir` cần `cap[Env]` toàn quyền hoặc allowlist khớp `HOME`/`USERPROFILE`; `env.temp_dir` cần
    toàn quyền hoặc allowlist khớp `TMPDIR`/`TMP`/`TEMP`.
  - `env.parse` là hàm thuần (phân tích chuỗi `.env`) nên **không** cần cap.
- **`cap[Term]`** cưỡng chế toàn bộ `std/term.*` (`supports_color`, `width`, `paint`, `table`) và
  `io.is_tty`, `io.read_line`, `io.read_stdin`; thiếu ⇒ trap `VS0604` (exit 2). `io.eprint`/`io.eprintln`,
  `print`/stdout và `std/log` (ghi stderr) **không** cần `cap[Term]`.
- **Cấu hình nội bộ:** `std/log`/`std/term` đọc 6 biến cấu hình cố định (`VIS_LOG_LEVEL`, `VIS_LOG_FORMAT`,
  `NO_COLOR`, `CLICOLOR`, `TERM`, `COLORTERM`) qua `EnvHost::get_cau_hinh` để không phá hành vi cũ; chương
  trình gọi trực tiếp `env.get("TERM")` (hoặc biến khác) **vẫn** cần `cap[Env]` cho tên đó.
- **Chế độ kiểm quyền:** `bat=true` khi `--strict-caps` (mặc định) **hoặc** chương trình khai ít nhất một
  `cap` — kể cả khi `--no-strict-caps`/`--audit-caps` đặt `siet=false` với cap loại khác thì mọi truy cập
  thiếu cap chuyên biệt vẫn fail-closed (`VS0604`). `bat=false` chỉ khi `--no-strict-caps` (hoặc
  `--audit-caps`) và chương trình **không khai cap nào** — khi đó giữ hành vi cũ (không chặn); `--audit-caps`
  ghi `[audit-caps] thiếu cap[Env]`/`[audit-caps] thiếu cap[Term]` ra stderr mà không chặn.
- **`--grant`:** `--grant tên=giá-trị` thay allowlist/root của cap `Env` đã khai (tên không khai ⇒ lỗi dùng,
  exit 2). Không có cách thêm cap chưa khai trên `main`.

**Trước** (`v0.12.0`, không cần khai cap cho env/terminal):

```text
fn main():
    let ten = env.get("USER")
    print(ten ?? "khong-co")
```

**Sau** (trên `main`, dưới `--strict-caps` mặc định — khai đúng biến cần dùng):

```python
use std/env
use std/term

fn main(e: cap[Env] @ "HOME", t: cap[Term]):
    let nha = env.get_or("HOME", "")
    print(nha)
    print(term.width("Việt"))
```

> Chương trình cũ chưa khai cap có thể chạy tạm bằng `--no-strict-caps` (chỉ khi **không** khai cap nào
> khác), hoặc rà bằng `--audit-caps` rồi thêm `cap[Env]`/`cap[Term]` đúng phạm vi. `cap[Term]` không
> nhận `@ "…"`; `cap[Env]` không nhận path literal `p"…"`.

### 1.11 IANA timezone/DST cho `std/time` (`ST-1385`, `ADR-037`, `0.13-4a`)

- Thêm 2 hàm vào `std/time` (`API-STD = 502/34`, mô hình lỗi `502 = 216 Result + 64 Option + 222 không kênh`):
  - `time.zone_offset(ms: int, tz: str) -> Result[int, Error]`: offset tại mốc UTC `ms` theo múi giờ IANA
    `tz`, trả về **phút** (dương = đông UTC). Ví dụ `Asia/Tokyo` = `540`; `America/New_York` = `-300`
    (giờ chuẩn, mùa đông) / `-240` (giờ hè, DST); `UTC`/`utc` luôn `0` trên mọi nền.
  - `time.format_rfc3339_zone(ms: int, tz: str) -> Result[str, Error]`: in
    `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` theo múi giờ `tz`; `UTC` in hậu tố `+00:00` (**không** in `Z`); đổi
    ngày/năm nhuận đúng; mốc mà giờ địa phương vượt dải năm `0000..=9999` ⇒ `Err`.
- **Provider TZif** thuần Rust (`crates/vis-core/src/tzif.rs`): đọc `/usr/share/zoneinfo` (Unix), override
  bằng `VIS_TZDIR` rồi `TZDIR` (**bắt buộc đường dẫn tuyệt đối**, nếu không ⇒ `Err`). Hỗ trợ TZif
  v1/v2/v3/v4, ưu tiên khối 64-bit, đọc `ttinfo` (`utoff`/`isdst`/`abbrind`) và footer POSIX TZ cơ bản.
  Tên múi giờ tương đối gồm `[A-Za-z0-9_+-]` ngăn bởi `/` (tối đa 255 byte/16 thành phần); canonicalize
  và từ chối `..`/đường dẫn tuyệt đối/`\`/symlink hoặc đường dẫn thoát gốc tzdb; chỉ đọc tệp thường
  ≤ **1 MiB**; cache theo luồng tối đa 32 mục (chỉ đọc gốc tzdb).
- **Giới hạn parser (không phải tzcode đầy đủ):** trước transition đầu dùng `type 0`; sau transition cuối
  (hoặc tệp không có transition) dùng footer POSIX TZ nếu parse được, footer lạ/không hỗ trợ fallback
  offset transition cuối (hoặc `type 0`); giây lẻ (chủ yếu LMT trước thế kỷ 20) bị cắt về phút. Không có
  tzdb (WASI/Windows/thiếu thư mục) ⇒ `Err` dữ liệu; `UTC`/`utc` luôn chạy. `--interp` ≡ VM.
- **Chưa có kiểu hạng nhất:** `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` vẫn chưa hợp
  nhất; `std/time` vẫn biểu diễn mốc bằng epoch `int` ms UTC; `std/toml` vẫn chưa hỗ trợ local
  date/time/local date-time. Đây là non-goal/hạn chế hiện hành.

```python
use std/time

fn main():
    match time.zone_offset(0, "UTC"):
        Ok(v): print(v)                         # 0
        Err(e): print(e.message)
    match time.format_rfc3339_zone(0, "UTC"):
        Ok(s): print(s)                         # 1970-01-01T00:00:00.000+00:00
        Err(e): print(e.message)
    match time.zone_offset(0, "../etc/passwd"):
        Ok(_): print("không được")
        Err(_): print("từ chối hợp lệ")
```

### 1.12 Stream adapter lười và bộ tiêu thụ (`ST-1386`, `ADR-036`, `0.13-3b`)

- `stream[T]` tăng từ 8 lên **20 phương thức lõi**: 8 gốc (`map`, `filter_map`, `filter`, `take`,
  `skip`, `collect`, `count`, `first`) + 12 mới:
  - **Lười:** `flat_map(fn(T) -> list[U]) -> stream[U]`, `take_while(fn(T) -> bool) -> stream[T]`,
    `drop_while(fn(T) -> bool) -> stream[T]`, `enumerate() -> stream[tuple[int, T]]` (cặp giống
    `list.enumerate`, in dạng `[[0, x], …]`; hỗ trợ `for (i, x) in ...`), `chain(stream[T] | list[T]) ->
    stream[T]`, `zip(stream[T] | list[T]) -> stream[tuple[T, T]]`.
  - **Tiêu thụ:** `fold(init, fn(acc, x) -> U) -> U` (fold trái), `any(fn(T) -> bool) -> bool`,
    `all(fn(T) -> bool) -> bool`, `find(fn(T) -> bool) -> T?`, `last() -> T?`, `nth(int) -> T?`
    (`nth` âm/ngoài biên ⇒ `None`).
- Tyck kiểm callback/arity/kiểu (`VS0412`/`VS0401`); callback `flat_map` phải trả `list[U]`; parity
  interp ≡ VM; GC xử lý `StreamOp` mới; `size_of::<Value>() == 32` giữ nguyên. `vis doc --std --methods`
  xuất **97 phương thức lõi** (96 hàng `METHODS` + `SHOW_UNIVERSAL`) so với 85 trước đây.
- **Giới hạn:** `flat_map` chỉ nhận callback trả `list[U]` (chưa trả stream); chưa có trait
  `Iterator[T]`/`Iterable`, `.lazy()`, `for await`, `stream[Result[T, E]]`/`try_*`; `zip` có thể kéo
  thừa một phần tử phía dài hơn khi bên ngắn cạn.

```python
fn main():
    print([1, 2, 3].stream().flat_map(x => [x, x * 10]).collect())
    print([1, 2, 3, 4].stream().take_while(x => x < 3).collect())
    print(["a", "b"].stream().enumerate().collect())
    print([1, 2, 3].stream().fold(0, (acc, x) => acc + x))
    print([1, 2, 3].stream().find(x => x > 1))
```

### 1.13 Derives `Default` / `Ord` / `Hash` (`ST-1388`, `ADR-038`, `0.13-2a`)

- `type`/`enum` cụ thể và generic nhận `derives Eq, Show, Json, Default, Ord, Hash`; derive lạ vẫn bị
  từ chối (`VS0403`, mẫu `t0080`). Trait chuẩn mới `Default`/`Ord`/`Hash` cũng `impl` tay được và dùng
  làm ràng buộc generic `[T: Default]`/`[T: Ord]`/`[T: Hash]`.
- **`Default`**: `T.default()` hoặc `T.default[int]()` (generic theo instantiation concrete) dựng giá
  trị mặc định — primitive (`int` 0, `float` 0.0, `bool` false, `str` `""`, `bytes` `b""`, `path` `p""`,
  `char` `'\0'`, `size` `0b`, `duration` `0ms`, `percent` `0pct`, `()`), container rỗng
  (`list`/`set`/`map`), `Option` `None`, `Result` ưu tiên `Ok(default T)` nếu được, ngược lại `Err(default E)`,
  record dựng đủ trường, enum chọn **biến thể đầu tiên** khai báo dựng được; hỗ trợ record/enum/container
  lồng nhau. Từ chối trường/biến thể kiểu hàm, `cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait`,
  đệ quy vô hạn hoặc enum không có biến thể dựng được ⇒ `VS0403` (`t0630` cho trường, `t0631` cho enum).
  **Chưa có** attribute `#[default]`; trường là instantiation generic lồng chưa dò sâu.
- **`Ord`**: sinh `cmp(self, other) -> int` trả `-1/0/1`; so lexicographic theo thứ tự trường/variant khai
  báo; hỗ trợ lồng `list`/`set`/`map`/`Option`/`Result`/record/enum (set/map không phụ thuộc thứ tự chèn).
  Từ chối `float`/hàm/`cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait` ở mọi độ sâu ⇒ `VS0403`,
  mẫu `t0628`.
- **`Hash`**: sinh `hash(self) -> int` FNV-1a 64-bit, trả `int` 63-bit không âm, ổn định; set/map băm
  không phụ thuộc thứ tự chèn; hỗ trợ lồng như `Ord`; từ chối `float`/hàm/kiểu không băm ổn định ⇒
  `VS0403`, mẫu `t0629`.
- Thêm phương thức phổ quát `x.cmp(y)` / `x.hash()` và ràng buộc `[T: Ord]`/`[T: Hash]`; `impl` người
  dùng ưu tiên hơn derives. Lưu ý `t0627` là thông điệp `cap[Env] @` của `ST-1387`, **không** dùng cho
  derive; `t0628`..`t0631` là các mẫu derive mới.

```python
type Diem derives Default, Ord, Hash:
    x: int
    y: str

fn main():
    let d: Diem = Diem.default()
    print(d)
    let e: Diem = {x: 1, y: "a"}
    print(e.cmp(d) > 0)
    print(e.hash() == e.hash())
```

### 1.14 Profiler subset `vis run --profile <tệp>` (`ST-1390`, `ADR-040`, `0.13-6d`)

- Cờ `--profile <tệp>` hoặc `--profile=<tệp>` ghi **báo cáo hồ sơ JSON một dòng + newline** sau khi runtime
  chạy; khoá cố định đúng thứ tự: `schema_version` (= 1), `engine` (`vm`/`interp`), `steps` (bước thật của
  engine), `elapsed_us` (micro-giây đồng hồ tường quanh đúng lời gọi runtime), `exit_code`, `stdout_bytes`,
  `stderr_bytes` (chỉ dòng chẩn đoán/trap của engine, không gồm TAP/`--time`/cảnh báo quyền),
  `functions` (mảng `{name, calls}` đếm lời gọi hàm người dùng thật, sắp theo **byte tên**, bỏ tiền tố
  module/kiểu và hậu tố `$async`; closure/lambda ẩn danh ghi `<lambda>`). Không timestamp.
- Quy tắc: lặp cờ/đường rỗng/thiếu giá trị ⇒ exit 2; không đi với `--dry`/`--dump-bytecode`/`--dump-deps`
  (exit 2); cho phép `--interp`, `--stdin`, `-e`, `--tap`, `--time`, `--sandbox`; lỗi nạp/parse/tyck/
  codegen trước runtime **không ghi** tệp; lỗi ghi tệp ⇒ stderr + exit 2; khi thành công không đổi
  stdout/stderr/mã thoát chương trình. Bộ đếm bật/tắt thread-local, không đổi `VBC1`/cache key.
- **Giới hạn:** `--workers > 1` có thể không cộng lời gọi worker vào `functions`; entry async đặc biệt
  có thể thiếu `main`; đây là subset tối thiểu, debugger DAP/coverage lcov vẫn non-goal.

```sh
vis run --profile ho-so.json app.vis
# ho-so.json (một dòng): {"schema_version":1,"engine":"vm","steps":...,"elapsed_us":...,
#   "exit_code":0,"stdout_bytes":...,"stderr_bytes":0,"functions":[{"name":"...","calls":...}]}
```

## 2. Bảng thay đổi API/hành vi

| Hạng mục | Trước (`v0.12.0`) | Trên `main` (`0.13.0` chưa phát hành) |
|---|---|---|
| `ref(expr)` | Hạ thành chính `expr` (identity) | Tạo ô nhớ heap `ref[T]` thật (phá vỡ tương thích) |
| Kiểu `ref[T]`/`weak[T]` | `VS0303` “chưa hỗ trợ” | Hợp lệ; phương thức `get/set/replace/weak/is_alive`, `upgrade/is_alive` |
| `weak(x)` | Chưa có | Builtin nhận `ref[T]` ⇒ `weak[T]` |
| `defer <expr>` | Chưa có | Từ khoá mềm đầu câu; LIFO theo phạm vi lexical; `fmt`/`check`/`run` |
| `API-STD` | `461` hàm / `29` module | **`502` hàm / `34` module** (`+std/text`, `std/compress`, `std/coll`, `std/testing`, `std/shell`; `net` UDP/DNS; `time` RFC3339 + IANA/DST `zone_offset`/`format_rfc3339_zone`; `crypto.blake3*`; `toml` offset date-time) |
| Mô hình lỗi stdlib | `461 = 181 + 64 + 216` | `502 = 216 Result + 64 Option + 222 không kênh` |
| `vis check --format` | `--json` / TAP | Thêm `--format text\|json\|sarif` (SARIF 2.1.0) |
| `vis lint` | Chưa có | Lệnh mới; rule `L001`..`L005`; `--json`/`--format sarif`; `--allow/--deny`; `--fix` chỉ L004 |
| `vis test` | TAP/JSON; fixture `.out`/`.err` | Thêm JUnit (`--reporter junit`/`--junit`/`--junit-out`), snapshot `.snap`, `--update-snapshots`/`--snapshot-update` |
| REPL | Lỗi có thể làm mất trạng thái; `fn main` chạy? | Trạng thái qua lượt và `:load` nguyên tử; `fn main` không tự chạy; top-level `await` |
| LSP | Gợi ý module/hàm nhưng không tự chèn `use` | Completion/quick-fix tự chèn `use std/<module>` bằng `additionalTextEdits` |
| Plugin ABI | `VIS_PLUGIN_ABI_V2 = 2` (nhận V1) | **`VIS_PLUGIN_ABI_V3 = 3`** (nhận V1/V2); thương lượng export/handshake/manifest; manifest v3 `timeout_ms`/`memory_max`/`fuel`; `vis plugin check` in thêm các khoá |
| `cap[Env]`/`cap[Term]` | Chưa cưỡng chế (env/terminal luôn đọc được) | Cưỡng chế thật dưới chế độ quyền: `cap[Env]` theo tên/allowlist (lọc `env.vars`), `cap[Term]` cho `term.*` + `io.is_tty`/`read_line`/`read_stdin`; thiếu ⇒ `VS0604` |
| `std/time` IANA/DST | Không có (chỉ offset cố định ±23:59) | **2 hàm mới** `time.zone_offset(ms, tz)` (phút) và `time.format_rfc3339_zone(ms, tz)` (`±HH:MM`, UTC `+00:00`); TZif v1–v4, `VIS_TZDIR`/`TZDIR`, chặn traversal/symlink/>1 MiB; thiếu tzdb/Windows/WASI ⇒ `Err`; **chưa có** kiểu `datetime`/`instant`/`timezone` |
| `stream[T]` | 8 phương thức lõi | **20 phương thức** (+`flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip`, `fold`, `any`, `all`, `find`, `last`, `nth`); tyck kiểm callback (`VS0412`/`VS0401`), parity interp≡VM, `Value` 32B; chưa có `Iterator[T]`/`for await`/`.lazy()`; `zip` có thể kéo thừa 1 phần tử phía dài |
| Derives | `Eq`, `Show`, `Json` | Thêm **`Default`/`Ord`/`Hash`** cho `type`/`enum` concrete + generic; `T.default()`/`T.default[int]()`, `cmp(self, other) -> int` (-1/0/1), `hash(self) -> int` FNV-1a 64-bit 63-bit; `x.cmp(y)`/`x.hash()`, bound `[T: Ord]`/`[T: Hash]`; `float`/`fn` bị chối (`t0628`/`t0629`), `Default` lỗi `t0630`/`t0631`; chưa có `#[default]` |
| Profiler | Chưa có | `vis run --profile <tệp>`/`--profile=<tệp>` ghi JSON một dòng `schema_version/engine/steps/elapsed_us/exit_code/stdout_bytes/stderr_bytes/functions`; không đi `--dry`/`--dump-*`; lỗi trước runtime không ghi; chưa có DAP/coverage lcov |

## 3. Trước/sau: ví dụ chuyển đổi

### 3.1 `ref(x)` và ô nhớ

```text
# Trước (0.12) — identity, không có ô nhớ dùng chung
var x = 1
let r = ref(x)   # r == 1
```

```python
# Sau (main) — ô nhớ thật
fn main():
    let r = ref(1)
    let r2 = ref(1)
    r.set(2)
    print(r.get(), r == r2)  # 2 false
```

### 3.2 `defer` dọn tài nguyên

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    let tam = "tmp-defer.txt"
    defer match fs.remove(tam):
        Ok(_): ()
        Err(_): ()
    match fs.write(tam, "x"):
        Ok(_): ()
        Err(e): print(e.message)
    # khi rời main: fs.remove("tmp-defer.txt") chạy LIFO
```

### 3.3 `use std/<module>` (không dùng cú pháp dấu chấm cũ)

```python
use std/text

fn main():
    match text.normalize("ệ", "NFD"):
        Ok(s): print(s.len())
        Err(e): print(e.message)
```

> Quy ước chuẩn luôn là `use std/<module>` rồi gọi `<module>.<fn>`; dạng dấu chấm cũ
> (`use std.fs`) đã bị từ chối bằng `VS0201` từ `0.7.0`.

### 3.4 Plugin ABI v3: manifest tương thích và trường hợp lỗi

```text
# Manifest v2 (v0.12.0) — vẫn chạy trên main
module=calc
abi=2
func=add;i64,i64;i64
cap=Dir;ro
ok

# Manifest v3 — hợp lệ vì abi=3; dùng timeout_ms/memory_max/fuel tuỳ chọn
module=calc
abi=3
func=add;i64,i64;i64
cap=Dir;ro
timeout_ms=10000
memory_max=33554432
ok

# LỖI VS0501: khoá timeout_ms trên manifest abi=2 (khoá v3 chỉ hợp lệ với abi=3)
```

- Nếu nâng plugin lên v3: export đúng một marker `vis_plugin_abi_v3`, handshake trả đúng một dòng
  `VIS_PLUGIN_ABI_V3=3`, manifest khai `abi=3`; cập nhật `vis plugin check` để thấy `abi: 3` và các dòng
  `timeout_ms:`/`memory_max:`/`fuel:` nếu khai.
- Nhớ rằng `fuel` hiện chỉ được kiểm cú pháp/giá trị, chưa giới hạn thực thi; `memory_max` chỉ kiểm tĩnh
  kích thước memory khai trong wasm; WASI sandbox vẫn chỉ cấp `cap[Dir]` qua `--cap-dir`.

### 3.5 `cap[Env]`/`cap[Term]`: nâng cấp mã đọc env/terminal

```text
# Trước — chạy không cần cap ở 0.12.0
use std/env
fn main():
    print(env.get("API_KEY") ?? "")
```

```python
# Sau — khai đúng tên biến cần đọc (allowlist)
use std/env

fn main(api: cap[Env] @ "API_KEY"):
    print(env.get_or("API_KEY", ""))
```

- Với `env.vars`, dùng `cap[Env] @ "A"`/`"B"` để chỉ nhận các biến cần thiết (hoặc `cap[Env]`/`@ "*"` khi
  thực sự cần toàn bộ); `env.os`/`env.arch` chỉ cần một `cap[Env]` bất kỳ.
- Với CLI tương tác (`io.read_line`/`io.read_stdin`/`io.is_tty`) và trang trí (`term.paint`,
  `term.width`, `term.supports_color`, `term.table`), thêm tham số `cap[Term]` trên `main`.
- Có thể chạy `vis run --audit-caps <tệp>` trước để liệt kê chỗ thiếu cap (không chặn), rồi bổ sung dần;
  tránh để chế độ `--no-strict-caps` trong CI/sản phẩm.

### 3.6 `std/time` IANA/DST: trước/sau

```text
# Trước (0.12.0) — chỉ có offset cố định hoặc tự cộng ms
let ms = time.parse_rfc3339("2026-01-15T12:00:00Z")
print(ms)  # 1768478400000
```

```python
# Sau (main) — đọc tzdb IANA tại mốc UTC
use std/time

fn main():
    let ms = match time.parse_rfc3339("2026-01-15T12:00:00Z"):
        Ok(v): v
        Err(_): 0
    match time.zone_offset(ms, "America/New_York"):
        Ok(v): print(v)                         # -300 (EST)
        Err(e): print(e.message)
    match time.format_rfc3339_zone(ms, "Asia/Tokyo"):
        Ok(s): print(s)                         # 2026-01-15T21:00:00.000+09:00
        Err(e): print(e.message)
```

- Trên Windows/WASI hoặc máy thiếu tzdb: các hàm trả `Err`; `"UTC"`/`"utc"` vẫn `Ok` (0 / `+00:00`).
  Không cần đổi mã cũ dùng offset cố định; chỉ dùng `zone_offset`/`format_rfc3339_zone` khi thật sự cần
  IANA/DST.

### 3.7 Stream adapter lười

```python
fn main():
    print([1, 2, 3].stream().flat_map(x => [x, x * 10]).collect())  # [1, 10, 2, 20, 3, 30]
    print([1, 2, 3, 4].stream().take_while(x => x < 3).collect())   # [1, 2]
    print([1, 2].stream().chain([3, 4]).collect())                   # [1, 2, 3, 4]
    print([1, 2].stream().zip([10, 20]).collect())                   # [[1, 10], [2, 20]]
    print([1, 2, 3, 4].stream().fold(0, (a, x) => a + x))            # 10
```

### 3.8 Derives `Default`/`Ord`/`Hash`

```python
type Diem derives Default, Ord, Hash:
    x: int
    y: str

fn main():
    let d: Diem = Diem.default()
    print(d)                              # Diem(x: 0, y: )
    let a: Diem = {x: 1, y: "a"}
    let b: Diem = {x: 2, y: "a"}
    print(a.cmp(b))                       # -1
    print(a.hash() == a.hash())           # true
```

### 3.9 `vis run --profile`

```sh
vis run --profile ho-so.json app.vis
vis run --profile=ho-so.json --interp app.vis
```

Hồ sơ ghi sau khi runtime chạy; không dùng chung với `--dry`/`--dump-bytecode`/`--dump-deps`.

## 4. Việc cần làm khi thử `main` / khi `0.13.0` phát hành

1. **Không có `vis migrate`.** Kiểm lại mã dùng `ref(...)`: nếu trước đây dựa vào identity cũ (giá trị thô),
   hãy bỏ `ref` hoặc dùng đúng `ref[T]` như ô nhớ (`get`/`set`/`replace`). Không cần sửa `vis.toml`/`vis.lock`
   cho các tính năng đã hợp nhất (tuỳ chọn thêm `[lint] allow/deny`).
2. Trong CI có thể dùng `vis lint --format sarif`, `vis check --format sarif` và
   `vis test --reporter junit` (hoặc `--junit-out`) song song với TAP/JSON hiện có; thêm
   `vis test --update-snapshots` khi chủ đích cập nhật `.snap` (không đi với `--jobs > 1`/`--list`).
3. Nếu dùng `vis lint`: lưu ý `L001` chỉ quét `let`/`var`, `L005` phụ thuộc `VS0417`, và `--fix` hiện
   chỉ an toàn cho `L004` (trailing whitespace).
4. Với LSP: không cần cấu hình client mới; client hỗ trợ `additionalTextEdits` sẽ tự chèn
   `use std/<module>` khi chấp nhận completion/quick-fix.
5. Với REPL: nếu trước đây dựa vào việc `fn main` tự chạy, hãy gọi `main()` thủ công; lỗi trong `:load`
   hoặc một lượt không còn làm mất biến đã có.
6. Với `std/text`: kiểm lại nếu so khớp casefold cần đầy đủ Unicode hoặc tách grapheme đúng chuẩn UAX #29
   cho Hangul/Indic/keycap; `std/compress` trả `Err` khi dữ liệu hỏng hoặc đầu ra vượt 64 MiB;
   `std/testing` trả `Result[(), Error]` không panic; `std/coll` trả `Err` khi list không sắp/`NaN`;
   `std/shell` từ chối NUL và không thực hiện expansion; `net.udp_recv_from` yêu cầu UTF-8 hợp lệ.
7. Với `defer`: tránh dựa vào `defer` để chạy khi trap/`panic`/task bị huỷ (chưa chạy trên các đường đó).
8. Với cưỡng chế `cap[Env]`/`cap[Term]` (`ST-1387`): trên `main` mặc định bật `--strict-caps`, nên chương
   trình gọi `std/env` (`get`/`has`/`get_or`/`require`/`vars`/`os`/`arch`/`home_dir`/`temp_dir`),
   `std/term.*` hoặc `io.is_tty`/`io.read_line`/`io.read_stdin` phải khai `cap[Env]`/`cap[Term]` trên `main`
   (xem §1.10/§3.5); thiếu ⇒ trap `VS0604` (exit 2). `env.parse`, `io.eprint`/`io.eprintln`, `print`/stdout,
   `std/log` không cần `cap[Term]`. Chạy thử bằng `--audit-caps` để rà trước; `--no-strict-caps` chỉ nới khi
   chương trình không khai cap nào khác (có cap loại khác vẫn fail-closed).
9. Với plugin ABI v3 (`ST-1384`): plugin v1/v2 vẫn chạy; muốn dùng manifest v3 (`timeout_ms`, `memory_max`,
   `fuel`) phải khai `abi=3` và export/handshake/manifest đều v3 (xem §1.9/§3.4). `fuel` **chưa được cưỡng
   chế runtime**, `memory_max` chỉ kiểm tĩnh trên wasm, bytes streaming chưa làm, WASI vẫn chỉ trao
   `cap[Dir]`; bản `vis` phát hành chưa đăng ký sẵn plugin tĩnh.
10. **Phần chưa hợp nhất/non-goal trên `main`** (không được xem là đã có): `Future[T]` lười/`Task[T]`
    redesign, `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, cú pháp `select {}`/`std/sync`, kiểu hạng
    nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` và TOML local date/time/local
    date-time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho
    std, `@cfg`, `Decimal`, ViShell job control (`&`, `jobs`/`fg`/`bg`/`kill`), debugger DAP/coverage lcov;
    soak 24h/fuzz 8h chưa chạy trên bản này — đang làm hoặc non-goal theo kế hoạch `0.13.0`; khi phát
    hành, bản nâng cấp đầy đủ (kể cả thay đổi phá vỡ tương thích có kiểm soát theo `ADR-035`..`ADR-041`)
    sẽ được bổ sung vào tài liệu này và `docs/COMPATIBILITY.md`.
11. **Với `std/time` IANA/DST (`ST-1385`):** dùng `time.zone_offset(ms, tz)` / `time.format_rfc3339_zone(ms, tz)`
    cho tzdb chuẩn (`/usr/share/zoneinfo` hoặc `VIS_TZDIR`/`TZDIR` tuyệt đối); thiếu tzdb/Windows/WASI ⇒
    `Result` `Err` (đừng unwrap mù), `"UTC"`/`"utc"` luôn chạy; chưa có kiểu hạng nhất `datetime`/`instant`/
    `timezone`, TOML local date/time vẫn là chuỗi/lỗi.
12. **Với `stream[T]` (`ST-1386`):** 20 phương thức lõi đã có; `flat_map` chỉ nhận callback trả `list[U]`,
    chưa có `Iterator[T]`/`Iterable`/`.lazy()`/`for await`/`stream[Result]`/`try_*`; cẩn thận `zip` có thể
    kéo thừa một phần tử phía dài khi bên ngắn cạn.
13. **Với derives `Default`/`Ord`/`Hash` (`ST-1388`):** dùng `T.default()`/`T.default[int]()` (generic phải
    gọi theo instantiation), `x.cmp(y)`/`x.hash()` hoặc bound `[T: Ord]`/`[T: Hash]`; `float`/`fn` bị chối
    cho `Ord`/`Hash`, `Default` chối trường fn/đệ quy vô hạn/enum không dựng được (`VS0403` với `t0628`..
    `t0631`); chưa có `#[default]` và generic lồng chưa dò sâu.
14. **Với `vis run --profile <tệp>` (`ST-1390`):** đọc JSON một dòng sau runtime (`schema_version`, `engine`,
    `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions`); không đi với `--dry`/
    `--dump-bytecode`/`--dump-deps`; lỗi trước runtime không ghi; `--workers > 1` có thể không cộng worker
    vào `functions`, entry async đặc biệt có thể thiếu `main`; debugger DAP/coverage lcov chưa có.
15. **Giới hạn đã biết của tính năng mới:** `ref` chưa được `CycleTracker` thu hồi chu trình (dùng `weak`
    để phá vòng); `defer` chưa chạy khi trap/`Pending`; `std/compress` trần 64 MiB; `std/shell.split_posix`
    không expansion/line-continuation/glob, `quote_windows` không phải escaping `cmd.exe`; `crypto.blake3`
    chưa keyed/derive/XOF/SIMD; `time` có hàm IANA/DST nhưng parser TZif là subset (footer POSIX cơ bản,
    fallback transition cuối/type 0, giây lẻ LMT cắt phút), chưa có kiểu `datetime`/`instant`/`timezone`;
    `toml` chưa hỗ trợ local date/time; snapshot `.snap` đọc stdout UTF-8 lossy; plugin ABI v3: `fuel` chưa
    cưỡng chế runtime, `memory_max` chỉ kiểm tĩnh, bytes streaming chưa làm, WASI vẫn chỉ trao `cap[Dir]`;
    `cap[Term]` không nhận `@` và `cap[Env] @` chỉ nhận str literal.

## 5. Tài liệu liên quan

- Hợp đồng tương thích & trạng thái `main`: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)
- Đặc tả ngôn ngữ/CLI: [`../SPEC.md`](../SPEC.md), §3.2/§4.1/§4.9 (ngôn ngữ), §8.3 (thư viện chuẩn) và §9 (CLI)
- Sổ tay CLI: [`cli.md`](cli.md)
- Thư viện chuẩn: [`thu-vien-chuan.md`](thu-vien-chuan.md)
- LSP JSON-RPC: [`lsp-jsonrpc.md`](lsp-jsonrpc.md)
- ADR liên quan: [`ADR-035`](../adr/ADR-035-bo-nho-ref-weak-va-defer.md),
  [`ADR-036`](../adr/ADR-036-async-future-iterator-select.md),
  [`ADR-037`](../adr/ADR-037-thoi-gian-va-mui-gio.md),
  [`ADR-038`](../adr/ADR-038-kieu-loi-va-cong-thai-hoc.md),
  [`ADR-039`](../adr/ADR-039-stdlib-mang-cap-va-dependency.md),
  [`ADR-040`](../adr/ADR-040-cong-cu-lsp-abi-va-phat-hanh.md)
- Kế hoạch `0.13.0` (chưa hoàn tất): [`../../agent/KE-HOACH-0.13.0.md`](../../agent/KE-HOACH-0.13.0.md)
- Hợp đồng/chữ ký chuẩn: [`../../agent/API-STD.txt`](../../agent/API-STD.txt)
