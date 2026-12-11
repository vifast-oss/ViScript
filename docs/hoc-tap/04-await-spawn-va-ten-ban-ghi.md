# 04 — `async` / `await` / `spawn` và vì sao tên bản ghi bị mất khi lồng

**Mục tiêu của bài này (1 dòng):** Hiểu `await` và `spawn` bằng ẩn dụ nhà bếp, và vì sao `await` lồng trong bản ghi từng bị chối oan trước khi vá ở ST-515a (lát việc a của Đợt 2).

## Câu hỏi mở đầu

Bạn vào quán phở gọi một tô. Có hai cách đợi món:

1. Đứng chờ tại quầy cho tới khi tô phở bưng ra. Trong lúc chờ, bạn không làm được việc gì khác.
2. Lấy phiếu số rồi về bàn làm việc. Khi bếp xong, người ta gọi số của bạn, bạn quay lại lấy tô.

Cả hai cách đều ra tô phở. Nhưng “phiếu số” và “tô phở” là hai thứ khác nhau.
Trong ViScript, nhầm phiếu với món ăn là một lỗi kiểu. Bài này dạy bạn phân biệt.
Vậy làm sao phân biệt phiếu với món ăn khi cả hai đều do cùng một hàm tạo ra?

## 1. Ba chữ: `async`, `await`, `spawn`

### Ẩn dụ đời thường

Quán phở có ba nhân vật:

- Đầu bếp: người nấu món. Món chưa xong ngay được.
- Phiếu số: tờ giấy ghi “món của bạn đang nấu”.
- Người trực quầy: người nhận phiếu và gọi bạn khi món xong.

`async` nói rằng món này do đầu bếp nấu, chưa trao ngay.
`spawn` là việc giao món cho bếp và cầm phiếu về.
`await` là việc đứng ở quầy đợi đúng phiếu đó xong.
Phiếu hẹn đó gọi là **task** (đọc là “tách”, nghĩa là việc đã giao cho bếp, chưa có kết quả).

### Sơ đồ

```
   gọi hàm async        bếp sau               phiếu task
   ─────────────>   ┌─────────────┐   ─────>  [ task[int] ]
                    │ đang nấu    │                 │
                    └─────────────┘                 │ await
                                                    v
                                              kết quả thật: 3
```

### Bảng đối chiếu

| Chữ | Đọc là | Nghĩa nhà bếp | Trong code |
|---|---|---|---|
| `async` | “a-sinh” | Món này nấu ở bếp sau | Hàm trả về task, chưa trả kết quả thật |
| `await` | “a-quây” | Đứng ở quầy đợi món | Đợi task xong, lấy kết quả thật |
| `spawn` | “xpôn” | Giao món cho bếp, cầm phiếu về | Chạy nền, nhận task ngay |

### Mã ViScript

```vis
async fn cong(a: int, b: int) -> int:   # hàm async: bếp sau, trả task[int]
    a + b                                # ruột là tổng, nhưng chưa trao ngay

let t = cong(1, 2)                       # gọi hàm async: nhận phiếu t, chưa có số 3
print(await t)                           # await t: đợi phiếu xong, in ra 3
```

Dòng 1 ghi `async` trước `fn`. Kiểu trả thật vẫn ghi là `int`, nhưng lúc gọi bạn nhận `task[int]` trước.
Dòng 3: `cong(1, 2)` chạy ở bếp sau. Biến `t` lúc này là phiếu, chưa phải số `3`.
Dòng 4: `await t` là đứng chờ tại quầy. Phiếu xong thì lấy số `3` ra in.

**Tự kiểm tra:** Sau `let t = cong(1, 2)`, biến `t` là số `3` hay là phiếu `task[int]`?

## 2. `task` là phiếu hẹn

### Ẩn dụ đời thường

Phiếu số ở quán phở không phải tô phở.
Bạn có thể cầm phiếu đi loanh quanh, đưa cho người khác, hoặc cất vào túi.
Chỉ khi quay lại quầy và đưa phiếu, bạn mới nhận được món ăn thật.

### Sơ đồ

```
   task[int]                         int
   ┌──────────────┐                ┌──────────┐
   │ phiếu hẹn    │   await/join   │ số 3     │
   │ "sẽ có int"  │ ─────────────> │ kết quả  │
   └──────────────┘                └──────────┘
        chưa có giá trị                có giá trị
```

### Bảng đối chiếu

| | `task[int]` | `int` |
|---|---|---|
| Là gì | Phiếu hẹn | Kết quả thật |
| Có số chưa? | Chưa | Rồi |
| Muốn lấy số phải làm gì? | `await` | Dùng trực tiếp |
| Ví dụ | `let t = cong(1, 2)` | `await t` |

### Mã ViScript

```vis
async fn viec(n: int) -> int:    # việc ở bếp sau: in n rồi trả n
    print("viec {n}")            # in chữ có chèn số n bằng dấu ngoặc nhọn
    n                            # trả n làm kết quả của task

fn dat_hang() -> int:                  # hàm thường, không phải async
    let t = spawn viec(9)              # giao bếp chạy nền, cầm phiếu t
    let _ = t                          # bỏ phiếu vào hộp tên gạch dưới, ý là bỏ qua
    0                                  # trả 0 ngay, không đợi bếp xong

let z = dat_hang()
print("xong dat")                      # in trước
```

Kết quả chạy đoạn trên là:

```
xong dat
viec 9
```

`spawn viec(9)` trả phiếu ngay, nên `dat_hang()` trả `0` trước khi bếp in.
Việc ở bếp có thể xong sau khi hàm đã trả.
`let _ = t` nghĩa là “tôi biết có phiếu nhưng không dùng tới”.

**Tự kiểm tra:** Vì sao `xong dat` in trước `viec 9`, dù `viec` được gọi trước?

## 3. Bản ghi và tên bản ghi

### Ẩn dụ đời thường

Một chiếc tủ có nhiều ngăn, mỗi ngăn dán tên: “áo”, “quần”, “giày”.
Ngoài cửa tủ còn có một tấm biển ghi tên chiếc tủ: “Tủ của An”.
Tên chiếc tủ rất quan trọng: nếu mất biển, người chuyển nhà không biết đây là tủ của ai.

### Sơ đồ

```
   Outer
   ┌──────────────────────────────────┐
   │ xs: list[Inner]                  │
   │   ┌────────────────────────────┐ │
   │   │ Inner                      │ │
   │   │   v: Result[int, str]      │ │
   │   └────────────────────────────┘ │
   └──────────────────────────────────┘

   có tên:  Outer(xs: [Inner(v: Err(e))])
   mất tên: {xs: [{v: Err(e)}]}
```

### Bảng đối chiếu

| Đời thường | Trong ViScript |
|---|---|
| Tấm biển tên chiếc tủ | Tên bản ghi: `Inner`, `Outer` |
| Ngăn có tên trong tủ | Trường của bản ghi: `v`, `xs` |
| Mất biển tên | In ra `{v: ...}` thay vì `Inner(v: ...)` |

### Mã ViScript

```vis
type Inner:                        # hộp trong, một ngăn v là Result
    v: Result[int, str]
type Outer:                        # hộp ngoài, một ngăn xs là danh sách Inner
    xs: list[Inner]

async fn tao() -> Result[int, str]:  # việc bếp sau trả Result
    Err("e")                         # trả lỗi e, ô Ok ảo chờ int như Bài 03

fn main():
    let o: Outer = {xs: [{v: await tao()}]}  # hộp ngoài chứa danh sách chứa hộp trong
    print(o)                         # kỳ vọng: Outer(xs: [Inner(v: Err(e))])
```

**Bản ghi** (*record*, đọc là “ri-cốt”) là hộp nhiều ngăn có tên.
**Tên bản ghi** (*record name*) là tên kiểu như `Inner`, `Outer`.
Tên này là “căn cước” của hộp: máy dùng nó để gọi đúng hàm in và đúng hành vi của hộp.

**Tự kiểm tra:** Mất tên bản ghi thì chỉ mất chữ khi in, hay còn hậu quả khác?

## 4. `await` lồng: chuyện gì khó?

### Ẩn dụ đời thường

Bạn gửi một hộp quà, trong hộp có một hộp nhỏ hơn, trong hộp nhỏ có phiếu hẹn món ăn.
Người nhận mở hộp lớn, thấy hộp nhỏ, rồi thấy phiếu. Muốn biết món gì, người đó phải đọc được phiếu.
Nếu người trực quầy chưa học chữ trên phiếu, cả dây chuyền bị tắc.

### Sơ đồ

```
   lớp 1:  Outer            ← vỏ ngoài, sạch
              │
   lớp 2:  xs: list         ← danh sách
              │
   lớp 3:  Inner            ← hộp trong, cần tên
              │
   lớp 4:  v: Result        ← chứa await tao()
              │
              └─ {error} ẩn bên trong
```

### Mã ViScript

Đoạn dưới đây chỉ là phần thân, dùng lại các kiểu `Inner`, `Outer` và hàm `tao()` ở mục 3. Muốn chạy thử, bạn chép thêm phần khai báo đó vào cùng một tệp.

```vis
# (tiếp nối các kiểu Inner, Outer, tao() ở mục 3)
fn main():
    let o: Outer = {xs: [{v: await tao()}]}
    print(o)      # in: Outer(xs: [Inner(v: Err(e))])
```

Đọc từ ngoài vào trong:

1. `Outer` là hộp ngoài có ngăn `xs`.
2. `xs` là `list[Inner]`, một danh sách hộp trong.
3. `{v: await tao()}` là một hộp trong chưa ghi tên. Tên của nó phải tự suy là `Inner` từ chỗ chứa.
4. `await tao()` là lấy kết quả thật từ bếp sau.

Chỗ khó nằm ở bước 3 và 4: thầy phải hiểu `await` để biết hộp trong có kiểu gì, rồi mới gán được tên `Inner`.

**Tự kiểm tra:** Trong ví dụ trên, hộp nào là hộp ngoài, hộp nào là hộp trong?

## 5. Vì sao từng bị chối oan (nợ #243)

### Ẩn dụ đời thường

Có hai người cùng làm hỏng việc:

1. Người trực quầy chưa học chữ `await` trên phiếu. Khách đưa phiếu, người đó lắc đầu: “không đọc được”.
2. Bác bảo vệ ở cửa cuối chỉ nhìn vỏ hộp ngoài. Thấy vỏ sạch thì cho qua, không mở hộp trong ra xem.

Một người không đọc được phiếu, một người không chịu mở hộp. Kết quả là hộp trong mất tên, và chương trình đúng bị chối oan.

### Sơ đồ

```
   Lỗi lớp 1: hạ mã chưa hiểu await
        │
        └─> hộp trong mất tên Inner, kiểu ruột thành {error}
                    │
   Lỗi lớp 2: cổng chỉ nhìn lớp ngoài
        │
        └─> không thấy {error} bên trong
             ├─ đường A: bỏ lọt (sai lặng)
             └─ đường B: chối cả hộp (chối oan)
```

### Mã ViScript

```vis
# Trước khi vá, đoạn này bị chối oan bằng VS0412 dù hoàn toàn đúng:
fn main():
    let o: Outer = {xs: [{v: await tao()}]}
    print(o)      # đáng lẽ in Outer(xs: [Inner(v: Err(e))])
```

**Hạ mã** (*lower*, đọc là “lau-ơ”) là bước dịch mã nguồn thành dạng máy dễ chạy.
Phần hạ mã phụ trách trả lời: “chỗ này là kiểu gì, tên bản ghi là gì?”.
Trước khi vá, phần này chưa học phép `await`, nên gặp `await tao()` là trả lời “không biết”.
Không biết thì hộp trong mất tên `Inner`.

Lớp thứ hai là cổng kiểu-cuối ở Bài 03.
Cổng chỉ kiểm lớp ngoài cùng. Gặp hộp ngoài `Outer` sạch, nó tưởng xong việc.
Nhưng bên trong danh sách còn hộp trong mang `{error}`. Cổng không **đệ quy** (đọc là “đề-quy”, nghĩa là tự gọi lại chính nó để chui vào từng lớp) nên hoặc bỏ lọt, hoặc chối cả hộp oan.

Đó là nợ **#243**, đã vá ở **ST-515a**.

**Tự kiểm tra:** Lỗi nằm ở lớp ngoài cùng hay lớp bên trong?

## 6. Sau khi vá: ba việc được sửa

### Ẩn dụ đời thường

Sau buổi họp, quán phở sửa ba thứ:

1. Dạy người trực quầy đọc chữ `await` trên phiếu.
2. Dạy bác bảo vệ mở từng lớp hộp ra kiểm.
3. Dặn bác: hộp rỗng thì tha, đừng bắt khách điền lại.

### Sơ đồ

```
   ST-515a
     ├─ hạ mã học await: bóc task ra lấy kiểu thật
     ├─ cổng đệ quy vào literal container (container viết trực tiếp như list, map): kiểm từng phần tử
     └─ guard rỗng: [] vẫn được tha như ô ảo
```

### Mã ViScript

```vis
# Ca qua map (bảng tra theo khoá chữ)
type Outer2:
    m: map[str, Inner]

fn main():
    let o: Outer2 = {m: {"k": {v: await tao()}}}  # await lồng qua map
    print(o)      # in: Outer2(m: {"k": Inner(v: Err(e))})
```

Ba thay đổi trên giúp ca đúng giữ được tên `Inner` và qua cổng.
Ca qua `map` cũng được vá, vì cổng biết chui vào từng giá trị của bảng.

```vis
# (tiếp nối Inner, Outer, tao() ở mục 3)
# Ca anh em: danh sách rỗng bên cạnh vẫn được tha
type Outer3:
    xs: list[Inner]
    inner: Inner

fn main():
    let o: Outer3 = {xs: [], inner: {v: await tao()}}
    print(o)      # in: Outer3(xs: [], inner: Inner(v: Err(e)))
```

Danh sách rỗng `[]` không có phần tử nào bẩn, nên guard rỗng tha.
Hộp `inner` vẫn giữ được tên `Inner` nhờ phần hạ mã đã học `await`.

**Bảng đối chiếu trước và sau:**

| Tình huống | Trước ST-515a | Sau ST-515a |
|---|---|---|
| `await` trong bản ghi lồng list | Mất tên `Inner`, `VS0412` oan | Giữ tên, in đúng |
| `await` trong map | Mất tên | Giữ tên |
| Danh sách rỗng bên cạnh | Có thể bị phạt oan | Guard rỗng tha |
| Phần tử bẩn thật | Có thể lọt | Vẫn bị chặn |

**Tự kiểm tra:** Sau khi vá, `await` lồng trong `map` có được xử lý không?

## 7. `await spawn` lồng thì sao?

### Ẩn dụ đời thường

Bạn giao món cho bếp sau, cầm phiếu, rồi đứng ngay tại quầy đợi phiếu đó.
Hai việc dính nhau: “giao cho bếp” và “đợi đúng phiếu vừa giao”.
Kết quả vẫn là tô phở, nhưng đường đi có thêm một bước.

### Sơ đồ

```
   await spawn tao()
        │      │
        │      └─ spawn: giao cho bếp, nhận phiếu
        └──────── await: đợi chính phiếu đó
                        │
                        v
                  kết quả thật
```

### Mã ViScript

```vis
# (tiếp nối Inner, Outer, tao() ở mục 3)
fn main():
    let o: Outer = {xs: [{v: await spawn tao()}]}  # giao bếp nền rồi đợi phiếu
    print(o)      # vẫn in: Outer(xs: [Inner(v: Err(e))])
```

Trước khi vá, `spawn` cũng làm mất tên hộp trong giống `await` trực tiếp.
**ST-515c** vá thêm ca này: hạ mã học nhánh `Spawn`, bọc kiểu `Task[ret]` (task chứa kiểu trả về `ret`) giống như lời gọi hàm.
Sau khi vá, hai đường `await tao()` và `await spawn tao()` cho cùng một tên `Inner`.

**Tự kiểm tra:** `await spawn tao()` đọc bằng tiếng nhà bếp là gì?

## 8. Vá không có nghĩa là tha hết

### Ẩn dụ đời thường

Bác bảo vệ được dạy mở hộp ra kiểm. Nhưng nếu trong hộp có quả thối thật, bác vẫn phải giữ lại.
Mở hộp để kiểm tốt hơn, không phải để bỏ qua mọi thứ.

### Sơ đồ

```
   {xs: [{v: await tao()}, {v: h("s")}]}
                              │
                              └─ phần tử bẩn thật
                                        │
                                        v
                                   VS0412
```

### Mã ViScript

```vis
# (tiếp nối Inner, Outer, tao() ở mục 3)
fn main():
    let h = fn(x): Ok(x)                    # hàm chưa chú thích như Bài 01
    let o: Outer = {xs: [{v: await tao()}, {v: h("s")}]}
    print(o)                                 # bị chặn VS0412
```

Phần tử thứ hai mang ruột còn `{error}` trong ô cần `int`, nên bị chặn.
Ca bẩn bị chặn là đúng.
Vá lỗi chối oan không có nghĩa là tha hết. Bẩn thật vẫn bị giữ ở cửa.

**Tự kiểm tra:** Sau ST-515a, một danh sách có cả `await` đúng lẫn `h("s")` sai thì kết quả thế nào?

## Hay bị hiểu nhầm

1. **“`await` và `spawn` là hai tên của cùng một việc.”** Sai. `spawn` là giao việc nền, cầm phiếu. `await` là đứng đợi phiếu đó xong.
2. **“Mất tên bản ghi chỉ là mất chữ khi in, không sao.”** Sai. Tên bản ghi là căn cước. Mất tên thì máy gọi sai hàm in hoặc hành vi, nặng hơn là bị chối oan cả chương trình đúng.
3. **“Vá lỗi chối oan nghĩa là tha mọi `await` lồng.”** Sai. Ca bẩn trong cùng danh sách vẫn bị `VS0412`. Vá chỉ giúp ca đúng giữ được tên và qua cổng.

## Nhớ nhanh 3 ý

```
┌─ NHỚ NHANH 3 Ý ──────────────────────────────────────────
│ 1. async trả task (phiếu); await đợi phiếu; spawn giao việc nền.
│ 2. Bản ghi có tên kiểu là căn cước; mất tên là mất đường gọi hàm.
│ 3. await lồng từng mất tên vì hạ mã chưa hiểu await + cổng không đệ quy;
│    ST-515a vá, ST-515c vá thêm await spawn.
└──────────────────────────────────────────────────────────
```

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Trong `let t = cong(1, 2)` với `cong` là `async`, biến `t` là số `3` hay là phiếu task? Vì sao?

**Câu 2.** `await spawn tao()` đọc bằng tiếng nhà bếp là gì?

**Câu 3.** Vì sao danh sách `[]` anh em bên cạnh `{v: await tao()}` trong cùng bản ghi không bị phạt oan?

### Đáp án

**Đáp án 1.** Là phiếu `task[int]`. Hàm `async` trả phiếu trước, kết quả thật `3` chỉ có sau khi `await t`.

**Đáp án 2.** “Giao việc cho bếp sau chạy nền, rồi đứng tại quầy đợi đúng phiếu đó xong luôn.”

**Đáp án 3.** Vì `[]` là ô ảo từ rỗng như Bài 03. Cổng có guard rỗng tha riêng cho ô này, nên nó không bị tính là bẩn thật.

## Phần này dùng ở đâu trong dự án ViScript thật

- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs:641` — `ret_await_long_243`, ca `Outer{xs: [{v: await tao()}]}` in đúng tên `Inner`, kèm ca map, ca anh em và ca bẩn.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs:751` — `ret_spawn_long_244`, ca `await spawn tao()` lồng qua list, qua `Some` (đọc là “xâm”, nghĩa là có giá trị), qua map.
- `test/sem/async/await-co-ban.vis` — ví dụ `await t` cơ bản ở mục 1.
- `test/sem/async/spawn-trong-ham.vis` — ví dụ `spawn` giao việc nền ở mục 2.
- `crates/vis-types/src/tyck/hop_phantom.rs` — nơi cổng học cách đệ quy ô ảo vào container viết trực tiếp (list, map).

`await` lồng đã thông. Bài sau gặp một “ô ảo” khác nằm ngay trên biến: nhãn dán lên biến trích từ mẫu chưa suy. Tên kỹ thuật là `pat_err_sym` ở Bài 05.
