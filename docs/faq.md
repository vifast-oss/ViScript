<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Câu hỏi thường gặp (FAQ)

## Phạm vi

Tài liệu này tổng hợp các câu hỏi thường gặp của người dùng ViScript, kèm câu trả lời ngắn gọn, ví dụ tối thiểu có thể chạy được và liên kết đến tài liệu chuyên đề. Đối với các trường hợp chưa được mô tả đầy đủ tại đây, cần tham chiếu tài liệu chuyên đề tương ứng trước khi mở issue.

## 1. Vì sao `1kb + 1kb` cho kết quả `2kb`, trong khi `2024b` cho `2.02kb`?

Kiểu `size` lưu trữ **số byte nguyên** (`i64`), không lưu số thực. Hệ số quy đổi: `kb = 1000`, `kib = 1024`. Các phép toán `+ - * / %` được thực hiện trên giá trị byte gốc và **không làm tròn trung gian**. Việc làm tròn chỉ xảy ra ở bước hiển thị (`print`/`show`), với tối đa 2 chữ số thập phân (làm tròn nửa lên). Do đó, biểu diễn hiển thị có thể rút gọn, nhưng giá trị nội tại vẫn chính xác đến từng byte.

```python
fn main():
    print(1kb + 1kb)              # 2kb (2000 byte)
    print(1kib + 1kb)             # 2.02kb (2024 byte)
    print(int((1kib + 1kb) / 1b)) # 2024 — giá trị byte đầy đủ
    print(999995b)                # 1000kb — làm tròn khi hiển thị, không tự chuyển sang 1mb
```

Tham chiếu: [`xu-ly-so-va-tien.md`](xu-ly-so-va-tien.md) §8.

## 2. Sự khác biệt giữa `kb` và `kib` là gì?

`kb` dùng thang thập phân (1000), còn `kib` dùng thang nhị phân (1024). Hai hậu tố này chỉ áp dụng cho **literal**. Kết quả hiển thị chuẩn hoá theo thang thập phân `b kb mb gb tb` (ví dụ `1024b` hiển thị `1.02kb`). Phép trộn `size` với `int` là lỗi tĩnh `VS0414`; tràn `i64` phát sinh trap `VS0507`; chia cho 0 phát sinh trap `VS0502`.

## 3. Vì sao `0.1 + 0.2` không bằng `0.3`?

`float` tuân theo IEEE-754 binary64, nên không biểu diễn chính xác một số thập phân như `0.1` và `0.2`. Không nên so sánh đẳng thức trực tiếp (`==`) giữa hai số thực; thay vào đó nên so sánh sai số tuyệt đối với epsilon, hoặc so sánh trên biểu diễn chuỗi đã làm tròn bằng `str.to_fixed`.

```python
use std/math
use std/str

fn main():
    print(0.1 + 0.2)                            # 0.30000000000000004
    print(math.abs((0.1 + 0.2) - 0.3) < 1e-9)   # true — so sánh theo sai số
    let r: Result[str, Error] = str.to_fixed(0.1 + 0.2, 2)
    match r:
        Ok(s): print(s)                         # 0.30
        Err(e): print(e.message)
```

## 4. Khác biệt giữa `/`, `//`, `%` và `int()` là gì?

- `/` luôn trả về `float` (`7 / 2 == 3.5`).
- `//` chia lấy phần nguyên và **làm tròn xuống** (`-7 // 3 == -3`).
- `%` lấy dư, dấu của kết quả theo **số chia** (`-7 % 3 == 2`, `7 % -3 == -2`).
- `int(x)` **cắt về 0** (`int(-2.9) == -2`), khác với `math.floor` (`-3.0`).

```python
use std/math

fn main():
    print(7 / 2, 7 // 2)                # 3.5 3
    print(-7 // 3, -7 % 3)              # -3 2
    print(int(-2.9), math.floor(-2.9))  # -2 -3
```

## 5. Vì sao `s[i]` bị từ chối, và `s.len()` đếm theo đơn vị nào?

ViScript không hỗ trợ cú pháp `s[i]` (lỗi tĩnh `VS0412`) vì chỉ số chuỗi được định nghĩa theo **scalar Unicode**, không theo byte. Cần dùng phương thức/hàm có ngữ nghĩa tường minh:

- `s.len()` / `s.char_count()` — số scalar (`"đ😀".len() == 2`).
- `str.byte_len(s)` — số byte UTF-8 (`"đ😀".byte_len() == 6`).
- `s.char_at(i)` — trả `str?`; `s.slice(start, end)` — cắt theo khoảng nửa mở trên scalar.

```python
use std/str

fn main():
    let s = "đ😀"
    print(s.len(), s.char_count(), s.byte_len())  # 2 2 6
    print(s.char_at(1))                           # Some(😀)
    print(s.slice(0, 1))                          # đ
```

Tham chiếu: [`xu-ly-chuoi.md`](xu-ly-chuoi.md), [`xu-ly-unicode.md`](xu-ly-unicode.md).

## 6. Vì sao `vis check` thành công nhưng chương trình vẫn trap khi chạy?

Một số lỗi phụ thuộc dữ liệu đầu vào và được cố ý để ở pha runtime: chỉ số ngoài biên (`xs[99]`), khoá thiếu (`m["z"]`), `panic`, `2 ** -1`, `NaN`, tràn `i64`. Khi cần hành vi an toàn, nên dùng API trả `Option`/`Result` thay vì API trap.

```python
use std/list

fn main():
    let xs = [10, 20]
    let m = {"a": 1}
    print(xs.get(99))          # None — không trap
    print(m.get("z") ?? -1)    # -1 — giá trị mặc định
```

Tham chiếu: [`xu-ly-loi-thuong-gap.md`](xu-ly-loi-thuong-gap.md) (mục "check xanh vẫn trap").

## 7. Khi `main -> Result` trả `Err` mà không in thông báo, cơ chế là gì?

Đây là quy ước vận hành: `main` trả `Err` được xem là **kết thúc với mã thoát 1 (im lặng)**, không phải trap. Nếu cần thông điệp, chương trình phải tự in trước khi trả `Err`, hoặc bắt lỗi ở nơi gọi. Ngược lại, trap runtime kết thúc với mã **101** và in mã `VSxxxx`; lỗi tĩnh kết thúc với mã **2**.

```python
# doc-smoke: skip
fn main() -> Result[(), str]:
    let loi = "không đọc được cấu hình"
    print("lỗi: {loi}")       # chương trình tự in trước khi trả Err
    return Err(loi)           # exit 1, không in thêm
```

## 8. Vì sao `sort_by` báo lỗi hoặc trap?

`sort_by`/`min_by`/`max_by` yêu cầu khoá có tính so sánh hợp lệ. Từ mốc ST-690, khoá `bool`/`list` bị từ chối tại pha `check` (`VS0412`); khoá `NaN` vẫn phát sinh trap runtime `VS0501` vì `NaN` không có thứ tự toàn phần. Cách xử lý: dùng khoá số/`str`/`char`, hoặc loại bỏ `NaN` trước khi sắp xếp.

Tham chiếu: [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md).

## 9. Có thể hiển thị mã lỗi/diễn giải bằng ngôn ngữ khác không?

Có, ở mức hỗ trợ của công cụ chẩn đoán:

- `vis explain <mã> --lang vi|en|ja|zh|ko` hiển thị diễn giải ngắn; thêm `--long` để xem "Nguyên nhân/Cách sửa" (khi có dữ liệu).
- `vis explain --search <từ khoá>` tìm theo mô tả (hỗ trợ vi/en/ja/zh/ko).
- Có thể đặt `VIS_LANG=en` (hoặc ngôn ngữ tương ứng) cho `vis explain`.

Lưu ý quy phạm: mã `VSxxxx` là định danh ổn định và không đổi theo ngôn ngữ. Mức độ bản địa hoá chẩn đoán biên dịch/runtime phụ thuộc vào mẫu thông điệp đã được ánh xạ `MsgId`; khi chưa có bản dịch đầy đủ, hệ thống có thể fallback về câu ngắn/sổ mã. Chi tiết lộ trình và giới hạn: [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md), [`cli.md`](vi/cli.md).

## 10. Duyệt map và dựng map từ danh sách cặp như thế nào?

`m.entries()` trả `list[tuple[K, V]]` theo **thứ tự chèn** (phương thức của giá trị map, không phải hàm `std/map.entries`), do đó `for (k, v) in m.entries()` là cách duyệt chuẩn. Phép nghịch đảo là `map.from_entries(pairs)`: khi trùng khoá, giá trị sau cùng thắng (`last-wins`) nhưng vị trí chèn đầu được giữ; thao tác dựng thực hiện một lần O(n). Không nên cập nhật bằng `m = m.insert(k, v)` trong vòng lặp vì mỗi lần tạo map mới (COW), dẫn đến chi phí O(n²).

```python
use std/map

fn main():
    let m = {"b": 2, "a": 1}
    for (k, v) in m.entries():
        print(k, v)                       # b 2 / a 1 — theo thứ tự chèn
    let m2 = map.from_entries([("x", 1), ("x", 2), ("y", 3)])
    print(m2)                             # {"x": 2, "y": 3} — last-wins
    print(m2.get("x"))                    # Some(2)
```

Tham chiếu: [`phuong-thuc-loi.md`](phuong-thuc-loi.md) §3, [`thu-vien-chuan.md`](thu-vien-chuan.md) §4.2.

## 11. Có cơ chế tự chạy lại khi tệp thay đổi không?

Có. `vis watch` theo dõi metadata và chạy lại `check`/`test`/`run` sau mỗi thay đổi (có debounce), đồng thời ghi thông báo watcher ra stderr:

```sh
vis watch check app.vis          # khi sửa: chạy lại vis check
vis watch test test/sem          # theo dõi cả thư mục test
vis watch run app.vis -- --port 8080
vis watch --once check app.vis   # CI: chạy một lần, trả mã thoát
```

`test` nhận thư mục; `check`/`run` yêu cầu tệp (truyền thư mục sẽ trả exit 2 với thông báo rõ). `--poll` mặc định 300 ms (tối thiểu 50 ms). Dừng bằng Ctrl-C. Tham chiếu: [`cli.md`](vi/cli.md) §2b.

## 12. `vis bundle` / tệp `.visb` là gì?

Đây là cơ chế đóng gói **toàn bộ đồ thị module** (tệp chính + mọi `use`; nếu có `use pkg/...` thì kèm `vis.toml`, `vis.lock` và `vendor/<name>@<ver>/…`) thành một tệp phát hành duy nhất (bundle v2, header `VISB` v1 `PHIEN_BAN=1`, payload `kind=1`).

```sh
vis bundle app.vis -o dist/app.visb
vis run dist/app.visb -- --port 8080
```

Gói mang checksum `sha256` toàn khối. Khi chạy, `vis` kiểm tra toàn vẹn, giải nén vào thư mục tạm quyền `0700`, rồi chạy lại chính nó với nguyên cờ/argv/cwd/stdio. Do đó các cờ như `--interp`, `--workers`, `--dry`, `--tap`, `--max-budget` và đối số sau `--` giữ hành vi như chạy từ nguồn (nhãn hiển thị dạng `<gói>!<tệp>`). Đóng gói bị từ chối nếu chương trình còn lỗi hoặc có đường dẫn không an toàn (`..`, tuyệt đối, trùng tên, tên thiết bị Windows). Hiện gói mang **nguồn** (`kind = 1`); `kind = 2` dành cho bytecode ở pha sau. Tham chiếu: [`cli.md`](vi/cli.md) §2c, [`xu-ly-du-an.md`](xu-ly-du-an.md) §8.

## 13. Có cơ chế tự động sửa lỗi không?

Có, khi chẩn đoán kèm gợi ý sửa máy đọc được. `vis check --fix app.vis` áp dụng gợi ý vào tệp chính (ví dụ `set.contains` → `has`) rồi kiểm tra lại. Có thể xem trước bằng `--dry-run` (thoát 1 nếu còn gợi ý):

```sh
vis check --fix --dry-run app.vis
vis check --fix app.vis
```

`--fix` có thể sửa mọi tệp trong chương trình (tệp chính + module được `use`), kể cả chèn `use std/<module>` còn thiếu. Tệp phải ở dạng **NFC/LF** (CRLF bị từ chối). `--fix` không dùng cùng `--json`/`--stdin`. Tham chiếu: [`cli.md`](vi/cli.md) §2.

## 14. Trả JSON từ HTTP server như thế nào?

Handler của `http.serve`/`http.serve_once` trả `HttpResp`; dùng `http.json(status, value)` để mã hoá JSON compact và tự đặt `Content-Type: application/json`.

```python
use std/http
use std/map

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "/")
        if p == "/health":
            http.json(200, {"ok": true})
        else:
            http.json(404, {"loi": "khong thay " + p})
    match http.serve_once("127.0.0.1:8080", xu_ly):
        Ok(_): print("xong")
        Err(e): print("lỗi: " + e.message)
```

Khi cần trả nhiều trường khác kiểu (`bool` + `int`), nên định nghĩa bản ghi `type KQ derives Json` rồi truyền vào, vì map literal trong ViScript yêu cầu đồng nhất kiểu. Hướng dẫn đầu-cuối: [`huong-dan-webhook.md`](huong-dan-webhook.md); chi tiết trần/kết nối: [`xu-ly-http.md`](xu-ly-http.md) §8. Khi trả HTML, phải escape mọi dữ liệu người dùng bằng `str.escape_html` (§8.4).

## 15. Nên đọc tài liệu nào tiếp theo?

- Bắt đầu: [`xu-ly-lo-trinh.md`](xu-ly-lo-trinh.md), [`getting-started.md`](vi/getting-started.md).
- Tra cứu nhanh cú pháp: [`xu-ly-cheat-sheet.md`](xu-ly-cheat-sheet.md).
- Chuyển ngữ từ ngôn ngữ khác: [Python](xu-ly-tu-python.md) · [JavaScript](xu-ly-tu-javascript.md) · [Rust](xu-ly-tu-rust.md) · [Java](xu-ly-tu-java.md) · [Go](xu-ly-tu-go.md) · [C/C++](xu-ly-tu-c.md) · [Kotlin](xu-ly-tu-kotlin.md) · [C#](xu-ly-tu-csharp.md) · [Swift](xu-ly-tu-swift.md).
- Bài toán đầu-cuối: [webhook JSON](huong-dan-webhook.md) · [ETL CSV → JSON](huong-dan-etl.md).
- Toàn bộ module chuẩn: [`thu-vien-chuan.md`](thu-vien-chuan.md).
