<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn ETL CSV → JSON (nhóm, tổng hợp, sắp xếp)

## Mục tiêu

Tài liệu này mô tả quy trình xây dựng một chương trình ETL (Extract–Transform–Load) tối thiểu bằng ViScript: trích xuất dữ liệu từ tệp CSV, biến đổi dữ liệu bằng các phép nhóm và tổng hợp, sau đó nạp kết quả đầu ra dưới dạng JSON. Ví dụ minh họa nhằm làm rõ cách phối hợp các mô-đun `std/csv`, `std/json`, `std/list`, `std/map`, `std/str`, `std/fs`, `std/io`, `std/args` và `std/proc` trong một chương trình có thể chạy và kiểm chứng được.

## Phạm vi

- **Đầu vào**: một tệp CSV có dòng tiêu đề cột.
- **Đầu ra**: chuỗi JSON in ra stdout, biểu diễn danh sách kết quả tổng hợp đã được sắp xếp.
- **Phạm vi xử lý**: dữ liệu vừa với bộ nhớ của một tiến trình đơn; chương trình đọc toàn bộ nội dung tệp vào bộ nhớ rồi mới xử lý.
- **Ngoài phạm vi**: lập lịch chạy, xử lý phân tán, và các kỹ thuật xử lý dữ liệu vượt bộ nhớ (xem tài liệu liên quan về xử lý dữ liệu lớn).

## Điều kiện tiên quyết

- Đã cài đặt công cụ `vis`/`visup` tương ứng với ViScript `v0.16.0`.
- Có hiểu biết cơ bản về các mô-đun chuẩn: `std/csv`, `std/json`, `std/list`, `std/map`.
- Có môi trường dòng lệnh để chạy `vis check`, `vis run` và các lệnh kiểm chứng bổ trợ (ví dụ `jq`).

## Mô hình dữ liệu và quy trình ETL

### Mô hình dữ liệu

Đầu vào minh họa là bảng đơn hàng với bốn cột chuỗi trong CSV:

| Cột | Ý nghĩa | Kiểu dữ liệu sau khi đọc CSV |
|---|---|---|
| `khu_vuc` | Khoá nhóm | `str` |
| `mat_hang` | Tên mặt hàng (không tham gia tổng hợp trong ví dụ) | `str` |
| `so_luong` | Số lượng đơn vị | chuỗi trong CSV, được chuyển sang `int` khi tính toán |
| `don_gia` | Đơn giá | chuỗi trong CSV, được chuyển sang `int` khi tính toán |

Đầu ra là danh sách bản ghi có cấu trúc tĩnh, được khai báo bằng kiểu `DongKQ`:

```python
type DongKQ derives Json:
    khu_vuc: str
    so_don: int
    doanh_thu: int
```

Việc gắn `derives Json` cho phép `json.encode_pretty` mã hóa trực tiếp `list[DongKQ]` và bảo toàn kiểu số (`int`) ở đầu ra, thay vì phải chuyển toàn bộ trường về chuỗi.

### Quy trình xử lý

Quy trình ETL trong ví dụ gồm ba pha:

1. **Extract (trích xuất)**: đọc tệp theo đường dẫn từ đối số dòng lệnh (hoặc mặc định `don-hang.csv`), sau đó phân tích cú pháp CSV.
2. **Transform (biến đổi)**:
   - Chuyển bảng `list[list[str]]` thành danh sách bản ghi `map[str, str]` bằng `csv.records`.
   - Nhóm bản ghi theo khoá `khu_vuc` bằng `list.group_by`.
   - Duyệt các khoá nhóm theo thứ tự xác định bằng `map.keys_sorted` để bảo đảm tính ổn định của kết quả.
   - Với mỗi nhóm, tính `so_don` (số bản ghi) và `doanh_thu` (`so_luong * don_gia`), với giá trị số được phân tích bằng `str.parse_int_or(..., 0)`.
   - Sắp xếp kết quả giảm dần theo `doanh_thu` bằng `list.sort_by_desc`.
3. **Load (nạp/xuất)**: mã hóa cấu trúc kết quả thành JSON định dạng đẹp và in ra stdout.

## Triển khai

### 1. Khởi tạo dự án

```bash
vis new bao-cao --template etl
cd bao-cao
```

Mẫu `etl` (ghi nhận theo `VD-767`) đọc stdin và tính tổng/trung bình; trong hướng dẫn này, tệp `src/main.vis` được thay bằng pipeline CSV mô tả ở các bước tiếp theo.

### 2. Chuẩn bị dữ liệu mẫu

Tạo tệp `don-hang.csv`:

```csv
khu_vuc,mat_hang,so_luong,don_gia
Bac,Ca phe,2,120000
Nam,Tra,5,80000
Bac,Tra,1,90000
Mien Trung,Ca phe,3,125000
Nam,Ca phe,1,130000
Bac,Ca phe,4,118000
```

### 3. Cài đặt chương trình `src/main.vis`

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

#### Ghi chú triển khai

- **`type DongKQ derives Json`**: bản ghi có cả trường `str` và `int`; `json.encode_pretty` nhận `list[DongKQ]` và giữ đúng kiểu số ở đầu ra.
- **`csv.parse` → `csv.records`**: `csv.parse` trả về `list[list[str]]` (bao gồm dòng tiêu đề); `csv.records` ghép tiêu đề với từng dòng dữ liệu để tạo `map[str, str]`, trong đó mọi giá trị ô vẫn là chuỗi.
- **`str.parse_int_or(..., 0)`**: CSV không mang thông tin kiểu; khi ô trống hoặc không phải số nguyên hợp lệ, giá trị mặc định `0` được dùng thay vì gây lỗi dừng chương trình.
- **`list.group_by` + `map.keys_sorted`**: dữ liệu được nhóm theo `khu_vuc`; việc duyệt khoá theo `map.keys_sorted` giúp thứ tự nhóm ổn định, vì thứ tự khóa của `map` không được bảo đảm.
- **`list.sort_by_desc(kq, d => d.doanh_thu)`**: khóa sắp xếp có thể là `int | str`; trong ví dụ này khóa là `int`.
- **`proc.exit(2)`**: giá trị `int` trả về từ `main` không đồng nhất với mã thoát tiến trình trong ngữ cảnh này; để báo lỗi cho môi trường gọi (ví dụ CI), chương trình sử dụng `proc.exit(2)`, thao tác này xả stdout đã đệm rồi kết thúc ngay.

### 4. Biên dịch kiểm tra và chạy

```bash
vis check src/main.vis
vis run --no-strict-caps src/main.vis -- don-hang.csv
```

Kết quả kỳ vọng:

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

Khi không truyền đối số tệp, chương trình đọc `don-hang.csv` trong thư mục hiện tại. Nếu tệp không tồn tại hoặc CSV không hợp lệ, chương trình in thông báo lỗi ra stderr và kết thúc với mã thoát `2`.

### 5. Hướng mở rộng

- **Giới hạn Top-N**: chèn `kq = list.take(kq, 5)` trước bước mã hóa JSON.
- **Xuất CSV**: dùng `csv.encode_records(list[map[str, str]], header)` thay cho `json.encode_pretty`; khi dựng bản ghi cần chuyển các giá trị `int` sang `str(...)`.
- **Lọc theo ngưỡng**: áp dụng `list.filter(ds, r => str.parse_int_or(...) > 0)` trước `group_by`.
- **Nhiều tệp đầu vào**: lặp qua `argv`, đọc từng tệp bằng `fs.read`, nối các danh sách dòng bằng `list.concat` trước khi nhóm.

Có thể kiểm chứng nhanh bằng `jq`:

```bash
vis run --no-strict-caps src/main.vis -- don-hang.csv | jq -r '.[] | "\(.khu_vuc) \(.doanh_thu)"'
```

## Kiểm thử và kiểm chứng

`vis test` chỉ thực thi các ca kiểm thử trong thư mục `tests/**` và không truyền đối số dòng lệnh cho chương trình. Do đó, với kịch bản ETL dạng CLI, nên kiểm chứng bằng lớp vỏ (shell) hoặc tách logic tính toán để kiểm thử đơn vị.

### Kiểm chứng bằng shell

```bash
vis run --no-strict-caps src/main.vis -- don-hang.csv > /tmp/kq.json
jq -e '.[0].khu_vuc == "Bac" and .[0].doanh_thu == 802000' /tmp/kq.json
vis run --no-strict-caps src/main.vis -- khong_ton_tai.csv; test $? -eq 2
```

Bộ lệnh trên kiểm chứng ba thuộc tính: chương trình chạy thành công với dữ liệu hợp lệ, kết quả tổng hợp đúng tại bản ghi đầu tiên, và chương trình trả mã thoát `2` khi tệp đầu vào không tồn tại.

### Kiểm thử đơn vị cho logic tổng hợp

Nếu cần đưa logic vào phạm vi của `vis test`, nên tách hàm xử lý dữ liệu, ví dụ `tong_hop(van_ban: str) -> Result[list[DongKQ], Error]`, sang `src/lib.vis`; `src/main.vis` chỉ chịu trách nhiệm đọc tệp và gọi hàm. Khi đó, các ca trong `tests/` có thể kiểm tra `tong_hop` với chuỗi CSV nhỏ, không phụ thuộc vào đối số dòng lệnh hay hệ thống tệp.

## Giới hạn và lưu ý an toàn

- **Dòng trống trong dữ liệu**: dòng trống có thể được giữ lại thành một hàng một ô rỗng; khi `records` tạo bản ghi, các cột thiếu sẽ được `map.get_or` thay bằng giá trị mặc định và bản ghi có thể rơi vào nhóm `?`. Cần lọc trước khi nhóm, ví dụ `list.filter(ds, r => map.get_or(r, "khu_vuc", "") != "")`. (BOM ở đầu chuỗi đã được `csv.parse` loại bỏ.)
- **Số thực**: `str.parse_int_or` không xử lý giá trị như `12.5`; nếu dữ liệu có số thực, cần dùng `str.parse_float_or` và điều chỉnh kiểu dữ liệu đầu ra sang `float` (lưu ý ràng buộc `Eq` cấm `float` trong các ngữ cảnh yêu cầu so sánh bằng theo kiểu hỗ trợ `Eq`).
- **Dấu phẩy trong ô CSV**: CSV theo RFC 4180 đặt ô chứa dấu phẩy trong cặp dấu ngoặc kép `"..."`; `csv.parse` xử lý trường hợp này. Không nên tự tách chuỗi bằng `str.split` trước khi phân tích cú pháp CSV.
- **Thiếu cột**: `map.get_or` trả giá trị mặc định khi khóa không tồn tại; dữ liệu thiếu `don_gia` sẽ được tính như `0`. Nếu yêu cầu nghiệp vụ cần phát hiện dữ liệu thiếu, nên kiểm tra rõ ràng bằng `map.contains_key` và báo lỗi.
- **Thứ tự bản đồ**: không nên phụ thuộc vào thứ tự duyệt của `map`; hãy dùng `map.keys_sorted` hoặc các hàm sắp xếp `list.sort_by*` khi cần thứ tự xác định.
- **Mã thoát tiến trình**: `return 2` trong `main` không làm `vis run` kết thúc với mã thoát `2`; để phản ánh trạng thái lỗi cho shell/CI, cần gọi `proc.exit(2)`.
- **Quy mô dữ liệu**: ví dụ này tải toàn bộ tệp vào bộ nhớ và xử lý trong một tiến trình; không phù hợp cho dữ liệu vượt bộ nhớ hoặc yêu cầu xử lý tăng dần/luồng.

## Tài liệu liên quan

- [`xu-ly-csv.md`](xu-ly-csv.md): hướng dẫn xử lý CSV.
- [`xu-ly-json.md`](xu-ly-json.md): hướng dẫn xử lý JSON.
- [`xu-ly-du-an.md`](xu-ly-du-an.md), mục §7: quy ước mã thoát.
- [`thu-vien-chuan.md`](thu-vien-chuan.md), mục §4: tham chiếu thư viện chuẩn.
- [`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md): hướng dẫn cho kịch bản dữ liệu lớn (ngoài phạm vi của ví dụ ETL tối thiểu này).
