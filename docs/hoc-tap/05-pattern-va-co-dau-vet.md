# 05 — Pattern `Ok(x)`, cờ “dấu vết” `pat_err_sym`, và bí danh `let y = x`

**Mục tiêu của bài này (1 dòng):** Hiểu vì sao lấy ruột ra bằng mẫu `Ok(x)` cần một “nhãn dán lên biến”, để thầy chấm nhớ nguồn gốc `{error}` của biến đó.

## Câu hỏi mở đầu

Bạn mượn một chiếc áo mưa của lớp. Trên áo có dán nhãn nhỏ: “áo của lớp 12A, còn ẩm”.
Bạn khoác áo đi qua sân, rồi đưa cho bạn khác mượn tiếp.
Nhãn vẫn dính trên áo. Bạn kia nhìn nhãn là biết ngay: “áo này còn ẩm, đừng mặc đi thi”.
Biến trong chương trình cũng cần một nhãn như vậy: nhãn nói “biến này sinh ra từ chỗ chưa rõ”. Bài này dạy tên của nhãn đó: `pat_err_sym`.
Vậy nhãn đó được dán, mang theo và đọc lại ra sao?

## 1. Pattern và destructure

### Ẩn dụ đời thường

Bạn có một hộp quà dán nhãn “Ok”, bên trong là một món đồ.
Bạn dùng một chiếc khuôn có hình dạng y hệt hộp đó để tháo: khuôn khớp thì món đồ rơi ra.
Nếu hộp dán nhãn “Err” thì khuôn “Ok” không khớp, bạn đi theo lối khác.

### Sơ đồ

```
   giá trị:  Ok("s")
                │
          mẫu: Ok(x)
                │
                └──> x = "s"     (ruột được lấy ra, đặt tên mới)
```

### Bảng đối chiếu

| Đời thường | Trong ViScript |
|---|---|
| Khuôn tháo hộp | Pattern (mẫu để so) |
| Món đồ lấy ra | Ruột của giá trị |
| Đặt tên cho món đồ | Biến mới trong mẫu, như `x` |
| Tháo hộp theo khuôn | Destructure |

**Pattern** đọc là “pa-tần”, nghĩa là mẫu để so.
**Destructure** đọc là “đi-strắc-chơ”, nghĩa là “tháo hộp theo khuôn, lấy ruột ra đặt tên”.

### Mã ViScript

```vis
fn main():
    let h = fn(x): Ok(x)              # hàm chưa chú thích, ruột chưa rõ kiểu
    let Ok(x) = h("s") else e:        # tháo Ok: lấy ruột đặt tên x
        print(e)                      # nếu là Err: in lỗi e rồi dừng
        return
    print(x)                          # dùng tự do: in x -> s
```

Dòng 2 là mẫu `Ok(x)`. Nếu giá trị là `Ok`, ruột được đặt tên `x`.
Nếu giá trị là `Err`, phần lỗi được đặt tên `e` và khối `else` chạy.
Dòng 5 chỉ in `x`, không ép kiểu, nên được phép.

**Tự kiểm tra:** Trong `Ok(x)`, biến `x` nhận phần nào của giá trị?

## 2. `let ... else`: tháo hộp, trượt thì đi lối phụ

### Ẩn dụ đời thường

Bạn thử mở cửa bằng chìa A. Nếu đúng chìa, bạn vào nhà.
Nếu sai chìa, bạn không đứng mãi ở cửa: bạn đi theo lối phụ đã chuẩn bị trước.
`let ... else` là cách nói: “tháo hộp; nếu không khớp thì chạy khối else rồi dừng”.

### Sơ đồ

```
   let Ok(x) = h("s") else e:
        │
        ├─ khớp Ok  ──> x = "s", chạy tiếp các dòng sau
        │
        └─ khớp Err ──> e = lỗi, chạy khối else, rồi return
```

### Mã ViScript

```vis
fn main():
    let h = fn(x): Ok(x)          # hàm chưa chú thích
    let Ok(x) = h("s") else e:    # thử tháo hộp Ok
        print(e)                  # nhánh trượt: in lỗi
        return                    # dừng hàm, không chạy tiếp
    print(x)                      # nhánh khớp: in ruột
```

Khối `else` bắt buộc phải dừng hàm, thường bằng `return`.
Nếu không dừng, chương trình sẽ chạy tiếp với `x` chưa có giá trị.
Vì vậy `let ... else` chỉ dùng khi nhánh trượt là nhánh kết thúc.

**Tự kiểm tra:** Nếu giá trị là `Err`, khối nào chạy trước khi hàm dừng?

## 3. Vấn đề: biến `x` mang `{error}` trần

### Ẩn dụ đời thường

Bạn nhận một món đồ từ chiếc hộp chưa dán nhãn rõ ràng.
Món đồ có thể là bút, có thể là thước, nhưng trên nó chỉ có tờ giấy ghi “chưa biết”.
Bạn cầm món đồ đó đi đưa cho người khác, tờ giấy vẫn dính theo.

### Sơ đồ

```
   {error} trần          {error} lồng
   ┌──────────┐          ┌──────────────────┐
   │ {error}  │          │ list[{error}]    │
   └──────────┘          └──────────────────┘
   cổng cũ tha           cổng cũ thấy và chặn
   (tưởng vô tội)        (vì nằm trong vỏ)
```

### Mã ViScript

```vis
fn main():
    let h = fn(x): Ok(x)          # chưa chú thích
    let Ok(x) = h("s") else e:    # x nhận ruột, kiểu là {error} trần
        print(e)
        return
    let w: int = x                # ép x vào hộp int
    print(w)                      # trước khi vá #242: in lặng s, sai mà không báo
```

Chữ **trần** ở đây nghĩa là `{error}` đứng một mình, không nằm lồng trong `list[...]` hay `Result[...]`.
Cổng kiểu-cuối ở Bài 03 vốn chỉ chặn `{error}` lồng.
Nó tha `{error}` trần, vì nhiều chỗ trần là hợp lệ, như ô ảo đã được đích điền tên.
Nên `let w: int = x` lọt qua cổng và in lặng chữ `s`. Đó là nợ **#242**.
Trong repo hiện tại, lát **ST-515b** đã vá: chạy đoạn trên sẽ thấy `VS0412` thay vì in lặng.

**Tự kiểm tra:** Vì sao cổng cũ tha `{error}` trần, dù nó có thể là dấu hiệu của sai lặng?

## 4. `pat_err_sym`: nhãn nguồn gốc

### Ẩn dụ đời thường

Nhãn trên áo mưa không ghi “áo này màu gì”. Nó ghi “áo này còn ẩm”.
Tức là nhãn trả lời câu hỏi “món đồ này đến từ đâu, có sạch không?”, chứ không chỉ hỏi “hiện tại nó trông thế nào”.
`pat_err_sym` là nhãn như vậy, dán lên biến.

### Sơ đồ

```
   biến x
   ┌─────────────────────────┐
   │ giá trị: "s"            │
   │ kiểu hiện tại: {error}  │
   │ nhãn: pat_err_sym = có  │  <-- nhãn nguồn gốc
   └─────────────────────────┘
```

### Bảng đối chiếu

| Mảnh tên | Đọc là | Nghĩa |
|---|---|---|
| `pat` | “pát” | Pattern, tức mẫu |
| `err` | “e-rờ” | Error, tức `{error}` |
| `sym` | “xim” | Symbol, tức ký hiệu / biến |

Ghép lại: **cờ báo biến trích `{error}` từ mẫu**.
Nói đời thường: “biến này được lấy ra từ một hộp chưa rõ kiểu, đừng quên nguồn gốc đó”.

```vis
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:   # x vừa nhận "s", vừa nhận nhãn pat_err_sym
        print(e)
        return
    print(x)                     # in: s
```

**Tự kiểm tra:** Nhãn `pat_err_sym` trả lời câu hỏi “kiểu hiện tại là gì” hay “biến sinh ra từ đâu”?

## 5. Bốn bước dán và đọc nhãn

### Ẩn dụ đời thường

Bạn dán nhãn lên áo, chụp ảnh lại để người khác xem, gỡ nhãn khi áo đã được giặt sạch, và nhìn nhãn ở cửa phòng thi.
Bốn bước: dán, chụp, gỡ, đọc. Thiếu bước nào cũng có thể khiến nhãn sai.

### Sơ đồ

```
   let Ok(x) = h("s")
        │
        ├─ 1. dán nhãn tại lá Bind (chỗ buộc tên x)
        │
        ├─ 2. snapshot EnvSnap (ảnh chụp môi trường biến)
        │
        ├─ 3. gỡ nhãn nếu sau đó có let x = 5 hoặc x = ...
        │
        └─ 4. cửa cuối đọc nhãn ở vế trần
```

### Mã ViScript

```vis
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:    # 1. dán nhãn lên x tại lá Bind
        print(e)
        return
    print(x)                      # 2. ra khỏi khối vẫn nhớ nhãn nhờ snapshot
    # let x = 5                   # 3. nếu ghi đè, nhãn cũ bị gỡ
```

Bước 1 xảy ra trong mẫu, tại chỗ đặt tên biến. **Lá** ở đây là chỗ tận cùng của mẫu.
Chỗ đó gọi là lá `Bind` (đọc là “bai-nd”, nghĩa là buộc tên vào một biến mới).
Bước 2 dùng **snapshot** (đọc là “xnáp-sốt”), nghĩa là ảnh chụp trạng thái các biến lúc đó, để ra khỏi khối `if let` (cách viết `if let Ok(x) = ...:`) vẫn nhớ nhãn nào còn hiệu lực.
Bản chụp đó tên là `EnvSnap` (đọc là “en-vi xnáp”, nghĩa là ảnh chụp môi trường biến).
Bước 3 quan trọng: nếu biến được gán giá trị mới sạch, nhãn cũ phải bị gỡ, nếu không sẽ phạt oan.
Bước 4 là cổng kiểu-cuối đọc nhãn ở vế trần: biến có nhãn thì `{error}` trần cũng tính là bẩn.

**Tự kiểm tra:** Nếu sau khi tháo hộp bạn gán `x = 5`, nhãn cũ còn hay bị gỡ?

## 6. Bí danh: nhãn đi theo áo, không theo người

### Ẩn dụ đời thường

Bạn dán nhãn “còn ẩm” lên chiếc áo, rồi đưa áo cho bạn khác.
Người mượn mới không phải người đã mượn cũ, nhưng nhãn vẫn nằm trên áo.
Nếu nhãn dính trên tên người mượn, chỉ cần đổi người là nhãn biến mất. Nhãn phải dính trên áo.

### Sơ đồ

```
   x  ──── let y = x ────>  y
   │                        │
   └─ giá trị "s"           └─ vẫn là "s"
   └─ nhãn pat_err_sym      └─ nhãn đi theo giá trị
```

### Mã ViScript

```vis
# (tiếp nối ví dụ Ok(x) ở trên — x đã có nhãn pat_err_sym)
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let y = x                # y là bí danh của x, cùng giá trị "s"
    let w: int = y           # ép bí danh y vào hộp int
    print(w)                 # phải vẫn bị chặn: nhãn đi theo qua bí danh
```

**Alias** đọc là “ây-li-ợt”, nghĩa là bí danh: thêm một tên khác cho cùng một giá trị.
Nếu nhãn chỉ dính trên tên `x` mà không đi theo giá trị, người viết chỉ cần đổi tên qua `y` là qua mặt được cửa.
Trong dự án thật, bí danh qua biến (`let y = x`) được khoá ở lát **ST-515d** (lát việc d của Đợt 2; nợ **#246**).
Phần sót còn mở là bí danh đã lưu qua container (hộp chứa như danh sách, map: `let ys = [x]` rồi đọc `ys[0]`), ghi ở nợ **#245**.

**Tự kiểm tra:** `let y = x` rồi `let w: int = y` có qua cửa không? Vì sao?

## 7. Ba đường đi của biến có nhãn

### Ẩn dụ đời thường

Chiếc áo còn ẩm có ba cách dùng:

1. Mang áo đi thi: bị giữ lại.
2. Gói áo vào hộp quà rồi mang đi thi: vẫn bị giữ lại, vì mở hộp ra là thấy áo ẩm.
3. Mặc áo ở nhà: được, miễn là không dùng vào việc cần áo khô.

Nhãn không cấm bạn dùng biến. Nhãn chỉ cấm **ép** biến vào chỗ ghi kiểu rõ ràng khi nguồn gốc còn bẩn.

### Sơ đồ

```
   x có nhãn
      │
      ├─ 1. let w: int = x        ──> chặn VS0412
      │
      ├─ 2. Ok(x) vào Result[int] ──> chặn VS0412
      │
      └─ 3. print(x), x.upper()   ──> cho qua
```

### Mã ViScript

```vis
# Đường 1 — ép trần, bị chặn
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let w: int = x        # VS0412: cửa đọc nhãn ở vế trần
    print(w)
```

```vis
# Đường 2 — ép qua constructor, cũng bị chặn
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let r: Result[int, str] = Ok(x)   # gói lại x vào Ok cần int
    print(r)                           # vẫn VS0412, vì x còn nhãn
```

```vis
# Đường 3 — dùng tự do, được phép
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    print(x)           # chỉ in ra, không ép kiểu -> in s
    print(x.upper())   # gọi hàm chữ trên x -> in S
```

Đường 3 quan trọng.
Nhãn không phải lệnh cấm dùng biến.
Nhãn chỉ cấm ép biến vào biên ghi kiểu rõ ràng khi nguồn gốc còn bẩn.
In tự do thì máy tự kiểm lúc chạy, vẫn an toàn.

**Tự kiểm tra:** Vì sao `print(x)` được phép còn `let w: int = x` bị chặn, cùng một biến `x`?

## 8. Đối chiếu sạch: chủ thể đã ghi kiểu rõ

### Ẩn dụ đời thường

Nếu ngay từ đầu người giao áo đã ghi rõ “áo này đã khô”, bạn không cần dán nhãn “còn ẩm” nữa.
Không có nhãn thì không có gì phải gỡ, cũng không có gì phải sợ.
Chỉ khi nguồn gốc chưa rõ mới cần nhãn.

### Sơ đồ

```
   h2(x: str) -> Result[str, str]
        │
        └─ chủ thể ghi rõ ruột là str
                │
                └─ Ok(x) cho x = str sạch, không cần nhãn
```

### Mã ViScript

```vis
fn h2(x: str) -> Result[str, str]:   # hàm ghi rõ: ruột là str
    Ok(x)

fn main():
    let Ok(x) = h2("s") else e:      # tháo ra thì x là str rõ ràng
        print(e)
        return
    let w: str = x                   # ép vào str -> đúng
    print(w)                         # in: s
```

Khi chủ thể ghi rõ kiểu ngay từ đầu, thầy suy ra được `x` là `str`.
Không có gì để dán nhãn.
Ép vào `str` thì qua. Ép vào `int` thì sai thật, và bị chặn vì lý do khác: `str` không khớp `int`.

**Tự kiểm tra:** Vì sao mẫu `Ok(x)` từ `h2` không cần nhãn `pat_err_sym`?

## Hay bị hiểu nhầm

1. **“Biến có nhãn `pat_err_sym` là biến sai.”** Sai. Biến vẫn dùng tự do được: in, gọi hàm chữ. Nhãn chỉ khiến cửa cuối nhớ nguồn gốc khi ép kiểu.
2. **“Đổi tên qua `let y = x` là tẩy được nhãn.”** Sai. Nhãn đi theo giá trị qua bí danh. Đây chính là lý do phải dán nhãn lên biến, không lên tên.
3. **“Mẫu `Ok(x)` lúc nào cũng cần nhãn.”** Sai. Chỉ khi chủ thể còn mang `{error}` trần mới dán nhãn. Chủ thể đã ghi kiểu như `h2` thì không.

## Nhớ nhanh 3 ý

```
┌─ NHỚ NHANH 3 Ý ──────────────────────────────────────────
│ 1. Pattern là khuôn tháo hộp; Ok(x) lấy ruột đặt tên x.
│ 2. x sinh từ hộp chưa rõ kiểu mang {error} trần + nhãn pat_err_sym.
│ 3. Nhãn đi theo giá trị qua bí danh; chỉ cấm ép kiểu, không cấm dùng.
└──────────────────────────────────────────────────────────
```

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Trong `let Ok(x) = h("s") else e:`, `x` và `e` lần lượt là ruột của ô nào?

**Câu 2.** Vì sao `let w: int = x` bị chặn còn `print(x)` được phép, cùng một biến `x`?

**Câu 3.** `let y = x` rồi `let w: int = y` có qua cửa không? Vì sao?

### Đáp án

**Đáp án 1.** `x` là ruột ô `Ok` (thành công). `e` là ruột ô `Err` (lỗi), chạy trong khối `else`.

**Đáp án 2.** `print(x)` không ép vào biên ghi kiểu, nên không cần biết `x` là `int` hay `str`. Còn `let w: int = x` ép vào biên `int`, mà nguồn gốc `x` còn bẩn nên cửa chặn.

**Đáp án 3.** Không qua. Nhãn đi theo giá trị qua bí danh `y`, nên cửa vẫn đọc được nguồn gốc `{error}`.

## Phần này dùng ở đâu trong dự án ViScript thật

- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs:513` — `ret_destructure_tran_242`, ca chính của bài: `let w: int = x` bị `VS0412`, còn bản ghi kiểu `Result[str, str]` và dùng tự do `print(x)` thì qua.
- `crates/vis-types/src/tyck/flow.rs:21` — `EnvSnap` có thêm trường `pat_err_sym`, cùng `gen_sym` và `empty_sym` của các lát trước.
- `crates/vis-types/src/tyck/hop.rs:610` — `kiem_kieu_cuoi`, nơi cửa đọc cờ ở “vế trần”: biểu thức chứa biến có nhãn thì trần cũng bẩn.

Nhãn trên biến đã rõ. Bài cuối quay lại câu hỏi đầu tiên của thầy chấm: tách hẳn “chưa biết” (`Unknown`) khỏi “đã lỗi” (`{error}`), và đo trên cả lớp 549 chương trình mẫu.
