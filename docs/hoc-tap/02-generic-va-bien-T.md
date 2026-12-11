# 02 — Hàm generic `fn giu[T]`, chữ `T`, và chuyện “xoá kiểu”

**Mục tiêu của bài này (1 dòng):** Hiểu vì sao trong thân hàm generic, `T` chưa biết là `int` hay `str`, và việc “xoá kiểu” `erase_gen` gây hậu quả gì.

## Câu hỏi mở đầu

Bạn có một chiếc hộp quà dùng chung cho cả lớp. Hộp đựng được bút, cũng đựng được thước.
Trên nắp hộp chỉ ghi: “đồ bên trong: món gì đó”.
Người nhận chỉ biết đó là bút hay thước khi mở nắp, hoặc khi người gửi nói rõ.
Hàm generic cũng vậy. Bài này dạy bạn đọc chữ `T` trên nắp hộp, và vì sao trình biên dịch (chương trình dịch mã nguồn sang dạng máy chạy được) từng tẩy nó đi.
Vậy làm sao thầy chấm biết `T` là kiểu gì khi chưa ai gọi hàm?

## 1. Generic: một hàm dùng chung cho nhiều kiểu

### Ẩn dụ đời thường

Một chiếc khuôn bánh hình tròn có thể đúc bánh nhân đậu, nhân dừa, hay nhân thịt.
Khuôn không quyết định nhân. Người làm bánh quyết định nhân ở mỗi lần đúc.
Hàm generic cũng là chiếc khuôn: cùng một thân hàm, mỗi lần gọi được “đúc” với một kiểu khác nhau.

### Sơ đồ

```
   fn giu[T](x: T) -> T
        │        │    │
        │        │    └─ trả về cũng kiểu T
        │        └────── nhận vào kiểu T
        └─────────────── T là tên tạm cho kiểu, chưa chốt

   gọi giu(1)    ->  T = int  ->  trả 1
   gọi giu("a")  ->  T = str  ->  trả a
```

### Bảng đối chiếu

| Đời thường | Trong lập trình |
|---|---|
| Khuôn bánh dùng chung | Hàm generic dùng chung cho nhiều kiểu |
| Nhân bánh chọn mỗi lần đúc | Kiểu `T` chọn mỗi lần gọi hàm |
| “Bánh nhân gì đó” lúc chưa đúc | `T` chưa chốt trong thân hàm |

### Mã ViScript

```vis
fn giu[T](x: T) -> T:    # hàm giữ nguyên: nhận kiểu T, trả đúng kiểu T
    x                    # trả lại chính x, không cộng trừ gì

print(giu(1))            # gọi với số 1 -> T là int -> in: 1
print(giu("a"))          # gọi với chữ "a" -> T là str -> in: a
```

**Generic** đọc là “gê-nê-ríc”, nghĩa là “dùng chung cho nhiều kiểu”.
`[T]` sau tên hàm là chỗ khai báo biến kiểu cho hàm này.
Cùng một hàm, hai lần gọi cho ra hai kiểu kết quả khác nhau.

**Tự kiểm tra:** Cùng một hàm `giu`, vì sao lần đầu trả số còn lần sau trả chữ?

## 2. `T` là biến kiểu, không phải kiểu cụ thể

### Ẩn dụ đời thường

Trên đơn xin việc có dòng “Họ tên: ______”.
Dòng đó không phải tên của ai cả. Nó là chỗ trống để điền tên thật khi có người nộp đơn.
`T` cũng là chỗ trống như vậy, nhưng dành cho **tên một kiểu**, không phải tên người.

### Sơ đồ

```
   biến thường:  [ giá trị ]      ví dụ: x = 7
   biến kiểu:    [   kiểu  ]      ví dụ: T = int

   T chỉ thành int / str khi có lời gọi thật.
```

### Bảng đối chiếu

| | Biến thường | Biến kiểu `T` |
|---|---|---|
| Chứa gì | Giá trị: `7`, `"An"` | Kiểu: `int`, `str` |
| Khi nào có giá trị | Ngay lúc gán | Khi gọi hàm |
| Ví dụ | `let x = 7` | `giu(1)` khiến `T = int` |

### Mã ViScript

```vis
fn giu[T](x: T) -> T:    # T xuất hiện 3 lần: khai báo, tham số, kiểu trả
    x                    # thân hàm chỉ biết "x cùng kiểu với kết quả"
```

Chữ `T` xuất hiện ba lần trong dòng đầu.
Cả ba lần là cùng một biến kiểu, nên chúng buộc tham số và kết quả phải cùng kiểu.
Nếu đổi tên thành `U` ở một chỗ, trình biên dịch sẽ hiểu đó là một cái tên khác chưa khai báo, và báo lỗi.

**Tự kiểm tra:** `T` có phải một kiểu cụ thể như `int` không? Nó chỉ thành `int` khi nào?

## 3. Bản ghi có tham số kiểu `Hop[T]`

### Ẩn dụ đời thường

Bạn có một chiếc hộp có một ngăn, trên ngăn dán nhãn “món gì đó”.
Khi đựng số 7, hộp thành “hộp số”. Khi đựng chữ z, hộp thành “hộp chữ”.
Chiếc hộp không đổi, chỉ có nhãn ngăn là được điền lúc dùng.

### Sơ đồ

```
   type Hop[T]:          Hop[int]              Hop[str]
     gia_tri: T      ┌─────────────┐       ┌─────────────┐
                     │ gia_tri: 7  │       │ gia_tri: "z"│
                     └─────────────┘       └─────────────┘
```

### Mã ViScript

```vis
type Hop[T]:                  # kiểu bản ghi Hop, một ngăn kiểu T
    gia_tri: T                # ngăn tên gia_tri, chứa kiểu T chưa chốt

fn lay[T](h: Hop[T]) -> T:    # lấy ruột: nhận Hop[T], trả về T
    h.gia_tri                 # đọc ngăn bằng dấu chấm

let a: Hop[int] = {gia_tri: 7}      # chốt T = int
let b: Hop[str] = {gia_tri: "z"}    # chốt T = str
print(lay(a))                        # in: 7
print(lay(b))                        # in: z
```

**Bản ghi** (*record*, đọc là “ri-cốt”) là hộp có nhiều ngăn, mỗi ngăn có tên.
`{gia_tri: 7}` là cách viết nhanh một bản ghi.
`Hop[int]` đọc là “hộp Hop mà ruột là số nguyên”.

**Tự kiểm tra:** `Hop[int]` và `Hop[str]` khác nhau ở chỗ nào?

## 4. Trong thân hàm, `T` chưa chốt

### Ẩn dụ đời thường

Bạn viết đơn xin việc nhưng chưa biết mình sẽ nộp cho công ty nào.
Trên đơn, dòng “Họ tên” vẫn để trống. Bạn không được tự điền một cái tên bất kỳ rồi coi đó là thật.
Trong thân hàm generic, thầy chấm cũng đứng ở tình trạng “chưa biết `T` là gì”.

### Sơ đồ

```
   lúc viết thân hàm          lúc gọi hàm
   ┌──────────────────┐      ┌──────────────────┐
   │ T = ?            │      │ cong(1, 2)       │
   │ a + b            │ ───> │ T = int          │
   │ (chưa biết kiểu) │      │ 1 + 2 = 3        │
   └──────────────────┘      └──────────────────┘
```

### Mã ViScript

```vis
fn cong[T](a: T, b: T) -> T:   # cộng hai thứ cùng kiểu T
    a + b                       # cộng số thì được; nối chữ cũng có thể

print(cong(1, 2))               # gọi với số -> in: 3
```

Nếu `T = int`, phép `+` là cộng số.
Nếu `T = str`, phép `+` trong ViScript là nối chữ.
Thầy chấm đọc thân hàm chưa biết lần gọi đầu là số hay chữ, nên không được tự giả định.

**Tự kiểm tra:** Khi thầy đọc thân `cong[T]`, `T` đã là `int` chưa? Vì sao thầy không dám chắc `a + b` là cộng số?

## 5. “Xoá kiểu” `erase_gen` là gì?

### Ẩn dụ đời thường

Bạn có một công thức viết bằng bút chì, trong đó chữ “T” là ký hiệu cho “nguyên liệu gì đó”.
Một người phụ trách lấy cục tẩy, xoá hết chữ “T”, rồi dán lên đó tờ giấy ghi “chưa biết”.
Công thức vẫn đọc được, nhưng thông tin về nguyên liệu đã mất.

### Sơ đồ

```
   trước khi xoá:                 sau khi xoá:
   a: T, b: T  ->  T      ──>     a: {error}, b: {error}  ->  {error}
        │                              │
        └─ còn nhớ T là gì             └─ mất hết manh mối
```

### Bảng đối chiếu

| Đời thường | Trong mã |
|---|---|
| Cục tẩy xoá chữ `T` | Hàm `erase_gen` thay `T` bằng `{error}` |
| Tờ giấy “chưa biết” dán lên | Nhãn `{error}` xuất hiện trong thân hàm |
| Công thức mất thông tin nguyên liệu | Thầy mất manh mối để kiểm phép toán trên `T` |

### Mã ViScript

```vis
fn cong[T](a: T, b: T) -> T:   # thân hàm nhìn thấy T
    a + b                       # trước lát E: erase_gen đã đổi T thành {error}
```

Trong mã thật, `erase_gen` nằm ở `crates/vis-types/src/tyck/mod.rs:108`.
Tên đọc là “i-rê-xơ-gien”, nghĩa là “xoá generic”.
Khi được gọi, nó thay mọi `T` trong thân bằng nhãn `{error}`. Trước lát E (lát việc cuối của Đợt 2), nó được gọi trong thân hàm generic; lát E bỏ các chỗ gọi đó và giữ lại `T`.

Vì sao lại xoá? Trình biên dịch cũ chưa giữ được chữ `T` trong thân hàm.
Xoá thành `{error}` rồi dựa vào **wildcard** (*đọc là “oai-cắc”, nghĩa là dấu sao cho qua hết*) để chương trình vẫn chạy.
Cách này cứu nhiều chương trình, nhưng che mất thông tin.

**Tự kiểm tra:** `erase_gen` xoá chữ `T` khỏi chương trình đang chạy, hay chỉ xoá trong đầu thầy chấm?

## 6. Hậu quả: mất “căn cước” của bản ghi

### Ẩn dụ đời thường

Một hộp quà được gửi đi nhưng nhãn tên người nhận bị bong mất.
Người shipper (đọc là “xíp-pơ”, nghĩa là người giao hàng) vẫn thấy hộp, vẫn biết hộp có đồ, nhưng không biết giao cho ai.
Máy tính cũng vậy: mất tên kiểu thật thì không biết gọi đúng hàm cho hộp đó.

### Sơ đồ

```
   type Hop[T]  +  trait Hien (khuôn hành vi, có hàm hien)
        │
        v
   let g = tao_genbin(3)        g là Hop[int], có số 4
        │
        ├─ in tĩnh:  Hop(v: 4)        đúng
        └─ ép dyn Hien: g.hien()      cần biết tên kiểu thật
                                        │
                                        └─ trước lát E: mất tên -> VS0501
```

### Mã ViScript

```vis
trait Hien:                       # khuôn hành vi: ai có hàm hien() thì in được
    fn hien(self) -> str
type Hop[T]:                      # hộp một ngăn kiểu T
    v: T
impl Hien for Hop[int]:           # Hop[int] có sẵn hàm hien để in
    fn hien(self) -> str:
        "Hop {self.v}"

fn tao_genbin[T](x: T) -> Hop[T]: # nhận T, trả hộp chứa T
    return {v: x + 1}             # phép cộng chạm T

fn main():
    let g = tao_genbin(3)         # hộp Hop[int], bên trong là 4
    print(g)                      # in tĩnh: Hop(v: 4) -> đúng
    let d: dyn Hien = g           # ép sang dạng động
    print(d.hien())               # trước lát E: chết VS0501, mã thoát 101
```

**Trait** đọc là “trây”, nghĩa là khuôn hành vi: kiểu nào muốn được coi là `Hien` thì phải có hàm `hien()`.
`dyn Hien` đọc là “đai-n”, nghĩa là “chỉ biết hành vi, không cần biết kiểu thật lúc viết code”.
Nhưng tới lúc chạy, máy vẫn cần **id bản ghi** (*record id*, đọc là “ri-cốt ai-đi”), tức tên kiểu thật của hộp, để tìm đúng hàm `hien`.

Phép `x + 1` chạm `T` đã bị xoá thành `{error}`, nên thầy mất dấu vết để ghi id.
Hậu quả trước lát E: bản động dừng bằng `VS0501` (lỗi lúc chạy), mã thoát `101`.
Đó là nợ kiến trúc **#224**, không phải lỗi của người viết chương trình.

Lát E của Đợt 2 (ST-515f/h/i) sửa bằng cách **giữ lại chữ `T`** thay vì xoá.
Trong repo hiện tại, ca này đã chạy đúng ở cả hai engine (đọc là “en-jin”, nghĩa là bộ máy chạy): test đổi tên thành `ret_gen_binop_dyn_chay`, kỳ vọng `Hop 4` cho bản động và `Hop(v: 4)` cho bản tĩnh.

**Tự kiểm tra:** Thiếu thông tin gì khiến bản động không gọi được hàm `hien()`?

## 7. Ca `let y: T` bị chối `VS0303`

### Ẩn dụ đời thường

Bạn dán nhãn “họ tên người nhận: ______” lên một chiếc hộp mới, rồi gửi đi luôn.
Người gửi hàng lắc đầu: “Chỗ trống này chưa điền, tôi không nhận.”
Trong thân hàm generic, `T` cũng còn là chỗ trống, nên không được dùng làm nhãn cho hộp mới.

### Sơ đồ

```
   fn f[T](v: T) -> int:
       let y: T = v      <-- T chưa chốt, không được làm nhãn hộp
            │
            └─ bị chối VS0303
```

### Mã ViScript

```vis
fn f[T](v: T) -> int:    # hàm generic, T chưa chốt
    let y: T = v         # sai: dùng T làm nhãn kiểu cho hộp mới
    1                    # (không chạy tới)

fn main():
    print(f(3))          # gọi thử với 3
```

Ca này bị chối bằng `VS0303`.
Lý do: trong thân hàm generic, `T` chưa được chốt, nên không được đem ra làm nhãn kiểu cho một biến mới.
Tạm hiểu: “đừng đặt hộp có nhãn chữ trống bên trong ruột hàm”.

**Tự kiểm tra:** Vì sao `let y: T = v` bị chối, trong khi `fn f[T](v: T)` thì hợp lệ?

## 8. Vì sao không giữ `T` ngay từ đầu?

### Ẩn dụ đời thường

Bạn muốn thay ổ khoá cửa chính. Nếu thay luôn cả ổ cửa sau, cửa sổ, cửa ban công trong cùng một buổi, mà chìa mới chưa thử, bạn sẽ không biết cửa nào hỏng nếu có sự cố.
Sửa từng ổ, thử từng ổ, là cách an toàn.

### Sơ đồ

```
   giữ T  ->  phép toán trên T phải có luật riêng
          ->  pattern (mẫu so khớp) chạm T phải có luật riêng
          ->  kiểm "đã xét hết trường hợp" phải học T
          ->  nhiều chương trình mẫu có thể từ xanh sang đỏ
```

### Bảng đối chiếu

| Việc phải sửa | Vì sao |
|---|---|
| Phép toán trên `T` | `+` với `T` chưa biết là cộng số hay nối chữ |
| Pattern chạm `T` | Mẫu so khớp cần biết `T` có những dạng nào |
| Kiểm “đã xét hết” | `match` cần biết đã phủ hết các trường hợp chưa |
| Đo lại corpus (kho mẫu, học ở Bài 06) | 549 chương trình mẫu có thể đổi kết quả |

Vì thế Đợt 2 làm lát E sau cùng, và làm tối thiểu.
Bài 06 sẽ đo kỹ việc “đổi một chỗ có thể làm nhiều chương trình từ xanh sang đỏ” nguy hiểm thế nào.

**Tự kiểm tra:** Vì sao không thể vừa giữ `T` vừa gỡ wildcard trong cùng một lần sửa?

## Hay bị hiểu nhầm

1. **“`T` là một kiểu cụ thể như `int`.”** Sai. `T` là tên tạm. Nó chỉ thành `int` hay `str` khi có lời gọi thật.
2. **“`erase_gen` xoá kiểu khỏi chương trình đang chạy.”** Sai. Nó chỉ xoá trong đầu thầy chấm. Giá trị thật như số `3` vẫn còn nguyên khi chạy.
3. **“Thân hàm generic bị xoá kiểu thì mọi phép toán đều sai.”** Sai. Chỉ phép toán chạm đúng `T` bị mất thông tin. Phép toán trên kiểu cụ thể như `1 + 2` vẫn được cứu.

## Nhớ nhanh 3 ý

```
┌─ NHỚ NHANH 3 Ý ──────────────────────────────────────────
│ 1. Generic là khuôn dùng chung; T là tên tạm cho kiểu, chốt ở lời gọi.
│ 2. Trong thân hàm, T chưa biết nên thầy không được đoán.
│ 3. erase_gen xoá T thành {error}; mất tên kiểu gây VS0501 khi ép dyn.
└──────────────────────────────────────────────────────────
```

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Trong `fn giu[T](x: T) -> T`, chữ `T` xuất hiện mấy lần? `T` có phải là số không?

**Câu 2.** Vì sao thầy chấm không dám chắc `a + b` trong thân `fn cong[T](a: T, b: T) -> T` là cộng số?

**Câu 3.** Ca `tao_genbin` in tĩnh đúng nhưng ép sang `dyn` lại chết `VS0501` (trước lát E). Thiếu thông tin gì khiến máy chết?

### Đáp án

**Đáp án 1.** Ba lần: trong `[T]`, trong `(x: T)`, và trong `-> T`. Không, `T` là tên tạm cho một kiểu chưa chốt.

**Đáp án 2.** Vì `T` chưa chốt là `int` hay `str`. Cộng số và nối chữ là hai hành động khác nhau, thầy không được đoán thay người viết.

**Đáp án 3.** Thiếu id bản ghi, tức tên kiểu thật của hộp. Phép `x + 1` chạm `T` đã bị xoá, nên thầy không ghi được id để máy gọi đúng hàm in. Lát E giữ lại `T` để vá chỗ này.

## Phần này dùng ở đâu trong dự án ViScript thật

- `test/sem/generic/danh-tinh-hai-kieu.vis` — hàm `giu[T]` ở đầu bài, in `1` rồi `a`.
- `test/sem/generic/cong-int.vis` — hàm `cong[T]` cộng hai thứ, gọi với số và in `3`.
- `test/sem/generic/gen-trong-ham.vis` — kiểu `Hop[T]` và hàm `lay[T]` lấy trường ra.
- `crates/vis-types/src/tyck/mod.rs:108` — hàm `erase_gen`, định nghĩa việc xoá `T` thành `{error}`.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs:162` — `ret_gen_binop_dyn_chay`, ca neo hành vi sau lát E.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs:176` — `ret_let_t_vs0303`, ca `let y: T` bị chối.

Hiểu `T` và việc xoá kiểu rồi, bài sau gặp một ô trống nhẹ nhàng hơn nhiều: ô `Ok` bị bỏ trống khi dùng `Err`.
