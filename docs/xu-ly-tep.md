<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý tệp và đường dẫn thực hành

`std.path` là chuỗi thuần (không chạm đĩa); `std.fs` đọc/ghi thật qua host và trả `Result`.
Mặc định chương trình chạy ở **strict-caps**: chỉ được chạm trong phạm vi khai bằng `cap`.
Trang này đi từ đường dẫn, đọc/ghi văn bản, JSON/byte, liệt kê, copy/xoá tới cách khai quyền.

## 1. Đường dẫn thuần với `std.path`

`path.join`/`normalize`/`relative`/`with_extension`… **không** kiểm tra tệp có tồn tại, không
chuẩn hoá ngầm ngoài hàm được gọi, và giữ nguyên `..`/`.` nếu bạn không gọi `normalize`.
Đường dẫn tương đối trong `fs.*` tính theo **cwd của tiến trình**, không theo vị trí tệp nguồn. `fs.canonicalize`/`fs.current_dir` là ngoại lệ: chúng **chạm đĩa/cwd** (khác `path.*`).

```python
use std/path

fn main():
    print(path.join("./", "a/../b.txt"))
    print(path.normalize("./a//b/./c/../d/"))
    print(path.relative("/a/b", "/a/c/d"))
    print(path.basename("/a/b.txt"))
    print(path.with_extension("/a/b.txt", "md"))
```

## 2. Văn bản theo dòng

- `fs.read`/`fs.write` đọc/ghi cả chuỗi; `fs.append` nối thêm (thư mục cha phải có sẵn).
- `fs.read_lines` bỏ `\r` cuối dòng (CRLF); `fs.write_lines` từ chối phần tử chứa `\n`/`\r`.
- Mọi lỗi dữ liệu/IO trả `Err`; ra ngoài phạm vi `cap` là trap `VS0604`.

Ví dụ dưới tự tạo và dọn thư mục `vis-tmp-doc` trong cwd; cần quyền ghi cwd
(`cap[Dir] @ p"." (write)`).

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    let d = "vis-tmp-doc/van-ban"
    match fs.mkdir_all(d):
        Ok(_): print("mkdir ok")
        Err(e): print("mkdir: " + e.message)
    match fs.write(d + "/a.txt", "một\nhai\n"):
        Ok(_): print("write ok")
        Err(e): print("write: " + e.message)
    match fs.append(d + "/a.txt", "ba\n"):
        Ok(_): print("append ok")
        Err(e): print("append: " + e.message)
    match fs.read_lines(d + "/a.txt"):
        Ok(xs): print(xs)
        Err(e): print("read_lines: " + e.message)
    match fs.write_lines(d + "/b.txt", ["x", "y"]):
        Ok(_): print("write_lines ok")
        Err(e): print("write_lines: " + e.message)
    match fs.read(d + "/b.txt"):
        Ok(s): print("nội dung: " + s)
        Err(e): print("read: " + e.message)
    match fs.remove_all("vis-tmp-doc"):
        Ok(_): print("dọn ok")
        Err(e): print("dọn: " + e.message)
```

## 3. JSON và byte

- `fs.write_json(p, v)` ghi **compact**, không newline, từ chối `NaN`/`inf`; `fs.read_json(p)`
  đọc **strict** và trả `Json`.
- `fs.write_bytes`/`fs.read_bytes` dùng `list[int]` trong `0..=255`; `write_bytes` kiểm toàn bộ
  phần tử trước khi chạm đĩa. Từ `ST-873` (`VD-897`), `fs.write_raw(p, bytes)`/`fs.read_raw(p)`
  (**dùng `bytes` thật**) là đường chuẩn cho dữ liệu nhị phân: `write_raw` ghi/cắt tệp, `read_raw`
  trả `Result[bytes, Error]`; hai hàm `*_bytes` vẫn được giữ làm API di sản. `fs.size` trả số byte.

```python
use std/fs
use std/json

fn main(goc: cap[Dir] @ p"." (write)):
    let d = "vis-tmp-json"
    match fs.mkdir_all(d):
        Ok(_): print("mkdir ok")
        Err(e): print(e.message)
    let v = match json.decode(r"""{"a":1,"b":[true,null]}"""):
        Ok(j): j
        Err(e): panic(e.message)
    match fs.write_json(d + "/c.json", v):
        Ok(_): print("write_json ok")
        Err(e): print("write_json: " + e.message)
    match fs.read_json(d + "/c.json"):
        Ok(j):
            match json.encode(j):
                Ok(s): print(s)
                Err(e): print(e.message)
        Err(e): print("read_json: " + e.message)
    match fs.write_bytes(d + "/b.bin", [0, 127, 255]):
        Ok(_): print("write_bytes ok")
        Err(e): print("write_bytes: " + e.message)
    match fs.read_bytes(d + "/b.bin"):
        Ok(xs): print(xs)
        Err(e): print("read_bytes: " + e.message)
    match fs.size(d + "/b.bin"):
        Ok(n): print("size={n}")
        Err(e): print("size: " + e.message)
    match fs.remove_all(d):
        Ok(_): print("dọn ok")
        Err(e): print(e.message)
```

## 4. Liệt kê và metadata

- `fs.list(d)` trả tên trực tiếp (đã sắp); `fs.walk(d)` duyệt đệ quy **bỏ symlink**, thư mục
  con có `/` cuối; `fs.glob(d, "*.txt")` lọc theo mẫu.
- `fs.exists` trả `bool` (không `Result`); `is_file`/`is_dir`/`is_symlink`/`size`/`modified`
  trả `Result` (hoặc `Err` khi không đọc được metadata).
- `fs.exists` trên symlink gãy trả `false`, dù `is_symlink` vẫn `true`. `exists` trả `bool` nhưng ra ngoài `cap` vẫn trap `VS0604`.

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    let d = "vis-tmp-meta"
    fs.mkdir_all(d + "/sub")
    fs.write(d + "/a.txt", "abc")
    fs.write(d + "/b.txt", "de")
    match fs.list(d):
        Ok(xs): print(xs)
        Err(e): print(e.message)
    match fs.walk(d):
        Ok(xs): print(xs)
        Err(e): print(e.message)
    match fs.glob(d, "*.txt"):
        Ok(xs): print(xs)
        Err(e): print(e.message)
    print(fs.exists(d + "/a.txt"))
    print(fs.exists(d + "/khong.txt"))
    match fs.is_file(d + "/a.txt"):
        Ok(b): print(b)
        Err(e): print(e.message)
    match fs.is_dir(d + "/sub"):
        Ok(b): print(b)
        Err(e): print(e.message)
    match fs.size(d + "/a.txt"):
        Ok(n): print(n)
        Err(e): print(e.message)
    match fs.modified(d + "/a.txt"):
        Ok(n): print(n > 0)
        Err(e): print(e.message)
    match fs.remove_all(d):
        Ok(_): print("dọn ok")
        Err(e): print(e.message)
```

## 5. Copy, rename, xoá

- `fs.copy` **không ghi đè**: đích đã tồn tại ⇒ `Err`; `fs.copy_all` chép đệ quy (đích tồn tại
  cũng `Err`).
- `fs.rename` đổi tên/đường dẫn; lỗi nếu đích đã có hoặc khác ổ đĩa.
- `fs.replace` đổi tên **ghi đè** đích đã có (khác `fs.rename`): nguồn biến mất, đích nhận nội
  dung mới; trên Unix là `renameat` **nguyên tử**, còn Windows xoá-rồi-đổi-tên (không nguyên tử).
  Nguồn phải là tệp thường; đích là thư mục/symlink ⇒ `Err`. Mẫu ghi an toàn:
  `fs.write(x + ".tmp", du_lieu)` rồi `fs.replace(x + ".tmp", x)`.
- Ba hàm xoá khác nhau: `fs.remove` xoá **tệp**; `fs.remove_dir` chỉ xoá thư mục **rỗng**;
  `fs.remove_all` xoá **đệ quy** (gốc phải là thư mục thật; symlink bên trong bị xoá chính nó,
  không đi theo).

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    let d = "vis-tmp-copy"
    fs.mkdir_all(d + "/sub")
    fs.write(d + "/a.txt", "abc")
    match fs.copy(d + "/a.txt", d + "/b.txt"):
        Ok(_): print("copy ok")
        Err(e): print("copy: " + e.message)
    match fs.copy(d + "/a.txt", d + "/b.txt"):
        Ok(_): print("copy lần 2 ok")
        Err(_): print("copy lần 2: Err")
    match fs.rename(d + "/b.txt", d + "/c.txt"):
        Ok(_): print("rename ok")
        Err(e): print("rename: " + e.message)
    match fs.remove_dir(d + "/sub"):
        Ok(_): print("remove_dir rỗng ok")
        Err(e): print("remove_dir: " + e.message)
    fs.mkdir_all(d + "/sub")
    fs.write(d + "/sub/x.txt", "x")
    match fs.remove_dir(d + "/sub"):
        Ok(_): print("remove_dir không rỗng ok")
        Err(_): print("remove_dir không rỗng: Err")
    match fs.remove(d + "/c.txt"):
        Ok(_): print("remove file ok")
        Err(e): print("remove: " + e.message)
    match fs.remove_all(d):
        Ok(_): print("dọn ok")
        Err(e): print(e.message)
```

## 6. Quyền `cap` và strict-caps

`main` khai phạm vi cần dùng; literal phải đúng loại:

```text
fn main(data: cap[Dir] @ p"./data", out: cap[Dir] @ p"./out" (write),
         net: cap[Net] @ "api.example.com"):
```

- `cap[Dir]`/`cap[File]` nhận **path literal** `p"..."`; `cap[Net]` nhận `str` host.
- Mặc định **strict-caps bật**: không khai mà đọc/ghi ⇒ trap `VS0604` (exit `2`), dù `vis check`
  vẫn xanh. `--no-strict-caps` chỉ tắt kiểm tra bổ sung, **không** nới quyền đã khai.
- Root phải tồn tại (trừ khi chính chương trình tạo); đường dẫn tương đối theo cwd.
- `--grant tên=đường-dẫn` **thay** root của cap `tên`, không cộng thêm quyền.
- `--dry` in cap rồi thoát; `--sandbox-check` in chẩn đoán sandbox; `--explain-perms` in nhật ký
  quyền (chủ yếu cho `proc`/DB).

```bash
vis run app.vis                         # strict-caps: chỉ trong cap đã khai
vis run --dry app.vis                   # in quyền rồi thoát
vis run --sandbox-check app.vis         # chẩn đoán sandbox
vis run --no-strict-caps app.vis        # học tập, không nới cap đã khai
vis run --grant data=./khac app.vis     # thay root cap tên `data`
```

## 7. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Ghép/chuẩn hoá đường dẫn | `path.join`/`normalize`/`relative` |
| Đọc/ghi cả tệp | `fs.read`/`fs.write` |
| Theo dòng | `fs.read_lines`/`fs.write_lines` |
| JSON | `fs.read_json`/`fs.write_json` |
| Byte | `fs.read_raw`/`fs.write_raw` (`bytes` thật; di sản `fs.read_bytes`/`write_bytes` `list[int]`) |
| Liệt kê | `fs.list`/`fs.walk`/`fs.glob` |
| Kiểm tra tồn tại | `fs.exists` (bool) + `is_file`/`is_dir` |
| Xoá | `remove` (tệp), `remove_dir` (rỗng), `remove_all` (đệ quy) |

Bẫy thường gặp:

- **Quên `cap`**: `vis check` xanh nhưng chạy trap `VS0604`; thêm `cap[Dir] @ p"." (write)` cho
  ví dụ tự chứa, hoặc dùng `--no-strict-caps` khi học.
- **Root chưa tồn tại**: `cap[Dir] @ p"./data"` mà `data/` chưa có ⇒ lỗi; tạo bằng `mkdir_all`
  hoặc dùng `p"."`.
- **`fs.copy`/`copy_all` không ghi đè**: đích tồn tại ⇒ `Err`; xoá đích trước nếu cần.
- **`remove_dir` chỉ xoá thư mục rỗng**: còn nội dung ⇒ `Err`; dùng `remove_all` khi muốn đệ quy.
- **Symlink**: `exists` trên link gãy = `false`; `walk` bỏ symlink; `modified(link)` có thể `Err`.
- **Đường dẫn tương đối theo cwd**, không theo tệp nguồn — chạy từ thư mục khác sẽ trỏ sai.
- **`write_json` compact/không newline**, `read_json` strict; đừng dùng `write_json` cho log NDJSON.

## 8. Mục lục `std.path` (17) và `std.fs` (32)

`std.path` là hàm **chuỗi thuần**, không chạm hệ thống; `std.fs` chạm tệp và cần `cap[Dir]`/
`cap[File]` dưới strict-caps.

| Việc | Hàm |
|---|---|
| `std.path` (17) | `ancestors` `basename` `components` `dirname` `ext` `is_abs` `is_absolute` `is_relative` `join` `join_all` `normalize` `relative` `stem` `strip_prefix` `with_extension` `with_file_name` `with_stem` |
| `fs` — đọc/ghi | `read` `read_lines` `read_bytes` `read_raw` `read_json` `write` `append` `write_lines` `write_bytes` `write_raw` `write_json` |
| `fs` — kiểm/metadata | `exists` `size` `modified` `is_file` `is_dir` `is_symlink` |
| `fs` — thư mục/liệt kê | `list` `walk` `glob` `mkdir` `mkdir_all` `current_dir` |
| `fs` — di chuyển/xoá/link | `copy` `copy_all` `rename` `replace` `remove` `remove_dir` `remove_all` `read_link` `canonicalize` |

Chi tiết và bẫy ở §1–§7; chuỗi/đường dẫn Windows (`r"…"`/`p"…"`) xem
[`xu-ly-chuoi.md`](xu-ly-chuoi.md) §8.
