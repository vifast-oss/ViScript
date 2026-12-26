<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn chuyển đổi tư duy từ Go sang ViScript

## Mục tiêu

Tài liệu này nhằm hỗ trợ người đã quen với Go tiếp cận ViScript một cách có hệ thống. Trọng tâm của tài liệu không phải là liệt kê đầy đủ cú pháp của hai ngôn ngữ, mà là thiết lập ánh xạ khái niệm giữa các thói quen lập trình phổ biến trong Go và các cơ chế tương ứng trong ViScript phiên bản 0.51.0. Từ đó, người đọc có thể dự đoán được cách biểu diễn dữ liệu, tổ chức mô-đun, xử lý lỗi và phối hợp tác vụ bất đồng bộ khi chuyển mã nguồn hoặc chuyển cách tư duy thiết kế.

## Phạm vi

Tài liệu áp dụng cho ViScript phiên bản 0.51.0 và tập trung vào các khác biệt có ảnh hưởng trực tiếp đến việc viết chương trình hằng ngày:

- Cú pháp và mô hình kiểu cơ bản (biến, hàm, cấu trúc dữ liệu, điều khiển luồng).
- Mô hình lỗi và giá trị vắng mặt (`Result`, `Option`) so với cách dùng `error`/`nil` trong Go.
- Trừu tượng hóa bằng `trait`/`impl` và đa hình động qua `dyn Trait`.
- Mô hình bất đồng bộ hợp tác với `async fn`, `spawn`, `await`, kênh và `scope:`.
- Những sai khác dễ gây lỗi khi người lập trình mang thói quen Go sang ViScript.

Tài liệu không thay thế đặc tả ngôn ngữ hay tài liệu mô-đun chuẩn. Với từng chủ đề chuyên sâu, người đọc nên đối chiếu thêm các tài liệu tham chiếu ở cuối trang.

## Ánh xạ khái niệm Go -> ViScript

Bảng sau tóm lược các tương ứng thường gặp. Các dòng có dấu "không có" biểu thị điểm khác biệt về mô hình, không chỉ là khác biệt cú pháp.

| Khái niệm trong Go | Cách biểu đạt trong ViScript | Ghi chú |
|---|---|---|
| `package` + `import` | Tệp là mô-đun; `use ./lib` (gọi qua tên mô-đun), `from ./lib use fn` (đưa tên vào phạm vi hiện tại), `use std/<module>` | `use ./lib` ràng tên mô-đun mặc định; muốn gọi trần tên cần dùng `from ... use ...` hoặc bí danh `as`. |
| `func f()` | `fn f()` | Phương thức được đặt trong khối `impl Ten:` và nhận `self`. |
| `:=` / `var` | `let` / `var` | `let` tạo ràng buộc bất biến; gán lại tên đã khai báo bằng `let` là lỗi. Không dùng `:=`. |
| `struct` + method receiver | `type S:` + `impl S:` | Không có nhúng struct hay kế thừa; tái sử dụng hành vi bằng `trait` hoặc bao (composition). |
| `interface` | `trait` + `impl Trait for Kieu:` | Đa hình động dùng `dyn Trait`. |
| `[]T` / `map[K]V` | `list[T]` / `map` (ví dụ `{"a": 1}`) | Ngoài ra có `set{1, 2}`. |
| `for` (ba dạng) | `for i in 0..n`, `for i in 0..=n`, `for x in xs`, `for (k, v) in m` | Không có dạng `for` kiểu C ba mệnh đề. |
| `switch` | `match` | `match` phải vét cạn các trường hợp; có thể dùng làm biểu thức. |
| `(T, error)` | `Result[T, str]` (hoặc kiểu lỗi khác) | Dùng `?` để lan truyền lỗi, dùng `match` hoặc các cách xử lý tường minh khác để phân nhánh. |
| `nil` | `None` cùng kiểu tuỳ chọn `T?` | Không có `nil` cho `list`/`map`; danh sách rỗng là `[]`. |
| `panic` (lỗi bất biến) | `panic`/trap | Lỗi bất biến không được mô hình hóa như `Result` để "bắt" theo luồng nghiệp vụ. |
| goroutine | `spawn` + `await` | `spawn` nhận lời gọi hàm/phương thức `async` hoặc closure/lambda nội tuyến; `await` là điểm chờ. |
| `chan` | `chan[T](../n)` | Kênh có sức chứa; thao tác `send`/`recv`/`close` là phương thức. |
| `WaitGroup` | `await` từng tác vụ, hoặc tổ chức theo `scope:` | Không có đối tượng đợi nhóm kiểu `WaitGroup`. |
| `select` | Có `select:` (kênh `recv`/`send`, `timeout`, `else`, `guard`) | Tương đương `select` của Go cho kênh/task/timer; nhiều nhánh kênh quét xoay vòng tất định, `recv ... as x` nhận `T?`, `await t as x` nhận `T`; chưa có nhánh `Future` lười. Vẫn có `select_recv*`/`select_send*`. |
| `defer` | Có `defer <expr>` LIFO theo phạm vi lexical (từ `v0.13.0`, `ST-1370`) | Chỉ một biểu thức, snapshot biến lúc gặp; từ `ST-1416` chạy LIFO cả khi trap/`panic` (giữ trap gốc; `Pending` chỉ treo nên không chạy); `return`/`break`/`continue`/`?` trong biểu thức `defer` bị chối tĩnh `VS0412`. |
| `fmt.Println` / chuỗi định dạng | `print(...)`, nội suy chuỗi `"{x}"` | `print` in các đối số theo quy ước của hàm. |
| `int` / `float64` | `int` (số nguyên 64-bit có dấu) / `float` | Phép `/` luôn cho kết quả số thực; phép `//` chia nguyên; tràn số nguyên bị chẩn đoán/trap. |

## Ví dụ đối chiếu

### 1. Mô-đun, ràng buộc tên và vòng lặp

Trong Go, tên nhập từ gói thường được dùng trực tiếp theo quy ước của gói. Trong ViScript, `use ./lib` tạo ràng buộc theo tên mô-đun mặc định; do đó lời gọi cần viết `lib.gap(...)`. Nếu muốn gọi tên trần, cần khai báo nhập tường minh bằng `from ./lib use gap`.

```python
# doc-smoke: skip
use ./lib

fn main():
    print(lib.gap("Go"))
```

Về biến và vòng lặp, ViScript phân biệt rõ `let` (bất biến) và `var` (có thể gán lại), đồng thời chỉ hỗ trợ `for ... in ...`:

```python
fn main():
    var tong = 0
    for i in 0..=2:
        tong += i
    for x in [10, 20]:
        tong += x
    let m = {"a": 1, "b": 2}
    for (k, v) in m:
        print("{k}={v}")
    print(tong, m.get("z"), m.get_or("z", 99))
```

Điểm cần đối chiếu với Go: không có `:=`, không có vòng `for` ba mệnh đề kiểu C, và không có cú pháp lặp bản đồ dạng `for k, v := range m`; trong ViScript dùng `for (k, v) in m`.

### 2. Kiểu dữ liệu, phương thức và giao diện

Cấu trúc dữ liệu và hành vi được tách thành `type` và `impl`. Giao diện được mô hình hóa bằng `trait`; đa hình động đạt được bằng cách gán giá trị vào biến kiểu `dyn Trait`.

```python
trait Hien:
    fn mo_ta(self) -> str

type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

impl Hien for Diem:
    fn mo_ta(self) -> str:
        "tổng {self.tong()}"

fn main():
    let d: dyn Hien = Diem(x: 1, y: 2)
    print(d.mo_ta())
```

Khác với Go, ViScript không có nhúng kiểu (embedding) và không có con trỏ kiểu `*T`/`&T` trong mô hình ngôn ngữ ở mức người dùng. Việc truyền và gán giá trị tuân theo ngữ nghĩa của ViScript (copy-on-write cho các giá trị phù hợp), thay vì mô hình con trỏ tường minh.

### 3. Lỗi và giá trị vắng mặt

Mẫu `(T, error)` trong Go tương ứng tự nhiên với `Result[T, E]` trong ViScript. Toán tử `?` dùng để lan truyền lỗi khi hàm trả về kiểu tương thích; nhánh `Err` cần được xử lý tường minh khi không lan truyền tiếp.

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x // 2)

fn tang(x: int) -> Result[int, str]:
    let v = nua(x)?
    Ok(v + 1)

fn main():
    print(tang(6), tang(-1))
    let khong: int? = None
    print(khong ?? -1)
```

Điểm khác biệt cốt yếu: `nil` không phải là giá trị vắng mặt tổng quát trong ViScript. Trường hợp "không có giá trị" được biểu diễn bằng `None` và kiểu `T?`. Danh sách rỗng (`[]`) là giá trị hợp lệ, không đồng nhất với "không có danh sách".

### 4. Phân nhánh bằng `match` và ngữ nghĩa số học

`match` trong ViScript buộc vét cạn các khả năng, giúp kiểm soát đầy đủ các trường hợp của `enum`. Đồng thời, `match` là biểu thức nên có thể trả về giá trị.

```python
enum Mau:
    Do
    Xanh(int)

fn ten(m: Mau) -> str:
    match m:
        Do: "đỏ"
        Xanh(n): "xanh {n}"

fn main():
    let rong: list[int] = []
    print(ten(Mau.Do), 7 / 2, 7 // 2, rong.len())
```

Khác với Go, phép chia `/` giữa số nguyên cho kết quả số thực (`7 / 2` cho `3.5`), còn `//` là chia nguyên. Tràn số nguyên kiểu `int` là lỗi thời gian chạy (trap), không quấn vòng (wrap-around).

### 5. Tác vụ bất đồng bộ và kênh

Mô hình goroutine trong Go được thay bằng tác vụ hợp tác. Một hàm `async` trả về `Task[T]`; `spawn` đưa tác vụ vào lịch thực thi, còn `await` chờ và lấy kết quả.

```python
async fn viec(x: int) -> int:
    x * 2

fn main():
    let c = chan[int](2)
    c.send(10)
    c.send(20)
    c.close()
    let t = spawn viec(21)
    var tong = 0
    while true:
        match c.recv():
            Some(v): tong += v
            None: break
    print(tong, await t)
```

Ví dụ trên cũng cho thấy quy ước làm việc với kênh: gửi giá trị bằng `send`, nhận bằng `recv` (trả về `Option`), và đóng kênh bằng `close` khi không còn giá trị cần gửi.

## Sai khác quan trọng

Các điểm sau thường là nguồn lỗi khi chuyển từ Go sang ViScript:

1. **`defer` có từ `v0.13.0` nhưng không giống Go trọn vẹn; không có khối `{}` tự do.** `defer <expr>` chạy LIFO khi rời phạm vi lexical, snapshot giá trị biến tại thời điểm gặp, chỉ nhận một biểu thức; từ `ST-1416` chạy cả khi trap/`panic` (giữ trap gốc, defer lỗi vẫn chạy tiếp defer còn lại), còn `Pending` chỉ treo nên không chạy; không dùng `return`/`break`/`continue`/`?` trong biểu thức `defer` (bị chối tĩnh `VS0412`). Với thao tác nhập/xuất, vẫn nên xử lý `Result` từng bước và dùng `defer` cho dọn dẹp đơn giản.
2. **`None` không đồng nhất với tập rỗng.** `nil` của Go không có đối ứng trực tiếp cho mọi kiểu; giá trị vắng mặt biểu diễn bằng `None`/`T?`. Danh sách rỗng `[]` là giá trị hợp lệ.
3. **Mô hình lỗi dựa trên `Result`/`Option`, không dựa trên cặp `(T, error)`.** Toán tử `?` chỉ áp dụng cho các ngữ cảnh tương thích với `Result`/`Option`. Lỗi bất biến (trap/panic) thuộc lớp lỗi khác và không được xử lý như lỗi nghiệp vụ thông thường.
4. **Truy cập khoá vắng trong `map` là lỗi.** Biểu thức kiểu `m["z"]` có thể gây trap khi khoá không tồn tại; khi cần truy vấn an toàn, dùng `get` hoặc `get_or`.
5. **Cú pháp duyệt khác với Go.** Không có `for k, v := range m`; dùng `for (k, v) in m`. Khi duyệt theo phần tử của `map` có thể nhận cặp `[k, v]`, nhưng nên ưu tiên bóc mẫu `(k, v)` để rõ nghĩa.
6. **Đồng thời hợp tác khác goroutine.** `spawn` phải nhận một lời gọi hợp lệ (ví dụ `spawn f(...)`), không phải chỉ tên hàm trần. Kết quả chỉ được quan sát khi `await` (hoặc thông qua cơ chế phối hợp phù hợp). Quên `close` kênh có thể dẫn tới treo chờ; gửi vào kênh đã đóng là lỗi.
7. **`select:` cho kênh/task/timer.** Dùng `select:` với `recv`/`send`/`await`/`timeout`/`else`/guard (chỉ trong frame async); nhánh `Future` lười chưa hỗ trợ.
8. **Ngữ nghĩa số học nghiêm ngặt hơn ở một số điểm.** `/` luôn tạo số thực; `//` mới chia nguyên. Tràn `int` bị chẩn đoán/trap thay vì quấn vòng. Khi cần chuyển đổi, hãy dùng phép chuyển kiểu tường minh.
9. **Quy tắc ràng buộc mô-đun rõ ràng.** `use ./lib` không tự đưa tên hàm vào phạm vi trần; gọi trần khi chưa nhập bằng `from ... use ...` sẽ là lỗi phân giải tên.

## Lộ trình chuyển đổi

Phần này đề xuất một lộ trình thực hành để chuyển mã hoặc chuyển thói quen lập trình từ Go sang ViScript.

### Bước 1: Chuẩn hóa mô hình dữ liệu và lỗi

- Thay các cấu trúc trả về `(T, error)` bằng `Result[T, E]`.
- Thay các trường hợp dùng `nil` để biểu thị "không có giá trị" bằng `Option` (`T?` / `None`).
- Xác định rõ đâu là lỗi nghiệp vụ (trả về `Result`) và đâu là vi phạm bất biến (trap/panic).

### Bước 2: Chuyển cấu trúc chương trình và mô-đun

- Tách `struct` + method receiver thành `type` + `impl`.
- Thay `interface` bằng `trait`; chỉ dùng `dyn Trait` khi thực sự cần đa hình động.
- Rà soát lại câu lệnh nhập mô-đun: quyết định dùng gọi có tiền tố mô-đun (`use ./lib`) hay nhập tên trần (`from ./lib use ...`).

### Bước 3: Chuyển điều khiển luồng và thao tác tập hợp

- Viết lại `switch` thành `match` và bảo đảm vét cạn trường hợp.
- Thay vòng lặp Go bằng `for ... in ...`; với `map`, dùng `for (k, v) in m`.
- Kiểm tra lại ngữ nghĩa chia số (`/` và `//`) và các điểm có nguy cơ tràn `int`.

### Bước 4: Chuyển mô hình đồng thời

- Thay goroutine bằng `async fn` + `spawn` + `await`.
- Thay kênh Go bằng `chan[T](../n)`; bảo đảm quy ước đóng kênh (`close`) rõ ràng.
- Với luồng có nhiều tác vụ con, cân nhắc dùng `scope:` để ràng buộc vòng đời tác vụ.
- Rà lại thói quen `defer` của Go: từ `v0.13.0` chỉ dùng một biểu thức `defer <expr>` (snapshot lúc gặp, LIFO theo phạm vi lexical, từ `ST-1416` chạy cả khi trap/`panic`, còn `Pending` chỉ treo nên không chạy); dọn dẹp quan trọng vẫn nên tường minh theo `Result`.

### Bước 5: Kiểm chứng bằng công cụ của ViScript

- Chạy kiểm tra tĩnh: `vis check`.
- Chạy chương trình: `vis run <tep>.vis` (hoặc `vis run <tep>.vis -- <tham-so>` khi cần truyền đối số).
- Chạy thử nghiệm tự động (nếu có): `vis test`.

Trong quá trình chuyển đổi, nên ưu tiên các thay đổi nhỏ, có thể chạy và kiểm chứng ngay, thay vì chuyển toàn bộ cú pháp trong một lần.

## Tham chiếu

- [Bắt đầu nhanh](guide/getting-started.md)
- [Kiểu dữ liệu và match](xu-ly-kieu-va-match.md)
- [Trait và đa hình](xu-ly-trait.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Bất đồng bộ](xu-ly-bat-dong-bo.md)
- [Danh sách](xu-ly-danh-sach.md)
- [Map và Set](xu-ly-map-va-set.md)
- [Hạn chế của ngôn ngữ](han-che-ngon-ngu.md)
- [Bảng tra cứu nhanh (cheat sheet)](xu-ly-cheat-sheet.md)
