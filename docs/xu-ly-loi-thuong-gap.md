<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Lỗi thường gặp — tra theo mã

Quy trình gỡ lỗi tổng quát (không chỉ tra mã): [`go-loi-viscript.md`](go-loi-viscript.md).

Trang này là **mục lục theo mã `VSxxxx`**: thông điệp thật (rút gọn), cách sửa một dòng, và
trang chi tiết. Bảng đầy đủ hơn ở [`thu-vien-chuan.md`](thu-vien-chuan.md) §6; hướng dẫn
`vis explain`/đa ngữ ở [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md).

Cả 59 mã có `vis explain --long <mã>` — **Nguyên nhân** + **Cách sửa** theo
`--lang vi|en|ja|zh|ko` (xem [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) và `docs/cli.md` §10).

## 1. Đọc chẩn đoán

- `vis check file.vis` in TAP: `not ok` + dòng `# VSxxxx L:C thông_điệp`; exit **1**.
- `vis run file.vis` in `file.vis:L:C: error VSxxxx: …`; exit **2** (lỗi tĩnh) hoặc **101**
  (trap runtime).
- `vis explain VS0412` / `--lang en|ja|zh|ko|all` / `--list` / `--json` — tra **sổ mã**, không phải
  chẩn đoán của chương trình cụ thể.

## 2. VS02xx — cú pháp quen tay ngôn ngữ khác

| Viết sai | Thông điệp (rút gọn) | Sửa |
|---|---|---|
| `if x = 1:` | ``mong `:`, thật `=` — so sánh dùng `==` `` | `==` |
| `a && b` | phép `and` dùng `and` | `a and b` |
| `if x is None:` | không có toán tử `is` | `==`/`match`/`??` (còn `x in xs` đã chạy — ST-821) |
| `if x is None:` | không có toán tử `is` | `==`/`match`/`??` |
| `!x` / `x++` | `mong biểu thức`/`mong xuống dòng` | `not x` / `x += 1` |
| `let mut x` | `mong `=`, thật `mut`` | `var x` |
| `def`/`class`/`import` | token lạ | `fn`/`type`+`impl`/`use` |

```python
fn main():
    var tong = 0
    for i in 0..3:
        if not (i == 1):
            tong += i
    let ten = "An"
    print("{ten}: {tong}")
```

## 3. VS03xx — tên và kiểu không tồn tại

| Viết sai | Thông điệp (rút gọn) | Sửa |
|---|---|---|
| `True/False/None` (hoa) | `tên không tồn tại` | `true/false/None` |
| `println/null/range` | `tên không tồn tại` | `print(...)`, `None`, `0..n` |
| `String`/`Int` | kiểu không tồn tại | `str`/`int` |
| `List`/`Dict`/`Set` | kiểu container chưa hỗ trợ | `list`/`map`/`set` |
| `void` | kiểu không tồn tại | bỏ `->` hoặc `-> ()` |

## 4. VS04xx — gọi hàm, trường, nhánh

| Mã | Thông điệp (rút gọn) | Sửa |
|---|---|---|
| VS0401 | `f` cần N đối số | đúng arity; `get(k,d)`→`get_or`; `replace(a,b,n)`→`str.replace_n` |
| VS0402 | `match` thiếu nhánh | thêm `None:`/`Err(e):`/`_:` |
| VS0403 | `list` không có trường `append` | `push`; `strip`→`trim`; `m.keys`→`keys()` |
| VS0405 | bản ghi không có trường `y` | khai/dùng đúng trường (dựng thiếu là VS0412) |

```python
fn tim(x: int) -> int?:
    if x > 0:
        Some(x)
    else:
        None

fn main():
    match tim(3):
        Some(x): print("co {x}")
        None: print("khong")
    match tim(-1):
        Some(x): print(x)
        None: print("khong")
```

## 5. VS0412 quá tải, VS0413/0414/0416

`VS0412` là mã **kiểu không khớp**, dùng cho nhiều tình huống — đọc vế trái/phải trong câu:

| Tình huống | Sửa |
|---|---|
| `int` vs `str` | đổi kiểu/`str(i)`/parse |
| `if xs:` truthiness | `if not xs.is_empty():` |
| `??` trên `Result` | `match`/`else` (chỉ `Option` mới `??`) |
| `?.` trên `Result` | `match` (chỉ `Option`) |
| `s[i]` | không có; dùng `str.char_at(s, i)`/`slice` |
| dựng record thiếu trường | truyền đủ trường bắt buộc |
| VS0413 | gán cho `let` | đổi `var` |
| VS0414 | `str + int`, `float % float` | f-string/đổi phép/kiểu |
| VS0416 | range không `int` (`float`; `size` khi duyệt `for`) | range `int`; `let r = 1mb..2mb` qua check nhưng trap `VS0501` |
| thống kê `list[int]` | `mean/median/stdev/sum_float` cần `list[float]` — đổi bằng `xs.map(x => float(x))` |

```python
fn main():
    let m = {"a": 1, "b": 2}
    print(m.get_or("z", 0), m.keys())
    let xs = [1, 2]
    print(xs.get(9) ?? -1)
```

## 6. Trap VS05xx và `main -> Result`

- `VS0501`: `panic`/`assert` sai, `remove_at` ngoài biên, khoá `sort_by` là `NaN` (trộn kiểu bool/list đã bị chối tĩnh).
- `VS0503`: `m["k"]` thiếu khoá; `xs[9]` ngoài biên — dùng `get`/`get_or`/`xs[i]?`.
- `VS0503`/`VS0501` là **trap**, không bắt bằng `match`.
- `main() -> Result` trả `Err` ⇒ exit **1 im lặng** (stdout/stderr rỗng) — tự `match` + print.

```python
use std/list
use std/str

fn main():
    var xs = [3, 1, 2]
    xs.push(4)
    print(list.sort_by(xs, x => x))
    print(str.trim("  ok  "))
```

## 7. VS06xx/VS07xx — quyền và module

| Mã | Nghĩa | Sửa |
|---|---|---|
| VS0604 | thiếu `cap[Dir]`/`cap[Net]`/`cap[Proc]` | khai cap ở `main`; ghi cần `(write)` |
| VS0701 | không thấy tệp module | tạo `./x.vis`/`./x.vish`, kiểm đường dẫn |
| VS0705 | không có module `std.*` | dùng đúng tên (`std.str`, `std.list`…) |
| VS0706 | chưa cài gói | `vis add foo` |

```python
type Diem:
    x: int
    y: int

fn main():
    let p = Diem(x: 1, y: 2)
    print(p.x + p.y)
```

## 8. Bảng tra nhanh

| Cần | Dùng |
|---|---|
| Xem nghĩa mã | `vis explain VS0412` |
| Năm ngôn ngữ | `vis explain VS0412 --lang all` |
| Sổ mã máy đọc | `vis explain --list --json` |
| Đúng/sai tĩnh | `vis check file.vis` (exit 1) |
| Chạy | `vis run file.vis` (exit 2/101) |
| Bảng triệu chứng đầy đủ | [`thu-vien-chuan.md`](thu-vien-chuan.md) §6 |

Bẫy: **cùng mã nhiều nguyên nhân** (VS0201/VS0412); **VS0405 chỉ khi đọc** trường;
**`check` xanh vẫn trap** với `sort_by` khoá `NaN`, `xs[i]` ngoài biên, `m[k]` thiếu khoá, `panic`, và `main -> Result` trả `Err` (exit 1 im lặng).
