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

`spawn` chỉ nhận **tên hàm `async`** (không lambda/biểu thức); các task chạy hợp tác theo thứ
tự spawn. Không `await` vẫn chạy nốt ở cuối chương trình (final-join) nhưng **mất kết quả** và
lỗi vẫn nổ — luôn `await` khi cần giá trị.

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

## 7. Giới hạn và bẫy

| Nhu cầu | Hiện có |
|---|---|
| Chạy nền | `spawn async_fn(args)` + `await` |
| Gửi dữ liệu giữa task | `chan[T](n)` + `send`/`recv`/`close` |
| Chờ có giới hạn | `recv_timeout(ms)`/`send_timeout(ms)` trong `async fn` |
| Nhiều kênh | `select_recv*/select_send*` (chỉ frame async) |
| Duyệt lười | `list.stream()` (đồng bộ) |
| Mạng có timeout | `http.*_timeout` + `cap[Net]` (xem [`xu-ly-http.md`](xu-ly-http.md)) |

Bẫy và giới hạn:

- **Quên `await` ≠ không chạy**: thân chạy muộn ở final-join, kết quả mất, lỗi vẫn `VS0506`.
- **`spawn` chỉ nhận tên hàm `async`** — lambda/biểu thức/`--named` là `VS0412`.
- **Quên `close()`** ⇒ `recv` chờ mãi tới `VS0505`; **gửi sau close** ⇒ `VS0504`;
  `chan(0)` không receiver cũng deadlock.
- **In trong task chỉ ổn định ở 1 worker** (mặc định); chạy `--workers > 1` thì `await` rồi in
  tổng kết, đừng dựa vào thứ tự in.
- **Không có** `Future`, cú pháp `select`, cancel/timeout task, `for await` (ST-844 đang mở).
- **Có** `async fn` trong trait + gọi qua `dyn` (ST-845/ADR-023): `trait Kho: async fn lay(self) -> int`;
  `await k.lay()` trả đúng kiểu; `spawn d.m()` vẫn là nợ `ST-845b`.
- **`recv_timeout`/`select_*` ở `main` đồng bộ** ⇒ `VS0501`; bọc trong `async fn`.
- **`sleep_ms` trong frame** trả `Err`; đừng minh hoạ timeout bằng sleep.
- **Ngân sách** 40.000.000 (`VS0510`) và trần 200.000 turn scheduler — vòng lặp task vô hạn sẽ trap.
