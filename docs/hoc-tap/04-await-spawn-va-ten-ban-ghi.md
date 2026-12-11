# 04 — `async` / `await` / `spawn` và vì sao tên bản ghi bị mất khi lồng

**Mục tiêu của bài này (1 dòng):** Hiểu `await` và `spawn` bằng ẩn dụ nhà bếp, và vì sao `await` lồng trong bản ghi từng bị chối oan ở Đợt 2 trước khi vá.

## Mở đầu bằng ví dụ đời thường

Bạn vào quán phở gọi một tô. Có hai cách đợi món:

1. **Đứng chờ tại quầy** cho tới khi tô phở bưng ra. Bạn không làm được việc gì khác trong lúc chờ.
2. **Lấy phiếu số rồi đi làm việc khác.** Khi bếp xong, người ta gọi số của bạn, bạn quay lại lấy tô.

Lập trình máy tính cũng có hai cách như vậy:

- Cách 1 là `await`: “đợi tại chỗ cho việc này xong”.
- Cách 2 là `spawn`: “giao việc cho bếp sau, cầm phiếu về”.

Phiếu số đó trong ViScript gọi là **task**. *Task* chỉ là một tờ phiếu hẹn: “việc này chưa xong, xong thì quay lại đây lấy kết quả”.

## Ba chữ cần học trong bài này

- **`async`** (đọc là “a-sinh”) ghi trước hàm: “hàm này làm việc chậm kiểu bếp sau, kết quả trả về là một task, chưa phải kết quả thật”.
- **`await`** ghi trước một task: “đứng tại quầy, đợi task này xong rồi mới đi tiếp”.
- **`spawn`** ghi trước một lời gọi hàm `async`: “giao việc này cho bếp sau chạy nền, trả ngay một task phiếu hẹn, đừng đợi”.

Ví dụ cơ bản nhất trong repo:

```vis
async fn cong(a: int, b: int) -> int:   # hàm async: bếp sau, trả task[int]
    a + b                                # ruột là tổng, nhưng chưa trao tay ngay

let t = cong(1, 2)                       # gọi hàm async: nhận phiếu t, chưa có số 3
print(await t)                           # await t: đợi phiếu xong, in ra 3
```

Chú thích:

- Dòng 1: ghi `async` trước `fn`. Kiểu trả thật vẫn ghi là `int`. Nhưng lúc gọi, bạn nhận được `task[int]` trước.
- Dòng 3: `cong(1, 2)` chạy nền ở bếp. Biến `t` lúc này là phiếu, chưa phải số `3`.
- Dòng 4: `await t` là đứng chờ tại quầy. Phiếu xong thì lấy số `3` ra in.

Cách rút gọn hay gặp:

```vis
async fn tao_diem() -> {x: int}:   # một hàm async khác (đừng nhầm với tao() ở mục dưới)
    {x: 5}
let d = await tao_diem()  # gọi async rồi await ngay: đợi tại quầy luôn
print(d.x)                # d là bản ghi thật đã lấy được, đọc trường x
```

## `spawn` khác `await` ở chỗ nào?

```vis
async fn viec(n: int) -> int:   # việc ở bếp sau, in n rồi trả n
    print("viec {n}")           # in chữ có chèn số n bằng dấu ngoặc nhọn
    n                           # trả n làm kết quả của task

fn dat_hang() -> int:                 # hàm thường, không phải async
    let t = spawn viec(9)             # giao cho bếp chạy nền, cầm phiếu t
    let _ = t                         # bỏ phiếu vào hộp tên gạch dưới, ý là bỏ qua
    0                                 # trả 0 ngay, không đợi bếp xong

print(dat_hang())               # in xong dat_hang trước, việc bếp chạy sau đó
```

Điểm cần nhớ:

- `spawn viec(9)` trả phiếu ngay. Việc ở bếp có thể xong sau khi hàm đã trả.
- `await viec(9)` (nếu đi đường này) thì đợi tới khi bếp xong mới đi tiếp.
- Cả hai đều có cùng một việc ở bếp. Khác nhau chỉ là cách đợi.

Thầy chấm cần phân biệt hai cách này, vì phiếu `task[int]` và kết quả `int` là hai kiểu khác nhau. Nhầm phiếu với món ăn là sai kiểu.

## Bản ghi là gì, tên bản ghi là sao?

**Bản ghi** (*record*) là hộp nhiều ngăn có tên, đã học nhanh ở Bài 00. Ví dụ `type Diem: x: int, y: int` là bản ghi có hai ngăn.

Mỗi bản ghi có một **tên bản ghi** (*record name* — tên kiểu như `Inner`, `Outer`, `Diem`). Tên này rất quan trọng khi in ra:

- Có tên: in `Inner(v: Err(e))`.
- Mất tên: in `{v: Err(e)}` — mất chữ `Inner`.

Mất tên nghe nhỏ, nhưng máy cần tên đó để gọi đúng hàm in và đúng hành vi của hộp. Mất tên là mất căn cước của hộp.

Ví dụ bản ghi lồng — hộp trong hộp:

```vis
type Inner:                        # hộp trong, một ngăn v là Result
    v: Result[int, str]
type Outer:                        # hộp ngoài, một ngăn xs là danh sách Inner
    xs: list[Inner]

async fn tao() -> Result[int, str]:  # việc bếp sau trả Result
    Err("e")                         # trả lỗi e, ô Ok ảo chờ int như Bài 03

fn main():
    let o: Outer = {xs: [{v: await tao()}]}  # hộp ngoài chứa danh sách chứa hộp trong
    print(o)                         # kỳ vọng in: Outer(xs: [Inner(v: Err(e))])
```

Đọc từng lớp từ ngoài vào trong:

1. `Outer` là hộp ngoài có ngăn `xs`.
2. `xs` là `list[Inner]`, một danh sách hộp trong.
3. `{v: await tao()}` là một hộp trong chưa ghi tên. Tên của nó phải tự suy là `Inner` từ chỗ chứa.
4. `await tao()` là lấy kết quả thật từ bếp sau.

## Vì sao `await` lồng bị chối oan?

Đây là nợ **#243** của sổ lỗi, đã vá ở ST-515a. Trước khi vá, đoạn trên bị thầy chấm chối oan bằng mã `VS0412`, dù chương trình hoàn toàn đúng.

Nguyên nhân gồm hai lớp, kể bằng tiếng đời thường:

### Lớp 1: Thầy “học quên” phép `await`

Phần hạ mã (*lower* — bước dịch mã nguồn thành dạng máy dễ chạy) phụ trách trả lời câu hỏi: “chỗ này là kiểu gì, tên bản ghi là gì?” Phần này gọi là `static_ty` / `type_of` (nghĩa là “kiểu tĩnh / kiểu của biểu thức”).

Trước khi vá, phần hạ mã chưa học phép `await`. Gặp `await tao()` thì nó trả lời “không biết”. Không biết thì hộp trong mất tên `Inner`.

Giống người trực quầy chưa học chữ `await` trên phiếu. Khách đưa phiếu `await`, người đó lắc đầu: “không đọc được”.

### Lớp 2: Cổng kiểu-cuối chưa nhìn vào hộp lồng

Cổng kiểu-cuối ở Bài 03 chỉ kiểm lớp ngoài cùng. Gặp hộp ngoài `Outer` sạch, nó tưởng xong việc. Nhưng bên trong danh sách còn có hộp trong mang nhãn `{error}` từ lớp 1. Cổng không đệ quy (không chui vào trong từng lớp) nên hoặc là bỏ lọt, hoặc là chối cả hộp oan tùy đường đi.

Sau khi vá:

- Phần hạ mã học thêm `await`: “đây là task, bóc task ra thì được kiểu thật”. Hộp trong giữ được tên `Inner`.
- Cổng kiểu-cuối học cách đệ quy vào literal container (danh sách / map viết trực tiếp): chui vào từng phần tử để kiểm ô ảo.
- Có một chốt giữ an toàn gọi là guard rỗng: danh sách rỗng `[]` vẫn được tha như ô ảo ở Bài 03, không bị phạt oan.

## Ba ca đối chiếu trong repo thật

Ca đúng nhiều lớp, phải giữ tên:

(Tiếp nối ví dụ ở khối trên — đã có sẵn `Inner`, `Outer`, `tao()` ở đó.)

```vis
let o: Outer = {xs: [{v: await tao()}]}   # await lồng qua list vào bản ghi
print(o)                                  # in: Outer(xs: [Inner(v: Err(e))])
```

Ca qua `map` (bảng tra theo khóa chữ):

```vis
# (đổi kiểu Outer ở khối trên thành: type Outer: m: map[str, Inner])
let o: Outer = {m: {"k": {v: await tao()}}}  # await lồng qua map
print(o)  # in: Outer(m: {"k": Inner(v: Err(e))})
```

Ca bẩn thật, phải bị chặn:

```vis
fn main():
    let h = fn(x): Ok(x)   # hàm chưa chú thích như Bài 01
    let o: Outer = {xs: [{v: await tao()}, {v: h("s")}]}
    print(o)
```
Phần tử thứ hai mang chữ `s` trong ô cần `int` nên bị thầy chấm lặng `VS0412` (tiếp nối khối trên: đã có sẵn `Inner`/`Outer`/`tao()`).

Ca bẩn bị chặn là đúng. Vá lỗi chối oan không có nghĩa là tha hết. Bẩn thật vẫn bị giữ ở cửa.

## `spawn` lồng thì sao?

ST-515c vá thêm ca `await spawn tao()`:

(Tiếp nối ví dụ trên.)

```vis
let o: Outer = {xs: [{v: await spawn tao()}]}  # giao bếp nền rồi đợi phiếu đó
print(o)  # vẫn in: Outer(xs: [Inner(v: Err(e))])
```

`spawn` tạo phiếu chạy nền. `await` ngay sau đó là đợi chính phiếu đó. Hai chữ dính nhau, đọc là: “giao việc cho bếp sau và đứng tại quầy đợi luôn”.

Trước khi vá, `spawn` cũng làm mất tên hộp trong giống `await` trực tiếp. Sau khi vá, hai đường cho cùng một tên `Inner`.

## Hay bị hiểu nhầm

1. **“`await` và `spawn` là hai tên của cùng một việc.”** Sai. `spawn` là giao việc nền, cầm phiếu. `await` là đứng đợi phiếu đó xong.
2. **“Mất tên bản ghi chỉ là mất chữ khi in, không sao.”** Sai. Tên bản ghi là căn cước. Mất tên thì máy gọi sai hàm in/hành vi, nặng hơn là bị chối oan cả chương trình đúng.
3. **“Vá lỗi chối oan nghĩa là tha mọi `await` lồng.”** Sai. Ca bẩn trong cùng danh sách vẫn bị `VS0412`. Vá chỉ giúp ca đúng giữ được tên và qua cổng.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Trong `let t = cong(1, 2)` với `cong` là `async`, biến `t` là số `3` hay là phiếu task? Vì sao?

**Câu 2.** `await spawn tao()` đọc bằng tiếng nhà bếp là gì?

**Câu 3.** Vì sao danh sách `[]` anh em bên cạnh `{v: await tao()}` trong cùng bản ghi không bị phạt oan?

### Đáp án

**Đáp án 1.** Là phiếu `task[int]`. Hàm `async` trả phiếu trước, kết quả thật `3` chỉ có sau khi `await t`.

**Đáp án 2.** “Giao việc cho bếp sau chạy nền, rồi đứng tại quầy đợi đúng phiếu đó xong luôn.”

**Đáp án 3.** Vì `[]` là ô ảo từ rỗng như Bài 03. Cổng có guard rỗng tha riêng cho ô này, nên nó không bị tính là bẩn thật.

## Phần này dùng ở đâu trong dự án ViScript thật

- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs`, hàm `ret_await_long_243` — ca `Outer{xs: [{v: await tao()}]}` in đúng tên `Inner`, kèm ca map, ca anh em và ca bẩn.
- Cùng tệp, hàm `ret_spawn_long_244` — ca `await spawn tao()` lồng qua list, qua `Some`, qua map.
- `test/sem/async/await-co-ban.vis` — ví dụ `await t` cơ bản.
- `test/sem/async/spawn-trong-ham.vis` — ví dụ `spawn` giao việc nền.
- `crates/vis-types/src/tyck/hop_phantom.rs` — nơi cổng học cách đệ quy ô ảo vào literal container.

`await` lồng đã thông. Bài sau gặp một “ô ảo” khác nằm ngay trên biến: nhãn dán lên biến trích từ mẫu chưa suy. Tên kỹ thuật là `pat_err_sym` ở Bài 05.
