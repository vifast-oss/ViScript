<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: CLI quản lý việc bằng JSON (thêm/xoá/đánh dấu)

Bài này dựng một CLI nhỏ đủ thật: `todo add`, `list`, `done`, `rm`, dữ liệu lưu trong
`todo.json`, mã thoát đúng cho CI. Dùng `vis new --template cli` để có khung dự án.

Liên quan: [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md) (`args`/`env`/`io`/`proc`),
[`xu-ly-json.md`](xu-ly-json.md) (`derives Json`, `from_json`), [`huong-dan-etl.md`](huong-dan-etl.md)
(đọc/ghi dữ liệu), [`thu-vien-chuan.md`](thu-vien-chuan.md) §4.

## 1. Tạo dự án

```bash
vis new so-viec --template cli
cd so-viec
```

Template `cli` có `args.parse` + `proc.exit`; bài này thay `src/main.vis` bằng CLI con (subcommand)
và tệp JSON.

## 2. `src/main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/fs
use std/io
use std/json
use std/list
use std/proc
use std/str

type Viec derives Json:
    id: int
    ten: str
    xong: bool

const TEP: str = "todo.json"

fn doc() -> list[Viec]:
    match fs.read(TEP):
        Ok(s):
            match json.decode(s):
                Ok(j):
                    let xs = json.as_list(j) ?? []
                    var ds: list[Viec] = []
                    for x in xs:
                        match Viec.from_json(x):
                            Ok(v): ds = ds.push(v)
                            Err(_): ()
                    ds
                Err(_): []
        Err(_): []

fn ghi(ds: list[Viec]) -> bool:
    match fs.write_json(TEP, ds):
        Ok(_): true
        Err(e):
            io.eprintln("ghi " + TEP + ": " + e.message)
            false

fn main(argv: list[str]) -> int:
    if argv.len() == 0:
        io.eprintln("dùng: todo add <việc> | list | done <id> | rm <id>")
        proc.exit(2)
    let lenh = argv[0]
    var ds = doc()
    if lenh == "add":
        if argv.len() < 2:
            io.eprintln("thiếu nội dung việc")
            proc.exit(2)
        let ten = str.join(list.slice(argv, 1, argv.len()), " ")
        var maxid = 0
        for v in ds:
            if v.id > maxid:
                maxid = v.id
        ds = ds.push(Viec(id: maxid + 1, ten: ten, xong: false))
        if not ghi(ds):
            proc.exit(1)
        print("thêm #{maxid + 1}: {ten}")
    elif lenh == "list":
        if ds.len() == 0:
            print("chưa có việc nào")
        for v in ds:
            let dau = if v.xong: "x" else: " "
            print("{v.id} [{dau}] {v.ten}")
    elif lenh == "done" or lenh == "rm":
        if argv.len() < 2:
            io.eprintln("thiếu id")
            proc.exit(2)
        let id = str.parse_int_or(argv[1], 0)
        var moi: list[Viec] = []
        var thay = false
        for v in ds:
            if v.id != id:
                moi = moi.push(v)
            elif lenh == "done":
                thay = true
                moi = moi.push(Viec(id: v.id, ten: v.ten, xong: true))
            else:
                thay = true
        if not thay:
            io.eprintln("không thấy việc #{id}")
            proc.exit(1)
        ds = moi
        if not ghi(ds):
            proc.exit(1)
        if lenh == "done":
            print("xong #{id}")
        else:
            print("xoá #{id}")
    else:
        io.eprintln("lệnh lạ: " + lenh)
        proc.exit(2)
    0
```

Vì sao viết như vậy:

- **`type Viec derives Json`** + `Viec.from_json(x)` cho phép đọc lại đúng kiểu (`id: int`,
  `xong: bool`) thay vì map chuỗi.
- **`var ds` + `ds = ds.push(...)`**: `push` trả list mới; với `var` phép gán giữ thay đổi.
  Trên `let`, `xs.push(x)` **không** sửa `xs` (bản mới bị bỏ) — xem `phuong-thuc-loi.md` §1.
- **`proc.exit(2)`** là mã thoát thật; `return 2` của `main` **không** phải mã thoát
  (`xu-ly-du-an.md` §7).
- **`id = max + 1`** chịu được xoá giữa danh sách; file hỏng/thiếu ⇒ danh sách rỗng thay vì trap.
- **`ghi` trả `bool`** để `main` quyết định exit 1 khi không ghi được (đĩa đầy/quyền).

## 3. Chạy thử

```bash
vis check src/main.vis
rm -f todo.json
vis run --no-strict-caps src/main.vis -- add mua sua
# thêm #1: mua sua
vis run --no-strict-caps src/main.vis -- add hoc bai
# thêm #2: hoc bai
vis run --no-strict-caps src/main.vis -- list
# 1 [ ] mua sua
# 2 [ ] hoc bai
vis run --no-strict-caps src/main.vis -- done 1
# xong #1
vis run --no-strict-caps src/main.vis -- rm 2
# xoá #2
vis run --no-strict-caps src/main.vis -- list
# 1 [x] mua sua
```

`todo.json` sau các lệnh trên:

```json
[{"id":1,"ten":"mua sua","xong":true}]
```

`--no-strict-caps` để CLI tự do đọc/ghi `todo.json`; khi bật strict-caps, khai `cap[Dir] @ p"."`
cho `main` (xem `xu-ly-du-an.md` §7).

## 4. Kiểm thử tự động

`vis test` chỉ chạy `tests/**` và không truyền argv, nên với CLI hãy kiểm bằng shell:

```bash
rm -f todo.json
vis run --no-strict-caps src/main.vis -- add test > /dev/null
vis run --no-strict-caps src/main.vis -- list | grep -q '1 \[ \] test'
vis run --no-strict-caps src/main.vis -- done 1 > /dev/null
vis run --no-strict-caps src/main.vis -- list | grep -q '1 \[x\] test'
vis run --no-strict-caps src/main.vis -- khong-co; test $? -eq 2
```

Muốn `vis test` phủ logic, tách `doc`/`ghi` sang `src/lib.vis` và cho `src/main.vis` chỉ điều phối.

## 5. Bẫy thường gặp

- **`xs.push(x)` trên `let` là no-op** — phải `var xs` và/hoặc `xs = xs.push(x)`.
- **Ghi tệp không nguyên tử**: `fs.write_json` ghi trực tiếp; muốn an toàn, ghi `todo.json.tmp`
  rồi `fs.replace` (cùng thư mục) — **không** dùng `fs.rename` vì nó từ chối đích đã tồn tại.
  `fs.replace` nguyên tử trên Unix, còn Windows là xoá-rồi-đổi-tên.
- **Hai tiến trình cùng ghi**: không có lock; CLI cá nhân chấp nhận, đa người dùng cần SQLite
  (`huong-dan-api-sqlite.md`).
- **File JSON hỏng**: `doc()` trả `[]` và lần ghi sau **ghi đè** — có thể mất dữ liệu; muốn giữ,
  kiểm `json.decode` lỗi và exit 1 thay vì bỏ qua.
- **`id` trùng** sau khi sửa tay tệp: `max+1` chỉ đúng nếu id là số; đừng dùng id làm chỉ số mảng.

## 6. Bài tập

1. Thêm `todo undo <id>` (đặt `xong: false`).
2. Thêm `todo clear` xoá các việc đã xong.
3. Sắp theo `id` hoặc theo `ten` (`list.sort_by`).
4. Đọc/ghi qua biến môi trường `TODO_FILE` (`env.get_or`).
