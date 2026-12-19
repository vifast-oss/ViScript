# Bài 04 — `async`, `await`, `spawn` và vấn đề mất tên bản ghi khi lồng biểu thức chờ

## Mục tiêu học tập

Sau khi hoàn thành bài học này, người học có thể:

- Phân biệt vai trò của `async`, `await` và `spawn` trong ViScript.
- Giải thích vì sao giá trị nhận được ngay sau lời gọi hàm `async` là một `task` (tác vụ đang chờ kết quả), chưa phải kết quả cuối cùng.
- Mô tả được ý nghĩa của "tên bản ghi" trong hệ kiểu và tác động của việc mất tên bản ghi.
- Phân tích nguyên nhân khiến biểu thức `await` lồng trong literal bản ghi từng bị suy luận sai ở các phiên bản trước, và cách hành vi hiện tại của v0.13.0 xử lý các tình huống này.
- Kiểm chứng bằng các ví dụ tối thiểu rằng trường hợp đúng được chấp nhận, còn trường hợp có lỗi kiểu thực sự vẫn bị từ chối.

## Điều kiện tiên quyết

Người học nên chuẩn bị trước các kiến thức sau:

- Cú pháp cơ bản của ViScript: khai báo hàm bằng `fn`, biến bằng `let`, in bằng `print`.
- Khái niệm kiểu dữ liệu cơ bản: `int`, `str`, `list[...]`, `map[...]`.
- Khái niệm bản ghi (record) và cách khai báo kiểu bằng `type`.
- Hiểu biết sơ bộ về `Result[T, E]` (giá trị thành công `Ok(...)` hoặc lỗi `Err(...)`).
- Đã cài đặt và chạy được công cụ `vis` ở phiên bản v0.13.0.

## Nội dung cốt lõi

### 1. Ba khái niệm: `async`, `await`, `spawn`

Trong ViScript, một hàm được đánh dấu `async` không trả ngay kết quả cuối cùng tại thời điểm gọi. Thay vào đó, lời gọi hàm tạo ra một tác vụ và cho người gọi một giá trị kiểu `task[T]`, trong đó `T` là kiểu kết quả được khai báo.

| Từ khóa | Vai trò | Giá trị liên quan |
|---|---|---|
| `async` | Đánh dấu hàm chạy dưới dạng tác vụ bất đồng bộ | Lời gọi hàm trả về `task[T]` |
| `await` | Chờ một `task[T]` hoàn tất và lấy kết quả | Biểu thức cho giá trị kiểu `T` |
| `spawn` | Khởi chạy một lời gọi hàm bất đồng bộ ở nền và nhận tác vụ ngay | Biểu thức cho giá trị kiểu `task[T]` |

Có thể hình dung `task[T]` như một "phiếu hẹn": phiếu xác nhận công việc đã được giao, nhưng chưa phải kết quả. Chỉ khi `await` phiếu đó, chương trình mới nhận được giá trị thực.

```text
lời gọi hàm async  -->  tạo tác vụ nền  -->  task[int] (phiếu hẹn)
                                                  |
                                                await
                                                  v
                                            int (kết quả thực)
```

Điểm cần lưu ý: `task[T]` và `T` là hai kiểu khác nhau. Nếu một ngữ cảnh yêu cầu `int` nhưng nhận được `task[int]`, chương trình sẽ sai kiểu; cần dùng `await` để lấy `int`.

### 2. Tác vụ (`task`) là giá trị có thể giữ lại

Vì `task[T]` là một giá trị, chương trình có thể gán nó cho biến, truyền đi, hoặc tạm thời không sử dụng. Việc `spawn` một tác vụ không đồng nghĩa với việc chờ tác vụ đó hoàn tất ngay lập tức.

```vis
async fn viec(n: int) -> int:
    print("viec {n}")
    n

fn dat_hang() -> int:
    let t = spawn viec(9)
    let _ = t
    0

let z = dat_hang()
print("xong dat")
```

Kết quả quan sát được:

```text
xong dat
viec 9
```

Giải thích: `spawn viec(9)` trả về tác vụ ngay, nên hàm `dat_hang()` có thể trả `0` trước khi tác vụ nền in ra `viec 9`. Biểu thức `let _ = t` thể hiện rằng người lập trình cố ý không dùng tiếp tác vụ đó.

### 3. Bản ghi và tên bản ghi

Bản ghi là kiểu dữ liệu có các trường được đặt tên. Khi khai báo bằng `type`, tên kiểu (ví dụ `Inner`, `Outer`) không chỉ phục vụ việc hiển thị; nó còn là thông tin kiểu mà trình biên dịch dùng để suy luận, kiểm tra và chọn hành vi phù hợp.

```vis
type Inner:
    v: Result[int, str]

type Outer:
    xs: list[Inner]
```

Một giá trị có tên kiểu đầy đủ có thể được in dưới dạng:

```text
Outer(xs: [Inner(v: Err(e))])
```

Nếu tên bản ghi bị mất trong quá trình suy luận kiểu, biểu diễn có thể thoái hóa thành dạng không có tên kiểu, ví dụ `{xs: [{v: Err(e)}]}`. Đây không chỉ là khác biệt về hình thức hiển thị: mất tên bản ghi đồng nghĩa với việc thông tin kiểu bị hỏng, có thể dẫn tới chẩn đoán sai hoặc hành vi sai.

### 4. Trường hợp khó: `await` lồng trong literal bản ghi

Xét tình huống bản ghi ngoài chứa danh sách các bản ghi trong, và trường của bản ghi trong được khởi tạo bằng một biểu thức `await`:

```vis
type Inner:
    v: Result[int, str]

type Outer:
    xs: list[Inner]

async fn tao() -> Result[int, str]:
    Err("e")

fn main():
    let o: Outer = {xs: [{v: await tao()}]}
    print(o)
```

Chương trình trên hợp lệ về mặt kiểu: `tao()` trả `task[Result[int, str]]`, nên `await tao()` cho `Result[int, str]`, phù hợp với trường `v` của `Inner`.

Tuy nhiên, đây là tình huống khó cho quá trình suy luận kiểu vì có nhiều lớp lồng nhau:

1. `Outer` chứa trường `xs`.
2. `xs` có kiểu `list[Inner]`.
3. Phần tử `{v: await tao()}` là literal bản ghi chưa ghi tên; tên `Inner` phải được suy ra từ ngữ cảnh chứa nó.
4. Giá trị của trường `v` lại đến từ `await`, nên bộ suy luận phải hiểu kiểu của biểu thức `await` trước khi xác định bản ghi trong.

Trước v0.8.0, có hai nguyên nhân kỹ thuật khiến trường hợp này bị xử lý sai:

- Bộ hạ mã (bước chuyển biểu thức nguồn sang dạng trung gian để kiểm tra/chạy) chưa xử lý đầy đủ biểu thức `await` ở vị trí này, nên không suy ra được kiểu thực của trường; bản ghi trong bị mất tên kiểu.
- Cổng kiểm tra kiểu cuối cùng chỉ xét lớp ngoài, không duyệt đệ quy vào các phần tử bên trong container literal (như `list` hoặc `map`). Vì vậy, lỗi kiểu ẩn bên trong có thể bị bỏ lọt hoặc khiến cả biểu thức ngoài bị chối bỏ oan.

Hệ quả là một chương trình đúng có thể bị báo lỗi kiểu oan, trong khi mục tiêu đúng phải là: giữ tên `Inner` và chấp nhận chương trình.

### 5. Hành vi từ v0.8.0 (hiện hành ở v0.13.0)

Từ v0.8.0 đến nay, hành vi đã được điều chỉnh theo ba hướng:

1. Bộ hạ mã hiểu biểu thức `await` khi suy luận kiểu cho literal bản ghi, nhờ đó lấy được kiểu kết quả thực bên trong `task`.
2. Cổng kiểm tra kiểu cuối cùng duyệt đệ quy vào các container literal (`list`, `map`) để kiểm tra từng phần tử/giá trị bên trong.
3. Container rỗng như `[]` vẫn được xem là trường hợp chưa có phần tử cần kiểm tra, nên không bị chối bỏ oan chỉ vì chưa có thông tin kiểu cụ thể từ phần tử.

Do đó, các trường hợp `await` lồng trong `list` hoặc `map` được suy luận đúng tên bản ghi. Đồng thời, trường hợp thực sự có lỗi kiểu vẫn tiếp tục bị chẩn đoán.

## Ví dụ minh hoạ

### Ví dụ 1 — Gọi hàm `async` và chờ kết quả

```vis
async fn cong(a: int, b: int) -> int:
    a + b

let t = cong(1, 2)
print(await t)
```

Kết quả mong đợi:

```text
3
```

Nhận xét: `t` có kiểu `task[int]`; `await t` cho giá trị `int`.

### Ví dụ 2 — `spawn` tạo tác vụ nền

```vis
async fn viec(n: int) -> int:
    print("viec {n}")
    n

fn dat_hang() -> int:
    let t = spawn viec(9)
    let _ = t
    0

let z = dat_hang()
print("xong dat")
```

Kết quả mong đợi:

```text
xong dat
viec 9
```

Nhận xét: việc hoàn tất của tác vụ nền có thể diễn ra sau khi hàm gọi đã trả về.

### Ví dụ 3 — `await` lồng trong bản ghi chứa `list`

```vis
type Inner:
    v: Result[int, str]

type Outer:
    xs: list[Inner]

async fn tao() -> Result[int, str]:
    Err("e")

fn main():
    let o: Outer = {xs: [{v: await tao()}]}
    print(o)
```

Kết quả mong đợi:

```text
Outer(xs: [Inner(v: Err(e))])
```

Nhận xét: tên bản ghi `Inner` được giữ nguyên, và giá trị `Err("e")` có kiểu phù hợp với `Result[int, str]`.

### Ví dụ 4 — `await` lồng trong bản ghi chứa `map`

```vis
type Inner:
    v: Result[int, str]

type Outer2:
    m: map[str, Inner]

async fn tao() -> Result[int, str]:
    Err("e")

fn main():
    let o: Outer2 = {m: {"k": {v: await tao()}}}
    print(o)
```

Kết quả mong đợi:

```text
Outer2(m: {"k": Inner(v: Err(e))})
```

Nhận xét: việc kiểm tra kiểu duyệt vào giá trị bên trong `map`, nên bản ghi lồng vẫn được suy luận đúng.

### Ví dụ 5 — `await spawn` lồng trong bản ghi

```vis
type Inner:
    v: Result[int, str]

type Outer:
    xs: list[Inner]

async fn tao() -> Result[int, str]:
    Err("e")

fn main():
    let o: Outer = {xs: [{v: await spawn tao()}]}
    print(o)
```

Kết quả mong đợi:

```text
Outer(xs: [Inner(v: Err(e))])
```

Nhận xét: `spawn tao()` tạo `task[Result[int, str]]`; `await` lấy `Result[int, str]` từ tác vụ đó. Từ v0.8.0 đến nay, đường suy luận này được xử lý tương tự trường hợp `await tao()`.

### Ví dụ 6 — Danh sách rỗng bên cạnh phần tử hợp lệ

```vis
type Inner:
    v: Result[int, str]

type Outer3:
    xs: list[Inner]
    inner: Inner

async fn tao() -> Result[int, str]:
    Err("e")

fn main():
    let o: Outer3 = {xs: [], inner: {v: await tao()}}
    print(o)
```

Kết quả mong đợi:

```text
Outer3(xs: [], inner: Inner(v: Err(e)))
```

Nhận xét: `[]` là container rỗng, không chứa phần tử sai kiểu; do đó không bị coi là lỗi.

### Ví dụ 7 — Lỗi kiểu thực sự vẫn bị chẩn đoán

```vis
type Inner:
    v: Result[int, str]

type Outer:
    xs: list[Inner]

async fn tao() -> Result[int, str]:
    Err("e")

fn main():
    let h = fn(x): Ok(x)
    let o: Outer = {xs: [{v: await tao()}, {v: h("s")}]}
    print(o)
```

Kết quả mong đợi: chương trình bị từ chối bởi chẩn đoán kiểu (mã `VS0412`).

Nhận xét: phần tử đầu hợp lệ, nhưng phần tử thứ hai tạo ra giá trị có thành phần kiểu chưa xác định theo cách không tương thích với ngữ cảnh `Result[int, str]`. Việc sửa lỗi chối oan cho `await` lồng không làm mất khả năng phát hiện lỗi kiểu thực sự.

## Bài tập/kiểm chứng

### Bài tập 1

Cho đoạn mã:

```vis
async fn cong(a: int, b: int) -> int:
    a + b

let t = cong(1, 2)
```

Hãy xác định kiểu của `t` và biểu thức cần dùng để nhận giá trị `3`.

### Bài tập 2

Giải thích sự khác nhau giữa `spawn viec(9)` và `await viec(9)` về thời điểm nhận kết quả và thời điểm chương trình tiếp tục.

### Bài tập 3

Vì sao tên bản ghi (như `Inner`, `Outer`) không nên bị xem là chi tiết chỉ dành cho việc in đẹp?

### Bài tập 4

Chạy lại Ví dụ 3 và Ví dụ 4 bằng `vis` v0.13.0. Quan sát xem tên bản ghi có được giữ nguyên trong kết quả in hay không.

### Bài tập 5

Chạy Ví dụ 7 và xác nhận rằng trình biên dịch vẫn báo lỗi kiểu. Nêu lý do vì sao đây là hành vi đúng.

### Gợi ý đáp án

- Bài tập 1: `t` có kiểu `task[int]`; cần dùng `await t`.
- Bài tập 2: `spawn viec(9)` trả về `task` ngay và cho phép chương trình tiếp tục; `await viec(9)` chờ tác vụ hoàn tất rồi mới cho kết quả `int`.
- Bài tập 3: tên bản ghi mang thông tin kiểu dùng cho suy luận/kiểm tra; mất tên có thể làm hỏng quá trình suy luận hoặc gây chẩn đoán sai.
- Bài tập 4: kết quả mong đợi là `Outer(xs: [Inner(v: Err(e))])` và `Outer2(m: {"k": Inner(v: Err(e))})`.
- Bài tập 5: chương trình phải bị từ chối với `VS0412` vì có phần tử chứa lỗi kiểu thực sự, không phải vì `await`.

## Tham chiếu

- Tệp ví dụ trong mã nguồn:
  - `test/sem/async/await-co-ban.vis`
  - `test/sem/async/spawn-trong-ham.vis`
- Ca kiểm thử hồi quy liên quan đến `await`/`spawn` lồng trong literal bản ghi:
  - `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs` (các ca `ret_await_long_243` và `ret_spawn_long_244`)
- Mã nguồn xử lý kiểm tra kiểu cho container literal:
  - `crates/vis-types/src/tyck/hop_phantom.rs`

Ghi chú: các đường dẫn trên phản ánh cấu trúc mã nguồn của ViScript v0.8.0 tại thời điểm viết bài.
