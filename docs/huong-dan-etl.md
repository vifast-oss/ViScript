<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: ETL CSV → JSON (nhóm, tổng hợp, sắp xếp)

## Mục tiêu

Tài liệu này trình bày quy trình xây dựng một chương trình ETL tối thiểu: đọc dữ liệu CSV, nhóm theo khoá (`khu_vuc`), tính các chỉ số tổng hợp (số đơn, doanh thu), sắp xếp kết quả và xuất JSON.

## Phạm vi

- Đầu vào: tệp CSV có tiêu đề cột.
- Đầu ra: JSON (stdout) mô tả kết quả tổng hợp.
- Không bao gồm lập lịch, phân tán, hoặc xử lý dữ liệu vượt bộ nhớ (xem `xu-ly-du-lieu-lon.md`).

## Điều kiện tiên quyết

- Đã cài `vis`/`visup` (ViScript `v0.8.0`).
- Kiến thức cơ bản về `std/csv`, `std/json`, `std/list`, `std/map`.

## Tài liệu liên quan

[`xu-ly-csv.md`](xu-ly-csv.md), [`xu-ly-json.md`](xu-ly-json.md), [`xu-ly-du-an.md`](xu-ly-du-an.md) §7 (mã thoát), [`thu-vien-chuan.md`](thu-vien-chuan.md) §4.

Liên quan: [`xu-ly-csv.md`](xu-ly-csv.md), [`xu-ly-json.md`](xu-ly-json.md),
[`xu-ly-du-an.md`](xu-ly-du-an.md) §7 (mã thoát), [`thu-vien-chuan.md`](thu-vien-chuan.md) §4.

## 1. Tạo dự án

```bash
vis new bao-cao --template etl
cd bao-cao
```

Template `etl` (`VD-767`) đọc stdin và tính tổng/trung bình; bài này thay `src/main.vis` bằng pipeline
CSV thật.

## 2. Dữ liệu mẫu `don-hang.csv`

```csv
khu_vuc,mat_hang,so_luong,don_gia
Bac,Ca phe,2,120000
Nam,Tra,5,80000
Bac,Tra,1,90000
Mien Trung,Ca phe,3,125000
Nam,Ca phe,1,130000
Bac,Ca phe,4,118000
```

## 3. `src/main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/args
use std/csv
use std/fs
use std/io
use std/json
use std/list
use std/map
use std/proc
use std/str

type DongKQ derives Json:
    khu_vuc: str
    so_don: int
    doanh_thu: int

fn main(argv: list[str]) -> int:
    let duong_dan = if argv.len() > 0: argv[0] else: "don-hang.csv"
    let van_ban = match fs.read(duong_dan):
        Ok(s): s
        Err(e):
            io.eprintln("đọc {duong_dan}: " + e.message)
            proc.exit(2)
    let hang = match csv.parse(van_ban):
        Ok(h): h
        Err(e):
            io.eprintln("CSV hỏng: " + e.message)
            proc.exit(2)
    if hang.len() < 2:
        io.eprintln("CSV cần tiêu đề + ít nhất 1 dòng dữ liệu")
        proc.exit(2)
    let ds = csv.records(hang)
    let nhom = list.group_by(ds, r => map.get_or(r, "khu_vuc", "?"))
    var kq: list[DongKQ] = []
    for kv in map.keys_sorted(nhom):
        let dong = map.get_or(nhom, kv, [])
        var tien = 0
        for r in dong:
            let sl = str.parse_int_or(map.get_or(r, "so_luong", "0"), 0)
            let dg = str.parse_int_or(map.get_or(r, "don_gia", "0"), 0)
            tien = tien + sl * dg
        kq = list.concat(kq, [DongKQ(khu_vuc: kv, so_don: dong.len(), doanh_thu: tien)])
    kq = list.sort_by_desc(kq, d => d.doanh_thu)
    match json.encode_pretty(kq):
        Ok(s): print(s)
        Err(e):
            io.eprintln("JSON: " + e.message)
            proc.exit(2)
    0
```

Vì sao viết như vậy:

- **`type DongKQ derives Json`**: bản ghi có cả `str` và `int`; `json.encode_pretty` nhận
  `list[DongKQ]` và in đúng kiểu số, không phải ép mọi thứ thành chuỗi.
- **`csv.parse` → `csv.records`**: `parse` trả `list[list[str]]` (kể cả dòng tiêu đề); `records`
  ghép tiêu đề với từng dòng thành `map[str, str]` — mọi ô vẫn là chuỗi.
- **`str.parse_int_or(..., 0)`**: CSV không có kiểu; ô trống/sai số nhận `0` thay vì trap.
- **`list.group_by` + `map.keys_sorted`**: nhóm theo `khu_vuc`; sắp tên nhóm để đầu ra ổn định
  (thứ tự map không được hứa).
- **`list.sort_by_desc(kq, d => d.doanh_thu)`**: khóa trả `int | str`; ở đây là `int`.
- **`proc.exit(2)`**: `int` trả về của `main` **không** phải mã thoát (`xu-ly-du-an.md` §7);
  muốn CI thấy lỗi thật thì dùng `proc.exit` — nó xả stdout đã đệm rồi dừng ngay.

## 4. Chạy

```bash
vis check src/main.vis
vis run --no-strict-caps src/main.vis -- don-hang.csv
```

Kết quả:

```json
[
  {
    "khu_vuc": "Bac",
    "so_don": 3,
    "doanh_thu": 802000
  },
  {
    "khu_vuc": "Nam",
    "so_don": 2,
    "doanh_thu": 530000
  },
  {
    "khu_vuc": "Mien Trung",
    "so_don": 1,
    "doanh_thu": 375000
  }
]
```

Không truyền tệp thì chương trình đọc `don-hang.csv` trong thư mục hiện tại. Tệp thiếu/hỏng ⇒
thông điệp ra stderr và thoát `2`.

## 5. Mở rộng

- **Top-N**: `kq = list.take(kq, 5)` ngay trước khi encode.
- **Xuất CSV**: `csv.encode_records(list[map[str, str]], header)` thay cho `json.encode_pretty`;
  nhớ đổi `int` thành `str(...)` khi dựng map.
- **Lọc theo ngưỡng**: `list.filter(ds, r => str.parse_int_or(...) > 0)` trước `group_by`.
- **Nhiều tệp**: lặp `argv`, gọi `fs.read` từng tệp rồi `list.concat` các dòng trước khi nhóm.

Dùng `jq` để kiểm nhanh:

```bash
vis run --no-strict-caps src/main.vis -- don-hang.csv | jq -r '.[] | "\(.khu_vuc) \(.doanh_thu)"'
```

## 6. Kiểm thử tự động

`vis test` chỉ chạy `tests/**` (không có đối số dòng lệnh), nên với ETL hãy kiểm bằng shell:

```bash
vis run --no-strict-caps src/main.vis -- don-hang.csv > /tmp/kq.json
jq -e '.[0].khu_vuc == "Bac" and .[0].doanh_thu == 802000' /tmp/kq.json
vis run --no-strict-caps src/main.vis -- khong_ton_tai.csv; test $? -eq 2
```

Nếu muốn `vis test` phủ phần tính toán, tách `tong_hop(van_ban: str) -> Result[list[DongKQ], Error]`
sang `src/lib.vis`, cho `src/main.vis` chỉ đọc tệp rồi gọi; `tests/` kiểm `tong_hop` với CSV nhỏ.

## 7. Bẫy thường gặp

- **Dòng trống** giữa dữ liệu được giữ thành hàng một ô rỗng; `records` sinh bản ghi thiếu cột,
  `map.get_or` trả mặc định và bản ghi rơi vào nhóm `?`. Lọc trước khi nhóm:
  `list.filter(ds, r => map.get_or(r, "khu_vuc", "") != "")`. (BOM đầu chuỗi thì `csv.parse` đã bỏ.)
- **Số thực** (`12.5`) không đi qua `parse_int_or`; dùng `str.parse_float_or` và đổi `DongKQ` sang
  `float` (nhớ `Eq` cấm `float`).
- **Dấu phẩy trong ô**: CSV RFC 4180 bọc ô bằng `"..."`; `csv.parse` xử lý, nhưng đừng tự
  `str.split` trước khi parse.
- **Thiếu cột**: `map.get_or` trả mặc định; dữ liệu thiếu `don_gia` thành `0` — có thể muốn kiểm
  `map.contains_key` để báo lỗi thay vì im lặng.
- **Thứ tự map**: không dựa vào thứ tự `map`; dùng `map.keys_sorted` hoặc `list.sort_by*`.
- **Mã thoát**: `return 2` trong `main` **không** làm `vis run` thoát `2`; dùng `proc.exit(2)`.

## 8. Bài tập

1. Thêm cột `so_don_trung_binh` = `doanh_thu / so_don`.
2. Lọc bỏ đơn có `so_luong == 0` trước khi nhóm.
3. Xuất kết quả ra `bao-cao.csv` bằng `csv.encode_records` thay vì JSON.
4. Đọc từ stdin khi `argv[0] == "-"` (dùng `io.read_stdin`).
