<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý lỗi thực hành

ViScript không có `try/catch`/exception. Hai kiểu “có thể vắng” là `T?` (`Option`) và
`Result[T, E]`; lỗi dữ liệu của thư viện chuẩn trả `Result`, còn vi phạm bất biến (chỉ số âm,
chia 0…) là **trap**. Trang này gom `?`, `else`, `??`, `?.` và cách chọn trap hay `Err`.

## 1. `Option` và `Result`

- `T?` nhận `Some(v)` hoặc `None`; `Result[T, E]` nhận `Ok(v)` hoặc `Err(e)`.
- Dựng **và** pattern đều viết hoa (`Some`, `None`, `Ok`, `Err`).
- `match` phải xét hết nhánh; `match` trên `int`/`str` bắt buộc có `_`.
- `fn main() -> Result[(), E]`: `Ok` ⇒ exit `0`, `Err` ⇒ exit `1` **im lặng** — muốn báo lỗi
  phải `match`/`else` rồi `print`.

```python
use std/str

fn lay(s: str) -> Result[int, str]:
    match str.parse_int(s):
        Some(n): Ok(n)
        None: Err("không phải số: " + s)

fn main():
    for s in ["42", "x"]:
        match lay(s):
            Ok(n): print("ok {n}")
            Err(e): print("lỗi: {e}")
    let co: int? = None
    match co:
        Some(n): print(n)
        None: print("không có")
```

## 2. Lan truyền bằng `?`

- `?` trên `Result` trả `Err` sớm; trên `Option` trả `None` sớm. Hàm gọi phải trả **cùng loại**
  (`Result`/`Option`).
- `xs[i]?` là cú pháp riêng: chỉ số có kiểm tra, trả `T?` (không trap); `xs[i]` ngoài biên vẫn
  trap `VS0503`.
- Không có `?` cho kiểu thường; lỗi kiểu báo `VS0412`.

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x)

fn tinh(x: int) -> Result[int, str]:
    let v = nua(x)?
    Ok(v + 1)

fn main():
    match tinh(-1):
        Ok(n): print("ok {n}")
        Err(e): print("lỗi: {e}")
    let xs = [10, 20]
    let a = xs[1]?
    let b = xs[9]?
    print("{a} {b}")
```

## 3. `else` — thoát sớm không cần lồng `match`

`let v = f() else:` bóc giá trị khi `Ok`/`Some`; khi `Err`/`None` chạy khối `else`.
Dùng `else e:` để nhận lỗi. Khối `else` **phải thoát mọi nhánh** (`return`/`break`/`continue`
hoặc `if`/`match` mọi nhánh thoát); rơi xuống cuối ⇒ `VS0206`.

```python
use std/str

fn lay(s: str) -> Result[int, str]:
    match str.parse_int(s):
        Some(n): Ok(n)
        None: Err("không phải số: " + s)

fn main():
    let v = lay("7") else e:
        print("bỏ qua: {e}")
        return
    print("v={v}")
    let w = lay("x") else e:
        print("bỏ qua: {e}")
        return
    print("w={w}")
```

## 4. `??` và `?.`

- `x ?? mặc_định` thay `None` bằng giá trị mặc định.
- `rec?.field` / `rec?.method()` chỉ gọi khi `Some`; `None` ⇒ `None` (đối số không được đánh giá).
- `?.` chỉ lift **một** lớp; `??` dùng để hạ lớp cuối. Với `T??`, `??` bóc **một** lớp:
  `Some(Some(3)) ?? None` ⇒ `Some(3)`; `Some(None) ?? Some(9)` ⇒ `None`.

```python
type User:
    ten: str
    tuoi: int

fn tim(x: int) -> User?:
    if x == 1:
        Some(User(ten: "An", tuoi: 30))
    else:
        None

fn tuoi_plus(x: int) -> int?:
    let u = tim(x)?
    Some(u.tuoi + 1)

fn main():
    let u = tim(2)
    print(u?.ten ?? "không có")
    print(tuoi_plus(1) ?? -1)
    print(tuoi_plus(2) ?? -1)
```

## 5. Trap hay `Err`?

| Tình huống | Hành vi |
|---|---|
| Lỗi dữ liệu thư viện (parse, JSON, CSV, IO, HTTP) | `Result` ⇒ `Err` |
| Chỉ số âm, chia 0, tràn `int`, `assert`/`panic` | **trap** `VS05xx`, exit `101` |
| `check` phát hiện kiểu/thiếu nhánh | `VS04xx`/`VS03xx`, exit `2` |

- `panic(msg)` dừng chương trình bằng trap `VS0501` (exit `101`) ở cả hai engine; dùng cho
  “không thể tiếp tục”, không dùng thay `Err` của thư viện.
- `assert cond` thất bại ⇒ `VS0501: assert thất bại`, exit `101`.

## 6. `Error` và lỗi tự tạo

- `Error` của thư viện chuẩn là **bản ghi nominal**: `message: str`, `source: Error?`,
  `span: Span?`; std trả `Result[_, Error]`.
- Có thể dựng `Error(message: "…", source: None, span: None)`; lỗi nghiệp vụ đơn giản vẫn nên
  dùng `Result[T, str]` (hoặc enum lỗi riêng) cho gọn.
- `Err("x")` **không** gán được cho `Error` (`VS0412`) — chọn `Result[_, str]` hoặc dựng `Error`.
- Muốn giữ nguyên lỗi std, trả `Result[_, Error]` và `?`; muốn đổi sang thông điệp người dùng,
  `match` rồi `Err(e.message)`.

```python
fn kiem_tuoi(t: int) -> Result[int, str]:
    if t < 0:
        Err("tuổi âm")
    elif t > 150:
        Err("tuổi quá lớn")
    else:
        Ok(t)

fn main():
    for t in [-1, 200, 30]:
        match kiem_tuoi(t):
            Ok(n): print("hợp lệ: {n}")
            Err(e): print("lỗi: {e}")
```

## 7. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Thay `None` bằng mặc định | `??` |
| Gọi field/method khi có giá trị | `?.` |
| Thoát sớm khi lỗi | `?` |
| Xử lý lỗi tại chỗ | `match` / `else e:` |
| Chỉ số an toàn | `xs[i]?` |
| “Không thể tiếp tục” | `panic` (trap) |

Bẫy thường gặp:

- **`else` phải thoát**: khối rơi xuống cuối là `VS0206`, không phải cảnh báo.
- **`main` trả `Err` im lặng**: exit `1` nhưng không in gì; tự in trong `main` nếu cần.
- **Không có `unwrap_or` trên `Result`**: dùng `match`/`else`; `??` chỉ dành cho `Option`.
- **`parse_*_or` nuốt lỗi**: sai cú pháp và tràn đều thành mặc định.
- **`?` không dùng cho kiểu thường**, chỉ `T?`/`Result` (và `xs[i]?`).
- **Trap không bắt được**: `panic`/`assert`/VS05xx là dừng chương trình, không phải `Err`.
- **`Error` nominal**: `Err("x")` chỉ hợp khi hàm trả `Result[_, str]`.
- **`?` không đổi kiểu lỗi**: hàm khai `Result[_, str]` mà `?` trên `Result[_, Error]` có thể
  qua `vis check` nhưng giá trị lỗi vẫn là `Error`; ghép chuỗi với nó có thể trap. Giữ **cùng
  kiểu lỗi** ở mọi bước.

## 8. Mã lỗi ổn định & thông điệp đa ngữ

Chẩn đoán **của trình biên dịch** (`VSxxxx`) là hợp đồng ổn định: **mã không đổi theo ngôn ngữ**,
chỉ câu chữ đổi. Tra sổ mã năm ngôn ngữ bằng `vis explain VS0412 --lang en|ja|zh|ko|all` (hoặc đặt
`VIS_LANG=en`); chẩn đoán biên dịch/runtime mới dịch 40 mẫu `MsgId` (111 điểm phát runtime, VD-919/ST-1215/ST-1219/ST-1224/ST-1225),
phần chưa có mẫu non-Vi dùng câu ngắn sổ mã (mất chi tiết), `vi` giữ câu gốc — lý do và lộ trình ở
[`chan-doan-da-ngu.md`](chan-doan-da-ngu.md). Vì mã ổn định, script nên bắt **mã** thay vì so chuỗi.

Lỗi **của chương trình bạn** thì bạn chọn ngôn ngữ: giữ **mã nghiệp vụ ổn định** (một `str`/enum)
ở tầng logic, chỉ dịch câu `message` ở tầng hiển thị:

```python
fn loi_cau_hinh(ngon_ngu: str) -> Error:
    match ngon_ngu:
        "en": Error(message: "invalid configuration", source: None, span: None)
        "ja": Error(message: "設定が不正です", source: None, span: None)
        _: Error(message: "cấu hình không hợp lệ", source: None, span: None)

fn main():
    let e = loi_cau_hinh("en")
    print(e.message)          # invalid configuration
```

Quy tắc thực dụng:

- **Đừng dịch chuỗi đã ghép** (`"kiểu `int` ≠ `str`"`): dịch **mẫu có tham số**, giữ nguyên tên
  biến/kiểu/số dòng — lý do ở [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) §3.
- Mã lỗi **không** phụ thuộc locale; đổi ngôn ngữ không được đổi mã (test/script dựa vào mã).
- `Result[T, str]` đủ cho mã đơn giản (`Err("E_CFG")`); cần ngữ cảnh/nguyên nhân lồng thì dùng
  `Error{message, source}` như trên.
- Ứng dụng cần **nhiều ngôn ngữ**: giữ mã `E_...` ổn định, catalog câu theo `lang`, fallback `vi`
  — mẫu chạy được ở [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) §7.
