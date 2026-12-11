# 02 — Hàm generic `fn cong[T]`, chữ `T` chưa biết, và chuyện “xoá kiểu”

**Mục tiêu của bài này (1 dòng):** Hiểu vì sao trong thân hàm generic, `T` chưa biết là `int` hay `str`, và việc “xoá kiểu” `erase_gen` gây hậu quả gì.

## Mở đầu bằng ví dụ đời thường

Bạn có một cái hộp dùng chung. Hộp này đựng được cả bút lẫn thước. Trên hộp ghi chữ “đồ bên trong: **T**”. Chữ `T` không phải bút, cũng không phải thước. `T` chỉ là cái tên tạm cho “thứ gì đó, lát nữa sẽ biết”.

Hàm generic cũng y hệt cái hộp đó. **Generic** (đọc là “gê-nê-ríc”) nghĩa là “dùng chung cho nhiều kiểu”. Chữ `T` là một **biến kiểu** (*type variable*): biến nhưng chứa kiểu, chứ không chứa số hay chữ.

## Hàm generic là gì?

Hãy nhìn hàm đổi chỗ hai món đồ.

```vis
fn giu[T](x: T) -> T:    # hàm giữ nguyên: lấy thứ kiểu T, trả lại đúng kiểu T
    x                    # trả lại chính x, không cộng trừ gì cả

print(giu(1))            # gọi với số 1 -> T lúc này là int, in: 1
print(giu("a"))          # gọi với chữ "a" -> T lúc này là str, in: a
```

Chú thích từng dòng:

- Dòng 1: `fn giu[T](x: T) -> T:` `[T]` đặt tên biến kiểu là `T` cho hàm này. Tham số `x` ghi kiểu `T`. Mũi tên `-> T` ghi trả về cũng kiểu `T`.
- Dòng 2: `x` — trả lại thứ vừa nhận. Dù `T` là số hay chữ, trả lại chính nó đều đúng.
- Hai dòng gọi cuối: lần đầu `T` được thay bằng `int`, lần hai `T` được thay bằng `str`. Việc thay này gọi là **khớp kiểu tại chỗ gọi** (*instantiation* — đọc là “in-stan-shi-ây-sần”): tới lúc gọi thật mới chốt `T` là kiểu gì.

Trong repo, ví dụ thật là `test/sem/generic/danh-tinh-hai-kieu.vis` với đúng hàm `giu[T]` trên, in ra `1` rồi `a`.

Một ví dụ khác dùng hộp có nhãn:

```vis
type Hop[T]:             # kiểu bản ghi Hop chứa một thứ kiểu T
    gia_tri: T           # trường gia_tri mang kiểu T chưa chốt

fn lay[T](h: Hop[T]) -> T:   # lấy trường ra: nhận Hop[T], trả về T
    h.gia_tri               # trường tên là gia_tri, lấy bằng dấu chấm

let a: Hop[int] = {gia_tri: 7}    # chốt T = int, hộp chứa số 7
let b: Hop[str] = {gia_tri: "z"}  # chốt T = str, hộp chứa chữ z
print(lay(a))              # in 7
print(lay(b))              # in z
```

**Bản ghi** (*record*) là một hộp có nhiều ngăn có tên. `{gia_tri: 7}` là cách viết nhanh một bản ghi. Ở đây `Hop[int]` đọc là “hộp Hop mà ruột là số”.

## Vì sao trong thân hàm, `T` chưa biết là int hay str?

Thân hàm là phần ruột bên trong hàm. Khi thầy chấm đọc thân hàm, học sinh chưa tới lớp gọi hàm. Thầy chưa biết lần gọi đầu tiên là số hay chữ.

`T` lúc đó giống chữ trống trên đơn xin việc: “họ tên: ____”. Chưa điền thì chưa biết người đó tên gì.

Hệ quả thực tế:

```vis
fn cong[T](a: T, b: T) -> T:   # cộng hai thứ kiểu T
    a + b                       # cộng số thì được, cộng chữ thì... chưa chắc

print(cong(1, 2))               # gọi với số -> in 3, chuyện này đúng
```

Nếu `T = int`, phép `+` là cộng số. Nếu `T = str`, phép `+` trong ViScript nối chữ. Thầy chấm ở thân hàm không được giả định. Thầy chỉ biết “hai thứ cùng một kiểu `T`”.

Vì thế có phép toán thầy cho qua ngay, và có phép toán thầy không dám chắc.

## Chuyện “xoá kiểu” (`erase_gen`) là gì?

Trong mã thật của trình biên dịch, có một hàm tên là `erase_gen`. Tên này đọc là “xoá generic”. Hàm đó làm đúng một việc: thay mọi chữ `T` trong thân bằng nhãn `{error}` của Bài 01.

Nói đời thường: thầy chấm đọc tới thân hàm generic thì lấy bút xoá và viết lên mọi chữ `T` hai chữ “chưa biết”.

Vì sao lại xoá? Lý do lịch sử rất thực tế: trình biên dịch cũ chưa giữ được chữ `T` trong thân hàm. Xoá thành `{error}` rồi dựa vào wildcard: wildcard nghĩa là “thôi, cho qua mọi kiểu”. Cụm này gọi là **wildcard** (*dấu sao cho qua hết*).

Xoá kiểu giúp nhiều chương trình chạy được, nhưng cũng che mất thông tin. Giống việc xoá tên trên đơn rồi đoán đại.

## Hậu quả: in lặng sai kiểu

Ca nguy hiểm nhất Đợt 2 nằm ở đây. Hãy nhìn hàm tạo hộp từ phép cộng.

```vis
type Hop[T]:              # hộp một ngăn, kiểu ruột là T
    v: T                  # ngăn tên là v

fn tao_genbin[T](x: T) -> Hop[T]:   # nhận T, trả hộp chứa T
    return {v: x + 1}               # nhét (x cộng 1) vào hộp

fn main():
    let g = tao_genbin(3)   # gọi với số 3 -> hộp số, tĩnh thì in bằng 4
    print(g)                # bản tĩnh in: {v: 4} -> đúng
    let d: dyn Hien = g     # ép sang dạng động (xem giải thích ngay dưới)
    print(d.hien())         # gọi hàm in qua khuôn hành vi — chỗ này sẽ chết
```

Đoạn trên chạy tĩnh thì đúng. Nhưng nếu sau đó ép hộp này thành dạng động (*dyn* — dạng “chỉ biết hành vi qua trait”), máy cần biết tên kiểu thật của hộp để gọi đúng hàm in. Tên thật đó gọi là **id bản ghi** (nhãn nhận dạng kiểu). Ở đây *trait* là khuôn hành vi: kiểu `dyn Hien` buộc hộp phải có sẵn các hàm trong khuôn `Hien` (ví dụ hàm `hien()` dùng để in hộp), và máy phải biết đúng kiểu thật của hộp mới tìm được hàm đó.

Phép cộng `x + 1` chạm `T` đã bị xoá thành `{error}`. Thầy mất dấu vết để ghi id. Hậu quả trong repo thật:

- Bản động bị dừng giữa chừng bằng mã `VS0501` (lỗi lúc chạy).
- Mã thoát là `101` (máy chết giữa chừng).
- Trong khi bản tĩnh cùng thân lại in đúng `{v: 4}`.

Đó không phải lỗi của người viết chương trình. Đó là nợ kiến trúc, ghi trong sổ là **#224**. Đợt 2 lát E sẽ sửa bằng cách **giữ lại chữ `T`** thay vì xoá thành `{error}`.

Một ca khác bị chặn ngay từ đầu:

```vis
fn f[T](v: T) -> int:    # hàm generic trả số nguyên
    let y: T = v         # tạo hộp y ghi kiểu T, chứa v
    1                    # trả 1 cho vui
fn main():
    print(f(3))          # gọi thử với 3
```

Ca trên bị thầy chấm chối bằng mã `VS0303`. Lý do: hộp ghi kiểu `T` trong thân generic chưa được phép, vì `T` còn chưa chốt. Tạm hiểu: “đừng đặt hộp ghi chữ trống trong ruột hàm”.

## Vì sao không xoá hết là xong ngay?

Giữ lại `T` nghe dễ, nhưng có cái giá. Nhiều chỗ trong trình biên dịch đang quen đọc nhãn `{error}` như “cho qua hết”.

Nếu đột nhiên giữ `T`:

- Phép toán trên `T` phải có luật riêng.
- Pattern (mẫu) chạm `T` phải có luật riêng.
- Kiểm tra “đã xét hết mọi trường hợp” cũng phải học `T`.

Đổi một chỗ có thể làm nhiều chương trình mẫu từ xanh sang đỏ (Bài 06 sẽ đo kỹ). Vì thế Đợt 2 làm lát E sau cùng, và làm tối thiểu.

## Hay bị hiểu nhầm

1. **“`T` là một kiểu cụ thể như `int`.”** Sai. `T` là tên tạm. `T` chỉ thành `int` hay `str` khi có chỗ gọi thật.
2. **“Xoá kiểu `erase_gen` là xoá khỏi chương trình đang chạy.”** Sai. Xoá chỉ xảy ra trong đầu thầy chấm. Giá trị thật như số `3` vẫn còn nguyên khi chạy.
3. **“Thân hàm generic bị xoá thì mọi phép toán đều sai.”** Sai. Chỉ phép toán chạm đúng `T` bị mất thông tin. Phép toán trên kiểu cụ thể như `1 + 2` vẫn được cứu.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Trong `fn giu[T](x: T) -> T`, chữ `T` xuất hiện mấy lần? `T` có phải là số không?

**Câu 2.** Vì sao thầy chấm không dám chắc `a + b` trong thân `fn cong[T](a: T, b: T) -> T` là cộng số?

**Câu 3.** Ca `tao_genbin` in tĩnh đúng `{v: 4}` nhưng ép sang `dyn` lại chết `VS0501`. Thiếu thông tin gì khiến máy chết?

### Đáp án

**Đáp án 1.** Ba lần: trong `[T]`, trong `(x: T)`, trong `-> T`. Không, `T` là tên tạm cho một kiểu chưa chốt.

**Đáp án 2.** Vì `T` chưa chốt là `int` hay `str`. Cộng số và nối chữ là hai hành động khác nhau, thầy không được đoán thay.

**Đáp án 3.** Thiếu id bản ghi (tên kiểu thật của hộp). Phép `x + 1` chạm `T` đã bị xoá, nên thầy không ghi được id để máy gọi đúng hàm in.

## Phần này dùng ở đâu trong dự án ViScript thật

- `test/sem/generic/danh-tinh-hai-kieu.vis` — hàm `giu[T]` ở đầu bài, in `1` rồi `a`.
- `test/sem/generic/cong-int.vis` — hàm `cong[T]` cộng hai thứ, gọi với số in `3`.
- `test/sem/generic/gen-trong-ham.vis` — kiểu `Hop[T]` và hàm `lay[T]` lấy trường ra.
- `crates/vis-types/src/tyck/mod.rs` — hàm `erase_gen` định nghĩa việc xoá `T` thành `{error}`.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs`, hàm `ret_gen_binop_giu_trap` và `ret_let_t_vs0303` — hai ca neo hành vi của bài này: chết `VS0501` khi ép `dyn`, và bị chối `VS0303` khi ghi `let y: T`.

Hiểu `T` và việc xoá kiểu rồi, bài sau gặp một ô trống nhẹ nhàng hơn nhiều: ô `Ok` bị bỏ trống khi dùng `Err`. Đó là Bài 03.
