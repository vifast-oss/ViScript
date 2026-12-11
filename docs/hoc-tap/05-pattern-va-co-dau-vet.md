# 05 — Pattern `Ok(x)`, cờ “dấu vết” `pat_err_sym`, và bí danh `let y = x`

**Mục tiêu của bài này (1 dòng):** Hiểu vì sao lấy ruột ra bằng mẫu `Ok(x)` cần một “nhãn dán lên biến”, để thầy chấm nhớ nguồn gốc `{error}` của biến đó.

## Mở đầu bằng ví dụ đời thường

Bạn mượn một chiếc áo mưa của lớp. Trên áo có dán nhãn nhỏ: “áo của lớp 12A, còn ẩm”.

Bạn khoác áo vào, đi qua sân, rồi đưa áo cho bạn khác mượn tiếp. Nhãn vẫn dính trên áo. Bạn kia nhìn nhãn là biết ngay: “áo này còn ẩm, đừng mặc đi thi.”

Biến trong chương trình cũng vậy. Nếu một biến sinh ra từ chỗ “chưa suy ra được kiểu”, thầy chấm cần dán nhãn lên biến đó. Đi qua bao nhiêu chỗ gán (`let y = x`), nhãn vẫn phải còn, để cửa cuối không quên.

Nhãn dán lên biến đó trong ViScript tên là **`pat_err_sym`**. Đọc từng chữ: `pat` = pattern (mẫu), `err` = error (`{error}`), `sym` = symbol (ký hiệu / biến). Dịch nguyên văn: “cờ báo biến trích `{error}` từ mẫu”.

## Pattern và destructure là gì?

**Pattern** (mẫu) là khuôn để so và lấy ruột. **Destructure** (đọc là “đi-strắc-chơ”) nghĩa là “tháo hộp theo khuôn, lấy ruột ra đặt tên”.

Ví dụ tháo hộp `Result` bằng mẫu `Ok(x)`:

```vis
fn main():
    let h = fn(x): Ok(x)              # hàm chưa chú thích, ruột chưa rõ kiểu
    let Ok(x) = h("s") else e:        # tháo Ok: lấy ruột đặt tên x, lỗi thì vào else
        print(e)                      # nhánh lỗi: in e rồi dừng ngay
        return
    print(x)                          # dùng tự do: in x -> s, chỗ này được phép
```

Chú thích từng dòng:

- Dòng 2: `h` là hàm ẩn danh chưa nói `x` là `int` hay `str`.
- Dòng 3: `let Ok(x) = h("s") else e:` Nếu là `Ok`, lấy ruột đặt tên `x`. Nếu là `Err`, lấy chữ lỗi đặt tên `e` và chạy khối `else`.
- Dòng 6: `print(x)` chỉ in ra màn hình, không ép kiểu. Thầy cho qua, vì in chữ hay in số đều in được.

Chỗ nguy hiểm nằm ở dòng sau khi tháo:

```vis
# tiếp nối ví dụ trên, sau khi đã có x từ Ok(x)
let w: int = x      # ép x vào hộp ghi int: mà x thật là chữ "s"
print(w)            # trước khi vá #242: in lặng s, sai mà không báo
                    # sau khi vá: bị chặn ở cửa bằng VS0412
```

## Vì sao cần dán nhãn lên biến?

`h("s")` gọi hàm chưa chú thích. Ruột `Ok` mang chữ `s`, nhưng thầy chưa suy ra được kiểu đầy đủ của `Result` đó. Khi tháo bằng mẫu `Ok(x)`, biến `x` nhận ruột. Kiểu của `x` lúc này là... `{error}` trần.

Chữ **trần** ở đây nghĩa là: `{error}` đứng một mình, không nằm lồng trong `list[...]` hay `Result[...]`.

Cổng kiểu-cuối ở Bài 03 vốn chỉ chặn `{error}` lồng. Nó tha `{error}` trần, vì nhiều chỗ trần là hợp lệ (như ô ảo đã được lấp). Nên `let w: int = x` lọt qua cổng.

Nhưng `x` không phải trần vô tội. `x` sinh ra từ mẫu tháo một hộp chưa suy. Đó là nguồn gốc khác hẳn ô ảo được đích lấp.

Nếu thầy quên nguồn gốc, chương trình lặng lẽ in chữ `s` trong chỗ ghi rõ là số `int`. Đó là **sai lặng** (*silent wrong*) của nợ **#242**.

## Nhãn `pat_err_sym` dán bằng cách nào?

Hãy xem nhãn như một tờ giấy dính trên áo mưa:

1. **Dán nhãn** — khi tháo mẫu `Ok(x)` / `Some(x)` từ một chủ thể (subject) còn mang `{error}` trần, thầy dán nhãn lên biến mới `x`. Việc dán xảy ra tại lá `Bind` trong mẫu. *Lá* ở đây là chỗ tận cùng của mẫu, nơi đặt tên biến. *Bind* đọc là “buộc tên vào một biến mới”.
2. **Mang theo snapshot** — thầy chụp ảnh môi trường (*snapshot* — ảnh chụp trạng thái các biến lúc đó) để ra khỏi khối `if let` vẫn nhớ nhãn nào còn hiệu lực.
3. **Mở nhãn khi ghi đè** — nếu sau đó có `let x = 5` hay gán lại `x = ...`, nhãn cũ bị gỡ vì biến đã là giá trị mới sạch.
4. **Đọc nhãn ở cửa cuối** — cổng kiểu-cuối đọc nhãn này ở vế trần: biến có nhãn thì trần cũng tính là bẩn, dù `{error}` đứng một mình.

Nói gọn: nhãn trả lời câu hỏi “biến này sinh ra từ đâu, có sạch không?” chứ không chỉ hỏi “kiểu hiện tại ghi là gì?”.

**Provenance** trong bài này nghĩa là “nguồn gốc của giá trị”. Một cửa chỉ hỏi kiểu hiện tại sẽ quên nguồn gốc. Cờ `pat_err_sym` chính là trí nhớ nguồn gốc.

## Bí danh `let y = x` — vì sao nhãn phải đi theo?

**Alias** (bí danh) nghĩa là thêm một tên khác cho cùng một giá trị. `let y = x` là tạo bí danh `y` của `x`.

(Tiếp nối khối `Ok(x)` ở trên — `x` đã có nhãn `pat_err_sym`.)

```vis
# x đã có nhãn pat_err_sym từ mẫu Ok(x) ở trên
let y = x            # y là bí danh của x, mang cùng giá trị chữ "s"
let w: int = y       # ép bí danh y vào hộp int
print(w)             # phải vẫn bị chặn: nhãn đi theo qua bí danh
```

Nếu nhãn chỉ dính trên tên `x` mà không đi theo giá trị, người viết chỉ cần đổi tên qua `y` là qua mặt được cửa. Giống việc dán nhãn áo mưa rồi đổi người mượn, nhãn phải đi theo chiếc áo, không đi theo người.

Trong dự án thật, bí danh qua biến (`let y = x`) được khoá ở lát ST-515d (#246); phần sót còn mở là alias đã lưu qua container (`ys = [x]` rồi đọc `ys[0]`, nợ #245/R2).

## Ba đường đi của biến có nhãn

Đường 1 — ép trần, bị chặn:

```vis
let Ok(x) = h("s") else e:   # tháo mẫu, x nhận nhãn
    print(e)
    return
let w: int = x               # cửa đọc nhãn ở vế trần -> VS0412
print(w)
```

Đường 2 — ép qua constructor, cũng bị chặn:

(Tiếp nối Đường 1 — vẫn dùng `x` ở trên.)

```vis
let r: Result[int, str] = Ok(x)  # gói lại x vào Ok cần int
print(r)                            # vẫn VS0412, vì x là chữ thật
```

Đường 3 — dùng tự do, được phép:

(Tiếp nối trên.)

```vis
print(x)          # chỉ in ra, không ép kiểu -> in s
print(x.upper())  # gọi hàm chữ trên x -> in S, được phép
```

Đường 3 quan trọng. Nhãn không phải cấm dùng biến. Nhãn chỉ cấm **ép** biến vào biên ghi kiểu rõ ràng khi nguồn gốc còn bẩn. In tự do thì máy tự kiểm lúc chạy, vẫn an toàn.

Đối chiếu sạch — chủ thể đã ghi kiểu rõ:

```vis
fn h2(x: str) -> Result[str, str]:  # hàm ghi rõ: ruột là str
    Ok(x)
fn main():
    let Ok(x) = h2("s") else e:   # tháo ra thì x là str rõ ràng
        print(e)
        return
    let w: str = x                # ép vào str -> đúng
    print(w)                      # in s
```

Khi chủ thể ghi rõ kiểu ngay từ đầu, thầy suy ra được `x` là `str`. Không có gì để dán nhãn. Ép vào `str` thì qua, ép vào `int` thì sai thật.

## Hay bị hiểu nhầm

1. **“Biến có nhãn `pat_err_sym` là biến sai.”** Sai. Biến vẫn dùng tự do được (in, gọi hàm chữ). Nhãn chỉ khiến cửa cuối nhớ nguồn gốc khi ép kiểu.
2. **“Đổi tên qua `let y = x` là tẩy được nhãn.”** Sai. Nhãn đi theo giá trị qua bí danh. Đây chính là lý do phải dán nhãn lên biến, không lên tên.
3. **“Mẫu `Ok(x)` lúc nào cũng cần nhãn.”** Sai. Chỉ khi chủ thể còn mang `{error}` trần mới dán nhãn. Chủ thể đã ghi kiểu như `h2` ở trên thì không.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Trong `let Ok(x) = h("s") else e:`, `x` và `e` lần lượt là ruột của ô nào?

**Câu 2.** Vì sao `let w: int = x` bị chặn còn `print(x)` được phép, cùng một biến `x`?

**Câu 3.** `let y = x` rồi `let w: int = y` có qua cửa không? Vì sao?

### Đáp án

**Đáp án 1.** `x` là ruột ô `Ok` (thành công). `e` là ruột ô `Err` (lỗi) trong khối `else`.

**Đáp án 2.** Vì `print(x)` không ép vào biên ghi kiểu, nên không cần biết `x` là `int` hay `str`. Còn `let w: int = x` ép vào biên `int`, mà nguồn gốc `x` còn bẩn nên cửa chặn.

**Đáp án 3.** Không qua. Nhãn đi theo giá trị qua bí danh `y`, nên cửa vẫn đọc được nguồn gốc `{error}`.

## Phần này dùng ở đâu trong dự án ViScript thật

- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs`, hàm `ret_destructure_tran_242` — ca chính của bài này: `let w: int = x` bị `VS0412`, còn bản ghi kiểu `Result[str, str]` và dùng tự do `print(x)` thì qua.
- `crates/vis-types/src/tyck/flow.rs` — định nghĩa `EnvSnap` có thêm trường `pat_err_sym`, kèm `gen_sym` và `empty_sym` của các lát trước.
- `crates/vis-types/src/tyck/hop.rs`, hàm `kiem_kieu_cuoi` — nơi cửa đọc cờ ở “vế trần”: biểu thức chứa biến có nhãn thì trần cũng bẩn.

Nhãn trên biến đã rõ. Bài cuối quay lại câu hỏi đầu tiên của thầy chấm: tách hẳn “chưa biết” (`Unknown`) khỏi “đã lỗi” (`{error}`), và đo trên cả lớp 549 chương trình mẫu. Đó là Bài 06.
