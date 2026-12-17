# Bài 02 — Hàm tổng quát, tham số kiểu `T` và cơ chế xóa kiểu

## Mục tiêu học tập

Sau khi hoàn thành bài học này, người học có thể:

- Giải thích vai trò của tham số kiểu `T` trong khai báo hàm tổng quát (`generic`).
- Phân biệt "biến giá trị" và "biến kiểu", đồng thời xác định thời điểm `T` được cụ thể hóa.
- Mô tả cách một kiểu bản ghi có tham số kiểu (ví dụ `Hop[T]`) được dùng với các kiểu cụ thể khác nhau.
- Phân tích vì sao trong thân hàm tổng quát, trình biên dịch không được giả định `T` là một kiểu cụ thể.
- Trình bày khái niệm "xóa kiểu" (`erase_gen`) và hệ quả của việc mất thông tin kiểu đối với kiểm tra kiểu tĩnh và phân phát động.
- Giải thích nguyên nhân một khai báo như `let y: T = v` bị từ chối trong thân hàm tổng quát.

## Điều kiện tiên quyết

Người học nên có các kiến thức nền tảng sau:

- Cú pháp cơ bản của ViScript: khai báo hàm, biến, lời gọi hàm, lệnh `print`.
- Khái niệm kiểu dữ liệu cơ bản như `int` và `str`.
- Nhận thức sơ bộ về bản ghi (kiểu có trường) và trait (giao diện hành vi); bài học sẽ nhắc lại ngắn gọn khi cần.

## Nội dung cốt lõi

### 1. Hàm tổng quát và tham số kiểu

Một hàm tổng quát là hàm được định nghĩa một lần nhưng có thể làm việc với nhiều kiểu dữ liệu. Thay vì viết riêng một hàm cho `int` và một hàm cho `str`, ta khai báo một tham số kiểu.

```vis
fn giu[T](x: T) -> T:    # hàm nhận một giá trị kiểu T và trả về cùng kiểu T
    x                    # trả lại chính giá trị đầu vào

print(giu(1))            # gọi với số nguyên: T được cụ thể hóa thành int, in ra: 1
print(giu("a"))          # gọi với chuỗi: T được cụ thể hóa thành str, in ra: a
```

Trong khai báo `fn giu[T](x: T) -> T`:

- `[T]` giới thiệu tham số kiểu `T` cho hàm.
- `x: T` cho biết tham số `x` có kiểu `T`.
- `-> T` cho biết giá trị trả về cũng có kiểu `T`.

Cùng một định nghĩa hàm, nhưng mỗi lời gọi có thể gắn `T` với một kiểu khác nhau. Tính tổng quát nằm ở định nghĩa; tính cụ thể xuất hiện tại điểm gọi.

Sơ đồ quan hệ:

```text
fn giu[T](x: T) -> T
      │      │    │
      │      │    └─ kiểu trả về đồng nhất với kiểu tham số
      │      └────── tham số x có kiểu T
      └───────────── T là tham số kiểu, chưa được cố định

giu(1)   => T = int => kết quả int
giu("a") => T = str => kết quả str
```

### 2. `T` là biến kiểu, không phải kiểu cụ thể

Cần phân biệt hai mức:

| Phạm trù | Biến thường | Biến kiểu `T` |
|---|---|---|
| Đại diện cho | Giá trị (`7`, `"An"`) | Kiểu (`int`, `str`) |
| Được xác định khi | Gán giá trị | Có lời gọi hàm cung cấp ngữ cảnh kiểu |
| Ví dụ | `let x = 7` | `giu(1)` làm cho `T = int` |

`T` không đồng nhất với `int`. `T` là một ký hiệu đại diện cho một kiểu sẽ được xác định sau. Trong cùng một chữ ký hàm, các vị trí dùng chung một tên `T` phải chỉ cùng một kiểu. Nếu một vị trí dùng tên khác (ví dụ `U`) mà không khai báo, trình biên dịch sẽ xem đó là tham số kiểu chưa được giới thiệu.

```vis
fn giu[T](x: T) -> T:    # ba lần xuất hiện của T phải nhất quán với nhau
    x
```

### 3. Kiểu bản ghi có tham số kiểu

Tham số kiểu không chỉ dùng cho hàm mà còn dùng cho định nghĩa kiểu. Ví dụ một bản ghi có một trường có kiểu chưa cố định:

```vis
type Hop[T]:                  # bản ghi Hop có một trường kiểu T
    gia_tri: T                # trường gia_tri mang kiểu T

fn lay[T](h: Hop[T]) -> T:    # nhận Hop[T] và trả về giá trị bên trong
    h.gia_tri                 # truy cập trường bằng cú pháp dấu chấm

let a: Hop[int] = {gia_tri: 7}      # cụ thể hóa T = int
let b: Hop[str] = {gia_tri: "z"}    # cụ thể hóa T = str
print(lay(a))                        # in: 7
print(lay(b))                        # in: z
```

`Hop[int]` và `Hop[str]` là hai kiểu cụ thể được sinh từ cùng một khuôn `Hop[T]`. Cấu trúc trường giống nhau về hình thức, nhưng kiểu của trường `gia_tri` khác nhau.

```text
type Hop[T]           Hop[int]              Hop[str]
  gia_tri: T      ┌─────────────┐       ┌─────────────┐
                  │ gia_tri: 7  │       │ gia_tri: "z"│
                  └─────────────┘       └─────────────┘
```

### 4. Trong thân hàm tổng quát, `T` chưa được cố định

Khi kiểm tra thân hàm tổng quát, trình biên dịch phải lập luận cho mọi kiểu `T` hợp lệ, chứ không được chọn ngẫu nhiên một kiểu cụ thể.

```vis
fn cong[T](a: T, b: T) -> T:   # cộng/ghép hai giá trị cùng kiểu T
    a + b

print(cong(1, 2))               # khi gọi với int, biểu thức cho kết quả 3
```

Quan sát quan trọng:

- Nếu `T` là `int`, phép `+` mang ý nghĩa cộng số học.
- Nếu `T` là `str`, phép `+` trong ViScript mang ý nghĩa nối chuỗi.

Do đó, tại thời điểm kiểm tra định nghĩa `cong[T]`, trình biên dịch chưa đủ căn cứ để kết luận `a + b` là cộng số. Nó chỉ biết `a` và `b` cùng kiểu `T`. Đây là lý do các phép toán trên tham số kiểu đòi hỏi quy tắc kiểu chặt chẽ.

### 5. Cơ chế xóa kiểu (`erase_gen`)

"Xóa kiểu" là thao tác trong đó trình biên dịch thay tham số kiểu chưa được xử lý đầy đủ bằng một kiểu lỗi nội bộ (ký hiệu `{error}`) trong quá trình kiểm tra. Trong mã nguồn của trình biên dịch ViScript, thao tác này được hiện thực bởi hàm `erase_gen` (`crates/vis-types/src/tyck/mod.rs`).

```text
Trước khi xóa:                  Sau khi xóa:
a: T, b: T -> T          =>     a: {error}, b: {error} -> {error}
      │                                  │
      └─ còn thông tin về T              └─ mất thông tin về T
```

Hệ quả trực tiếp:

- Trình biên dịch mất mối liên hệ giữa các vị trí cùng dùng `T`.
- Các phép toán phụ thuộc vào `T` không còn được kiểm tra theo đúng nghĩa tổng quát.
- Một số chương trình có thể vẫn được "cho qua" nhờ cơ chế dung nạp lỗi, nhưng thông tin kiểu cần thiết cho các bước sau bị mất.

Điểm cần phân biệt: xóa kiểu ở đây là việc mất thông tin trong pha kiểm tra kiểu, không phải là việc xóa giá trị lúc chạy chương trình. Giá trị thời gian chạy vẫn tồn tại; thứ bị mất là tri thức kiểu của trình biên dịch.

Về trạng thái hiện hành của v0.10.0: trong thân hàm tổng quát, trình biên dịch giữ lại tham số kiểu `T` thay vì xóa nó. Do đó, các ca phụ thuộc vào thông tin `T` có thể được xử lý đúng hơn so với cách tiếp cận xóa kiểu trước đây.

### 6. Hệ quả khi mất thông tin kiểu: phân phát động thất bại

Khi một giá trị có kiểu tổng quát cần được dùng qua trait đối tượng (`dyn Trait`), hệ thống thời gian chạy cần biết kiểu cụ thể thực tế để chọn đúng phương thức. Nếu thông tin kiểu đã bị xóa ở pha kiểm tra, dữ liệu cần thiết có thể không được gắn đúng.

Ví dụ minh họa:

```vis
trait Hien:                       # trait yêu cầu phương thức hien()
    fn hien(self) -> str

type Hop[T]:                      # bản ghi có tham số kiểu
    v: T

impl Hien for Hop[int]:           # cung cấp hiện thực cho Hop[int]
    fn hien(self) -> str:
        "Hop {self.v}"

fn tao_genbin[T](x: T) -> Hop[T]: # trả về Hop[T] từ giá trị kiểu T
    return {v: x + 1}             # phép toán chạm vào T

fn main():
    let g = tao_genbin(3)         # g có kiểu cụ thể Hop[int], giá trị bên trong là 4
    print(g)                      # in tĩnh: Hop(v: 4)
    let d: dyn Hien = g           # ép sang đối tượng trait động
    print(d.hien())               # gọi phương thức qua dyn Hien
```

Diễn giải:

- `trait Hien` khai báo hành vi `hien()`.
- `impl Hien for Hop[int]` cung cấp cách hiển thị cho `Hop[int]`.
- `dyn Hien` là giá trị "chỉ biết hành vi Hien", nhưng khi gọi phương thức ở thời gian chạy, hệ thống vẫn cần định danh kiểu thực tế của giá trị bên trong.

Với cách xóa kiểu cũ, phép `x + 1` làm mất dấu vết kiểu cần thiết, dẫn đến lỗi thời gian chạy `VS0501` (mã thoát 101) khi gọi qua `dyn Hien`. Ở phiên bản hiện hành, ca tương ứng được xử lý đúng: in tĩnh cho `Hop(v: 4)` và lời gọi động cho kết quả `Hop 4`.

### 7. Trường hợp bị từ chối: `let y: T = v`

```vis
fn f[T](v: T) -> int:    # hàm tổng quát
    let y: T = v         # không hợp lệ trong ngữ cảnh này
    1

fn main():
    print(f(3))
```

Trình biên dịch từ chối khai báo `let y: T = v` với lỗi `VS0303`. Nguyên nhân là `T` chỉ là tham số kiểu của hàm tổng quát, chưa được cụ thể hóa thành một kiểu có thể dùng làm nhãn kiểu cho biến cục bộ theo cách này. Chữ ký hàm `fn f[T](v: T)` hợp lệ vì nó đang khai báo quan hệ kiểu; còn `let y: T = v` lại đòi hỏi sử dụng `T` như một kiểu đã sẵn sàng trong thân hàm.

### 8. Vì sao không thể xử lý tạm bằng cách "cho qua" mọi phép toán

Việc giữ nguyên `T` trong thân hàm tổng quát đòi hỏi các quy tắc rõ ràng cho nhiều tình huống:

| Tình huống | Khó khăn khi `T` chưa cụ thể |
|---|---|
| Phép toán như `a + b` | Cần xác định phép toán nào hợp lệ cho `T` |
| So khớp mẫu chạm vào giá trị kiểu `T` | Cần biết cấu trúc/biến thể có thể có của `T` |
| Kiểm tra tính đầy đủ của `match` | Cần biết tập trường hợp nào phải được bao phủ |
| Tương thích với tập chương trình hiện có | Thay đổi quy tắc kiểu có thể làm một số ca trước đây được chấp nhận chuyển sang bị từ chối |

Do đó, cơ chế xóa kiểu từng là một giải pháp tạm thời để giữ khả năng chạy cho một số chương trình, nhưng đánh đổi bằng độ chính xác của thông tin kiểu. Hướng tiếp cận đúng đắn hơn là giữ `T` và hoàn thiện các quy tắc liên quan.

## Ví dụ minh hoạ

### Ví dụ A — Đồng nhất tham số kiểu trong hàm

```vis
fn giu[T](x: T) -> T:
    x

print(giu(1))
print(giu("a"))
```

Kết quả mong đợi:

```text
1
a
```

Điểm quan sát: cùng một hàm, cùng một thân hàm, nhưng kiểu cụ thể được xác định bởi từng lời gọi.

### Ví dụ B — Bản ghi có tham số kiểu

```vis
type Hop[T]:
    gia_tri: T

fn lay[T](h: Hop[T]) -> T:
    h.gia_tri

let a: Hop[int] = {gia_tri: 7}
let b: Hop[str] = {gia_tri: "z"}
print(lay(a))
print(lay(b))
```

Kết quả mong đợi:

```text
7
z
```

Điểm quan sát: `Hop[T]` là một khuôn kiểu; `Hop[int]` và `Hop[str]` là các thể hiện cụ thể.

### Ví dụ C — Phép toán trong ngữ cảnh tổng quát

```vis
fn cong[T](a: T, b: T) -> T:
    a + b

print(cong(1, 2))
```

Kết quả mong đợi:

```text
3
```

Điểm quan sát: lời gọi cụ thể cho phép xác định `T = int`; tuy nhiên, khi chỉ nhìn định nghĩa, trình biên dịch không được mặc định `T` là `int`.

### Ví dụ D — Dùng giá trị tổng quát qua trait động

```vis
trait Hien:
    fn hien(self) -> str

type Hop[T]:
    v: T

impl Hien for Hop[int]:
    fn hien(self) -> str:
        "Hop {self.v}"

fn tao_genbin[T](x: T) -> Hop[T]:
    return {v: x + 1}

fn main():
    let g = tao_genbin(3)
    print(g)
    let d: dyn Hien = g
    print(d.hien())
```

Kết quả mong đợi:

```text
Hop(v: 4)
Hop 4
```

Điểm quan sát: ca này đòi hỏi thông tin kiểu được bảo toàn đủ để hỗ trợ cả in tĩnh và gọi phương thức qua `dyn Hien`.

## Bài tập/kiểm chứng

### Bài tập 1

Trong khai báo `fn giu[T](x: T) -> T`, tham số kiểu `T` xuất hiện bao nhiêu lần và mỗi lần mang vai trò gì?

**Gợi ý đáp án:** `T` xuất hiện ba lần: (1) khai báo tham số kiểu của hàm, (2) kiểu của tham số `x`, (3) kiểu của giá trị trả về. `T` không phải giá trị số; nó là ký hiệu cho một kiểu.

### Bài tập 2

Vì sao trình biên dịch không thể khẳng định `a + b` trong `fn cong[T](a: T, b: T) -> T` là phép cộng số học khi mới chỉ kiểm tra định nghĩa hàm?

**Gợi ý đáp án:** Vì `T` chưa được cụ thể hóa. Nếu `T` là `int` thì `+` là cộng số học; nếu `T` là `str` thì `+` là nối chuỗi. Trình biên dịch phải tuân theo thông tin kiểu đã biết, không được suy đoán.

### Bài tập 3

Trong ví dụ `tao_genbin`, vì sao việc ép sang `dyn Hien` có thể thất bại nếu thông tin kiểu bị xóa?

**Gợi ý đáp án:** Vì lời gọi động cần định danh kiểu thực tế của giá trị để chọn phương thức `hien()` phù hợp. Khi thông tin `T` bị xóa trong pha kiểm tra, chuỗi thông tin cần thiết có thể bị đứt, dẫn đến lỗi thời gian chạy.

### Bài tập 4

Giải thích vì sao `fn f[T](v: T)` hợp lệ, nhưng `let y: T = v` trong thân hàm lại bị từ chối.

**Gợi ý đáp án:** Chữ ký hàm đang khai báo quan hệ tổng quát giữa tham số và kiểu. Ngược lại, `let y: T = v` sử dụng `T` như một kiểu cục bộ đã xác định trong ngữ cảnh mà `T` chưa được cụ thể hóa, nên bị trình biên dịch từ chối (`VS0303`).

### Kiểm chứng trong kho mã

Có thể đối chiếu các ca minh họa với các tệp sau trong kho mã ViScript:

- `test/sem/generic/danh-tinh-hai-kieu.vis`
- `test/sem/generic/cong-int.vis`
- `test/sem/generic/gen-trong-ham.vis`
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs` (các ca kiểm chứng hành vi liên quan đến `dyn` và `let y: T`)

## Tham chiếu

- Tệp bài học nguồn: `docs/hoc-tap/02-generic-va-bien-T.md`
- Đặc tả từ vựng/ngữ pháp ViScript: `docs/SPEC-lex.md`
- Hiện thực xóa kiểu trong trình kiểm tra kiểu: `crates/vis-types/src/tyck/mod.rs` (hàm `erase_gen`)
- Ví dụ ngữ nghĩa generic:
  - `test/sem/generic/danh-tinh-hai-kieu.vis`
  - `test/sem/generic/cong-int.vis`
  - `test/sem/generic/gen-trong-ham.vis`
- Kiểm thử hành vi liên quan:
  - `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs`
