<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý trait và impl thực hành

`trait` khai giao diện method, `impl Trait for Kieu:` cài đặt, `impl Kieu:` thêm method nội tại.
Đa hình chạy được dùng **`dyn Trait`**; ràng buộc `[T: Trait]` được **kiểm tại điểm gọi** từ
`ST-810` (sai ⇒ `VS0412`/`VS0403`), và `ST-872` mở upcast sạch kiểu cụ thể/bound `T` sang
`dyn Trait` kể cả qua container/hàm generic. Trang này đi từ trait + impl, method mặc định,
`derives`, `dyn`, trait cho enum tới supertrait và bẫy.

## 1. Trait và impl cho hai kiểu

- `trait Ten:` chứa chữ ký `fn m(self, …) -> K` (có thể kèm thân mặc định).
- `impl Ten for Kieu:` cài trait; `impl Kieu:` thêm method nội tại (không nhận `pub`).
- Gọi trực tiếp `x.m()`; trait nhập từ tệp khác phải `pub` + `use`.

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

## 2. Method mặc định và ghi đè

Trait có thể cho thân mặc định; `impl` chỉ cần cài method còn thiếu và có thể **ghi đè** method
mặc định. Không khai method nội tại (`impl Kieu:`) trùng tên với method trait — sẽ là `VS0302`.
Thân mặc định gọi `self.m()` khác mà kiểu không cài ⇒ `VS0403`.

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

## 3. `derives Show/Eq` và impl tay

Chỉ có ba derive: `Show` (`.show()` + `print`), `Eq` (`.eq()`, cấm `float`), `Json`
(`.to_json()`/`from_json`). `==` chạy sẵn không cần `Eq`. Derive sinh method "chuẩn"; nếu bạn
tự viết method cùng tên trong `impl Kieu:`, gọi `x.show()` dùng bản nội tại nhưng `print(x)`
vẫn in bản derive — đừng trộn hai nguồn.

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

## 4. `dyn Trait`: đa hình chạy được

`dyn Trait` dispatch theo kiểu runtime; dùng được trong `list[dyn Trait]` và tham số hàm.
Ép `dyn` một kiểu chưa impl ⇒ `VS0412`; `dyn Eq`/`dyn Error` trực tiếp ⇒ `VS0301`. Upcast ngầm
chạy cho kiểu cụ thể hoặc `T` có bound `[T: Trait]`, kể cả qua `list/set/map/Option/Result/tuple`
và tham số/return generic (`ST-810`/`ST-872`); `T` không bound ⇒ `VS0412`.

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

## 5. Trait cho enum

`impl Ten for Enum:` cài method dùng `match self` — tiện gom hành vi theo trạng thái. Variant
rỗng khi dựng vẫn phải `Enum.Variant`.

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

## 6. Supertrait và method nội tại

`trait B: A:` yêu cầu kiểu cài `B` phải cài cả `A`; qua `dyn B` gọi được method của `A`.
`impl Kieu:` thêm method tiện ích gọi lại các method trait.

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

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Giao diện chung | `trait` + `impl Trait for Kieu` |
| Method tiện ích riêng kiểu | `impl Kieu` |
| Đa hình nhiều kiểu | `list[dyn Trait]` / `dyn Trait` |
| In/so sánh/JSON chuẩn | `derives Show`/`Eq`/`Json` |
| Kế thừa giao diện | `trait B: A` |
| Ràng buộc generic | `[T: Trait]` kiểm tại điểm gọi (`ST-810`); upcast `T` có bound → `dyn Trait` (`ST-872`) |

Bẫy thường gặp:

- **Thiếu/thừa method** so với trait ⇒ `VS0403`; sai arity/kiểu ⇒ `VS0401`/`VS0412`.
- **Đảo thứ tự** `impl Kieu for Trait:` ⇒ `VS0403` (đúng: `impl Trait for Kieu:`).
- **Hai trait trùng tên method cùng kiểu** ⇒ `VS0302` (mơ hồ khi gọi).
- **`async fn` trong trait** đã hỗ trợ (ST-845/ADR-023): `trait Kho: async fn lay(self) -> int`;
  gọi `await k.lay()` (kể cả qua `dyn`) trả `Task[int]`. Lệch `async` giữa trait và impl ⇒ `VS0412`.
  `async trait T:` (async trên **khai báo trait**) vẫn là `VS0415`.
- **`derives Eq` có `float`** (kể cả generic instantiate với `float`) ⇒ `VS0403`; derive `Json` cấm
  `cap`/`Chan`/`Task`/hàm.
- **Bound `[T: Trait]`** — `ST-810` kiểm tại điểm gọi: kiểu thiếu impl ⇒ `VS0412`, gọi method
  ngoài bound ⇒ `VS0403`. `T` có bound upcast được sang `dyn Trait` (`ST-872`); `T` không bound
  thì không — thêm bound hoặc truyền `dyn` từ ngoài.
- **`var self`** sửa bản sao giá trị, không đổi biến gốc; `&self` hạ như `self`.
- **Thân mặc định tự gọi `self.m`** mà không ghi đè ⇒ đệ quy vô hạn; đừng viết default tự quy chiếu.
