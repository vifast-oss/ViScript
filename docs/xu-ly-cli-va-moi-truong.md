<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý CLI, môi trường và log thực hành

`std.args`, `std.env`, `std.io`, `std.log`, `std.proc` là bộ công cụ cho script dòng lệnh.
Trang này đi từ nhận đối số, đọc biến môi trường, I/O chuẩn, log tới chạy tiến trình con — kèm
các bẫy về `stderr`, mã thoát và `cap[Proc]`. Lưu ý: `vis run x.vis -- a b` mới chuyển `a b`
vào `main`.

Bài đầu-cuối CLI + JSON (subcommand, `proc.exit`, kiểm thử shell):
[`huong-dan-cli-todo.md`](huong-dan-cli-todo.md).

## 1. Nhận đối số: `main(argv)` và `--`

Đối số sau `--` **đầu tiên** vào `main(argv: list[str])`, **không** kèm tên chương trình.
Không có `args.get`/`args.all`; thô thì duyệt `argv`, có ràng buộc thì dùng `args.parse`.

```python
fn main(argv: list[str]):
    print("n={len(argv)}")
    var i = 0
    while i < len(argv):
        print(argv[i])
        i += 1
```

Chạy: `vis run dem.vis -- An bạn` ⇒ `n=2`, `An`, `bạn`.

## 2. Phân tích tuỳ chọn: `args.parse`, `args.help`

Spec dạng `"long|short:kind=default"` (`str`, `int`, `float`, `flag`); gọi
`args.parse(argv, spec)` — **argv trước, spec sau**. Kết quả là `Json`, đọc bằng
`json.get_path` (`values.<tên>`, `flags`, `positionals`). Tuỳ chọn lạ ⇒ `Err` dữ liệu.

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

Chạy: `vis run demo.vis -- --mode fast -v in.txt` ⇒ `fast` + bảng trợ giúp; `--loi` ⇒
``lỗi: tuỳ chọn không rõ `--loi` ``.

## 3. Biến môi trường: `env.*`

`env.get` trả `str?`; `env.get_or` có mặc định; `env.require` trả `Result` và **`Err` dữ liệu**
khi thiếu (không trap, trừ khi thiếu host). `env.vars` trả map đã sắp theo tên; biến không phải
UTF-8 bị lọc. `env.parse("A=1\nB=2")` đọc dotenv từ chuỗi.

```python
use std/env

fn main():
    print(env.get_or("VIS_DEMO", "mặc định"))
    match env.require("VIS_DEMO"):
        Ok(s): print("require={s}")
        Err(e): print("lỗi: " + e.message)
```

Chạy không đặt biến ⇒ `mặc định` + lỗi thiếu `VIS_DEMO`; `VIS_DEMO=chào vis run …` ⇒ hai dòng
`chào`/`require=chào`.

## 4. I/O chuẩn và stderr: `io.*`

`io.eprint`/`eprintln` ghi **stderr thật** (không bị `vis` nuốt); `io.read_line` đọc một dòng
(cắt `\r\n`, byte không phải UTF-8 ⇒ `Err`); `io.read_stdin` đọc tới EOF (EOF ⇒ `Ok("")`,
UTF-8 lossy, trần 8 MiB). `io.is_tty` chỉ xét **stdout**.

```python
use std/io

fn main():
    io.eprint("Tên: ")
    match io.read_line():
        Ok(s): print("Chào " + s)
        Err(e): print("lỗi đọc: " + e.message)
    print("tty={io.is_tty()}")
```

Chạy: `printf 'An\n' | vis run chao.vis` ⇒ stdout `Chào An`/`tty=false`, stderr `Tên: `.

## 5. Log: `log.*`

Bốn mức `debug/info/warn/error` + `log.with_fields(mức, thông điệp, map)`, tất cả ghi
**stderr** và trả `Result[(), Error]`. Mặc định mức `info` (ẩn `debug`); đổi bằng
`VIS_LOG_LEVEL=debug|off`, đổi định dạng bằng `VIS_LOG_FORMAT=text|json`. Không có timestamp.

Log có cấu trúc (timestamp + `request_id`, `jq`, job/systemd):
[`huong-dan-log-cau-truc.md`](huong-dan-log-cau-truc.md).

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

stdout chỉ có `xong`; stderr (mặc định) là `[info] bắt đầu`, `[warn] cảnh báo nhẹ`,
`[error] có lỗi`, `[info] kèm trường a=1 k=v` (khoá sắp theo tên).

## 6. Tiến trình con: `proc.run`, `proc.run_with`, `proc.run_out`, `proc.run_with_out`

`proc.run(chương trình, argv, stdin)` chạy **trực tiếp, không qua shell**; `run_with` thêm
`cwd` và map biến môi trường. Kết quả là map `{stdout, stderr, code, ok}` dạng **chuỗi**;
mã thoát khác 0 vẫn là `Ok` — đọc `code`/`ok` để quyết định. Từ `ST-873` (`VD-897`),
`proc.run_out`/`proc.run_with_out` cùng cách gọi nhưng trả bản ghi dựng sẵn
`ProcOut { code: int, stdout: str, stderr: str }` (chặt kiểu hơn, `code == 0` tương đương `ok`,
không còn trường `ok` chuỗi; hai hàm map cũ vẫn giữ). Cần `cap[Proc]` (mặc định strict-caps
bật); thiếu host/cap ⇒ trap `VS0604`; frame `async` ⇒ `Err` dữ liệu.

```python
use std/map
use std/proc

fn main(p: cap[Proc]):
    match proc.run("echo", ["xin chào"], ""):
        Ok(m): print("code=" + map.get_or(m, "code", "?"))
        Err(e): print("lỗi: " + e.message)
```

Chạy `echo` ⇒ `code=0`; `sh -c "exit 7"` ⇒ `code=7`, `ok=false` nhưng vẫn `Ok`.

## 7. Mã thoát & bẫy

| Tình huống | Mã thoát |
|---|---|
| `main` trả `int` (kể cả 7) | **0** — `int` bị bỏ qua |
| `main -> Result` trả `Err` | 1 |
| `proc.exit(n)` với `0 <= n <= 255` | **n** (xả stdout đã đệm trước khi thoát) |
| trap `VS05xx`/`panic` | 101 |
| thiếu quyền/host (`VS0604`) | 2 |

`proc.exit(code)` dừng **ngay** (không chạy câu lệnh sau), mã `0..=255`; ngoài miền là trap
`VS0501`, không thoát. `proc.pid()` trả PID hiện tại (`int`, WASI `0`). Cả hai **không** cần
`cap[Proc]` vì không chạm tiến trình ngoài. Muốn thoát 1 cách "sạch" theo kiểu `Result` vẫn có
thể cho `main` trả `Result`.

Bẫy thường gặp:

- **`--` đầu tiên** dừng phân tích của `vis`; token sau nó vào `argv`, kể cả `-v`.
- **`args.parse(argv, spec)`** — sai thứ tự tham số là lỗi; kết quả là `Json`, không phải map.
- **`env.require` là `Err` dữ liệu**, không trap; `cap[Env]` chưa được dispatch kiểm tra.
- **`read_stdin` lossy UTF-8**, còn **`read_line` trả `Err`** với byte lạ; cả hai chặn trong
  frame `async`.
- **`log`/`eprint*` ra stderr**: test chỉ đọc stdout sẽ không thấy; bắt riêng stderr.
- **`proc.run`/`run_with` cần `cap[Proc]`**, không shell, `exit != 0` vẫn `Ok`; `proc.pid/exit`
  không cần cap nhưng `proc.exit` bỏ qua mọi mã ngoài `0..=255` (trap `VS0501`).
- **`env.vars`/`os`/`arch`/`temp_dir` phụ thuộc máy** — đừng in thô trong tài liệu/test.

Hướng dẫn CLI đầy đủ: [`cli.md`](cli.md); mẫu chạy được:
[`../web/server/static/content/examples/args-log.vis`](../web/server/static/content/examples/args-log.vis).
