<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý lỗi trong ViScript

## Mục tiêu

Tài liệu này trình bày mô hình xử lý lỗi của ViScript ở mức ngôn ngữ và thư viện chuẩn, nhằm giúp người đọc:

- hiểu cách biểu diễn giá trị có thể vắng hoặc phép tính có thể thất bại;
- sử dụng đúng các cơ chế `Option`/`Result`, `?`, `??`, `?.` và `else`;
- phân biệt lỗi dữ liệu (có thể xử lý trong chương trình) với vi phạm bất biến (dẫn đến trap);
- viết mã xử lý lỗi rõ ràng, có thể kiểm chứng và phù hợp với ngữ nghĩa của v0.13.0.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.45.0 và tập trung vào các cơ chế xử lý lỗi ở mức ngôn ngữ cốt lõi:

- kiểu `T?` (`Option`) và `Result[T, E]`;
- đối sánh mẫu (`match`) với `Some`/`None`/`Ok`/`Err`;
- lan truyền lỗi bằng `?`, truy cập an toàn bằng `?.`, giá trị mặc định bằng `??`;
- cú pháp `let ... else` để thoát sớm;
- hành vi của `panic`/`assert`, mã chẩn đoán và kiểu `Error` của thư viện chuẩn.

ViScript không có cơ chế ngoại lệ kiểu `try`/`catch`. Do đó, luồng lỗi phải được biểu diễn tường minh qua kiểu trả về hoặc dừng chương trình bằng trap khi bất biến bị vi phạm.

## Khái niệm và mô hình lỗi

### 1. Hai lớp tình huống lỗi

ViScript phân biệt hai lớp tình huống chính:

| Lớp tình huống | Biểu diễn khuyến nghị | Hành vi quan sát được |
|---|---|---|
| Dữ liệu thiếu, không hợp lệ, hoặc thao tác có thể thất bại trong điều kiện bình thường | `T?` hoặc `Result[T, E]` | Chương trình tiếp tục, người gọi tự quyết định xử lý |
| Vi phạm bất biến hoặc trạng thái không thể tiếp tục an toàn | trap (`panic`/`assert`/lỗi runtime) | Chương trình dừng với mã chẩn đoán/trạng thái thoát tương ứng |

Quy ước này có ý nghĩa quy phạm: lỗi dữ liệu nên được mô hình hóa thành giá trị (`None`/`Err`) để người gọi xử lý; trap chỉ dùng cho tình huống chương trình không nên tiếp tục.

### 2. Kiểu `Option` và `Result`

- `T?` là kiểu tùy chọn, nhận `Some(v)` hoặc `None`.
- `Result[T, E]` biểu diễn kết quả thành công hoặc thất bại, nhận `Ok(v)` hoặc `Err(e)`.
- Tên biến thể khi dựng giá trị và khi đối sánh mẫu đều viết hoa: `Some`, `None`, `Ok`, `Err`.
- `match` phải xét hết các nhánh. Khi `match` trên `int` hoặc `str`, cần có nhánh `_`.

Hành vi của điểm vào `main` khi trả `Result`:

- `fn main() -> Result[(), E]`: `Ok(())` cho mã thoát `0`; `Err(e)` cho mã thoát `1` và không in thông báo tự động. Nếu cần hiển thị lỗi, chương trình phải tự in trước khi trả về hoặc tự xử lý trong `main`.

### 3. Trap và mã chẩn đoán

- Vi phạm bất biến như chỉ số âm, chia cho 0, tràn số nguyên, `assert` thất bại hoặc `panic` gây trap (nhóm mã `VS05xx`) và kết thúc tiến trình với mã thoát `101`.
- Lỗi phát hiện ở pha kiểm tra tĩnh (ví dụ lỗi kiểu, thiếu nhánh) được báo bằng chẩn đoán `VS04xx`/`VS03xx` và quá trình kiểm tra kết thúc với mã thoát `2`.
- Trap không phải là `Err` và không thể được bắt như một giá trị `Result`.

Mã chẩn đoán của trình biên dịch/runtime là định danh ổn định. Khi cần tự động hóa, nên dựa vào mã `VSxxxx` thay vì so khớp toàn văn thông điệp.

### 4. Kiểu `Error` của thư viện chuẩn

Thư viện chuẩn cung cấp bản ghi nominal `Error` với các trường:

- `message: str` — thông điệp người đọc (có thể bản địa hoá)
- `source: Error?` — nguyên nhân gốc (chuỗi `.context` nối qua đây)
- `span: Span?` — vị trí nguồn (nếu có)
- `kind: str` — phân loại máy đọc được (mặc định `"error"`, không bản địa hoá; `Result.context` kế thừa từ `Error` gốc, nguồn không phải `Error` dùng `"context"`; lỗi `std/*` dùng `io`/`network`/`parse`/`time`/`process`/`database`/`assertion`/`crypto`/`data`/`sync` kèm `code = "<module>.<fn>"`)
- `code: str` — mã ổn định máy đọc được (mặc định `""`; lỗi `std/*` đã phân loại dùng dạng `"<module>.<fn>"`, vd `"json.decode"`)

Từ `ST-1417`, hai trường `kind`/`code` có mặc định nên cú pháp 3 trường cũ vẫn chạy:

```python
let e = Error(message: "cấu hình không hợp lệ", source: None, span: None)
let e2 = Error(message: "bad json", source: None, span: None, kind: "parse", code: "json.decode")
print(e.kind + "|" + e.code)    # error|
print(e2.kind + "|" + e2.code)  # parse|json.decode
```

Lưu ý quy tắc kiểu: `Err("x")` có kiểu lỗi là `str`, không gán được cho ngữ cảnh yêu cầu `Error`. Khi hàm khai báo `Result[_, Error]`, cần trả `Err(Error(...))` hoặc lan truyền một `Error` hiện có.

## Cơ chế ngôn ngữ (Option/Result/?/??/?.)

### 1. Đối sánh mẫu với `match`

`match` là cách cơ bản và tường minh nhất để xử lý `Option`/`Result`.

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

Ví dụ trên cho thấy `str.parse_int` trả về `int?`; chương trình chuyển đổi trường hợp thiếu giá trị thành `Result` có thông điệp lỗi.

### 2. Lan truyền sớm bằng `?`

Toán tử hậu tố `?` dùng để thoát sớm khi gặp thất bại:

- trên `Result[T, E]`: nếu là `Err(e)` thì trả `Err(e)` ngay; nếu là `Ok(v)` thì cho giá trị `v`;
- trên `Option[T]` (`T?`): nếu là `None` thì trả `None` ngay; nếu là `Some(v)` thì cho giá trị `v`.

Ràng buộc kiểu: hàm đang chứa biểu thức `?` phải có kiểu trả về tương thích (`Result` hoặc `Option` tương ứng). `?` không áp dụng cho kiểu thường.

Ngoài ra, ViScript có cú pháp riêng cho truy cập chỉ số an toàn: `xs[i]?` trả `T?` (không trap khi chỉ số ngoài biên). Ngược lại, `xs[i]` ngoài biên là vi phạm bất biến và gây trap.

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

Trong ví dụ, `a` nhận giá trị hợp lệ, còn `b` là `None`; chương trình không trap ở phép truy cập `xs[9]?`.

### 3. Thoát sớm có cấu trúc bằng `let ... else`

Cú pháp `let v = f() else:` bóc giá trị khi biểu thức cho `Ok(...)` hoặc `Some(...)`. Khi gặp `Err(...)` hoặc `None`, khối `else` được thực thi. Có thể dùng `else e:` để nhận giá trị lỗi.

Quy tắc ngữ nghĩa quan trọng: khối `else` phải thoát khỏi luồng hiện tại ở mọi nhánh (`return`, `break`, `continue`, hoặc một cấu trúc điều khiển mà mọi nhánh đều thoát). Nếu khối `else` rơi xuống cuối, trình biên dịch báo lỗi.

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

### 4. Giá trị mặc định với `??` và truy cập an toàn với `?.`

- `x ?? mặc_định` thay `None` bằng giá trị mặc định.
- `rec?.field` hoặc `rec?.method()` chỉ được đánh giá khi bên trái là `Some`; nếu là `None`, toàn biểu thức cho `None`. Các đối số của lời gọi phương thức không được đánh giá khi bên trái là `None`.
- `?.` chỉ nâng (lift) một mức tùy chọn. Khi làm việc với `T??`, `??` cũng chỉ bóc một lớp.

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

Ví dụ về bóc một lớp với `T??`: `Some(Some(3)) ?? None` cho `Some(3)`; `Some(None) ?? Some(9)` cho `None`.

### 5. `panic` và `assert`

`panic(msg)` dừng chương trình bằng trap `VS0501` (mã thoát `101`) ở cả hai engine. `assert cond` khi điều kiện sai cũng gây trap `VS0501` với thông điệp tương ứng.

Hai cơ chế này dùng cho điều kiện "không thể tiếp tục" hoặc vi phạm bất biến; không dùng để thay thế `Err` trong luồng lỗi dữ liệu.

## Ví dụ thực hành

### 1. Kiểm tra dữ liệu đầu vào và trả `Result`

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

Mẫu này phù hợp khi giá trị không hợp lệ là tình huống dự kiến và người gọi cần phản hồi có kiểm soát.

### 2. Chuyển lỗi kỹ thuật thành thông điệp cho người dùng

Khi cần giữ nguyên lỗi của thư viện chuẩn, hãy trả `Result[_, Error]` và dùng `?`. Khi cần đổi sang thông điệp phù hợp ngữ cảnh người dùng, đối sánh `Err(e)` rồi tạo lỗi mới (ví dụ `Err(e.message)` hoặc mã lỗi nghiệp vụ).

```python
fn loi_cau_hinh(ngon_ngu: str) -> Error:
    match ngon_ngu:
        "en": Error(message: "invalid configuration", source: None, span: None, kind: "config", code: "config.invalid")
        "ja": Error(message: "設定が不正です", source: None, span: None, kind: "config", code: "config.invalid")
        _: Error(message: "cấu hình không hợp lệ", source: None, span: None, kind: "config", code: "config.invalid")

fn main():
    let e = loi_cau_hinh("en")
    print(e.message)
```

Khuyến nghị thực dụng:

- giữ mã lỗi nghiệp vụ ổn định ở tầng logic;
- chỉ dịch hoặc thay đổi câu thông điệp ở tầng hiển thị;
- không ghép chuỗi đã bản địa hóa thành một chuỗi cố định rồi dịch lại nguyên khối; nên dùng mẫu thông điệp có tham số và giữ nguyên định danh kỹ thuật (tên biến, tên kiểu, số dòng).

## Trường hợp biên/giới hạn

### 1. Lựa chọn cơ chế theo mục đích

| Nhu cầu | Cơ chế khuyến nghị |
|---|---|
| Cung cấp giá trị mặc định khi thiếu dữ liệu | `??` |
| Gọi field/method chỉ khi có giá trị | `?.` |
| Lan truyền lỗi/th thiếu lên caller | `?` |
| Xử lý lỗi ngay tại điểm phát sinh | `match` hoặc `let ... else e:` |
| Truy cập chỉ số mảng an toàn | `xs[i]?` |
| Dừng chương trình vì bất biến bị phá vỡ | `panic`/`assert` (trap) |

### 2. Các bẫy thường gặp

- **`else` phải thoát hoàn toàn**: khối `else` rơi xuống cuối là lỗi biên dịch, không phải cảnh báo.
- **`main` trả `Err` thì im lặng**: chương trình thoát với mã `1` nhưng không tự in lỗi.
- **`??` chỉ dành cho `Option`**: không dùng `??` như một phép thay thế cho `Result`; với `Result`, dùng `match` hoặc `else`.
- **`parse_*_or` che giấu nguyên nhân lỗi**: lỗi cú pháp và lỗi tràn đều bị quy về giá trị mặc định.
- **`?` không dùng cho kiểu thường**: chỉ áp dụng cho `Option`/`Result` (và cú pháp `xs[i]?`).
- **Trap không bắt được như lỗi dữ liệu**: `panic`/`assert` và các lỗi runtime dạng trap kết thúc chương trình.
- **`Error` là kiểu nominal**: `Err("x")` chỉ phù hợp khi kiểu lỗi là `str`.
- **`?` không tự chuyển đổi kiểu lỗi**: nếu hàm khai báo `Result[_, str]` nhưng bên trong dùng `?` trên `Result[_, Error]`, kiểu lỗi không khớp về mặt ngữ nghĩa mong muốn. Cần giữ nhất quán kiểu lỗi ở các bước lan truyền, hoặc chuyển đổi lỗi một cách tường minh.

### 3. Quy ước về mã lỗi nghiệp vụ

- Với lỗi nghiệp vụ đơn giản, `Result[T, str]` có thể đủ dùng.
- Khi cần ngữ cảnh hoặc nguyên nhân gốc, nên dùng `Error` và gắn `source`.
- Mã lỗi nghiệp vụ nên ổn định, độc lập với ngôn ngữ hiển thị; thông điệp có thể được chọn theo locale ở tầng trình bày.

## Tham chiếu

- [Chẩn đoán đa ngôn ngữ (`vi/en/ja/zh/ko`)](chan-doan-da-ngu.md)
- [Bộ công cụ và lệnh `vis`](cli.md)
- [Tính năng ngôn ngữ](../SPEC.md)
