<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý bất đồng bộ trong ViScript

## Mục tiêu

Tài liệu này trình bày mô hình lập trình bất đồng bộ của ViScript ở phiên bản v0.28.0 theo góc nhìn thực hành. Nội dung tập trung vào cách tạo và chờ tác vụ, cách phối hợp tác vụ bằng kênh, cũng như các trường hợp biên mà người viết chương trình cần nắm để suy luận đúng về thứ tự thực thi và kết quả.

## Phạm vi

Tài liệu bao gồm các chủ đề sau:

- Khái niệm `async fn`, `Task[T]`, `await`, `spawn` và `scope:`.
- Kênh đệm `chan[T]`, các thao tác `send`/`recv`/`close`.
- Cơ chế chờ có giới hạn bằng `recv_timeout`/`send_timeout` và các hàm chọn kênh dạng `select_*` khi có trong ngữ cảnh bất đồng bộ.
- Một số tiện ích vòng đời tác vụ hiện có: `t.cancel()`, `t.await_timeout(ms)`, `task_all`, `task_race`.
- Các giới hạn hiện hành và lỗi thường gặp.

Tài liệu không đi sâu vào các giao thức mạng cụ thể; đối với HTTP bất đồng bộ và quyền truy cập mạng, xem thêm [`xu-ly-http.md`](xu-ly-http.md). Cần phân biệt rõ: `stream[T]` trong ViScript hiện là cơ chế duyệt lười **đồng bộ**, không phải dòng bất đồng bộ.

## Mô hình thực thi bất đồng bộ

ViScript sử dụng mô hình thực thi hợp tác (cooperative). Một hàm khai báo bằng `async fn` khi được gọi sẽ trả về giá trị kiểu `Task[T]`; lời gọi đó **không** thực thi thân hàm. Thân hàm chỉ được thực thi khi tác vụ được `await`, hoặc khi tác vụ được đưa vào bộ lập lịch thông qua `spawn`.

Các tác vụ do `spawn` tạo ra được lập lịch hợp tác theo thứ tự tạo (FIFO) trong điều kiện thực thi mặc định. Khi chương trình kết thúc, các tác vụ đã được tạo nhưng chưa được chờ vẫn có thể được chạy nốt ở pha nối cuối (final-join). Tuy nhiên, cách này không cho phép thu lại kết quả một cách có cấu trúc, và nếu thân tác vụ phát sinh lỗi thì lỗi vẫn được báo ra. Do đó, về mặt phương pháp, nên dùng `await` tại điểm cần kết quả hoặc cần quan sát lỗi.

Ở cấu hình mặc định một worker, thứ tự xuất ra màn hình từ các tác vụ thường ổn định hơn để quan sát. Khi chạy với nhiều worker (`--workers > 1`), thứ tự in có thể xen kẽ; vì vậy không nên phụ thuộc vào thứ tự in, mà nên `await` rồi mới tổng hợp và in kết quả cuối.

Bộ thực thi có ngân sách giới hạn để ngăn vòng lặp vô hạn tiêu tốn tài nguyên. Khi vượt ngân sách thực thi ngữ nghĩa, chương trình bị chẩn đoán lỗi `VS0510`; ngoài ra còn có trần số lượt chuyển của bộ lập lịch. Các chương trình có vòng lặp tác vụ vô hạn vì thế không được bảo đảm chạy mãi.

## Task, await, spawn và scope

### `async fn`, `Task[T]` và `await`

- `async fn f() -> T` trả về `Task[T]`. Lời gọi `f()` chỉ tạo tác vụ, chưa chạy thân hàm.
- `await t` chạy tác vụ `t` đến khi hoàn tất và trả về giá trị kiểu `T`. Trong `main` đồng bộ vẫn có thể dùng `await`.
- Nếu `await` cùng một tác vụ nhiều lần, lần sau trả về kết quả đã được lưu (cache), không thực thi lại thân hàm.

```python
async fn binh(x: int) -> int:
    print("thân đang chạy")
    x * x

fn main():
    let t = binh(7)
    print("chưa chạy")
    print(await t)
```

### `spawn`: tạo tác vụ chạy hợp tác

`spawn` nhận một trong các dạng sau:

- Tên hàm `async`.
- Phương thức `async` (kể cả lời gọi qua đối tượng trait động như `spawn obj.m()`).
- Giá trị hàm hoặc closure (`let f = fn ...; spawn f(...)`), bao gồm cả lambda nội tuyến dạng `spawn (fn ...)(...)`.

Đối với closure, môi trường được chụp tại thời điểm tạo tác vụ (snapshot). Việc ghi vào biến bị chụp từ bên trong closure là lỗi tĩnh (`VS0413`), do đó tác vụ không thể làm thay đổi biến bên ngoài thông qua capture. Khi chạy với `--workers > 1`, closure cấp chương trình không được xem là có thể gửi an toàn giữa các worker và sẽ bị chặn bởi lỗi `VS0508`; closure cục bộ trong thân tác vụ worker vẫn có thể chạy.

Các tham số đặt tên bằng cú pháp `--tên` khi `spawn` closure/hàm giá trị được đối chiếu theo tham số khai báo; sai, thiếu hoặc thừa tham số sẽ bị từ chối tĩnh (`VS0412`). Riêng dạng `spawn d.m()` trên đối tượng trait động hiện chưa nhận tham số đặt tên kiểu này.

```python
async fn viec(n: int) -> int:
    print("task {n} chạy")
    n * 2

fn main():
    let t1 = spawn viec(1)
    let t2 = spawn viec(2)
    print("đã tạo")
    let a = await t1
    let b = await t2
    print(a + b)
```

### Kết quả tác vụ và biểu diễn lỗi

Một tác vụ có thể trả về bất kỳ kiểu nào, kể cả `Result`. Với lỗi nghiệp vụ dự kiến, nên biểu diễn bằng `Result` để bên gọi xử lý bằng `match`; tránh để thân tác vụ kết thúc bằng lỗi văng (trap) nếu đó là tình huống cần xử lý có chủ đích.

```python
async fn chia(a: int, b: int) -> Result[int, str]:
    if b == 0:
        Err("chia cho 0")
    else:
        Ok(a // b)

fn main():
    let t = spawn chia(9, 3)
    match await t:
        Ok(v): print(v)
        Err(e): print(e)
    let t2 = spawn chia(1, 0)
    match await t2:
        Ok(v): print(v)
        Err(e): print(e)
```

### `scope:` và đồng thời có cấu trúc

Khối `scope:` gom các tác vụ con vào một phạm vi có vòng đời rõ ràng:

- Nếu khối thoát bình thường, thời điểm chạy tiếp sau scope sẽ diễn ra sau khi các tác vụ con được nối (join) lần lượt theo thứ tự tạo.
- Nếu khối thoát bất thường (do `return`, `break`, `continue` hoặc lỗi văng xuyên khối), các tác vụ con còn sống sẽ bị hủy trước khi thoát.

Nhờ đó, tác vụ con không thể sống lâu hơn phạm vi đã khai báo. Tác vụ tạo bằng `spawn` với closure cũng là tác vụ con của scope khi được tạo trong scope. Bên trong `scope:` vẫn có thể dùng `await`, kênh, và các thao tác bất đồng bộ khác theo quy tắc thông thường.

`scope:` cũng có thể được dùng như một biểu thức khối, nhận giá trị của câu cuối:

```python
fn f() -> int:
    scope:
        41
```

Ví dụ cơ bản:

```python
async fn noi(n: int) -> int:
    print(n)
    n

fn main():
    scope:
        spawn noi(1)
        spawn noi(2)
        print("trong")
    print("sau")   # được in sau khi các tác vụ trong scope hoàn tất
```

`scope:` hoạt động trong frame bất đồng bộ mặc định (một worker) và cũng hoạt động khi chạy với `--workers >= 2`. Khi một tác vụ cha bị hủy, cây tác vụ con liên quan cũng được hủy theo cơ chế hiện có.

## Kênh, timeout và mẫu chọn thao tác

### Kênh `chan[T]`

`chan[T](../n)` tạo một kênh có bộ đệm kích thước `n`.

- `send(v)` gửi một giá trị vào kênh.
- `recv()` nhận một giá trị và trả về `T?` (kiểu tùy chọn).
- `close()` đóng kênh; gọi `close()` lần thứ hai là thao tác vô hại.

Ngữ nghĩa quan trọng:

- Kênh hoạt động theo thứ tự FIFO.
- Sau khi kênh đã đóng, `recv()` tiếp tục trả về các phần tử còn lại trong hàng đợi; khi hàng đợi rỗng thì trả `None`.
- Nếu quên `close()` trong khi phía nhận vẫn đang chờ dữ liệu, chương trình có thể rơi vào trạng thái chờ mãi và bị chẩn đoán deadlock `VS0505`.
- Gửi vào kênh đã đóng gây lỗi `VS0504`.
- Kênh dung lượng `0` mà không có bên nhận cũng có thể dẫn đến deadlock.

```python
async fn san_xuat(c: chan[int]):
    c.send(10)
    c.send(20)
    c.send(30)
    c.close()

fn main():
    let c = chan[int](4)
    spawn san_xuat(c)
    var tong = 0
    while true:
        match c.recv():
            Some(v): tong += v
            None: break
    print(tong)
```

### Timeout thăm dò

`recv_timeout(ms)` và `send_timeout(ms, v)` chỉ được dùng trong frame bất đồng bộ (ví dụ bên trong `async fn`). Gọi các thao tác này ở `main` đồng bộ sẽ bị chẩn đoán `VS0501`.

Khi `ms = 0`, thao tác mang tính thăm dò tức thời và có tính tất định: phù hợp để kiểm tra kênh rỗng/đầy mà không cần đưa chương trình vào trạng thái ngủ.

```python
async fn thu(c: chan[int]) -> str:
    match c.recv_timeout(0):
        Some(v): "có {v}"
        None: "rỗng ngay"

fn main():
    let c = chan[int](1)
    let t = spawn thu(c)
    print(await t)
    c.send(5)
    let t2 = spawn thu(c)
    print(await t2)
```

### Chọn nhiều kênh: `select:`

Từ `ST-1441` (`0.15`, `VD-1037`), ViScript có cú pháp `select:` (khối thụt lề như `match:`) để chọn
một nhánh sẵn sàng giữa nhiều kênh `Chan[T]` (kể cả khác kiểu), timer và nhánh mặc định:

```python
fn main():
    let hang = chan[int](1)
    let tin = chan[int](1)
    let _ = tin.send(7)
    select:
        recv hang as x:
            print("hang", x)
        recv tin as msg:
            print("tin", msg)
        timeout 100:
            print("het gio")
    select:
        recv hang as y:
            print("co", y)
        else:
            print("khong san sang")
```

- `recv <kênh> [as <pattern>] [if <guard>]:` — nhận giá trị đã có hoặc `None` khi kênh đã đóng;
  `as <pattern>` nhận `T?` (ví dụ `as x` rồi `match x`), không có `as` chỉ tiêu thụ/dọn giá trị.
- `send <kênh>, <giá trị> [if <guard>]:` — gửi khi kênh nhận được ngay; nhánh gửi trên kênh đã đóng
  bị bỏ qua (không trap).
- `await <Task[T]> [as <pattern>] [if <guard>]:` — nhánh sẵn sàng khi task đã xong; `as <pattern>`
  nhận `T`, không có `as` vẫn `await` để lan lỗi `VS0506` (mã gốc) nếu task lỗi. Ví dụ
  `await t1 as a:` / `await t2 as b:`.
- `timeout <ms> [if <guard>]:` — `ms=0` thăm dò tức thời; `ms>0` hẹn timer reactor (nhiều timeout
  chọn `ms` nhỏ nhất); `else:` thắng khi không kênh/task nào sẵn sàng (mặc định).
- Kênh, giá trị gửi, `ms`, guard được đánh giá **một lần** theo thứ tự nhánh khi vào `select`; guard
  false bỏ nhánh đó. Các nhánh kênh sẵn sàng được quét xoay vòng tất định (fairness).
- Nếu mọi nhánh kênh đều chờ và không có `timeout`/`else` mà không còn tác vụ nào chạy được ⇒
  deadlock `VS0505`; gọi `select:` ngoài đường frame async bị từ chối bằng `VS0501`.
- Vẫn giữ các hàm thấp `select_recv*`/`select_send*` cho trường hợp cùng một kiểu kênh hoặc cần
  kết quả dạng chỉ số/record. Nhánh `Future` lười trong `select:` còn là non-goal hiện tại; `Task`
  đã hỗ trợ qua `await <task>`.

## Trường hợp biên và giới hạn

### Bảng tóm tắt khả năng

| Nhu cầu | Cơ chế hiện có |
|---|---|
| Chạy tác vụ nền | `spawn` trên hàm/phương thức/giá trị hàm async + `await` |
| Trao đổi dữ liệu giữa các tác vụ | `chan[T](../n)` với `send`/`recv`/`close` |
| Chờ có giới hạn / thăm dò tức thời | `recv_timeout(ms)` / `send_timeout(ms, v)` trong `async fn` |
| Phối hợp nhiều kênh/task/timer | Cú pháp `select:` (`recv`/`send`/`await`/`timeout`/`else`/guard) hoặc các hàm `select_recv*`/`select_send*` trong frame async |
| Gom vòng đời tác vụ con | `scope:` (join khi thoát bình thường, hủy khi thoát bất thường) |
| Hủy hoặc chờ tác vụ có hạn | `t.cancel()`, `t.await_timeout(ms)`, `task_all`, `task_race` |
| Duyệt lười dữ liệu trong bộ nhớ | `list.stream()` (đồng bộ) |
| Mạng có timeout | Các hàm `http.*_timeout` kết hợp `cap[Net]` |

### Các giới hạn và bẫy cần lưu ý

- **Quên `await` không đồng nghĩa với không chạy**: tác vụ có thể vẫn được chạy nốt ở pha nối cuối, nhưng kết quả bị bỏ mất; nếu có lỗi, lỗi vẫn xuất hiện (chẳng hạn `VS0506`).
- **`spawn` chỉ nhận mục tiêu hợp lệ**: hàm/phương thức `async` (kể cả phương thức trên trait động), giá trị hàm/closure, hoặc lambda nội tuyến. Đối với closure, tham số đặt tên `--tên` được kiểm tra tĩnh theo tham số khai báo (sai/thiếu/thừa báo `VS0412`); dạng `spawn d.m()` trên trait động chưa nhận cú pháp này.
- **Closure chụp theo snapshot**: ghi vào biến bị chụp là lỗi tĩnh `VS0413`. Khi chạy `--workers > 1`, closure cấp chương trình bị chặn bởi `VS0508`; closure cục bộ bên trong thân tác vụ worker vẫn được phép.
- **Đóng kênh đúng thời điểm**: quên `close()` có thể khiến `recv()` chờ vô hạn đến deadlock `VS0505`; gửi sau khi đóng gây `VS0504`; kênh dung lượng `0` không có bên nhận cũng có thể deadlock.
- **Thứ tự in không phải hợp đồng ngữ nghĩa khi đa worker**: ở chế độ mặc định một worker, đầu ra dễ quan sát hơn; ở `--workers > 1`, nên `await` rồi mới in tổng kết.
- **Những gì chưa có**: không có kiểu `Future` công khai, không có `for await`; cú pháp `select:` đã có cho kênh/timer/else/guard và `Task` (`await t as x`), nhưng chưa nhận nhánh `Future` lười. Những gì đã có gồm `t.cancel()`, `t.await_timeout(ms)`, `task_all`, `task_race` và `scope:`.
- **Hàm `async` trong trait**: ViScript hỗ trợ khai báo và gọi hàm `async` trong trait, kể cả gọi qua đối tượng trait động; `await k.lay()` trả về đúng kiểu và `spawn k.lay()` tạo tác vụ tương ứng.
- **Ràng buộc ngữ cảnh của timeout/select**: `recv_timeout`/`send_timeout`, `select_*` và cú pháp `select:` gọi ở runtime đồng bộ (không có `async fn`/kênh bị động) sẽ bị `VS0501`; chương trình có `select:` được CLI định tuyến sang frame async.
- **`sleep_ms` trong frame bất đồng bộ**: trong frame được bật, `sleep_ms(0)` trả ngay; `sleep_ms(ms > 0)` nhường lịch hợp tác theo timer (không chặn worker). Chỉ giá trị âm hoặc vượt trần mới trả `Err`.
- **Giới hạn tài nguyên**: vượt ngân sách thực thi ngữ nghĩa (40.000.000) gây `VS0510`; ngoài ra có trần 200.000 lượt của bộ lập lịch. Vòng lặp tác vụ vô hạn sẽ bị dừng bởi các giới hạn này.

## Tham chiếu

- [Xử lý HTTP](xu-ly-http.md)
- [Thư viện chuẩn](thu-vien-chuan.md)
- [Bắt đầu nhanh](guide/getting-started.md)
- [CLI](cli.md)
