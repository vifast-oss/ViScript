<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trait và impl trong ViScript

## Mục tiêu

Tài liệu này trình bày cơ chế trait, khai báo `impl`, ràng buộc kiểu generic và đa hình thời gian chạy bằng `dyn Trait` trong ViScript v0.12.0. Mục tiêu là giúp người đọc hiểu mô hình ngữ nghĩa của trait, cách hệ thống kiểm tra phương thức tại điểm khai báo và điểm gọi, cũng như cách sử dụng các thuộc tính dẫn xuất (`derives`) một cách nhất quán.

## Phạm vi

Tài liệu bao gồm:

- khai báo `trait`, `impl Trait for Kieu` và `impl Kieu`;
- phương thức mặc định, ghi đè phương thức mặc định và siêu trait (supertrait);
- ràng buộc trait trên tham số kiểu generic và cơ chế upcast sang `dyn Trait`;
- `dyn Trait` trong tham số hàm, container và giá trị cục bộ;
- các thuộc tính dẫn xuất `Show`, `Eq`, `Json` và tương tác với hệ kiểu;
- các trường hợp biên, giới hạn và lỗi chẩn đoán thường gặp.

Tài liệu không trình bày chi tiết cú pháp generic; xem [`xu-ly-generic.md`](xu-ly-generic.md). Cơ chế kiểu dữ liệu và so khớp mẫu xem [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md). Quy ước xử lý lỗi xem [`xu-ly-loi.md`](xu-ly-loi.md).

## Khai báo trait và impl

### Cú pháp cơ bản

Một `trait` khai báo giao diện phương thức bằng các chữ ký dạng `fn m(self, …) -> K`. Chữ ký có thể kèm thân mặc định. Khối `impl Ten for Kieu:` cung cấp phần cài đặt trait cho một kiểu cụ thể; khối `impl Kieu:` bổ sung phương thức nội tại cho kiểu đó (không dùng từ khóa `pub` trong khối này).

Phương thức được gọi theo cú pháp `x.m()`. Khi trait được định nghĩa ở tệp khác, trait cần được xuất khẩu bằng `pub` và được đưa vào phạm vi bằng `use`.

```python
trait Hien:
    fn mo_ta(self) -> str

type HocSinh:
    ten: str
    diem: int

impl Hien for HocSinh:
    fn mo_ta(self) -> str:
        "{self.ten} được {self.diem} điểm"

type GiaoVien:
    ten: str
    mon: str

impl Hien for GiaoVien:
    fn mo_ta(self) -> str:
        "{self.ten} dạy môn {self.mon}"

fn main():
    print(HocSinh(ten: "An", diem: 9).mo_ta())
    print(GiaoVien(ten: "Lan", mon: "Toán").mo_ta())
    print(HocSinh(ten: "An", diem: 9))
```

Ví dụ trên minh họa cùng một trait được cài cho hai kiểu khác nhau. Lời gọi `print(...)` trên giá trị bản ghi phụ thuộc vào khả năng hiển thị của kiểu; khi kiểu có dẫn xuất `Show` hoặc cung cấp phương thức hiển thị phù hợp theo ngữ cảnh, giá trị có thể được in trực tiếp.

### Phương thức mặc định và ghi đè

Một trait có thể cung cấp thân mặc định cho phương thức. Khi đó, khối `impl` chỉ cần cài đặt các phương thức còn thiếu và có thể ghi đè phương thức đã có thân mặc định.

Cần phân biệt hai loại phương thức: phương thức thuộc trait và phương thức nội tại của kiểu (`impl Kieu:`). Việc khai báo phương thức nội tại trùng tên với phương thức trait của cùng kiểu bị từ chối (`VS0302`). Nếu thân mặc định gọi một phương thức khác của `self` mà kiểu không cài đặt, chương trình báo lỗi `VS0403`.

```python
trait Hien:
    fn ten(self) -> str
    fn chao(self) -> str:
        "chào " + self.ten()
    fn chao_kem(self) -> str:
        "kính chào từ " + self.ten()

type Nguoi:
    ten: str
    diem: int

impl Hien for Nguoi:
    fn ten(self) -> str:
        self.ten
    fn chao(self) -> str:
        "kính chào từ impl"

fn main():
    let p = Nguoi(ten: "An", diem: 9)
    print(p.chao())
    print(p.chao_kem())
```

Trong ví dụ này, `chao()` được ghi đè ở `impl`, còn `chao_kem()` dùng thân mặc định và gọi lại `self.ten()`.

### Trait cho kiểu liệt kê (enum)

Trait có thể được cài cho `enum`. Cách triển khai thường dùng `match self` để gom hành vi theo từng biến thể. Khi dựng biến thể rỗng, cú pháp cần có tiền tố kiểu enum, ví dụ `Hinh.Vuong(...)` hoặc tên biến thể theo ngữ cảnh đã được ngôn ngữ chấp nhận tại vị trí tương ứng; trong ví dụ dưới đây, biến thể có dữ liệu được dựng trực tiếp bằng tên biến thể.

```python
trait DienTich:
    fn tinh(self) -> int

enum Hinh:
    Vuong(canh: int)
    ChuNhat(dai: int, rong: int)

impl DienTich for Hinh:
    fn tinh(self) -> int:
        match self:
            Vuong(c) if c > 0: c * c
            Vuong(_): 0
            ChuNhat(d, r): d * r

fn main():
    print("tinh={Hinh.Vuong(2).tinh()}")
    print("tinh={ChuNhat(4, 5).tinh()}")
    print(Vuong(5))
```

### Siêu trait và phương thức nội tại

Khai báo `trait B: A:` biểu thị `B` là siêu trait có yêu cầu `A`: mọi kiểu cài `B` phải cài cả `A`. Một giá trị có kiểu `dyn B` có thể gọi các phương thức của `A`. Bên cạnh đó, `impl Kieu:` có thể bổ sung phương thức tiện ích để kết hợp các phương thức trait đã có.

```python
trait A:
    fn a(self) -> int

trait B: A:
    fn b(self) -> int

type P:
    x: int

impl A for P:
    fn a(self) -> int:
        self.x

impl B for P:
    fn b(self) -> int:
        self.x + 1

impl P:
    fn tong(self) -> int:
        self.a() + self.b()

fn main():
    let p = P(x: 20)
    print(p.a())
    print(p.b())
    print(p.tong())
```

## Trait bound và dyn Trait

### Ràng buộc trait trên generic

Ràng buộc dạng `[T: Trait]` (hoặc `fn f[T: Trait](x: T)`) được kiểm tra tại điểm gọi. Nếu kiểu cụ thể truyền vào không cài trait yêu cầu, trình biên dịch báo lỗi `VS0412`. Nếu trong thân hàm generic gọi một phương thức không nằm trong ràng buộc đã khai báo, lỗi `VS0403` được phát sinh.

Ràng buộc trait cũng ảnh hưởng đến khả năng upcast sang `dyn Trait`. Một giá trị có kiểu tham số `T` chỉ được chuyển ngầm sang `dyn Trait` khi `T` có ràng buộc tương ứng. Nếu `T` không có ràng buộc, việc upcast không được phép; cách xử lý là bổ sung ràng buộc hoặc truyền giá trị `dyn Trait` từ bên ngoài.

### Đa hình thời gian chạy với `dyn Trait`

`dyn Trait` là dạng đa hình thời gian chạy: lời gọi phương thức được phân giải theo kiểu thực tế của giá trị tại thời điểm chạy. Kiểu `dyn Trait` có thể dùng làm kiểu phần tử của container (ví dụ `list[dyn Trait]`), làm tham số hàm, hoặc làm kiểu chú thích cho biến cục bộ.

Quá trình chuyển đổi ngầm (upcast) sang `dyn Trait` được chấp nhận đối với kiểu cụ thể đã cài trait, hoặc đối với tham số kiểu `T` có ràng buộc trait phù hợp. Cơ chế này áp dụng cả trong các cấu trúc lồng như `list`, `set`, `map`, `Option`, `Result`, tuple, cũng như trong tham số và giá trị trả về của hàm generic.

Một số trường hợp bị từ chối bởi trình kiểm tra kiểu:

- ép một kiểu chưa cài trait sang `dyn Trait` cho kết quả `VS0412`;
- dùng `dyn Eq` hoặc `dyn Error` trực tiếp cho kết quả `VS0301`.

```python
trait Hien:
    fn mo_ta(self) -> str

type HocSinh:
    ten: str
    diem: int

impl Hien for HocSinh:
    fn mo_ta(self) -> str:
        "{self.ten} được {self.diem} điểm"

type GiaoVien:
    ten: str
    mon: str

impl Hien for GiaoVien:
    fn mo_ta(self) -> str:
        "{self.ten} dạy môn {self.mon}"

fn in_tat_ca(xs: list[dyn Hien]):
    for x in xs:
        print("Xin chào: " + x.mo_ta())

fn main():
    let xs: list[dyn Hien] = [
        HocSinh(ten: "An", diem: 9),
        GiaoVien(ten: "Lan", mon: "Toán"),
    ]
    in_tat_ca(xs)
    let h: dyn Hien = HocSinh(ten: "An", diem: 9)
    print(h.mo_ta())
```

## Derives và tương tác với hệ kiểu

ViScript hỗ trợ sáu thuộc tính dẫn xuất: `Show`, `Eq`, `Json` và (trên `main`, `0.13.0` chưa phát hành, `ST-1388`) `Default`, `Ord`, `Hash`.

- `Show` sinh phương thức `.show()` và cho phép giá trị được in bằng `print`.
- `Eq` sinh phương thức `.eq()`; thuộc tính này cấm trường kiểu `float`.
- `Json` sinh `.to_json()` và `.from_json()`.
- `Default` sinh `T.default()`/`T.default[int]()` dựng giá trị mặc định; chưa có `#[default]`, trường là instantiation generic lồng chưa dò sâu; trường/biến thể không dựng được ⇒ `VS0403` (`t0630`/`t0631`).
- `Ord` sinh `cmp(self, other) -> int` (`-1/0/1`); cấm `float`/hàm/`cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait`; gọi được phổ quát `x.cmp(y)` và ràng buộc `[T: Ord]`.
- `Hash` sinh `hash(self) -> int` FNV-1a 64-bit (63-bit không âm, ổn định); set/map băm không phụ thuộc thứ tự chèn; cấm `float`/hàm; gọi được `x.hash()` và ràng buộc `[T: Hash]`.

`Default`/`Ord`/`Hash` là các trait chuẩn có thể `impl` tay; `impl` người dùng ưu tiên hơn derives. Gọi `cmp`/`hash` trên kiểu không phù hợp ⇒ `VS0412`. Lỗi derive tương ứng `VS0403` với `t0628` (`Ord`), `t0629` (`Hash`), `t0630` (`Default` record), `t0631` (`Default` enum).

Toán tử `==` hoạt động sẵn và không yêu cầu khai báo `Eq`. Do đó, `Eq` nên được hiểu là cơ chế cung cấp phương thức so sánh tường minh `.eq()` theo giá trị.

Khi dùng dẫn xuất, cần phân biệt phương thức được sinh tự động với phương thức do người dùng tự định nghĩa. Nếu người dùng tự viết phương thức cùng tên trong `impl Kieu:`, lời gọi trực tiếp `x.show()` có thể dùng bản nội tại, nhưng `print(x)` vẫn sử dụng bản do `Show` dẫn xuất. Vì vậy, không nên trộn hai nguồn cài đặt cho cùng một hành vi.

Đối với `Eq`, việc kiểm tra tính hợp lệ được thực hiện trên các thành phần kiểu sau khi tham số generic đã được cụ thể hóa. Một khai báo generic có `derives Eq` có thể hợp lệ ở mức khai báo, nhưng thể hiện hóa có thành phần `float` bị từ chối khi được kiểm tra (`VS0403`).

Đối với `Json`, các kiểu chứa `cap`, `Chan`, `Task` hoặc hàm không được dẫn xuất JSON.

```python
type Nguoi derives Show, Eq:
    ten: str
    tuoi: int

enum KetQua derives Show:
    Dat(diem: int)
    Rot

fn main():
    let a = Nguoi(ten: "An", tuoi: 20)
    print(a.show())
    print(a)
    print(a.eq(Nguoi(ten: "An", tuoi: 20)))
    print(Dat(80).show())
```

## Trường hợp biên/giới hạn

### Lỗi thường gặp khi khai báo và cài đặt trait

| Tình huống | Chẩn đoán/kết quả |
|---|---|
| Thiếu hoặc thừa phương thức so với trait | `VS0403` |
| Sai số lượng tham số hoặc sai kiểu khi cài phương thức | `VS0401` / `VS0412` |
| Đảo thứ tự khai báo thành `impl Kieu for Trait:` | `VS0403` (dạng đúng: `impl Trait for Kieu:`) |
| Hai trait cung cấp cùng tên phương thức cho một kiểu, gây mơ hồ khi gọi | `VS0302` |
| Khai báo phương thức nội tại trùng tên phương thức trait của cùng kiểu | `VS0302` |
| Gọi phương thức ngoài ràng buộc của tham số kiểu generic | `VS0403` |
| Kiểu cụ thể không thỏa ràng buộc trait tại điểm gọi | `VS0412` |
| Upcast sang `dyn Trait` nhưng kiểu không cài trait (hoặc `T` không có bound) | `VS0412` |
| Dùng `dyn Eq` hoặc `dyn Error` trực tiếp | `VS0301` |
| `derives Eq` áp dụng cho kiểu có `float` (kể cả sau khi cụ thể hóa generic) | `VS0403` |
| `derives Json` áp dụng cho kiểu chứa `cap`, `Chan`, `Task` hoặc hàm | bị từ chối theo quy tắc dẫn xuất |
| `async` đặt trên khai báo trait (`async trait T:`) | `VS0415` |
| Mức độ `async` giữa trait và `impl` không khớp | `VS0412` |

### Ghi chú về ngữ nghĩa

- **Phương thức bất đồng bộ trong trait**: ViScript cho phép khai báo phương thức bất đồng bộ trong trait, ví dụ `trait Kho: async fn lay(self) -> int`. Lời gọi `await k.lay()` (kể cả qua `dyn Trait`) cho kết quả có kiểu `Task[int]`. Điều kiện là phần khai báo trong trait và phần cài đặt trong `impl` phải khớp về tính chất `async`.
- **Ràng buộc và upcast**: ràng buộc `[T: Trait]` được kiểm tra tại điểm gọi. Tham số kiểu có ràng buộc có thể được chuyển ngầm sang `dyn Trait`; tham số kiểu không có ràng buộc thì không thể.
- **`self` theo giá trị**: tham số `var self` cho phép thay đổi bản sao cục bộ của giá trị nhận, không làm thay đổi biến gốc ở vị trí gọi. Tham số `&self` được hạ xuống theo cùng mô hình với `self`.
- **Thân mặc định tự gọi lại chính nó**: nếu thân mặc định của một phương thức gọi `self.m()` và kiểu cài đặt không ghi đè `m()`, lời gọi có thể dẫn đến đệ quy vô hạn. Do đó, thân mặc định không nên tự quy chiếu nếu không có điều kiện dừng rõ ràng.

## Tham chiếu

- [Kiểu dữ liệu và `match`](xu-ly-kieu-va-match.md)
- [Generic trong ViScript](xu-ly-generic.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Đặc tả ngôn ngữ](../SPEC.md)
- [Thư viện chuẩn](thu-vien-chuan.md)
