<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý dữ liệu lớn thực hành

Điểm quan trọng nhất: ViScript **đã có streaming kéo lười** (`fs.read_lines_stream`,
`csv.stream`, `json.decode_lines_stream`, `proc.spawn`/`proc.spawn_with`) cho tệp/tiến trình
lớn theo dòng, nhưng các API gom lô (`fs.read`/`read_lines`/`read_bytes`, `csv.parse`,
`json.decode_lines`, `json.decode_lines_stream` khi gọi `.collect()`) vẫn **nạp toàn bộ** vào
RAM. `fs.read`/`read_bytes`/`read_lines`/`read_raw` có trần **16 MiB** (vượt ⇒ `Err`/trap),
`fs.append`/`write` không có trần; streaming mỗi dòng có trần **8 MiB**. Trang này dạy xử lý
theo **lô trong bộ nhớ**, kiểm kích thước trước khi đọc, dùng stream khi cần, và các bẫy
newline/CSV/SQLite. Nền API xem [`xu-ly-tep.md`](xu-ly-tep.md),
[`xu-ly-csv.md`](xu-ly-csv.md), [`xu-ly-json.md`](xu-ly-json.md),
[`xu-ly-sqlite.md`](xu-ly-sqlite.md).

## 1. Sự thật bộ nhớ: eager hay stream?

| API | Bản chất |
|---|---|
| `fs.read` / `fs.read_bytes` / `fs.read_raw` | Nạp **toàn bộ** tệp, trần **16 MiB** |
| `fs.read_lines` | **List eager**, trần **16 MiB** |
| `fs.read_lines_stream(path)` | `Result[stream[str], Error]` kéo lười từng dòng (trần 8 MiB/dòng) |
| `csv.parse(s)` | Parse **cả chuỗi** (field nhiều dòng cần cả chuỗi) |
| `csv.stream(path)` | `Result[stream[list[str]], Error]` đọc CSV theo dòng bản ghi |
| `json.decode_lines(s)` | All-or-nothing: một dòng hỏng là `Err` cả lô |
| `json.decode_lines_stream(s)` | `Result[stream[Json], Error]` NDJSON từng dòng |
| `proc.spawn` / `proc.spawn_with` | Stream stdout tiến trình ngoài theo dòng, timeout/kill nhóm |
| `list.chunk` / `.stream()` | Chỉ chia lô **sau khi** list đã nằm trong RAM |

Trần `fs` đọc là **16 MiB** (`FS_READ_MAX_BYTES`), không phải 8 MiB (8 MiB là `net.read`/HTTP/
stdin/trần một dòng stream). Tệp lớn hơn ngưỡng: dùng `fs.read_lines_stream`/`csv.stream`/
`json.decode_lines_stream` (tiêu thụ lười) hoặc chia ở tầng ngoài (split/`head`/DB). Nhớ
`cap[Dir]`; ghi cần `(write)`:

```python
use std/fs
use std/str

fn main(goc: cap[Dir] @ p"." (write)):
    match fs.mkdir_all("vis-tmp-lon"):
        Ok(_): print("mkdir ok")
        Err(e): print(e.message)
    match fs.write("vis-tmp-lon/so.txt", "10\n20\n30\n"):
        Ok(_): print("ghi ok")
        Err(e): print(e.message)
    let dong = match fs.read_lines("vis-tmp-lon/so.txt"):
        Ok(v): v
        Err(e): panic(e.message)
    var tong = 0
    for d in dong:
        tong += match str.parse_int(d):
            Some(n): n
            None: 0
    print("dong={dong.len()}")
    print("tong={tong}")
    match fs.remove_all("vis-tmp-lon"):
        Ok(_): print("don ok")
        Err(e): print(e.message)
```

## 2. Đếm và tổng theo dòng

`fs.read_lines` trả `list[str]` đã bỏ `\r` cuối và bỏ dòng rỗng do newline cuối; dòng rỗng ở
giữa vẫn giữ. Duyệt list một lần, tránh `str.split("\n")` (giữ cả newline cuối và `\r`).

## 3. Ghi nối theo lô

- `fs.write` ghi đè; `fs.append` mở append + `write_all` — **không** đảm bảo atomic/fsync, cha
  phải tồn tại.
- `fs.write_lines(path, xs)` tự thêm newline giữa các dòng.
- Ghi từng dòng trong vòng lặp lớn là nhiều syscall; gom lô rồi `append` một lần.

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    match fs.mkdir_all("vis-tmp-lon"):
        Ok(_): print("mkdir ok")
        Err(e): print(e.message)
    match fs.write("vis-tmp-lon/a.txt", "một\n"):
        Ok(_): print("write ok")
        Err(e): print(e.message)
    match fs.append("vis-tmp-lon/a.txt", "hai\n"):
        Ok(_): print("append ok")
        Err(e): print(e.message)
    match fs.read_lines("vis-tmp-lon/a.txt"):
        Ok(v): print(v)
        Err(e): print(e.message)
    match fs.write_lines("vis-tmp-lon/b.txt", ["x", "y"]):
        Ok(_): print("write_lines ok")
        Err(e): print(e.message)
    match fs.read("vis-tmp-lon/b.txt"):
        Ok(s): print(s)
        Err(e): print(e.message)
    match fs.remove_all("vis-tmp-lon"):
        Ok(_): print("don ok")
        Err(e): print(e.message)
```

## 4. CSV: parse cả chuỗi, không parse từng dòng

- `csv.parse(s)` trả `list[list[str]]`; `csv.records(s)` trả list map theo header.
- **Field chứa newline/ dấu phẩy trong ngoặc kép** chỉ đúng khi parse **cả chuỗi**; parse từng
  dòng sẽ vỡ bản ghi nhiều dòng.
- `csv.encode(rows)` sinh CSV có quote khi cần; BOM chỉ xử lý ở đầu chuỗi.
- `csv.stream(path)` trả `stream[list[str]]` đọc theo dòng, hợp với tệp lớn; `csv.parse(s)` vẫn
  là cách parse cả chuỗi khi cần bản ghi nhiều dòng.

```python
use std/csv

fn main():
    let rows = match csv.parse("An,8.5\nBình,9\n"):
        Ok(v): v
        Err(e): panic(e.message)
    for r in rows:
        print(r[0] + ": " + r[1])
    print(csv.encode([["a", "b"], ["x,y", "2"]]))
```

## 5. NDJSON và chia lô

- `json.decode_lines(s)` all-or-nothing; muốn **cứu dòng hỏng**, lặp `json.decode` từng dòng và
  bỏ qua `Err`.
- `list.chunk(xs, n)` giữ phần dư; `chunks_exact` bỏ dư; `n = 0` trap `VS0501`.
- `.stream().take(k)` lười **tính toán**, nhưng nguồn vẫn nằm trong RAM — không cứu OOM.

```python
use std/json
use std/list

fn main():
    let lines = [r"""{"a":1}""", "hong", r"""{"a":2}"""]
    var ok: list[Json] = []
    for s in lines:
        match json.decode(s):
            Ok(v): ok = ok.push(v)
            Err(e): print("bo dong hong")
    var tong = 0
    for v in ok:
        tong += json.get_path_int(v, "a") ?? 0
    print("tong={tong}")
    print("chunk={list.chunk([1, 2, 3], 2)}")
```

## 6. SQLite lô: transaction + tham số hoá

- `sqlite.execute_batch(h, sql)` **không nhận tham số** và **không nguyên tử** nếu thiếu
  `BEGIN`: lỗi giữa chừng vẫn để lại các câu trước.
- Lô an toàn: `sqlite.begin(h)` → `execute(h, "… VALUES (?)", [SqlValue.…])` → `commit`;
  lỗi thì `rollback`.
- Đọc nhiều dòng dùng `query`/`query_one`, bóc `SqlValue` bằng `sqlite.as_int/as_str/as_float`.

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (x INTEGER)", [])
    match sqlite.begin(h):
        Ok(_): print("begin ok")
        Err(e): print(e.message)
    sqlite.execute(h, "INSERT INTO t VALUES (?)", [SqlValue.Integer(1)])
    sqlite.execute(h, "INSERT INTO t VALUES (?)", [SqlValue.Integer(2)])
    match sqlite.commit(h):
        Ok(_): print("commit ok")
        Err(e): print(e.message)
    match sqlite.query_one(h, "SELECT COUNT(*) FROM t", []):
        Ok(r): print("count={sqlite.as_int(r.rows[0][0]) ?? 0}")
        Err(e): print(e.message)
    match sqlite.close(h):
        Ok(_): print("closed")
        Err(e): print(e.message)
```

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Kiểm kích thước trước đọc | `fs.size(path)` |
| Đọc dòng | `fs.read_lines` (eager ≤16 MiB) / `fs.read_lines_stream` |
| CSV/NDJSON lớn | `csv.stream` / `json.decode_lines_stream` |
| Ghi đè / nối | `fs.write` / `fs.append` |
| Ghi nhiều dòng | `fs.write_lines` |
| CSV cả tệp | `csv.parse` / `csv.records` |
| NDJSON chịu lỗi | lặp `json.decode` từng dòng |
| Chia lô | `list.chunk` / `chunks_exact` |
| Lô SQLite | `begin` + `execute(?)` + `commit` |

Bẫy thường gặp:

- **`fs.read`/`read_lines` nạp cả tệp và có trần 16 MiB** — kiểm `fs.size` hoặc dùng stream.
- **Newline cuối**: `lines` bỏ dòng rỗng cuối, `split("\n")` giữ — chọn đúng hàm.
- **CRLF**: `lines` bóc `\r`, `split` giữ — chuẩn hoá trước khi parse số.
- **CSV field nhiều dòng** vỡ nếu parse từng dòng — luôn parse cả chuỗi.
- **NDJSON một dòng hỏng** làm `decode_lines` hỏng cả lô — lặp `decode` để cứu.
- **`execute_batch` không tham số/không nguyên tử** — dùng transaction + `?`.
- **`chunk(0)` trap `VS0501`**; `chunk` giữ dư, `chunks_exact` bỏ dư.
- **`stream` không giảm RAM nguồn** — chỉ lười phần tính toán.
- **Nối chuỗi/COW trong vòng lặp lớn** là O(n²) — gom lô rồi ghi một lần.
