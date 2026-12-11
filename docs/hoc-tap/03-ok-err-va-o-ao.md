# 03 — `Result` / `Ok` / `Err` và “ô ảo” của constructor

**Mục tiêu của bài này (1 dòng):** Hiểu vì sao `Err("e")` để trống ô `Ok` mà vẫn đúng kiểu, và “cổng kiểu-cuối” dùng để làm gì.

## Câu hỏi mở đầu

Bạn nộp đơn xin nghỉ học.

Trên đơn có hai ô, chọn đúng một trong hai:

- Ô A: “Em ốm, có giấy khám bệnh kèm theo.”
- Ô B: “Gia đình có việc.”

Bạn chỉ tích **một** ô. Ô còn lại để trống.

Đó không phải thiếu sót. Đó là cách điền đúng: chọn một, trống một.

Tự kiểm tra: Chọn ô A rồi để trống ô B có phải là điền thiếu không?

## `Result`, `Ok`, `Err` là gì?

`Result` trong ViScript cũng có hai ô như vậy.

Ô thành công gọi là `Ok`. Ô thất bại gọi là `Err`.

Mỗi lần chỉ mang theo một ô thật. Ô kia là **ô ảo**.

*Ô ảo*, tiếng Anh là *phantom slot*, đọc là “phan-tom slót”. Tức là “trên giấy có ghi tên ô, nhưng không có giá trị thật”.

**`Result[int, str]`** đọc là: “Một kết quả có hai khả năng. Thành công thì mang số nguyên `int`. Thất bại thì mang chữ `str` báo lỗi.”

- `Ok(1)` — tích ô thành công, mang số `1`.
- `Err("hỏng")` — tích ô thất bại, mang chữ `"hỏng"`.

Hai tên `Ok` và `Err` gọi là **constructor**. Đọc là “côn-strắc-tơ”, tức là “cách tạo ra một giá trị”.

Mỗi constructor chỉ điền một ô của `Result`.

```text
Đơn xin nghỉ học              Result[int, str]
---------------------------   -----------------------------
[X] Em ốm...                 [X] Ok(1)        <- mang số 1
[ ] Gia đình có việc          [ ] Err          <- ô ảo, trống
```

Tự kiểm tra: `Err("hỏng")` tích ô nào, mang theo thứ gì?

## Xem kết quả bằng `match`

Ví dụ thật trong repo:

```vis
fn f() -> Result[int, str]:   # hàm f trả kết quả: Ok mang int, Err mang str
    Ok(1)                     # tích ô Ok, mang số 1

match f():                    # xem hàm trả ô nào rồi rẽ nhánh
    Ok(v): print(v)           # nếu là Ok thì v là số bên trong, in ra
    Err(e): print(e)          # nếu là Err thì e là chữ báo lỗi, in ra
```

Chú thích thêm:

- `match` là lệnh rẽ nhánh theo dạng của giá trị. Nó giống `if` nhưng chia theo “ô nào được tích”.
- `Ok(v)` trong mẫu gọi là **pattern**, tức là “mẫu để so”. Nếu trúng ô `Ok`, lấy ruột ra đặt tên là `v`.
- Kết quả chạy đoạn trên là in `1`.

Đổi một chữ là ra ca thất bại:

```vis
fn f() -> Result[int, str]:   # cùng một kiểu trả như trên
    Err("hỏng")               # tích ô Err, mang chữ hỏng
match f():                    # lại rẽ theo ô được tích
    Ok(v): print(v)           # nhánh này không đi qua lần này
    Err(e): print(e)          # nhánh này đi qua, in: hỏng
```

Tự kiểm tra: `match f()` ở ví dụ thứ hai đi vào nhánh nào, và in ra chữ gì?

## Vì sao `Err("e")` để trống ô `Ok` mà vẫn đúng?

Nhìn một mình `Err("e")`, thầy chấm chỉ thấy ô lỗi là `str`.

Ô `Ok` trống trơn. Thầy dán nhãn `{error}` nghĩa 2 ở Bài 01 vào ô trống đó: “chưa suy ra được”.

Nhưng ô trống đó có tên sẵn trong kiểu đích.

Khi bạn ghi rõ đích là `Result[int, str]`, thầy điền vào ô ảo là `int`. Không có gì mâu thuẫn cả.

```vis
fn main():
    let r: Result[int, str] = Err("e")   # đích ghi rõ: Ok là int, Err là str
    print(r)                              # in: Err(e)
    let xs: list[Result[int, str]] = [r] # bỏ r vào danh sách cùng kiểu đích
    print(xs)                             # in: [Err(e)]
```

Ý chính cần nhớ, chỉ 4 ý:

1. `Err("e")` một mình là “thiếu ô `Ok`”.
2. Ô thiếu đó là ô ảo, chờ đích điền tên giúp.
3. Đích ghi `Result[int, str]` điền ô ảo là `int`.
4. Nên đoạn trên đúng, không phải lỗi.

Trong mã thật, hiện tượng này gọi là hợp nhất ô ảo theo constructor.

Tức là hai nhánh `if`, một bên `Ok`, một bên `Err`, vẫn hợp thành một `Result[int, str]` chung.

```text
Một mình Err("e")               Đích Result[int, str]
+-------------------+           +---------------------------+
| Ô Err: "e" (thật) |           | Ô Err: str   <- khớp "e"   |
| Ô Ok:  ??? (ảo)   |  điền --->| Ô Ok:  int   <- đích điền  |
+-------------------+           +---------------------------+
```

Tự kiểm tra: Ai điền tên `int` cho ô `Ok` đang trống của `Err("e")`?

## Khi nào ô ảo lại thành lỗi thật?

Ô ảo chỉ vô tội khi đích nói rõ tên của nó.

Nếu nơi chứa không nói gì, thầy không có chỗ điền tên cho ô ảo. Lúc đó ô ảo thành “chưa suy ra được” thật.

Nhưng còn một trường hợp khác nữa. Ruột thật đã rõ, mà lại rõ… sai kiểu.

```vis
fn main():
    let h = fn(x): Ok(x)                    # hàm chưa ghi kiểu, ruột chưa rõ kiểu
    let v: list[Result[int, str]] = [h("s")] # h("s") mang chữ, nhưng ô Ok cần int
    print(v)                                 # bị thầy chặn VS0412, không in lặng
```

Chú thích từng dòng:

- `h("s")` tạo ra một `Ok` mang chữ `s`.
- Đích cần `Ok` mang số `int`.
- Chữ `s` và số `int` mâu thuẫn thật.
- Thầy báo `VS0412` ở cổng, thay vì in lặng chữ `s`.

Khác biệt cốt lõi nằm ở đây:

- `Err("e")` vào đích rõ nghĩa: ô ảo được điền tên, không mâu thuẫn, cho qua.
- `h("s")` vào đích cần số: ruột thật là chữ, mâu thuẫn, bị chặn.

```text
Đời thường                       Trường hợp trong mã
------------------------------   -------------------------------------
Ô trống nhưng có người ghi giúp  Err("e") + đích Result[int, str] -> qua
Có chữ thật nhưng ghi sai ô      h("s") + đích cần int -> chặn VS0412
```

Tự kiểm tra: Vì sao `h("s")` bị chặn, còn `Err("e")` được tha?

## Cổng kiểu-cuối giải quyết gì?

**Cổng kiểu-cuối**, tiếng Anh là *final type gate*, đọc là “phai-nồ tai gết”.

Tức là “chốt chặn cuối cùng trước khi một giá trị được ép vào một biên có ghi kiểu rõ ràng”.

Biên ở đây là chỗ ghi như `let xs: list[...] = ...`.

Cổng này hỏi ba câu:

1. Kiểu nguồn còn chứa `{error}` lồng bên trong không?
2. `{error}` đó có nguồn gốc từ generic không? Đây là chuyện ở Bài 02.
3. `{error}` đó có sinh từ danh sách rỗng không?

Danh sách rỗng như `[]` cũng có ô ảo: chưa biết phần tử là số hay chữ. Đó là ô ảo thứ hai, cũng chờ đích điền tên.

Nếu cả ba câu trả lời là:

- Còn `{error}` lồng.
- Không phải từ generic.
- Không phải từ rỗng.
- Đích cũng không tự gánh `{error}`.

thì cổng chặn bằng `VS0412`.

Cổng gợi ý: “hãy chú thích kiểu tường minh tại điểm khai báo”. *Tường minh* tức là “ghi rõ ra, không để thầy tự đoán”.

Nói đời thường: cổng kiểu-cuối là bác bảo vệ ở cửa cuối.

Khách có giấy mời ghi rõ tên ô ảo thì qua. Khách không giấy mời mà còn mang ô trống không rõ nguồn gốc thì bị giữ lại.

Tự kiểm tra: Cổng kiểu-cuối hỏi mấy câu? Ba câu đó là những câu nào?

## Ví dụ hai nhánh hợp lại

```vis
fn f(b: bool) -> list[Result[int, str]]:  # trả danh sách kết quả
    if b:                                  # nếu b đúng:
        [Err("x")]                         #   một Err, ô Ok ảo chờ int
    else:                                  # còn không:
        [Ok(1)]                            #   một Ok, ô Err ảo chờ str
fn main():
    print(f(true))                         # in: [Err(x)]
    print(f(false))                        # in: [Ok(1)]
```

Hai nhánh đều có ô ảo.

Nhưng kiểu trả của hàm đã ghi rõ `Result[int, str]`. Mỗi nhánh điền tên cho ô ảo của nhánh kia.

Cổng kiểu-cuối cho qua. Đó là lý do ca này trong repo chạy đúng ở cả hai nhánh.

Trường hợp bị chặn đối chiếu:

```vis
fn main():
    let h = fn(x): Ok(x)                          # chưa ghi kiểu
    let v: list[Result[int, str]] = [Ok(1), h("s")] # một phần tử sạch, một phần tử bẩn
    print(v)                                       # vẫn bị chặn VS0412
```

Một phần tử bẩn là đủ. Phần tử sạch kề bên không cứu được phần tử bẩn.

Cổng kiểm từng phần tử. Không kiểm trung bình.

```text
[ Ok(1) , h("s") ]
    sạch     bẩn thật (chữ trong chỗ cần số)
      \       /
       \     /
        Kết quả: cả dòng bị chặn VS0412
  Phần tử sạch không cứu được phần tử bẩn
```

Tự kiểm tra: Danh sách có một phần tử sạch và một phần tử bẩn. Cổng cho qua hay chặn?

## Hay bị hiểu nhầm

1. **“`Err("e")` thiếu ô `Ok` nên là lỗi.”** Sai. Ô `Ok` của `Err` là ô ảo. Đích `Result[int, str]` điền tên `int` cho ô đó.
2. **“Cứ có ô ảo là cho qua hết.”** Sai. Cho qua chỉ khi đích điền được tên và không có mâu thuẫn thật như `h("s")` ở trên.
3. **“Cổng kiểu-cuối là luật mới phát minh thêm.”** Sai một nửa. Cổng đã có từ Đợt 1. Đợt 2 chỉ học thêm cách đọc ô ảo lồng sâu hơn, như `await` lồng ở Bài 04.

## Nhớ nhanh 3 ý

> 1. `Ok` / `Err` chỉ tích một ô. Ô kia là ô ảo chờ đích điền tên.
> 2. Đích rõ nghĩa thì ô ảo vô tội. Ruột thật sai kiểu thì bị chặn.
> 3. Cổng kiểu-cuối kiểm từng phần tử, chặn bằng `VS0412` khi còn bẩn thật.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** `let r: Result[int, str] = Err("e")` có đúng không? Ô ảo nào được điền tên là gì?

**Câu 2.** Vì sao `[Ok(1), h("s")]` vào `list[Result[int, str]]` vẫn bị `VS0412` dù `Ok(1)` là sạch?

**Câu 3.** Danh sách rỗng `[]` vào `list[int]` có ô ảo không? Đích điền tên gì cho ô đó?

### Đáp án

**Đáp án 1.** Đúng. Ô `Ok` đang trống được đích điền là `int`, ô `Err` thật mang chữ `"e"` đã khớp `str`.

**Đáp án 2.** Vì cổng kiểm từng phần tử. Phần tử `h("s")` mang chữ thật trong ô cần số, nên mâu thuẫn thật, không phải ô ảo vô tội.

**Đáp án 3.** Có. Phần tử của `[]` chưa biết là kiểu gì. Đích `list[int]` điền tên là `int`, nên danh sách rỗng vẫn đúng.

## Phần này dùng ở đâu trong dự án ViScript thật

- `test/sem/result/ok.vis` và `test/sem/result/err.vis` — hai hàm `f` trả `Ok(1)` và `Err("hỏng")`.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs`, hàm `ret_if_list_err_ok` và `ret_mixed_branches_ok` — hai nhánh `Err` / `Ok` hợp lại qua `if`, `match`, `let`.
- Cùng tệp, hàm `ret_undet_elements_rejected` — các ca `h("s")` bị chặn `VS0412` ở list, map và bản ghi.
- `crates/vis-types/src/tyck/hop.rs`, hàm `kiem_kieu_cuoi` — định nghĩa cổng kiểu-cuối.

Ô ảo đã thông. Bài sau gặp một kiểu ô ảo khác: ô chờ kết quả của một việc chưa xong, tên là `await` và `spawn`.
