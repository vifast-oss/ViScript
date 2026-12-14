<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Công thức thường dùng

Mười ba mẩu ngắn tra nhanh; mỗi mục link trang chi tiết. Khối có `cap`/mạng chỉ cần chạy tay
đúng môi trường — `vis check` vẫn xanh.

## 1. Đọc tệp, đếm dòng → [`xu-ly-tep.md`](xu-ly-tep.md)

```python
use std.fs

fn main(goc: cap[Dir] @ p"." (write)):
    fs.write("tmp.txt", "a\nb\nc\n")
    match fs.read_lines("tmp.txt"):
        Ok(xs): print(xs.len())
        Err(e): print(e.message)
    match fs.remove("tmp.txt"):
        Ok(_): print("don xong")
        Err(e): print(e.message)
```

## 2. JSON get/set → [`xu-ly-json.md`](xu-ly-json.md)

```python
use std.json

fn main():
    let v = match json.decode(r"""{"server":{"port":8080}}"""):
        Ok(v): v
        Err(e): panic(e.message)
    print(json.get_path_int(v, "server.port") ?? 0)
    let m = match json.set_path(v, "server.port", Json.Num(9090)):
        Ok(j): j
        Err(e): panic(e.message)
    print(json.get_path_int(m, "server.port") ?? 0)
```

## 3. CSV đọc/ghi → [`xu-ly-csv.md`](xu-ly-csv.md)

`csv.encode` trả `str` (không `Result`) và dùng CRLF giữa hàng.

```python
use std.csv

fn main():
    let rows = match csv.parse("ten,diem\nAn,8\nBình,9\n"):
        Ok(r): r
        Err(e): panic(e.message)
    for rec in csv.records(rows):
        print(rec["ten"] + "=" + rec["diem"])
    print(csv.encode(rows))
```

## 4. HTTP GET JSON → [`xu-ly-http.md`](xu-ly-http.md)

Chạy tay với mock (`python3 web/server/static/content/examples/http-mock.py`); `get_json` là `Err` khi ≠ 2xx hoặc JSON hỏng.

```python
use std.http
use std.json

fn main(net: cap[Net] @ "127.0.0.1"):
    match http.get_json("http://127.0.0.1:8765/data.json"):
        Ok(j):
            match json.get_path_int(j, "server.port"):
                Some(n): print("port={n}")
                None: print("port=?")
        Err(e): print(e.message)
```

## 5. SQLite query → [`xu-ly-sqlite.md`](xu-ly-sqlite.md)

`:memory:` không cần tệp/cap; luôn dùng `?` cho dữ liệu.

```python
use std.sqlite
from std.sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (ten TEXT, diem REAL)", [])
    sqlite.execute(h, "INSERT INTO t VALUES (?, ?)", [SqlValue.Text("An"), SqlValue.Real(9.5)])
    match sqlite.query(h, "SELECT ten, diem FROM t", []):
        Ok(rs): print(rs.rows)
        Err(e): print(e.message)
    let _ = sqlite.close(h)
```

## 6. Regex trích → [`xu-ly-regex.md`](xu-ly-regex.md)

Nhóm bắt là `str?`; in thẳng ra `Some(...)`, nên dùng `??`.

```python
use std.regex

fn main():
    match regex.captures(r"(\d{4}-\d{2}-\d{2}) (\w+) (.+)", "2026-12-12 ERROR mat ket noi"):
        Ok(c):
            print(c[1] ?? "?")
            print(c[2] ?? "?")
            print(c[3] ?? "?")
        Err(e): print(e.message)
```

## 7. CLI args → [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md)

`--` tách argv của chương trình; `args.parse(argv, spec)` trả `Json`.

```python
use std.args
use std.json

fn main(argv: list[str]):
    match args.parse(argv, ["mode:str=dev", "port|p:int=8080"]):
        Ok(k):
            print(json.get_path_str(k, "values.mode") ?? "?")
            print(json.get_path_int(k, "values.port") ?? 0)
        Err(e): print(e.message)
```

## 8. Cấu hình env/file → [`xu-ly-cau-hinh.md`](xu-ly-cau-hinh.md)

`env.parse` đọc chuỗi `.env`; `env.get_or` đọc biến tiến trình. Precedence tự viết: env > file > mặc định.

```python
use std.env
use std.map

fn main():
    let tu_file = {"APP_MUC": "info"}
    let tu_env = match env.parse("APP_MUC=debug\n"):
        Ok(v): v
        Err(e): panic(e.message)
    print(map.get_or(tu_env, "APP_MUC", map.get_or(tu_file, "APP_MUC", "warn")))
    print(env.get_or("VIS_DEMO", "chua-dat"))
```

## 9. Async gọi hai việc → [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md)

`spawn` nhận hàm/method `async` và closure (kể cả lambda inline); chưa `await` thì thân chưa chạy.

```python
async fn viec(n: int) -> int:
    n * 2

fn main():
    let t1 = spawn viec(3)
    let t2 = spawn viec(4)
    let a = await t1
    let b = await t2
    print(a + b)
```

## 10. `test fn` → [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md)

Tệp test **không có `fn main`** (chung tệp là `VS0302`); chạy `vis test <tệp>`.

```python
fn cong(a: int, b: int) -> int:
    a + b

test fn cong_dung():
    assert cong(1, 2) == 3
    assert cong(-1, 1) == 0
```

## 11. `map.entries` / `map.from_entries` + top-N → [`phuong-thuc-loi.md`](phuong-thuc-loi.md)

`entries()` trả list cặp theo thứ tự chèn; `from_entries()` là nghịch đảo (last-wins, O(n)).
Tuple không chỉ số được — chuyển sang record khi cần `sort_by`.

```python
use std.list
use std.map
use std.str

fn main():
    let dem = list.frequency(str.split("vi script vi chạy nhanh vi script", " "))
    var rows: list[{ten: str, n: int}] = []
    for (k, v) in dem.entries():
        rows.push({ten: k, n: v})
    print(rows.sort_by(r => r.n).reverse().take(2))
    var chuan: list[tuple[str, str]] = []
    for (ten, sdt) in [(" An ", "1"), ("Bình", "2"), ("An", "3")]:
        chuan.push((str.trim(ten), sdt))
    let ds = map.from_entries(chuan)
    print(ds, ds.get("An"))
```

## 12. Bytes, hex và SHA-256 → [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md)

`bytes.len` đếm **byte**, khác `str.char_count` (scalar Unicode).

```python
use std.bytes
use std.crypto

fn main():
    let bs = bytes.from_str("ViScript")
    print(bytes.len(bs))          # 8
    print(bytes.hex(bs))          # 5669536372697074
    print(crypto.sha256("ViScript"))
```

## 13. Stream lười: dừng trước khi tính hết → [`xu-ly-hieu-nang.md`](xu-ly-hieu-nang.md)

`stream()` lười; `collect()` mới chạy. Dùng khi chỉ cần vài phần tử đầu.

```python
fn main():
    let xs = [1, 2, 3, 4, 5, 6]
    let kq = xs.stream().filter(n => n % 2 == 0).map(n => n * n).take(2).collect()
    print(kq)     # [4, 16]
    print(xs)     # list gốc không đổi
```
