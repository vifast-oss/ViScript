<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Sổ tay dùng CLI `vis`

**Tiếng Việt** · [English](../en/cli.md) · [日本語](../ja/cli.md) · [简体中文](../zh/cli.md) · [한국어](../ko/cli.md)

Trang này là **hướng dẫn thực hành** cho các lệnh thường dùng. Cấu trúc dự án (module, test/sem, pkg, CI): [`xu-ly-du-an.md`](xu-ly-du-an.md). Đặc tả chuẩn tắc đầy đủ
nằm ở [`SPEC.md`](../SPEC.md) §9; trang này chỉ đưa ví dụ và mẹo CI.

## 0. Một phút làm quen

```sh
vis --version            # vis 0.32.0
vis run chao.vis         # chạy (mặc định VM + cache)
vis check chao.vis       # chỉ kiểm cú pháp + kiểu
vis fmt --check chao.vis # CI: mã đã đúng định dạng chưa
vis test                 # chạy bộ test gần nhất (mặc định test/sem); --reporter tap|json|junit chọn định dạng
vis lint app.vis         # lint tĩnh L001..L005 (--json/--format sarif, --allow/--deny, --fix)
vis completion bash      # in script hoàn thành shell (bash|zsh|fish|powershell)
```

Ba quy ước dễ nhầm:

- `vis <tệp.vis|.vish|.visb>` tương đương `vis run <tệp…>`.
- Mọi thứ **sau `--`** là đối số của chương trình, không phải cờ của `vis`.
- Ví dụ dùng `sh`; trên PowerShell thay `< tệp` bằng `Get-Content tệp |`, `VAR=…` bằng
  `$env:VAR=…`, và `jq`/`sort` bằng lệnh PowerShell tương đương.
- Mã thoát: `0` sạch; `1` có chẩn đoán (`check`/compiler), `main` trả `Result.Err`, test đỏ hoặc `fmt --check` cần sửa;
  `2` dùng sai CLI (kể cả `run` gặp lỗi cú pháp/kiểu; cap bị từ chối `VS0604`, là `2`); `3` không cưỡng chế được sandbox kernel;
  `4` `--sandbox-check` không đọc được trạng thái LSM; `101` trap runtime; `130` Ctrl-C trong REPL. Với `vis run` native (feature `http2`), `SIGINT`/`SIGTERM` cho mã `130`/`143`; nếu đang có `http.serve`, tín hiệu đầu drain mềm rồi thoát `0`, tín hiệu lần hai thoát ngay `130`/`143`.

## 1. Chạy chương trình

```sh
vis run app.vis
vis run app.vis -- --ten Minh --lan 3   # main(args) nhận ["--ten","Minh","--lan","3"]
vis run --interp app.vis                # engine thông dịch HIR (đối chiếu/debug)
vis run --no-cache app.vis              # VM (mặc định), không đọc/ghi cache
vis run -e 'print("hi")'                # mã inline, không cache
vis run --stdin < app.vis               # đọc chương trình từ stdin
vis run --time app.vis                  # thêm "# time: …" ra stderr
vis run --profile ho-so.json app.vis    # ghi hồ sơ JSON một dòng sau runtime
```

- `--strict-caps` bật mặc định; `--no-strict-caps` tắt tường minh (cảnh báo chỉ khi chương trình dùng `use pkg/...`).
- `--dry` in danh sách capability rồi thoát; `--sandbox-check` in chẩn đoán sandbox.
- `--explain-perms` in giải thích quyền đã cấp/bị chặn khi chạy.
- `--sqlite-debug` in banner phiên bản SQLite và thông điệp thô từ SQLite (không trùng chức năng với `--explain-perms`).
- `--tap` xuất TAP 13 cho một lần chạy.
- `VIS_WORKERS`/`--workers` chọn số worker; `--max-budget` đặt ngân sách bước chạy (mặc định **40.000.000**; vượt ngưỡng ⇒ `VS0510`, exit 101); `--unlimited-budget` tắt giới hạn ngữ nghĩa.
- `VIS_SSRF_GUARD=1` bật guard SSRF/DNS pinning: chặn đích loopback/private/link-local/unspecified/multicast/CGNAT/tài liệu (kể cả IPv4-mapped IPv6 `::ffff:127.0.0.1`), kiểm sau phân giải và nối đúng địa chỉ đã duyệt; mặc định tắt.
- `--dump-bytecode` in bytecode; `--dump-deps` in đồ thị phụ thuộc.
- `--sandbox` chạy trong sandbox; `--audit-caps` ghi truy cập thiếu cap (`[audit-caps] thiếu cap[...]`, gồm `cap[Env]`/`cap[Term]`) mà không chặn.
- `--grant <tên>=<giá-trị>` **thay root/allowlist** của cap đã khai (gồm `cap[Dir]`/`cap[Net]`/`cap[Proc]`/`cap[Env]`, vd `--grant e=HOME`) — không thêm quyền mới; tên không khai là lỗi dùng (exit 2).
- `--profile <tệp>` / `--profile=<tệp>` (từ `v0.14.0`, `ST-1390`): ghi báo cáo hồ sơ JSON **một dòng** sau khi runtime chạy, khoá cố định đúng thứ tự `schema_version` (= 1), `engine` (`vm`/`interp`), `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions` (mảng `{name, calls}` đếm lời gọi hàm người dùng, sắp theo byte tên; bỏ tiền tố module/kiểu và hậu tố `$async`, closure/lambda ghi `<lambda>`). Dùng được với `--interp`, `--stdin`, `-e`, `--tap`, `--time`, `--sandbox`; **không** đi với `--dry`/`--dump-bytecode`/`--dump-deps` (exit 2); lặp cờ, đường rỗng hoặc thiếu giá trị ⇒ exit 2; lỗi nạp/parse/tyck/codegen trước runtime không ghi tệp; lỗi ghi tệp ⇒ stderr + exit 2; khi thành công không đổi stdout/stderr/exit chương trình. Từ `ST-1398`: đếm đủ worker (`--workers > 1`) và entry async (`async fn main`); debugger DAP/coverage lcov chưa có.
- Từ `v0.14.0`, cưỡng chế `cap[Env]`/`cap[Term]` (`ST-1387`): `env.get/has/get_or/require` cần `cap[Env]` đúng tên (trần/`@ "*"` cho mọi biến, nhiều `@ "NAME"` hợp allowlist); `env.vars` lọc theo allowlist; `std/term.*` + `io.is_tty`/`io.read_line`/`io.read_stdin` cần `cap[Term]`; thiếu ⇒ trap `VS0604` (chỉ nêu tên biến). `env.parse`, `io.eprint`/`eprintln`, `print`/stdout, `std/log` không cần `cap[Term]`.

## 2. Kiểm tra trước khi chạy

```sh
vis check app.vis
vis check --syntax app.vis          # chỉ lex/parse, bỏ kiểm kiểu
vis check --no-extern app.vis       # tắt chương trình ngoài
vis check --json app.vis            # một object JSON nén cho CI
vis check --json --with-help app.vis  # thêm cause/fix cho cả 59 mã
vis check --json --with-help --lang en app.vis  # cause/fix tiếng Anh
vis check --lang en app.vis                     # câu chẩn đoán tiếng Anh (ST-825)
vis run --lang ja app.vis                       # câu chẩn đoán tĩnh tiếng Nhật
vis check --fix app.vis             # áp gợi ý sửa máy đọc được (suggestion)
vis fix app.vis                     # alias ngắn của `check --fix`
vis check --fix --dry-run app.vis   # chỉ liệt kê; exit 1 nếu còn gợi ý
vis check --stdin < app.vis
vis check --format sarif app.vis    # SARIF 2.1.0 một dòng JSON (cùng --stdin)
vis check --format json app.vis     # tương đương --json (schema v2)
```

Mặc định `vis check` in TAP (`ok 1 - <tệp>` / `not ok 1 - <tệp>` + chẩn đoán). `--format text|json|sarif` chọn định dạng đầu ra: `text` là TAP 13, `json` tương đương `--json` (schema v2), `sarif` xuất **SARIF 2.1.0 một dòng JSON** (`runs[0].tool.driver.name = "vis"`, `rules` kèm `shortDescription`, `results` với `ruleId`/`level`/`message`/`locations` và `fixes` khi chẩn đoán có `suggestion`) cho CI/IDE; hỗ trợ cả đường tệp lẫn `--stdin` (tệp ảo `-`), giữ quy ước exit và `--lang` như TAP/`--json`. `--format=<giá trị>` tương đương; giá trị lạ hoặc `--format` lặp lại, `--json` đi với `--format text|sarif`, `--with-help` ngoài chế độ JSON, và `--fix` đi với `--json`/`--format sarif` đều trả exit 2 (stdout rỗng).

`vis check --json` (schema v2) có dạng:

```json
{"schema_version":2,"ok":false,"files":[{"file":"app.vis","diagnostics":[
  {"code":"VS0412","line":3,"col":11,"severity":"error","message":"…",
   "suggestion":{"title":"Thay `contains` bằng `has`","replacement":"has",
                 "line":3,"col":13,"end_line":3,"end_col":21}}
]}]}
```

`diagnostics[]` có thể kèm `suggestion` (tuỳ chọn) — gợi ý sửa **máy đọc được**: `title` để hiện,
`replacement` thay vào vùng `[line:col, end_line:end_col)` (1-based, kết thúc **exclusive** như LSP).
Chẩn đoán không có gợi ý thì khoá này **vắng mặt** (đầu ra cũ giữ nguyên byte).

`--json --with-help` (ST-777, mở rộng ST-780) thêm `cause`/`fix` — **Nguyên nhân**/**Cách sửa**
cho **cả 59 mã** (cùng nội dung `vis explain --long`).
`--lang vi|en|ja|zh|ko` chọn ngôn ngữ cho **câu chẩn đoán** (`MsgId` 45 mẫu cấu trúc + catalog 631 mẫu
chi tiết Tier-1; biến thể chưa có mẫu ở ngôn ngữ khác Vi dùng câu ngắn của mã bản địa — mất chi tiết, còn `vi` giữ nguyên câu gốc) và `cause`/`fix` (phủ đủ 59 mã, cả 5 ngôn ngữ); thứ tự ưu tiên **`--lang` > `VIS_LANG` >
`[diagnostics] lang` trong `vis.toml` > `vi`**. Mặc định `vi` giữ **nguyên văn byte-identical**;
mã `VSxxxx` không đổi. `vis run` cũng đọc `[diagnostics] lang` gần tệp script. Khoá vắng mặt khi mã chưa có mô tả dài; **không** cờ thì đầu ra giữ nguyên byte:

```json
{"code":"VS0204","line":1,"col":9,"severity":"error","message":"…",
 "cause":"`const A = 1` thiếu kiểu; `const` không suy kiểu từ giá trị.",
 "fix":"Ghi kiểu tường minh: `const A: int = 1` (tương tự `str`, `bool`, `float`)."}
```

`vis check --fix` áp các gợi ý đó vào **mọi tệp của chương trình** (tệp chính + module được `use`):
mỗi tệp sắp theo offset, bỏ gợi ý chồng lấn, ghi rồi kiểm lại và in TAP còn lại.
Ngoài gợi ý thay thế của bộ kiểu, `--fix` còn chèn `use std/<module>` khi chẩn đoán `VS0301` báo
module chưa được `use` (sau khối chú thích `#`/`use` đầu tệp). Tệp phải ở dạng **NFC/LF** (span byte trỏ
vào văn bản đã chuẩn hoá; CRLF/không NFC ⇒ exit 2, không sửa). `--dry-run` không ghi, thoát 1 nếu
còn gợi ý; `--fix` không đi với `--json`/`--stdin`.

Dùng `jq` để lấy mã:

```sh
vis check --json app.vis | jq -r '.files[].diagnostics[].code' | sort -u
# xem gợi ý sửa (nếu có)
vis check --json app.vis | jq -r '.files[].diagnostics[] | select(.suggestion)
  | "\(.suggestion.line):\(.suggestion.col) \(.suggestion.title) → \(.suggestion.replacement)"'
```

## 2a. Lint tĩnh: `vis lint`

```sh
vis lint app.vis                     # text: tệp:dòng:cột, mức, mã rule + thông điệp
vis lint --json src/                 # một object JSON nén (schema_version 1)
vis lint --format sarif src/         # SARIF 2.1.0 cho CI
vis lint --allow L004 app.vis        # tắt rule (mã L00x/tên rule, hoặc `all`)
vis lint --deny unused-var app.vis   # nâng mức rule thành error
vis lint --fix app.vis               # áp sửa an toàn (L001 unused-var → _tên, L003 unused-import đơn dòng, L004 trailing-whitespace)
vis lint --lang en app.vis           # thông điệp rule tiếng Anh
```

Rule ổn định: `L001 unused-var` (biến ràng buộc bởi `let`/`var` không dùng — **chỉ** `let`/`var`,
kể cả destructuring trong `let`; không kiểm tham số hàm/lambda, biến vòng lặp `for`, mẫu
`match`/`if let`; tên bắt đầu `_` được bỏ qua), `L002 unreachable-code` (câu lệnh sau
`return`/`break`/`continue`/`panic` hoặc sau nhánh `if`/`match` luôn thoát), `L003 unused-import`
(mục `use`/`from ... use` không dùng; bỏ qua `pub use`/`pub(pkg) use`), `L004 trailing-whitespace`
(khoảng trắng/tab cuối dòng — `L001` có gợi ý đổi tên thành `_tên`, `L004` có gợi ý xoá; `--fix` sửa cả hai),
`L005 must-use` (bỏ giá trị trả về của lời gọi/phương thức thuần — lấy trực tiếp từ chẩn đoán
`VS0417` của bộ kiểm kiểu, không có phân tích must-use riêng).
Tệp có lỗi cú pháp/kiểu được báo mã `VSxxxx` (rule `compile`, mức `error`) và không chạy rule HIR.

Định dạng: text `tệp:dòng:cột: mức[mã tên-rule]: thông điệp` (mức `warning` mặc định, `error` khi
`--deny`); `--json` (= `--format json`) là một object JSON nén `schema_version: 1` gồm
`ok`/`files[].diagnostics[]` (`code`, `rule`, `severity`, `line`, `col`, `message`, `fix` nếu có);
`--format sarif` xuất SARIF 2.1.0 một dòng (`vis-lint`). `--allow <rule>`/`--deny <rule>` nhận mã
`L001`..`L005`, tên rule hoặc `all` (có thể phân tách bằng dấu phẩy); lặp lại thì cờ sau thắng.
`--fix` áp sửa an toàn rồi lint lại, in số lỗi đã sửa ra stderr và không đi với
`--json`/`--format json|sarif`.

Thư mục được duyệt đệ quy các tệp `.vis`/`.vish` (bỏ thư mục ẩn, `vendor`, `target`,
`node_modules`, không đi symlink). Cấu hình tối thiểu trong `vis.toml` gần đường dẫn đầu vào:

```toml
[lint]
allow = ["L004"]
deny = ["unused-var"]
```

Thứ tự ưu tiên rule: cờ CLI thắng `[lint]`; `--allow`/`--deny` lặp lại thì cờ sau thắng.
`--lang` chọn ngôn ngữ thông điệp (ưu tiên `--lang` > `VIS_LANG` > `[diagnostics] lang` > `vi`);
thông điệp rule có vi/en (ngôn ngữ khác rơi về vi), còn chẩn đoán trình biên dịch đủ 5 ngữ.
Mã thoát: `0` sạch, `1` có chẩn đoán (warning hoặc error, kể cả lỗi cú pháp/kiểu của tệp),
`2` dùng sai CLI, rule lạ, không đọc được tệp/`vis.toml`, hoặc thư mục không có tệp `.vis`/`.vish`.

## 2b. Tự chạy lại khi sửa: `vis watch`

```sh
vis watch check app.vis              # sửa tệp ⇒ tự chạy lại vis check
vis watch test test/sem              # theo dõi cả thư mục, chạy lại vis test
vis watch run app.vis -- --ten Minh # đối số sau -- chuyển cho chương trình
vis watch --poll 100 check app.vis   # chu kỳ quét 100 ms (tối thiểu 50)
vis watch --once run app.vis         # CI: chạy một lần, trả mã thoát của vis run
```

Watcher quét metadata (không thêm dependency), gộp thay đổi liên tiếp bằng debounce rồi mới
chạy lại; thông báo của watcher ra **stderr**, stdout là của chương trình con. `--once` không
vòng lặp — hợp với CI hoặc test. Ctrl-C để dừng. `test` nhận **thư mục**; `check`/`run` cần
**tệp** (thư mục ⇒ exit 2 nêu rõ).

## 2c. Đóng gói một tệp: `vis bundle`

Chương trình nhiều tệp có thể gói thành **một** tệp `.visb` để copy/phát hành:

```sh
vis bundle app.vis                      # → app.visb (mặc định cùng tên)
vis bundle                              # trong dự án có vis.toml: dùng entry, sinh <name>.visb
vis bundle app.vis -o dist/app.visb     # chọn đích
vis bundle app.vis --force              # ghi đè gói đã có
vis run dist/app.visb -- --ten Minh     # chạy y như bản nguồn
vis bundle --verify dist/app.visb       # CI: kiểm sha256/định dạng, không chạy
vis bundle --list dist/app.visb         # liệt kê `<rel>\t<số byte>` từng tệp
vis bundle app.vis --lang en            # chẩn đoán nạp/kiểm kiểu theo ngôn ngữ
```

Gói chứa **nguồn** của cả đồ thị module (kể cả `use pkg/...` thì kèm `vis.toml` + `vis.lock` +
`vendor/<name>@<ver>/…`; bundle v2 với header `VISB` v1 `PHIEN_BAN=1`, `kind=1`), được kiểm `sha256` toàn khối khi mở. Đóng gói **từ chối** khi chương trình còn lỗi, khi `-o` trùng tệp đầu vào, hoặc đường dẫn
không an toàn (tuyệt đối, `..`, trùng tên, tên thiết bị Windows…). Chạy `.visb` giữ nguyên cờ
`vis run` (`--interp`, `--workers`, `--dry`, `--tap`, `--max-budget`…), đối số sau `--`, cwd và
stdio; chẩn đoán hiện `<gói>!<rel>` thay vì đường tạm. Đuôi `.visb` là container `VISB` v1 —
hiện `kind = 1` (nguồn), `kind = 2` dành cho bytecode về sau. Chẩn đoán lúc đóng gói dịch theo
`--lang vi|en|ja|zh|ko` > `VIS_LANG` > `[diagnostics] lang` trong `vis.toml` > `vi` (ST-1217).

## 3. Chạy test

```sh
vis test                         # test/sem gần nhất
vis test test/std                # thư mục cụ thể
vis test --filter cong           # chỉ ca có "cong" trong tên
vis test --fail-fast             # dừng sau ca đỏ đầu
vis test --list                  # liệt kê, không chạy
vis test --json                  # TAP/JSON cho CI
vis test --repeat 3 --shuffle --seed 7
vis test --shard 1/4             # chia đều cho 4 máy
vis test --jobs 4                # chạy song song
vis test --slowest 5             # in 5 ca chậm nhất ra stderr
vis test --json-out kq.json      # ghi JSON chẩn đoán ra tệp (stdout vẫn TAP)
vis test --timeout 2000          # mỗi ca ≤ 2000 ms
vis test --reporter junit        # stdout là JUnit XML (một testsuite)
vis test --junit                 # bí danh của --reporter junit
vis test --junit-out kq.xml      # ghi JUnit XML ra tệp (stdout vẫn theo reporter/TAP)
vis test --update-snapshots      # cập nhật/tạo .snap (bí danh --snapshot-update; cấm với --list/--jobs > 1)
```

- `vis test` **không** nhận `--`/đối số chương trình; nó chạy test, không chạy `main`.
- Fixture `<tên>.vis` + `.out` so byte stdout (bỏ dòng SPDX đầu của `.out`); nếu có
  `<tên>.snap` thì so stdout thô byte-chính-xác (không bỏ SPDX, kể cả newline cuối) và `.snap`
  ưu tiên hơn `.out`; `.err` yêu cầu đỏ đúng mã (`VS05xx` ⇒ exit 101, còn lại 2).
- `--update-snapshots` (bí danh `--snapshot-update`): ghi đè `.snap` sẵn có bằng stdout thô khi exit
  khớp hoặc tạo `.snap` mới cho fixture chưa có `.out/.snap/.err/.trap/.out_prefix`; không đi với
  `--list`/`--jobs > 1`; báo `# snapshots: đã ghi N tệp .snap` ra stderr. **Giới hạn:** stdout được đọc
  dạng UTF-8 lossy nên byte không hợp lệ có thể bị thay — không dùng `.snap` khoá output nhị phân thô.
- **Fixture hook (`ST-1402`, `ST-1426`)**: trong tệp có `test fn`, `fn before_each()`/`fn after_each()` (hàm thường, không `async`, 0 đối số) chạy quanh mỗi test (`before_each` → test → `after_each`); hook lỗi ⇒ ca đỏ; `--filter`/`--list` không chạy hook; fixture không có `test fn` không bị áp hook; `after_each` dùng `defer` nên vẫn chạy khi thân test trap/`panic`; trap trong `before_each` vẫn bỏ qua `after_each`.
- `--timeout <ms>` áp cho cả `test fn` và fixture.
- `--filter <từ khoá>` lọc theo tên `test fn` hoặc đường dẫn hiển thị: không phân biệt hoa/thường;
  nhiều từ cách nhau bởi khoảng trắng là AND (mỗi từ khớp tên hoặc đường dẫn).
- `--interp` chọn engine thông dịch HIR (VM là mặc định; `--vm` đã gỡ); `--strict-caps`/`--no-strict-caps` như `vis run`.
- `--json-out <tệp>` ghi **JSON** (không phải TAP); thêm `--json` để stdout cũng là JSON.
- `--reporter tap|json|junit` chọn định dạng stdout (mặc định `tap`). `--reporter junit` (hoặc bí danh
  `--junit`) in **JUnit XML** gồm một `<testsuite name="viscript" tests="N" failures="F" errors="0"
  skipped="0" time="…">`, mỗi ca là một `<testcase name="…" time="…">` (giây, 3 chữ số lẻ), ca đỏ có
  `<failure message="…">…</failure>`; exit 0/1/2 như thường. `--junit-out <tệp>`/`--junit-out=<tệp>` ghi
  cùng XML ra tệp, độc lập với reporter stdout (mặc định stdout vẫn TAP; kết hợp được với `--reporter`
  hoặc `--json-out`). `--reporter` lặp/giá trị lạ, `--junit` kèm `--json` hoặc `--reporter junit` kèm
  `--json`, `--junit-out` rỗng/lặp, và `--junit`/`--junit-out` đi với `--list` đều là dùng sai (exit 2).

## 3b. Đo hiệu năng: `vis bench`

```sh
vis bench                              # mọi bench fn trong dự án/thư mục hiện tại
vis bench bench/so_sanh.vis            # tệp/thư mục cụ thể
vis bench --filter map_build --json    # lọc tên bench/đường dẫn (không phân biệt hoa/thường, nhiều từ AND), đầu ra máy đọc
vis bench --warmup 2 --iters 1000 --samples 7
vis bench --json-out base.json && vis bench --compare base.json  # so median_ns (delta ra stderr)
vis bench --compare base.json --threshold 10%  # cổng CI: vượt 10% / thiếu baseline ⇒ exit 1
```

Mỗi `bench fn` chạy trong tiến trình con `vis run --no-cache` trên đúng tệp gốc (giữ `use ./`,
`../`, `vis.lock`, `pub(pkg)` cùng gói, `[dev-dependencies]`), đo bằng `time.monotonic_ns()`
quanh `N` vòng sau `W` vòng khởi động. Cờ: `--interp`, `--strict-caps`/`--no-strict-caps`,
`--cap <spec>`, `--filter <từ khoá>` (không phân biệt hoa/thường; nhiều từ cách nhau bởi khoảng
trắng là AND trên tên bench/đường dẫn), `--list`, `--json`, `--json-out <path>`,
`--compare <baseline.json>` (in delta median_ns ra stderr, không đổi stdout/exit),
`--threshold <pct>` (cần `--compare`; nhận `10`/`10%`; median_ns tăng quá ngưỡng, thiếu
baseline hoặc benchmark lỗi ⇒ exit 1 kèm tổng kết stderr; stdout giữ nguyên),
`--warmup <N>` (mặc định 2), `--iters <N>` (bỏ trống ⇒ tự hiệu chỉnh tới ~50 ms/mẫu),
`--samples <N>` (mặc định 5, 1..=10000). Bảng stdout:
`bench <tên> (<tệp>): iters=<n> samples=<s> min=… median=… p95=… max=… mean=…`;
exit `0` thành công, `1` có bench trap/lỗi, `2` lỗi dùng/không thấy đường dẫn.

## 4. Định dạng mã

```sh
vis fmt app.vis                  # in bản đã định dạng
vis fmt --write app.vis          # ghi đè
vis fmt --check app.vis          # CI: 0 đúng, 1 cần sửa, 2 lỗi cú pháp
vis fmt --check --stat src/      # tóm tắt số tệp
vis fmt --check --diff app.vis   # xem diff (--diff chỉ đi với --check)
vis fmt --check --json src/      # máy đọc: {ok, files:[…]}
vis fmt --check --list src/      # chỉ in tệp cần sửa
vis fmt --indent-report src/     # báo cáo thụt lề từng tệp
vis fmt --stdin --mode command < app.vish
vis fmt --check --normalize-use src/    # chuẩn hoá/gom use/from/pub use (opt-in)
vis fmt --line-width 80 --write src/    # ngắt dòng dài tại dấu phẩy/pipe (opt-in, idempotent)
vis fmt --lang en app.vis               # câu lỗi cú pháp dịch sang tiếng Anh
```

Mặc định: NFC, CRLF→LF, tab→4 dấu cách, bỏ khoảng trắng cuối dòng, đúng một newline cuối.
`--lang vi|en|ja|zh|ko` (hoặc `VIS_LANG`, `[diagnostics] lang` trong `vis.toml`) dịch câu chẩn
đoán cú pháp trong lỗi `fmt` (cả text, `--json` và `--stdin`) qua `MsgId`/catalog 5 ngữ (ST-1294);
chẩn đoán từ vựng chưa có mẫu dùng câu ngắn sổ mã bản địa. Thứ tự `--lang` > `VIS_LANG` >
`vis.toml` > `vi`; mặc định `vi` nguyên văn byte-identical (ST-1220).
`--normalize-space` (opt-in) chuẩn hoá thêm khoảng trắng biểu thức; không truyền thì giữ
nguyên. `--normalize-use` (opt-in) sắp xếp/khử trùng và gom danh sách `use`/`from`/`pub use`/
`pub from`/`pub(pkg) use`/`pub(pkg) from` (giữ ranh giới visibility, giữ node có chú thích bên
trong, không gom qua chú thích/dòng trống); `pub ( pkg )` được chuẩn hoá thành `pub(pkg)` mặc
định. `pub(test)` đã bỏ ở `v0.7.0` (parser báo `VS0201`). `--line-width <N>` (opt-in, `ST-1405`,
`N` trong `20..=1000`) ngắt dòng dài tại dấu phẩy trong ngoặc hoặc trước `|>`/`.`/`?.`, thụt lề
theo độ sâu khối + ngoặc, không cắt token/comment, lossless và idempotent; chỉ áp cho script
(`.vish` giữ nguyên; `--stdin --mode command` + cờ ⇒ exit 2).

## 5. Tài liệu API từ chú thích `##`

```sh
vis doc src/                    # Markdown cho cả thư mục
vis doc src/ --format json      # máy đọc
vis doc src/ --format html      # trang HTML tự chứa (mở bằng trình duyệt)
vis doc src/ --format html --out site/   # ghi bộ trang tĩnh: index.html + mỗi tệp
vis doc --std                   # tra cứu 502 hàm std/<module> (nhóm theo module)
vis doc --std --module http     # chỉ một module (http, str, time, …)
vis doc --std --methods         # liệt kê 99 phương thức lõi (nhóm theo receiver)
vis doc --std --methods --module list   # chỉ một nhóm receiver (list, map, str, Error, *…)
vis doc --std --search path.join  # lọc theo tên hoặc chữ ký (không phân biệt hoa/thường)
vis doc --std --lang en         # tiêu đề md/html 5 ngữ (vi|en|ja|zh|ko)
vis doc --std --format html --out api/   # API HTML tĩnh, không cần mã nguồn
vis doc src/ --public-only      # chỉ mục công khai
vis doc src/ --lang en          # chẩn đoán parse theo ngôn ngữ
```

Chú thích `##` gắn với item cấp tệp; `vis doc` hỗ trợ tệp đơn và thư mục đệ quy.
`--format html` thoát HTML (`&lt;`, `&amp;`…), có mục lục anchor + liên kết `use ./` nội bộ, CSS
inline tự chứa — **không** JS/asset ngoài; `--public-only` áp cho cả ba định dạng. Đầu ra `md`/`json`
giữ nguyên byte. `--out <thư-mục>` (chỉ với `html`) ghi `index.html` + một trang cho mỗi tệp
(`<slug>.html`), liên kết tương đối, chạy lại ghi đè; tệp đơn ghi `index.html`.
Với `<path>`, `--search <từ khoá>` lọc item tài liệu nguồn (không phân biệt hoa/thường; nhiều từ khoảng
trắng là AND trên đường dẫn + chữ ký + chú thích `##`); thư mục bỏ tệp không có item khớp.
`--std` sinh trang tra cứu **từ một nguồn `FUNCS`** (tên + chữ ký, nhóm theo 35 module), không cần
`<path>`; `--module <tên>` lọc còn một module (tên lạ ⇒ exit 2); `--search <từ khoá>` lọc tiếp theo
**tên đầy đủ hoặc chữ ký** (không phân biệt hoa/thường; nhiều từ cách nhau bởi khoảng trắng là AND),
kết hợp được với `--module`; không khớp ⇒
`0` hàm / `0` module (md/json/html vẫn hợp lệ); thiếu cả `--std` lẫn `<path>` hoặc từ khoá rỗng ⇒ exit 2; `md`/`json`/`html` như trên,
`--out` ghi `index.html`. `--methods` (chỉ với `--std`) xuất 99 phương thức lõi
từ `builtin_method::METHODS` + `SHOW_UNIVERSAL` (md/json/html; JSON dùng `groups`/`group_count`; lọc
`--search` AND như trên); `--module <receiver>` lọc đúng một nhóm receiver (không phân biệt hoa/thường,
`*` là nhóm `show` phổ quát; receiver lạ ⇒ exit 2). Với `--std`, tiêu đề/nhãn `md`/`html` theo `--lang` > `VIS_LANG` >
`vi` (đủ 5 ngữ); JSON trung lập ngôn ngữ và giống nhau cả 5 ngữ. Chẩn đoán parse của `vis doc`
dịch theo `--lang` > `VIS_LANG` > `[diagnostics] lang` trong `vis.toml` > `vi` (ST-1218); khung
tài liệu nguồn và chữ giao diện HTML (vd `Mục lục`) vẫn tiếng Việt.

## 6. REPL

```sh
vis repl                    # giao diện text
vis repl --lang en          # dịch chẩn đoán VSxxxx sang tiếng Anh
vis repl --format viterm    # giao diện Viterm
:type 1 + 2
:doc str.split             # in chữ ký: str.split(str, str) -> list[str]
:doc map.entries           # cả method: map.entries(map[K, V]) -> list[tuple[K, V]]
:doc list.                 # liệt kê mọi thành viên của receiver `list` (std/method/phiên)
:doc Diem.x                # trường bản ghi / biến thể enum trong phiên (vd :doc Mau.Do)
:env                       # liệt kê tên + kiểu tĩnh của phiên
:load vd.vis               # nộp cả tệp như một khối nguyên tử
:help        # alias :h
:reset
:quit        # alias :q
```

Alias ẩn: `:q`/`:h`/`:d`/`:t` (tương ứng `:quit`/`:help`/`:doc`/`:type`).
Mỗi dòng in `=> <giá trị> : <kiểu>`; khối nhiều dòng nộp khi dòng trống (ST-824).
`:load <tệp>` thiếu tệp chỉ báo stderr và giữ nguyên phiên (exit 0 khi thoát).
`--format viterm` in khung `hello`/`text`/`diag`/`bye` trên stdout; lỗi `vis repl:` vẫn ra
stderr chữ thuần. `--lang vi|en|ja|zh|ko` (hoặc `VIS_LANG`, `[diagnostics] lang` trong `vis.toml`)
dịch câu chẩn đoán `VSxxxx` có `MsgId` (cả text lẫn khung `diag`); thứ tự `--lang` > `VIS_LANG` >
`vis.toml` > `vi`; lệnh phiên (`:help`…) và usage vẫn tiếng Việt. Trên TTY, lịch sử lệnh được append vào
`$VIS_HOME/repl-history` (mặc định `$HOME/.vis/repl-history`, tệp mới quyền `0600`) và nạp lại phiên sau
(`ST-1412`); `--history <tệp>` chọn tệp, `--no-history` tắt; đường ống/non-TTY không ghi lịch sử.

REPL chỉ commit trạng thái khi nạp + kiểm kiểu + chạy sạch; lỗi không làm mất biến đã có.
Trạng thái cấp tệp được giữ qua lượt, kể cả đột biến trong `if`/`for`/biểu thức/gọi hàm; initializer
`let`/`var` không chạy lại. `:load <tệp>` nạp cả tệp như một khối nguyên tử vào cùng phiên (lỗi kiểu
hoặc runtime không phá biến đã có và đột biến của lượt lỗi không được commit). `fn main` chỉ là hàm
thường, không tự chạy mỗi lượt (gọi `main()` thủ công nếu cần); `await` cấp tệp chạy được trong REPL,
kể cả task được tạo ở lượt trước. Từ `ST-1399`, câu lệnh `use`/`from … use` được giữ trong prefix
như mọi khai báo nên dùng được module ở lượt sau; chẩn đoán cú pháp, kiểu và runtime đều có vị trí
`tệp:dòng:cột` thật (văn bản ảo `-`), cả đầu ra text lẫn khung `diag` của viterm.
`:doc <tên>` tra chữ ký khai báo người dùng trong phiên (hàm, bản ghi, enum, alias/newtype, const, trait,
phương thức `Type.method`, trường `Type.field`, biến thể `Enum.Variant`; `extern cmd` hiển thị đủ `--tên` và
`...rest: T`) trước, rồi tới
std/method/builtin (`panic`) mà không cần rời phiên.
`:doc std.<module>` / `:doc std.<module>.<fn>` là bí danh của `:doc <module>[.]` / `:doc <module>.<fn>`
(vd `:doc std.str` liệt kê `str.*`, `:doc std.str.split` tra chữ ký); `:doc <module>` (vd `:doc time`)
cũng liệt kê thành viên module chuẩn.
`:doc <receiver>.` (vd `:doc list.`, `:doc Diem.`) liệt kê mọi thành viên khớp (với bảy kiểu thời gian `:doc Instant.`/`:doc PlainDate.`/`:doc ZonedDateTime.`/`:doc timezone.`… in thêm method sugar kèm chữ ký `std/time` tương ứng — `ST-1406`; `:doc Instant.epoch_ms`/`:doc PlainDate.add_days` cũng tra được alias (`ST-1413`)): hàm `std/<receiver>.*`,
phương thức lõi `METHODS` (kể cả `*.` cho `show` phổ quát), trường bản ghi, biến thể enum (rỗng hoặc
kèm trường) và phương thức `impl`/trait trong phiên; riêng `:doc std.` liệt kê 35 module chuẩn dạng
`std.<module>  std/<module> (N hàm)`; khử trùng theo nhãn đầy đủ, sắp theo byte; receiver lạ báo lỗi như cũ.
**Tab** (TTY) hoàn thành lệnh `:` (`:type`, `:doc`, `:env`, `:load`, `:reset`, `:help`, `:quit`), path
cho `:load`, đối số `:doc` (tên std/builtin/method và khai báo/phương thức/trường/biến thể trong phiên,
kể cả sau dấu chấm như `str.upp`/`Diem.to`/`Diem.x`/`Mau.Do`), trường record/enum/biến từ ngữ cảnh kiểu
và tên phiên; nhiều ứng
viên in listing ngắn ra stderr (không lẫn stdout), Tab ở vị trí thụt lề vẫn chèn 4 khoảng trắng.

> **ST-839 (`ST-824b`)/ST-1372**: lượt sau khôi phục **env cấp tệp** của phiên, nên đột biến bên
> trong hàm/vòng lặp/`if`/biểu thức (`inc()`, `for …: c = c + 1`, `xs.push(v)`) vẫn giữ qua lượt.
> Initializer của `let`/`var` **không** chạy lại, nên tác dụng phụ không bị lặp. `:reset` xoá cả
> prefix lẫn env của phiên.

## 7. Gói và phụ thuộc

```sh
vis add mypkg@^1.0.0
vis add github:user/repo@v0.2.0
vis add mylib --path ../mylib
vis remove mypkg
vis sync [--locked|--frozen|--offline] [--dry-run] [--verify-store]
vis update [mypkg] [--dry-run]
vis pkg vendor
vis pkg list --json
vis pkg tree --json
vis pkg outdated
vis pkg verify
vis pkg pack -o mypkg.tar.gz
vis pkg pack --dry-run         # chỉ tính băm và in; không ghi tệp
vis pkg publish --registry ./registry
vis pkg keygen -o keys
vis pkg gc --dry-run --root .
```

- `vis.toml` là nguồn sự thật duy nhất (kèm `[toolchain].vis` cho `visup`); `vis.lock` v4 TOML
  ghim MVS đa major + `archive_sha256`/`tree_sha256`; kho toàn cục `$VIS_HOME/store/pkg/`.
- `vis add`/`remove`/`update` cập nhật nguyên tử `vis.toml` + `vis.lock`; `--registry <dir|url>`
  và `--registry-key` chọn nguồn; `vis sync --locked/--frozen` kiểm lock chặt.
  `add`/`remove`/`update` hỗ trợ `--dry-run` (giải trong bộ nhớ, in kế hoạch, **không ghi**
  `vis.toml`/`vis.lock`/store — vẫn có thể đọc mạng và ghi cache `$VIS_HOME/cache/` như
  `sync`/`lock`); `--verify-store` chỉ dùng với `vis sync` (deep-verify mọi gói sau đồng bộ,
  `VS0707` khi store bị sửa) hoặc `vis pkg verify`; `sync --dry-run --verify-store` bị từ chối
  tường minh.
- Mọi lỗi gói in `vis pkg: …`/`vis add: …` và exit 2 (trừ `VS07xx` khi nạp).
- Registry HTTPS cần khoá Ed25519 (`--registry-key`, `VIS_PKG_KEYS`, `VIS_REGISTRY_KEY`
  hoặc `[trust].keys`); `--allow-unsigned-local` chỉ miễn cho registry thư mục cục bộ/loopback.

## 8. Plugin WASI

```sh
vis plugin check plugin.wasm --cap-dir ./data=rw
vis plugin run plugin.wasm add int:2 int:3 --cap-dir ./data=ro
```

- Hỗ trợ ABI **v1/v2/v3** (`VIS_PLUGIN_ABI_V3 = 3`, tương thích V1/V2): plugin export đúng một
  marker `vis_plugin_abi_v1`/`v2`/`v3`, trả handshake `VIS_PLUGIN_ABI_V1=1`/`V2=2`/`V3=3` ở chế độ
  `abi` và khai `abi=1|2|3` trong manifest; cả ba lớp phải khớp. Lệch/thiếu/đa marker hoặc ABI lạ ⇒
  `VS0501`.
- `vis plugin check` in `plugin:`, `abi: <1|2|3>`, `runtime:`, danh sách hàm, `cap yêu cầu:`; với
  manifest v3 có thêm `timeout_ms:`, `memory_max:`, `fuel:` khi các khoá này được khai.
- Manifest ABI v3 thêm khoá tuỳ chọn (chỉ hợp lệ khi `abi=3`; manifest v1/v2 dùng khoá v3 ⇒
  `VS0501`): `timeout_ms` trong `1..=120000` (mặc định 20000; runner thực thi hạn thật mỗi lượt
  `call`, hết hạn ⇒ kill và `VS0501`), `memory_max` trong `1..=4294967296` byte (kiểm tĩnh
  section 5 của wasm và **cưỡng chế động** theo runtime: wasmtime `-W max-memory-size`, Python
  `Store.set_limits`, Node `--wasm-max-mem-pages`), `fuel` trong `1..=1000000000000`
  (cưỡng chế động ở wasmtime CLI/Python wasmtime; runtime không hỗ trợ như Node bị **fail-closed**
  `VS0501` thay vì bỏ qua — `ST-1401`). Khoá lạ/trùng/ngoài miền hoặc thiếu
  `ok`/`module=`/`abi=` ⇒ `VS0501`.
- Manifest chỉ nhận `cap=<Kind>;ro|rw` (hoặc `read`/`write`) với `Kind` ∈
  `Dir|File|Net|Proc|Env|Term`; kind lạ/trùng hoặc quyền lạ ⇒ `VS0501`. **Giới hạn/non-goal:** bytes streaming
  chưa làm; sandbox WASI vẫn chỉ trao `cap[Dir]`, không cấp net/proc/env/term/sqlite.
- Giá trị: `int:5`, `str:abc`, `bool:true`, `float:1.5`, `bytes:<hex>`, `unit`; không tiền
  tố ⇒ `str`.
- `--cap-dir` trao `cap[Dir]` tại `/cap0`, `/cap1`…; mặc định `ro`.
- `--strict-caps`/`--sandbox` tắt cứng plugin động (`VS0604`) trước khi đọc tệp.
- `--lang vi|en|ja|zh|ko` (hoặc `VIS_LANG`/`[diagnostics] lang` gần tệp wasm) dịch câu lỗi
  nạp/gọi plugin qua câu ngắn sổ mã của mã `VSxxxx` tương ứng (ST-1245).

## 9. Cache, doctor, phiên bản

```sh
vis cache --path
vis cache --clear
vis doctor            # vis/os/arch/sqlite/features
vis doctor --json
vis version --json
vis new ung-dung --template bin   # bin|lib|cli|http|etl
vis lsp --stdio                   # Language Server cho trình soạn thảo
```

`vis doctor` không đọc môi trường/tệp/mạng; đầu ra tất định cho CI.

`vis new --template` có 5 khung chạy được ngay (`vis check`/`vis test` xanh, mỗi khung kèm
`vis.toml`, `.gitignore`, `README.md`, `tests/smoke.vis`): `bin` (`src/main.vis` hello),
`lib` (`src/lib.vis` facade `pub use ./greet` + `src/greet.vis`), `cli` (`std/args` + `proc.exit` cho mã thoát thật),
`http` (`http.serve_once` + `http.resp`, cổng lấy từ argv: `vis run -- 8080` rồi
`curl -i http://127.0.0.1:8080/health`), `etl` (đọc stdin, tổng/trung bình).
`vis init [--lib|--bin]` khởi tạo `vis.toml` + `.gitignore` tại thư mục hiện tại (không ghi đè mã nguồn).

`vis lsp --stdio` chạy Language Server JSON-RPC 2.0 trên stdio (khung `Content-Length`, vòng đời
`initialize`/`shutdown`/`exit`, method tài liệu/workspace, `textDocument/documentLink` cho module địa
phương và `publishDiagnostics`); completion/quick-fix tự chèn `use std/<module>` qua
`additionalTextEdits` (không thêm trùng, tách helper `goi_y` dùng chung — `ST-1374`); đặc tả đầy đủ ở
[`lsp-jsonrpc.md`](lsp-jsonrpc.md).

## 10. Mã lỗi và giải thích

```sh
vis explain VS0412
vis explain --long VS0301         # thêm Nguyên nhân + Cách sửa (mã hay gặp)
vis explain --search chia         # tìm mã theo từ khoá (cả 5 ngôn ngữ)
vis explain VS0412 --lang en
vis explain VS0412 --lang all    # vi + en + ja + zh + ko cùng lúc
vis explain --list --json
```

- 59 mã có câu vi/en/ja/zh/ko; `--lang vi|en|ja|zh|ko` áp cho `explain` **và** chẩn đoán `check`/`run`; riêng `--lang all` chỉ dùng cho `vis explain`.
- `VIS_LANG=vi|en|ja|zh|ko` đặt ngôn ngữ **mặc định** cho `vis explain` (ST-680), câu chẩn đoán của
  `check`/`run` (ST-825) và `cause`/`fix` của
  `vis check --json --with-help` (ST-785); `--lang` thắng env, giá trị lạ bỏ qua. Nếu không có
  env/cờ, `[diagnostics] lang` trong `vis.toml` gần thư mục hiện tại/tệp đầu được dùng
  (`explain`: ST-796; `check`: ST-792). Với 45 mẫu `MsgId` cấu trúc + **631 mẫu catalog Tier-1**
  (`MsgId::Catalog`, ST-1242), `message` của `check`/`run` (và `repl`/`bundle`/`doc`) được dịch;
  `vis fmt` (ST-1294) cũng mang `msg_id`/`args` từ `FmtError` nên dịch chi tiết theo catalog 5 ngữ
  (chẩn đoán từ vựng chưa có mẫu dùng câu ngắn sổ mã bản địa); tiêu đề `suggestion.title`/`--fix --dry-run` cũng theo `--lang` (`ST-1254`).
  Biến thể chưa có mẫu ở non-Vi dùng câu ngắn sổ mã, còn `vi` giữ nguyên câu gốc (`VD-858`).
- `--lang all` với một mã in 5 dòng; với `--list` chia 5 khối `# vi`/`# en`/`# ja`/`# zh`/`# ko`.
  `--json` chưa hỗ trợ `all` (giữ hợp đồng một dòng máy đọc).
- `--long` (một mã, không đi với `--list`) in thêm **Nguyên nhân**/**Cách sửa** theo `--lang`;
  `--json` thêm `cause`/`fix`. Hiện **cả 59 mã** trong sổ đều có mô tả dài (đếm động theo
  `vis explain --list`); mã **ngoài sổ** là lỗi dùng (exit 2). Đây là **sổ mã**; không thay thế chẩn đoán của chương trình.
- `--search <từ khoá>` lọc 59 mã theo **mã, câu mô tả ngắn hoặc mô tả dài `--long` (nguyên nhân/cách
  sửa)** cả năm ngôn ngữ (không phân biệt hoa/thường; nhiều từ cách nhau bởi khoảng trắng là AND —
  mọi từ đều phải khớp); không khớp ⇒
  không in gì, exit **0** (riêng `--json` trả `{"codes":[]}`); `--lang all` chia năm khối. Không đi
  cùng mã/`--list`/`--long` (exit 2).
- Chẩn đoán của chương trình (`vis check`/`vis run`) đã đọc `--lang`/`VIS_LANG`/`[diagnostics]
  lang` cho các mẫu `MsgId` + catalog Tier-1; phần chưa có mẫu fallback câu ngắn của mã. Xem
  [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) để biết phạm vi.

## 11. Mẫu CI tối thiểu

```sh
set -eu
vis fmt --check src/
vis check --json app.vis > check.json || { cat check.json; exit 1; }
vis test --json --fail-fast --jobs 4
```

Khối trên dùng `sh` (Linux/macOS/Git Bash). Trên PowerShell, đặt
`$ErrorActionPreference = "Stop"` rồi chạy ba lệnh `vis` tương tự.

Với GitHub Actions, cài bằng `install.sh`/`install.ps1` (xem
[`getting-started.md`](guide/getting-started.md)) rồi chạy đúng ba lệnh trên; không cần
`cargo` trên máy CI.

## 12. Tra cứu nhanh

- Đặc tả CLI đầy đủ: [`SPEC.md`](../SPEC.md) §9 (gói một tệp: §9.2b).
- Đóng gói nhiều tệp thành `.visb`: [`xu-ly-du-an.md`](xu-ly-du-an.md) §8.
- Cài đặt/visup: [`VISUP.md`](../VISUP.md).
- Hợp đồng mã thoát/ABI: [`COMPATIBILITY.md`](../COMPATIBILITY.md).
