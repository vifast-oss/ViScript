<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ Rust sang ViScript

## Mục tiêu

Tài liệu này cung cấp một ánh xạ có hệ thống giữa các khái niệm quen thuộc trong Rust và cách biểu đạt tương ứng trong ViScript. Mục tiêu là giúp người đã biết Rust nhận diện nhanh những điểm tương đồng về cú pháp, đồng thời nắm được các khác biệt ngữ nghĩa quan trọng để tránh suy luận sai khi chuyển mã nguồn.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.12.0. Phạm vi bao gồm:

- Ánh xạ cú pháp và mô hình ngữ nghĩa cơ bản: ràng buộc biến, sở hữu/ mượn (ở mức đối chiếu), kiểu dữ liệu, cấu trúc điều khiển, mẫu khớp (`match`), xử lý lỗi.
- Các cấu trúc dữ liệu và trừu tượng thường gặp: `type`/`impl`, `enum`, `trait`/`dyn Trait`, generic, `Result`/`Option`, bất đồng bộ (`async`/`await`).
- Mô-đun chuẩn (`std/*`) và tổ chức mã nguồn theo tệp.
- Ví dụ minh hoạ ngắn, có thể kiểm tra bằng công cụ dòng lệnh `vis`.

Tài liệu không nhằm thay thế đặc tả ngôn ngữ hay tài liệu mô-đun chi tiết. Các chủ đề chuyên sâu được dẫn chiếu ở mục [Tham chiếu](#tham-chiếu).

## Ánh xạ khái niệm Rust -> ViScript

Bảng dưới đây tóm lược các tương ứng thường gặp. Cột "ViScript" mô tả cách viết hoặc cơ chế tương đương; các khác biệt ngữ nghĩa được phân tích thêm ở mục [Sai khác quan trọng](#sai-khác-quan-trọng).

| Khái niệm Rust | Cách biểu đạt trong ViScript | Ghi chú |
|---|---|---|
| `let mut x = ...` | `var x = ...` | Không có từ khoá `mut`. |
| `let x = ...` | `let x = ...` | Ràng buộc bất biến. |
| `&x`, `&mut x`, `*x`, `.clone()` | Không có tương đương | Không có tham chiếu/mượn/con trỏ; gán và truyền theo ngữ nghĩa sao chép khi ghi (COW). |
| `struct` + `impl` | `type` + `impl Tên:` | Phương thức nhận `self` (không có `&self`/`&mut self`). |
| `enum` + `match` | `enum` + `match` | `match` yêu cầu vét cạn các nhánh. |
| `Option<T>` / `Result<T, E>` | `T?` / `Result[T, E]` | Cú pháp generic dùng dấu ngoặc vuông. |
| `?` | `?` | Lan truyền lỗi theo cùng kiểu `Result`. |
| `if let` / `while let` | `if let` / `while let` | Hỗ trợ giải cấu trúc mẫu trong điều kiện. |
| `Vec<T>` / `HashMap` / `HashSet` | `list[T]` / `map` / `set{...}` | `map` giữ thứ tự chèn; `set` dùng cú pháp literal `set{...}`. |
| `String` / `&str` | `str` | Gộp thành một kiểu chuỗi. |
| `.iter().map(...).collect()` | `.map(...)` / `.filter(...)` trực tiếp trên list; chuỗi qua `.stream()` rồi `.collect()` | `collect` chỉ có trên đối tượng stream. |
| `println!` / macro | `print(...)` | Không có macro; chuỗi nội suy dùng `"{x}"`. |
| `trait` / `dyn Trait` | `trait` / `dyn Trait` | Ràng buộc trait được kiểm tra tại điểm gọi; có thể nâng kiểu (upcast) từ kiểu cụ thể hoặc tham số có ràng buộc lên `dyn Trait`. |
| `#[derive(...)]` | `derives Show/Eq/Json/Default/Ord/Hash` | `Default`/`Ord`/`Hash` có trên `main` (`0.13.0` chưa phát hành, `ST-1388`); chưa có `#[default]`. |
| `async fn` / `.await` | `async fn` trả `Task[T]` / `await` | Không có `async fn` trong trait. |
| `use std::...` | `use std/<module>` hoặc `from std/<module> use ...` | Phân tách mô-đun bằng `/`. |
| `mod` / `pub` | Tệp riêng + `use ./lib` hoặc `from ./lib use ten` + `pub fn` | Không có `mod` nội tuyến; có thể dùng `as` để đặt bí danh. |
| `unsafe`, lifetime, macro | Không có | Không hỗ trợ các cơ chế này. |

## Ví dụ đối chiếu

Các ví dụ sau minh hoạ cách viết ViScript cho những mẫu Rust phổ biến. Mỗi ví dụ có thể được lưu vào tệp `.vis` và chạy bằng `vis run`.

### Biến, danh sách, ánh xạ và tập hợp

Rust dùng `let mut` cho biến đổi được và phân biệt sở hữu/mượn; ViScript dùng `var` cho ràng buộc có thể gán lại và áp dụng sao chép khi ghi (COW) cho `list`/`map`/`str`. Không có `clone()` hay tham chiếu.

```python
use std/list

fn main():
    var xs = [1, 2, 3]
    xs.push(4)
    print(xs)
    print([1, 2, 3, 4].filter(x => x > 2).map(x => x * x))
    print([1, 2, 3, 4].filter(x => x > 1))
    let m = {"b": 2, "a": 1}
    print(m.get_or("z", 99), m.insert("c", 3))
    print(set{3, 1, 2})
```

### Kiểu có cấu trúc (`type`) và phương thức (`impl`)

`struct`/`impl` trong Rust tương ứng với `type`/`impl` trong ViScript. Phương thức nhận `self` theo giá trị; không khai báo `&self`.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

fn main():
    let d = Diem(x: 1, y: 2)
    print(d.tong(), d, d.tong())
```

### Enum, `match` và vét cạn nhánh

Enum trong ViScript có thể mang payload. Variant rỗng được dựng bằng cú pháp có định danh kiểu (`Mau.Do`), trong khi mẫu khớp viết tên variant trần (`Do`).

```python
enum Mau:
    Do
    Xanh(int)
    Vang

fn ten(m: Mau) -> str:
    match m:
        Do: "đỏ"
        Xanh(n): "xanh {n}"
        Vang: "vàng"

fn main():
    print(ten(Mau.Do), ten(Xanh(7)), ten(Mau.Vang))
```

### `Result`, toán tử `?` và `if let`

`Option<T>` được viết gọn là `T?`. Toán tử `?` lan truyền lỗi khi kiểu `Result` tương thích. `if let` cho phép giải mẫu `Some(...)` trong điều kiện.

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
    print(tang(6))
    print(tang(-1))
    let co: int? = Some(3)
    if let Some(v) = co:
        print("some {v}")
```

### Trait, đối tượng động (`dyn Trait`) và bất đồng bộ

Trait được cài đặt bằng `impl Trait for Kieu:`. Một danh sách `list[dyn Trait]` có thể chứa các kiểu khác nhau cùng cài trait đó. Hàm bất đồng bộ trả về `Task[T]`; giá trị kết quả chỉ có sau khi `await`.

```python
trait Hien:
    fn mo_ta(self) -> str

type HocSinh:
    ten: str

impl Hien for HocSinh:
    fn mo_ta(self) -> str:
        "An được 9 điểm"

type GiaoVien:
    mon: str

impl Hien for GiaoVien:
    fn mo_ta(self) -> str:
        "Lan dạy môn Toán"

fn main():
    let ds: list[dyn Hien] = [HocSinh(ten: "An"), GiaoVien(mon: "Toán")]
    for x in ds:
        print(x.mo_ta())
```

```python
async fn tang(x: int) -> int:
    x + 1

fn main():
    let t = tang(4)
    print(await t)
```

## Sai khác quan trọng

Phần này nhấn mạnh những điểm mà người dùng Rust dễ suy luận sai nếu chỉ dựa trên tương đồng cú pháp.

1. **Không có borrow checker, lifetime, hay `unsafe`.** ViScript không mô hình hoá quyền sở hữu/mượn như Rust. Mã không cần chú thích lifetime và không có khối `unsafe`.
2. **Gán là sao chép khi ghi (COW), không phải di chuyển (move).** Gán `list`/`map`/`str` tạo ra ngữ nghĩa bản sao độc lập khi có sửa đổi; việc sửa bản sao không làm thay đổi giá trị gốc. Do đó, không cần `.clone()` và cũng không có lỗi "use after move" theo kiểu Rust.
3. **Khả biến được biểu diễn bằng `var`.** `let` tạo ràng buộc bất biến; `var` cho phép gán lại. Các dạng như `let mut`, `mut x`, `&mut` không thuộc cú pháp ViScript.
4. **Kiểu chuỗi và collection được đơn giản hoá.** `String`/`&str` được gộp thành `str`; `Vec<T>` trở thành `list[T]`. Tên kiểu theo phong cách Rust như `String`, `Vec[int]` không phải là kiểu ViScript hợp lệ.
5. **`map` giữ thứ tự chèn; `set` là literal.** `map` bảo toàn thứ tự chèn. Tập hợp được viết bằng `set{...}` và không có mô-đun `std/set` riêng.
6. **Iterator/list pipeline có ranh giới rõ.** `.map`, `.filter`, `.flat_map`, `.filter_map` có thể gọi trực tiếp trên list. Tuy nhiên, `.collect()` chỉ tồn tại trên stream; để thu kết quả từ pipeline dạng stream cần dùng `.stream().collect()`. `filter_map` nhận hàm trả về `Option`.
7. **`derives` có sáu khả năng.** `Show`, `Eq`, `Json`, và trên `main` (`0.13.0` chưa phát hành, `ST-1388`) `Default`, `Ord`, `Hash` (`Ord`/`Hash` từ chối `float`/hàm; chưa có `#[default]` cho enum). Thuộc tính kiểu `#[derive(...)]` của Rust không phải cú pháp ViScript tương đương.
8. **`match` phải vét cạn.** Khi thiếu nhánh, trình biên dịch báo lỗi. Cần bổ sung nhánh cụ thể còn thiếu hoặc nhánh `_`.
9. **`async fn` trả về `Task[T]`.** Kết quả của lời gọi bất đồng bộ là một tác vụ; quên `await` sẽ không tự động thực thi/nhận giá trị theo ý định. Không có `async fn` trong trait.
10. **Mô-đun là tệp riêng.** ViScript không có `mod` nội tuyến. Mã được tổ chức theo tệp và nạp bằng `use ./ten` hoặc `from ./ten use ...`; ký hiệu công khai cần `pub`.
11. **Hạn chế công cụ hoá cấp ngôn ngữ.** Không có macro, không có `unsafe`, và không có hệ thống lifetime. Các mẫu trong Rust phụ thuộc vào macro hoặc unsafe cần được thiết kế lại bằng API/kiểu sẵn có của ViScript.

## Lộ trình chuyển đổi

Quy trình dưới đây giúp chuyển mã Rust sang ViScript theo từng bước, giảm rủi ro sai lệch ngữ nghĩa.

1. **Phân loại mã nguồn theo mức phụ thuộc ngôn ngữ.** Tách các phần phụ thuộc mạnh vào borrow checker, lifetime, macro, `unsafe`, hoặc trait object phức tạp. Các phần này cần thiết kế lại trước khi dịch cú pháp.
2. **Ánh xạ kiểu dữ liệu.** Thay `String`/`&str` bằng `str`; `Vec<T>` bằng `list[T]`; `HashMap` bằng `map`; `HashSet` bằng `set{...}`; `Option<T>` bằng `T?`; `Result<T, E>` giữ cấu trúc nhưng dùng ngoặc vuông.
3. **Chuyển mô hình biến và cập nhật dữ liệu.** Đổi `let mut` thành `var`. Loại bỏ tham chiếu, deref, và `clone()`. Rà các chỗ dựa vào aliasing/move để đảm bảo hành vi COW không làm thay đổi giả định.
4. **Chuyển cấu trúc kiểu và hành vi.** Đổi `struct`/`impl` sang `type`/`impl`; đổi chữ ký phương thức về `self`. Chuyển `enum` và đảm bảo `match` vét cạn. Với `trait`, kiểm tra lại ràng buộc generic tại điểm gọi và cách dùng `dyn Trait`.
5. **Chuyển xử lý lỗi và bất đồng bộ.** Giữ mẫu `Result`/`?` khi phù hợp; dùng `if let`/`while let` cho nhánh `Option`. Với hàm bất đồng bộ, bảo đảm lời gọi được `await` hoặc được lập lịch phù hợp, và không giả định tồn tại `async fn` trong trait.
6. **Tổ chức lại mô-đun.** Tách `mod` nội tuyến thành tệp riêng. Dùng `use std/<module>` cho thư viện chuẩn và `use ./...`/`from ./... use ...` cho mô-đun cục bộ; đánh dấu API công khai bằng `pub`.
7. **Kiểm tra bằng công cụ ViScript.** Chạy kiểm tra cú pháp/kiểu và thực thi các ca thử tối thiểu:

```bash
vis check tep.vis
vis run tep.vis
vis test
```

Khi gặp lỗi chẩn đoán, xử lý theo mã lỗi và thông điệp báo ra; đặc biệt chú ý các lỗi liên quan đến cú pháp Rust không còn hợp lệ, thiếu nhánh `match`, hoặc dùng `.collect()` ngoài ngữ cảnh stream.

## Tham chiếu

- [Xử lý hàm và closure](xu-ly-ham.md)
- [Xử lý kiểu, enum và match](xu-ly-kieu-va-match.md)
- [Xử lý trait và `dyn Trait`](xu-ly-trait.md)
- [Xử lý bất đồng bộ](xu-ly-bat-dong-bo.md)
- [Xử lý generic](xu-ly-generic.md)
- [Xử lý dự án và mô-đun](xu-ly-du-an.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Xử lý danh sách](xu-ly-danh-sach.md)
- [Xử lý map và set](xu-ly-map-va-set.md)
- [CLI `vis`](cli.md)
