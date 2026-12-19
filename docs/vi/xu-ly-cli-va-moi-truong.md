<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý dòng lệnh, môi trường và nhật ký trong ViScript

## Mục tiêu

Tài liệu này trình bày cách xây dựng chương trình dòng lệnh (CLI) bằng ViScript thông qua các mô-đun chuẩn `std/args`, `std/env`, `std/io`, `std/log`, `std/proc` và (trên `main`/`0.13.0` chưa phát hành) `std/shell`. Nội dung tập trung vào việc tiếp nhận đối số, truy xuất biến môi trường, làm việc với luồng vào/ra chuẩn, ghi nhật ký và khởi chạy tiến trình con, kèm theo quy ước về mã thoát.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.12.0. Các ví dụ sử dụng cú pháp và API của các mô-đun `std/*` nêu trên.

Một số quy ước chung cần nắm trước:

- Khi chạy bằng `vis run`, chỉ các token nằm sau dấu phân tách `--` đầu tiên mới được chuyển vào chương trình dưới dạng đối số. Ví dụ: `vis run x.vis -- a b` truyền `a b` vào `main`.
- Các hàm ghi nhật ký và ghi lỗi chuẩn (`log.*`, `io.eprint`, `io.eprintln`) xuất ra **stderr**. Do đó, khi kiểm thử bằng cách chỉ đọc stdout, đầu ra này sẽ không xuất hiện.
- Một số thao tác bị chặn trong ngữ cảnh `async` (khung bất đồng bộ): `io.read_stdin`, `io.read_line`, `proc.run`, `proc.run_with`, `proc.run_out`, `proc.run_with_out` trả `Err` dữ liệu thay vì thực hiện thao tác chặn.

## Đối số, biến môi trường và đầu vào/ra

### 1. Đối số dòng lệnh

Hàm `main(argv: list[str])` nhận danh sách đối số nằm sau `--` đầu tiên. Danh sách này **không** bao gồm tên chương trình.

```python
fn main(argv: list[str]):
    print("n={len(argv)}")
    var i = 0
    while i < len(argv):
        print(argv[i])
        i += 1
```

Ví dụ chạy: `vis run dem.vis -- An bạn` cho kết quả `n=2`, sau đó là `An` và `bạn`.

Khi cần phân tích tuỳ chọn có cấu trúc, nên dùng `args.parse` thay vì tự duyệt chuỗi thủ công.

### 2. Phân tích tuỳ chọn với `std/args`

Mỗi phần tử đặc tả (spec) có dạng `"long|short:kind=default"`.

- `long`: tên dài, bắt đầu bằng chữ cái ASCII, chỉ gồm `[A-Za-z0-9_-]`.
- `short`: tuỳ chọn, đúng một ký tự ASCII chữ hoặc số.
- `kind`: một trong `flag`, `str`, `int`, `float`.
- `default`: với `flag` chỉ nhận `true`/`false`; với `int`/`float` phải là giá trị số hợp lệ (số thực phải hữu hạn); với `str` nhận nguyên văn.

Hàm `args.parse(argv, spec)` nhận **`argv` trước, `spec` sau**. Kết quả trả về là `Result[Json, Error]`:

- Khi thành công, giá trị là một đối tượng JSON có ba trường: `positionals` (mảng chuỗi), `flags` (đối tượng tên → bool), `values` (đối tượng tên → số/chuỗi). Có thể đọc bằng `json.get_path` với đường dẫn như `values.mode` hoặc `flags.verbose`.
- Khi gặp tuỳ chọn không hợp lệ, thiếu giá trị, hoặc spec sai, hàm trả `Err` dữ liệu (không gây trap).

Hàm `args.help(program, spec)` trả chuỗi hướng dẫn được sinh theo đúng thứ tự `spec`.

```python
use std/args
use std/json

fn main(argv: list[str]):
    let spec = ["mode:str=dev", "port|p:int=8080", "verbose|v:flag"]
    match args.parse(argv, spec):
        Ok(k):
            match json.get_path(k, "values.mode"):
                Some(x):
                    match json.as_str(x):
                        Some(s): print(s)
                        None: print("?")
                None: print("?")
            print(args.help("demo", spec))
        Err(e): print("lỗi: " + e.message)
```

Ví dụ chạy: `vis run demo.vis -- --mode fast -v in.txt` in ra `fast` và bảng trợ giúp. Trường hợp truyền `--loi` cho ra lỗi dữ liệu dạng ``lỗi: tuỳ chọn không rõ `--loi` ``.

Quy tắc phân tích đáng chú ý:

- `--` (đứng riêng) dừng phân tích tuỳ chọn; mọi token sau đó, kể cả token bắt đầu bằng `-`, được xem là đối số vị trí.
- Hỗ trợ dạng `--long`, `--long=value`, `--long value`, `-s`, `-sVALUE`, `-s value`, và gộp cờ ngắn như `-abc`.
- Tuỳ chọn lặp lại: cờ giữ giá trị `true`; tuỳ chọn có giá trị lấy giá trị xuất hiện cuối cùng (last-wins).
- Token có dạng số âm như `-5` hoặc `-1.5` (không khớp tên ngắn đã khai báo) được xem là đối số vị trí.
- `--flag=...` là lỗi; thiếu giá trị cho tuỳ chọn có tham số cũng là lỗi.

### 3. Biến môi trường với `std/env`

Các hàm cơ bản:

- `env.get(name) -> str?`: trả giá trị biến môi trường, hoặc `None` nếu biến không tồn tại hoặc giá trị không phải UTF-8.
- `env.has(name) -> bool`: kiểm tra sự tồn tại của biến (phân biệt được trường hợp biến có nhưng không đọc được dưới dạng UTF-8).
- `env.get_or(name, default) -> str`: trả giá trị biến hoặc giá trị mặc định.
- `env.require(name) -> Result[str, Error]`: trả `Ok` khi có giá trị; trả `Err` dữ liệu khi thiếu biến. Hàm này không gây trap do thiếu biến (trừ trường hợp không có host môi trường).
- `env.vars() -> map[str, str]`: trả toàn bộ biến môi trường dưới dạng ánh xạ, được sắp theo tên để kết quả tất định. Các biến có tên hoặc giá trị không phải UTF-8 bị bỏ qua.
- `env.parse(text) -> Result[map[str, str], Error]`: phân tích chuỗi dạng dotenv (`A=1\nB=2`) theo quy tắc thuần (không truy cập host).
- `env.os() -> str`, `env.arch() -> str`: trả thông tin nền tảng.
- `env.home_dir() -> str?`, `env.temp_dir() -> Result[str, Error]`: trả thư mục nhà và thư mục tạm (phụ thuộc hệ thống).

**Quyền `cap[Env]`** (trên `main`, `0.13.0` chưa phát hành, `ST-1387`/`ADR-039`): dưới chế độ quyền
(`--strict-caps` mặc định hoặc chương trình có khai cap), `env.get`/`env.has`/`env.get_or`/`env.require`
cần `cap[Env]` khớp **đúng tên biến** — `cap[Env]` trần hoặc `cap[Env] @ "*"` cho mọi biến, còn
`cap[Env] @ "TÊN"` (str literal; `@ p"…"` báo `VS0412`) là allowlist, nhiều tham số `cap[Env] @ "A"`,
`cap[Env] @ "B"` hợp lại. Thiếu quyền ⇒ trap `VS0604` (exit 2) và thông điệp chỉ nêu tên biến, **không in
giá trị**. `env.vars` cần ít nhất một `cap[Env]` và chỉ trả các biến được phép (lọc trong `EnvGuard`);
`env.os`/`env.arch` cần một `cap[Env]` bất kỳ; `env.home_dir` cần `cap[Env]` toàn quyền hoặc allowlist khớp
`HOME`/`USERPROFILE`; `env.temp_dir` cần toàn quyền hoặc allowlist khớp `TMPDIR`/`TMP`/`TEMP`; `env.parse`
thuần nên không cần cap. `--grant tên=giá-trị` thay allowlist/root của cap `Env` đã khai.

```python
use std/env

fn main(e: cap[Env] @ "VIS_DEMO"):
    print(env.get_or("VIS_DEMO", "mặc định"))
    match env.require("VIS_DEMO"):
        Ok(s): print("require={s}")
        Err(e): print("lỗi: " + e.message)
```

Khi chưa đặt biến, chương trình in `mặc định` và một thông báo lỗi thiếu `VIS_DEMO`. Khi chạy với `VIS_DEMO=chào`, cả hai dòng đều cho giá trị `chào`. Nếu gọi `env.vars()` hoặc đọc biến khác ngoài allowlist, cần khai thêm `cap[Env]` tương ứng.

Ghi chú về `env.parse`: hỗ trợ dòng trống, chú thích `#`, tiền tố `export `, giá trị có hoặc không có dấu ngoặc; giá trị trong dấu nháy đơn được giữ nguyên văn, giá trị trong dấu nháy kép hỗ trợ escape `\\`, `\"`, `\n`, `\r`, `\t`. Khoá trùng nhau được xử lý theo quy tắc last-wins.

### 4. Đầu vào/ra chuẩn với `std/io`

Các hàm chính:

- `io.eprint(s) -> Result[(), Error]` và `io.eprintln(s) -> Result[(), Error]`: ghi ra stderr thật của tiến trình.
- `io.is_tty() -> bool`: kiểm tra stdout có đang gắn với terminal hay không.
- `io.read_line() -> Result[str, Error]`: đọc một dòng từ stdin, bỏ ký tự xuống dòng `\n` và `\r` cuối dòng. Nếu dữ liệu không phải UTF-8 hợp lệ, hàm trả `Err`. Mỗi dòng bị giới hạn kích thước 8 MiB.
- `io.read_stdin() -> Result[str, Error]`: đọc toàn bộ stdin đến EOF. EOF cho kết quả `Ok("")`. Dữ liệu không phải UTF-8 được chuyển đổi theo chế độ lossy. Tổng kích thước bị giới hạn 8 MiB.

**Quyền `cap[Term]`** (trên `main`, `0.13.0` chưa phát hành, `ST-1387`): `io.is_tty`, `io.read_line` và
`io.read_stdin` cần `cap[Term]` trên `main`; thiếu ⇒ trap `VS0604` (exit 2). `cap[Term]` là quyền terminal
không có `@` (`cap[Term] @ "x"` ⇒ `VS0412`). `io.eprint`/`io.eprintln` ghi stderr nên **không** cần
`cap[Term]`; `print`/stdout cũng vậy.

```python
use std/io

fn main(t: cap[Term]):
    io.eprint("Tên: ")
    match io.read_line():
        Ok(s): print("Chào " + s)
        Err(e): print("lỗi đọc: " + e.message)
    print("tty={io.is_tty()}")
```

Ví dụ: `printf 'An\n' | vis run chao.vis` cho stdout gồm `Chào An` và `tty=false`, trong khi `Tên: ` được ghi ra stderr.

### 5. Nhật ký với `std/log`

Mô-đun cung cấp bốn mức nhật ký: `debug`, `info`, `warn`, `error`, cùng hàm `log.with_fields(level, message, fields)` để đính kèm trường có cấu trúc (kiểu `map[str, str]`). Tất cả các hàm đều ghi ra stderr và trả `Result[(), Error]`.

Hành vi được điều khiển bởi biến môi trường:

- `VIS_LOG_LEVEL`: `debug`, `info`, `warn`, `error`, hoặc `off`. Mặc định là `info` (ẩn `debug`). Giá trị không hợp lệ cho kết quả `Err` dữ liệu.
- `VIS_LOG_FORMAT`: `text` (mặc định) hoặc `json`. Giá trị không hợp lệ cho kết quả `Err` dữ liệu.

`std/log` ghi stderr nên **không** cần `cap[Term]`. Trên `main` (`ST-1387`), `std/log` (và `std/term`) đọc 6
biến cấu hình nội bộ cố định (`VIS_LOG_LEVEL`, `VIS_LOG_FORMAT`, `NO_COLOR`, `CLICOLOR`, `TERM`,
`COLORTERM`) qua `EnvHost::get_cau_hinh` để không phá hành vi; chương trình tự gọi `env.get("TERM")` trong
mã người dùng vẫn cần `cap[Env]` cho `TERM`.

Đặc điểm định dạng:

- Không có dấu thời gian (timestamp); đầu ra được thiết kế để tất định.
- Ở chế độ `text`: dạng `[level] message`, các trường bổ sung được sắp theo tên khoá.
- Ở chế độ `json`: một dòng JSON có các trường `level`, `msg`, `fields` (trường `fields` luôn hiện diện).

```python
use std/log

fn main():
    log.debug("ẩn mặc định")
    log.info("bắt đầu")
    log.warn("cảnh báo nhẹ")
    log.error("có lỗi")
    log.with_fields("info", "kèm trường", {"k": "v", "a": "1"})
    print("xong")
```

Với cấu hình mặc định, stdout chỉ có `xong`; stderr gồm các dòng `[info] bắt đầu`, `[warn] cảnh báo nhẹ`, `[error] có lỗi`, `[info] kèm trường a=1 k=v` (khoá được sắp theo tên).

Lưu ý: `log.with_fields` chỉ nhận mức `debug|info|warn|error` để phát log; mức `off` chỉ dùng cho cấu hình `VIS_LOG_LEVEL`.

### 6. Chuẩn hoá dòng lệnh shell với `std/shell` (`main`)

`use std/shell` (`ST-1380`, trên `main`/`0.13.0` chưa phát hành) cung cấp 6 hàm **thuần**, không chạy shell:
`quote_posix`, `quote_windows`, `join_posix`, `join_windows`, `split_posix`, `split_windows` — đều trả
`Result[..., Error]`, gặp NUL ⇒ `Err`. POSIX giữ nguyên tập an toàn `[A-Za-z0-9_@%+=:,./-]`, rỗng ⇒ `''`,
còn lại bọc nháy đơn (`'` ⇒ `'\''`); Windows theo `CommandLineToArgvW`/MSVCRT (**không phải** escaping của
`cmd.exe`). `split_posix` tách theo space/tab/newline/CR, xử lý `'...'`/`"..."`/backslash nhưng **không**
expansion/command substitution (giữ nguyên `$x`, backtick, `;|&`) và không xử lý line-continuation/glob/`~`;
`split_windows` chỉ tách space/tab. Với `proc.run*`, ưu tiên truyền `argv` dạng `list[str]` (không qua shell).

```python
use std/shell

fn main():
    match shell.join_posix(["git", "commit", "-m", "xin chào"]):
        Ok(s): print(s)
        Err(e): print(e.message)
    match shell.split_windows("\"a b\" c"):
        Ok(xs): print(xs)
        Err(e): print(e.message)
```

## Thực thi tiến trình và mã thoát

### 1. Khởi chạy tiến trình con với `std/proc`

Các hàm chạy tiến trình con thực thi chương trình **trực tiếp**, không thông qua shell:

- `proc.run(cmd, argv, stdin) -> Result[map[str, str], Error]`
- `proc.run_with(cmd, argv, stdin, cwd, env) -> Result[map[str, str], Error]`
- `proc.run_out(cmd, argv, stdin) -> Result[ProcOut, Error]`
- `proc.run_with_out(cmd, argv, stdin, cwd, env) -> Result[ProcOut, Error]`

Trong đó:

- `argv` là danh sách chuỗi đối số cho tiến trình con.
- `stdin` là chuỗi đầu vào chuẩn cấp cho tiến trình con.
- `cwd` là thư mục làm việc (`str | path`, `PathLike` từ `ST-1309`/`VD-954`; chuỗi rỗng được coi là không chỉ định); `cmd` cũng nhận `str | path` (`PathLike`, `ST-1319`/`VD-960`).
- `env` là ánh xạ `map[str, str]` các biến môi trường bổ sung.

Kết quả của `proc.run` và `proc.run_with` là một ánh xạ chuỗi có các khoá `stdout`, `stderr`, `code`, `ok`. Trường `code` và `ok` được biểu diễn dưới dạng chuỗi. Một tiến trình kết thúc với mã thoát khác 0 vẫn được coi là `Ok` ở tầng API; chương trình gọi cần tự kiểm tra `code` hoặc `ok`.

`proc.run_out` và `proc.run_with_out` trả bản ghi `ProcOut { code: int, stdout: str, stderr: str }`, giúp làm việc với mã thoát dưới dạng số nguyên. Điều kiện `code == 0` tương đương ý nghĩa thành công của trường `ok` trong dạng ánh xạ.

```python
use std/map
use std/proc

fn main(p: cap[Proc]):
    match proc.run("echo", ["xin chào"], ""):
        Ok(m): print("code=" + map.get_or(m, "code", "?"))
        Err(e): print("lỗi: " + e.message)
```

Ví dụ: gọi `echo` cho `code=0`; chạy `sh -c "exit 7"` cho `code=7`, `ok=false` nhưng giá trị trả về vẫn là `Ok`.

Các hàm điều khiển tiến trình hiện tại:

- `proc.pid() -> int`: trả PID của tiến trình hiện tại (trên WASI trả `0`).
- `proc.exit(code) -> ()`: kết thúc tiến trình ngay lập tức với mã thoát `code` (hợp lệ trong khoảng `0..=255`). Hàm này không chạy tiếp các câu lệnh sau nó. Trước khi thoát, stdout đã đệm được xả. Mã ngoài khoảng `0..=255` gây trap `VS0501`.

`proc.pid()` và `proc.exit()` không yêu cầu `cap[Proc]` vì không thao tác trên tiến trình con bên ngoài.

### 2. Yêu cầu quyền và điều kiện lỗi

- `proc.run`, `proc.run_with`, `proc.run_out`, `proc.run_with_out` yêu cầu `cap[Proc]`. Khi thiếu quyền hoặc thiếu host tương ứng, hệ thống phát trap `VS0604`.
- Khi bị gọi trong khung `async`, các hàm trên trả `Err` dữ liệu với thông báo chưa hỗ trợ trong frame async (không chuyển sang thực thi chặn ngầm).
- Lỗi khởi chạy tiến trình hoặc lỗi timeout ở tầng host được trả về dưới dạng `Err(Error)` dữ liệu (trừ trường hợp bị từ chối quyền `VS0604`, vốn là trap).

### 3. Quy ước mã thoát

| Tình huống | Mã thoát |
|---|---:|
| `main` trả `int` (kể cả giá trị khác 0) | 0 (giá trị `int` bị bỏ qua) |
| `main` trả `Result` và nhận `Err` | 1 |
| `proc.exit(n)` với `0 <= n <= 255` | `n` (xả stdout đã đệm trước khi thoát) |
| Trap `VS05xx` hoặc `panic` | 101 |
| Thiếu quyền hoặc thiếu host (`VS0604`) | 2 |

Nếu cần báo lỗi theo phong cách "sạch" mà không dùng `proc.exit`, có thể để `main` trả `Result` và trả về `Err` khi thất bại.

## Ví dụ thực hành

### Ví dụ 1: Phân tích đối số và in trợ giúp

```python
use std/args
use std/json

fn main(argv: list[str]):
    let spec = ["mode:str=dev", "port|p:int=8080", "verbose|v:flag"]
    match args.parse(argv, spec):
        Ok(k):
            match json.get_path(k, "values.mode"):
                Some(x):
                    match json.as_str(x):
                        Some(s): print(s)
                        None: print("?")
                None: print("?")
            print(args.help("demo", spec))
        Err(e): print("lỗi: " + e.message)
```

Mục đích: minh hoạ cách khai báo spec, phân tích đối số, đọc trường từ kết quả JSON và sinh trợ giúp.

### Ví dụ 2: Đọc stdin, ghi stderr và kiểm tra TTY

```python
use std/io

fn main(t: cap[Term]):
    io.eprint("Tên: ")
    match io.read_line():
        Ok(s): print("Chào " + s)
        Err(e): print("lỗi đọc: " + e.message)
    print("tty={io.is_tty()}")
```

Mục đích: phân biệt rõ stdout và stderr, đồng thời quan sát hành vi khi stdin được chuyển hướng; cần
`cap[Term]` cho `io.read_line`/`io.is_tty` (còn `io.eprint` thì không).

### Ví dụ 3: Nhật ký theo mức và định dạng

```python
use std/log

fn main():
    log.debug("ẩn mặc định")
    log.info("bắt đầu")
    log.warn("cảnh báo nhẹ")
    log.error("có lỗi")
    log.with_fields("info", "kèm trường", {"k": "v", "a": "1"})
    print("xong")
```

Mục đích: minh hoạ lọc mức mặc định, ghi log có cấu trúc và cách điều hướng đầu ra sang stderr.

### Ví dụ 4: Chạy tiến trình con và kiểm tra mã thoát

```python
use std/map
use std/proc

fn main(p: cap[Proc]):
    match proc.run("echo", ["xin chào"], ""):
        Ok(m): print("code=" + map.get_or(m, "code", "?"))
        Err(e): print("lỗi: " + e.message)
```

Mục đích: minh hoạ cách gọi tiến trình con không qua shell và cách đọc mã thoát từ kết quả.

### Ví dụ tham chiếu đầy đủ hơn

Kho mã nguồn có ví dụ kết hợp `std/args`, `std/log`, `std/env` và `proc.exit` tại `web/server/static/content/examples/args-log.vis`. Ví dụ này phù hợp để tham khảo cách tổ chức một chương trình CLI nhỏ có xử lý `--help`, tham số có giá trị mặc định và mã thoát.

## Trường hợp biên và giới hạn

- **Phân tách đối số của `vis` và của chương trình:** dấu `--` đầu tiên thuộc về bộ phân tích của `vis`. Mọi token sau `--` được chuyển nguyên vào `argv` của chương trình, kể cả các token dạng `-v`.
- **Thứ tự tham số của `args.parse`:** hàm nhận `(argv, spec)`. Đảo thứ tự sẽ gây lỗi.
- **Kiểu dữ liệu kết quả của `args.parse`:** kết quả thành công là `Json` (cấu trúc có `values`, `flags`, `positionals`), không phải `map` thông thường.
- **Ngữ nghĩa lỗi của `env.require`:** thiếu biến môi trường cho kết quả `Err` dữ liệu; đây không phải trap. Thiếu `cap[Env]` mới là trap `VS0604` (trên `main`, `0.13.0` chưa phát hành), và thông điệp lỗi chỉ nêu tên biến, không in giá trị.
- **Quyền `cap[Env]`/`cap[Term]`:** dưới `--strict-caps` mặc định (hoặc khi chương trình khai ít nhất một cap), mọi truy cập `std/env`/`std/term`/`io.is_tty`/`io.read_line`/`io.read_stdin` thiếu cap tương ứng đều fail-closed `VS0604`. `env.parse`, `io.eprint`/`io.eprintln`, `print`/stdout, `std/log` không cần `cap[Env]`/`cap[Term]`. Chạy `vis run --audit-caps <tệp>` để rà trước; `--no-strict-caps` chỉ giữ hành vi cũ khi chương trình không khai cap nào.
- **Khác biệt UTF-8 giữa các hàm đọc stdin:** `io.read_stdin` dùng chuyển đổi lossy và trả `Ok` với dữ liệu đã chuyển đổi; `io.read_line` trả `Err` nếu gặp byte không phải UTF-8 hợp lệ.
- **Giới hạn kích thước đầu vào:** cả `io.read_stdin` và `io.read_line` áp dụng trần 8 MiB.
- **Luồng đầu ra của nhật ký và lỗi:** `log.*`, `io.eprint` và `io.eprintln` ghi ra stderr; không nên kỳ vọng thấy chúng trên stdout.
- **Quyền và ngữ cảnh thực thi của `proc.*`:** `proc.run`/`run_with`/`run_out`/`run_with_out` yêu cầu `cap[Proc]`, không chạy qua shell, và không hỗ trợ thực thi chặn trong frame `async`. Tiến trình con thoát với mã khác 0 vẫn trả `Ok` ở tầng API.
- **Phạm vi của `proc.exit`:** chỉ chấp nhận mã trong `0..=255`; giá trị ngoài miền này gây trap `VS0501`. `proc.pid()` và `proc.exit()` không yêu cầu `cap[Proc]`.
- **Tính phụ thuộc môi trường:** `env.vars()`, `env.os()`, `env.arch()`, `env.temp_dir()` và `env.home_dir()` phụ thuộc máy/tiến trình chạy; khi viết tài liệu hoặc kiểm thử, nên tránh giả định giá trị cụ thể.

## Tham chiếu

- [Hướng dẫn CLI](cli.md)
- [Bài thực hành: CLI quản lý việc cần làm](huong-dan-cli-todo.md)
- [Hướng dẫn log có cấu trúc](huong-dan-log-cau-truc.md)
- [Ví dụ: `args-log.vis`](../../web/server/static/content/examples/args-log.vis)
- Mô-đun chuẩn liên quan: `std/args`, `std/env`, `std/io`, `std/log`, `std/proc`, `std/term`
- Quyền `cap[Env]`/`cap[Term]`: [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) §6, [`nang-cap-0.12-len-0.13.md`](nang-cap-0.12-len-0.13.md) §1.10
