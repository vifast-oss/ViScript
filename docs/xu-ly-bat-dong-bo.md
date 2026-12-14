<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý bất đồng bộ thực hành

ViScript có `async fn` trả `Task[T]`, `spawn`, `await`, kênh `chan[T]` và `stream[T]` **đồng
bộ**. Trang này chốt thứ tự chạy, kênh, kết quả task, timeout thăm dò và giới hạn hiện tại.
Nhớ: **gọi `async fn` không chạy thân** — chỉ `await`/`spawn` mới chạy.

## 1. `async fn`, `Task[T]` và `await`

- `async fn f() -> T` trả `Task[T]`; gọi `f()` chỉ tạo task.
- `await t` chạy tới xong và trả `T`; `main` đồng bộ vẫn `await` được.
- `await` hai lần cùng task trả **cache** kết quả, không chạy lại.

```python
async fn binh(x: int) -> int:
    print("thân đang chạy")
    x * x

fn main():
    let t = binh(7)
    print("chưa chạy")
    print(await t)
```

## 2. `spawn`: chạy song song hợp tác, FIFO

`spawn` nhận **tên hàm `async`**, **phương thức `async`** (`spawn obj.m()`, kể cả trên `dyn
Trait` — ST-845b) hoặc **giá trị hàm/closure** (`let f = fn…; spawn f(…)` — ST-844c). Closure
chụp **snapshot** môi trường lúc tạo; ghi vào biến bắt không xuyên ra ngoài. Chạy
`--workers > 1` với closure ⇒ trap `VS0508` (không Sendable). Các task chạy hợp tác theo thứ tự
spawn. Không `await` vẫn chạy nốt ở cuối chương trình (final-join) nhưng **mất kết quả** và lỗi
vẫn nổ — luôn `await` khi cần giá trị.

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

## 3. Kết quả task: `Result` và bản ghi

Task trả bất kỳ kiểu nào, kể cả `Result`; lỗi nghiệp vụ nên để trong `Result` thay vì để thân
task trap.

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

## 4. Kênh: `chan[T](n)`, `send`, `recv`, `close`

`chan[T](n)` tạo kênh đệm `n`; `send(v)`/`recv() -> T?` FIFO; `close()` đóng (gọi hai lần vô
hại). `recv` sau `close` trả hết hàng rồi `None`. Quên `close` ⇒ `recv` chờ tới deadlock
`VS0505`; gửi sau close ⇒ `VS0504`.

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

## 5. Timeout thăm dò: `recv_timeout(0)`, `send_timeout`

`recv_timeout(ms)`/`send_timeout(ms, v)` **chỉ chạy trong frame async** (gọi ở `main` đồng bộ là
`VS0501`). `ms = 0` là thăm dò tức thời, tất định — tiện kiểm kênh rỗng/đầy mà không `sleep`.
Không có cú pháp `select`; `select_recv*/select_send*` cũng chỉ trong `async fn`.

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

## 6. `stream[T]` là đồng bộ

`list.stream()` tạo stream lười, các method `filter/map/filter_map/take/collect` chạy đồng bộ — **không**
phải async stream và không có `for await`.

```python
fn main():
    let xs = [1, 2, 3, 4].stream().filter(x => x % 2 == 0).map(x => x * 10).collect()
    print(xs)
    var dem = 0
    for v in [5, 6, 7].stream().take(2):
        dem += v
    print(dem)
```

## 7. `scope:` — structured concurrency

`scope:` gom các task con vào một phạm vi: ra khối **bình thường** ⇒ join lần lượt theo thứ tự
tạo; thoát **bất thường** (`return`/`break`/`continue`/trap xuyên khối) ⇒ huỷ các task con còn
sống rồi mới thoát. Task con không sống quá scope.

```python
async fn noi(n: int) -> int:
    print(n)
    n

fn main():
    scope:
        spawn noi(1)
        spawn noi(2)
        print("trong")
    print("sau")   # in sau khi 1, 2 xong
```

Task tạo bằng `spawn <closure>` cũng là con của scope. Bên trong scope vẫn dùng `await`, `chan`,
HTTP async như thường. `scope:` cũng là **biểu thức
khối** (giá trị của câu cuối), ví dụ `fn f() -> int: scope: 41`. Scope chạy đúng ở frame async mặc định (W=1) và cả
`--workers >= 2`; huỷ cây con khi task cha bị `cancel()` đã có.

## 8. Giới hạn và bẫy

| Nhu cầu | Hiện có |
|---|---|
| Chạy nền | `spawn async_fn(args)` + `await` |
| Gửi dữ liệu giữa task | `chan[T](n)` + `send`/`recv`/`close` |
| Chờ có giới hạn | `recv_timeout(ms)`/`send_timeout(ms)` trong `async fn` |
| Nhiều kênh | `select_recv*/select_send*` (chỉ frame async) |
| Gom task con | `scope:` — join khi ra, huỷ anh em khi thoát bất thường |
| Huỷ/chờ task | `t.cancel()`, `t.await_timeout(ms)`, `task_all`, `task_race` |
| Duyệt lười | `list.stream()` (đồng bộ) |
| Mạng có timeout | `http.*_timeout` + `cap[Net]` (xem [`xu-ly-http.md`](xu-ly-http.md)) |

Bẫy và giới hạn:

- **Quên `await` ≠ không chạy**: thân chạy muộn ở final-join, kết quả mất, lỗi vẫn `VS0506`.
- **`spawn`** nhận tên hàm/method `async` (kể cả `spawn d.m()` trên `dyn`), closure giá trị
  hàm (`spawn f(…)`) và lambda inline `spawn (fn…)(…)`; `--tên` cho closure xếp theo tham số
  khai báo (sai/thiếu/thừa ⇒ `VS0412` tĩnh), riêng `spawn d.m()` vẫn chưa nhận `--tên`.
  Closure chụp snapshot — ghi vào capture là lỗi tĩnh `VS0413`, nên ghi trong task không đổi
  biến ngoài; `--workers > 1` với closure cấp chương trình ⇒ `VS0508` (closure cục bộ trong
  thân task worker vẫn chạy).
- **Quên `close()`** ⇒ `recv` chờ mãi tới `VS0505`; **gửi sau close** ⇒ `VS0504`;
  `chan(0)` không receiver cũng deadlock.
- **In trong task chỉ ổn định ở 1 worker** (mặc định); chạy `--workers > 1` thì `await` rồi in
  tổng kết, đừng dựa vào thứ tự in.
- **Không có** `Future`, cú pháp `select`, `for await`; đã có `t.cancel()`, `t.await_timeout(ms)`,
  `task_all`, `task_race` và `scope:` (ADR-022).
- **Có** `async fn` trong trait + gọi qua `dyn` (ST-845/ADR-023): `trait Kho: async fn lay(self) -> int`;
  `await k.lay()` trả đúng kiểu; `spawn k.lay()` tạo task đúng (ST-845b).
- **`recv_timeout`/`select_*` ở `main` đồng bộ** ⇒ `VS0501`; bọc trong `async fn`.
- **`sleep_ms` trong frame** trả `Err`; đừng minh hoạ timeout bằng sleep.
- **Ngân sách** 40.000.000 (`VS0510`) và trần 200.000 turn scheduler — vòng lặp task vô hạn sẽ trap.
