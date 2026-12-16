<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Câu hỏi thường gặp (FAQ)

Trang này gom các câu hỏi **người dùng thật** hay gặp, trả lời ngắn kèm ví dụ chạy được và
link tới trang chi tiết. Nếu câu trả lời chưa đủ, đọc trang chuyên đề tương ứng trước khi mở
issue.

## 1. Vì sao `1kb + 1kb` in `2kb` còn `2024b` in `2.02kb`?

`size` lưu **số byte nguyên** (`i64`), không lưu số thực. `kb = 1000`, `kib = 1024`; mọi phép
`+ - * / %` tính trên byte gốc, **không làm tròn từng bước**. Chỉ lúc `print`/`show` mới in tối
đa 2 chữ số lẻ (làm tròn nửa lên), nên con số trên màn hình có thể rút gọn nhưng giá trị trong
biến vẫn chính xác đến từng byte.

```python
fn main():
    print(1kb + 1kb)              # 2kb (2000 byte)
    print(1kib + 1kb)             # 2.02kb (2024 byte)
    print(int((1kib + 1kb) / 1b)) # 2024 — xem đủ số byte
    print(999995b)                # 1000kb — làm tròn khi in, không tự nhảy 1mb
```

Chi tiết: [`xu-ly-so-va-tien.md`](xu-ly-so-va-tien.md) §8.

## 2. `kb` và `kib` khác nhau thế nào?

`kb` là thang **thập phân** (1000), `kib` là thang **nhị phân** (1024). Hai hậu tố này chỉ dùng
ở **literal**; kết quả hiển thị luôn theo thang thập phân `b kb mb gb tb` (`1024b` in `1.02kb`).
Trộn `size` với `int` là lỗi tĩnh `VS0414`; tràn `i64` trap `VS0507`, chia 0 trap `VS0502`.

## 3. Vì sao `0.1 + 0.2` không bằng `0.3`?

`float` là IEEE-754 binary64, không biểu diễn chính xác `0.1`/`0.2`. Đừng so sánh `==` hai số
thực; so hiệu tuyệt đối với epsilon, hoặc in/so chuỗi đã làm tròn bằng `str.to_fixed`.

```python
use std/math
use std/str

fn main():
    print(0.1 + 0.2)                            # 0.30000000000000004
    print(math.abs((0.1 + 0.2) - 0.3) < 1e-9)   # true — so sánh có sai số
    let r: Result[str, Error] = str.to_fixed(0.1 + 0.2, 2)
    match r:
        Ok(s): print(s)                         # 0.30
        Err(e): print(e.message)
```

## 4. `/`, `//`, `%` và `int()` khác nhau ra sao?

- `/` **luôn** ra `float` (`7 / 2 == 3.5`).
- `//` chia lấy phần nguyên, **làm tròn xuống** (`-7 // 3 == -3`).
- `%` lấy dư, dấu theo **số chia** (`-7 % 3 == 2`, `7 % -3 == -2`).
- `int(x)` **cắt về 0** (`int(-2.9) == -2`), khác `math.floor` (`-3.0`).

```python
use std/math

fn main():
    print(7 / 2, 7 // 2)          # 3.5 3
    print(-7 // 3, -7 % 3)        # -3 2
    print(int(-2.9), math.floor(-2.9))  # -2 -3
```

## 5. Vì sao `s[i]` báo lỗi, và `s.len()` đếm gì?

ViScript **không có** `s[i]` (lỗi tĩnh `VS0412`): chỉ số chuỗi tính theo **scalar Unicode**,
không theo byte, nên dùng method rõ nghĩa:

- `s.len()` / `s.char_count()` — số **scalar** (`"đ😀".len() == 2`).
- `str.byte_len(s)` — số **byte UTF-8** (`"đ😀".byte_len() == 6`).
- `s.char_at(i)` — `str?`; `s.slice(start, end)` — nửa mở theo scalar.

```python
use std/str

fn main():
    let s = "đ😀"
    print(s.len(), s.char_count(), s.byte_len())  # 2 2 6
    print(s.char_at(1))                           # Some(😀)
    print(s.slice(0, 1))                          # đ
```

Chi tiết: [`xu-ly-chuoi.md`](xu-ly-chuoi.md), [`xu-ly-unicode.md`](xu-ly-unicode.md).

## 6. `vis check` xanh nhưng chạy vẫn trap — vì sao?

Một số lỗi **cố ý** để runtime vì phụ thuộc dữ liệu: chỉ số ngoài biên (`xs[99]`), khoá thiếu
(`m["z"]`), `panic`, `2 ** -1`, `NaN`, tràn `i64`. Muốn an toàn, dùng API trả `Option`:

```python
use std/list

fn main():
    let xs = [10, 20]
    let m = {"a": 1}
    print(xs.get(99))          # None — không trap
    print(m.get("z") ?? -1)    # -1 — giá trị mặc định
```

Danh sách đầy đủ: [`xu-ly-loi-thuong-gap.md`](xu-ly-loi-thuong-gap.md) §"check xanh vẫn trap".

## 7. `main -> Result` trả `Err` mà không in gì?

Đó là quy ước: `Err` là **exit 1 im lặng** (không phải trap). Muốn thấy thông điệp, in trước khi
trả, hoặc dùng `?` trong hàm `Result` để chuyển lỗi lên `main` rồi tự in ở nơi gọi. Trap runtime
thì exit **101** và in `VSxxxx`; lỗi tĩnh exit **2**.

```python
# doc-smoke: skip
fn main() -> Result[(), str]:
    let loi = "không đọc được cấu hình"
    print("lỗi: {loi}")       # tự in trước khi trả Err
    return Err(loi)           # exit 1, không in thêm
```

## 8. Vì sao `sort_by` báo lỗi khoá hoặc trap?

`sort_by/min_by/max_by` cần khoá **so sánh được**. Từ ST-690, khoá `bool`/`list` bị chối ngay
khi `check` (`VS0412`); khoá `NaN` vẫn là trap runtime `VS0501` vì `NaN` không sắp được. Đổi
khoá sang số/`str`/`char`, hoặc lọc bỏ `NaN` trước khi sort. Chi tiết:
[`xu-ly-danh-sach.md`](xu-ly-danh-sach.md).

## 9. Mã lỗi có đổi được sang tiếng Anh/Nhật/Trung/Hàn không?

`vis explain <mã> --lang vi|en|ja|zh|ko` đổi **câu ngắn**; thêm `--long` để xem **Nguyên nhân + Cách sửa** (cả 59 mã, cả 5 ngôn ngữ). Không nhớ mã
thì `vis explain --search <từ khoá>` tìm theo câu mô tả (vi/en/ja/zh/ko).

Có, nhưng **chỉ cho sổ mã**: `vis explain VS0412 --lang en|ja|zh|ko|all` (hoặc đặt `VIS_LANG=en`).
Khuyến nghị: giữ **mã ổn định**, dịch **mẫu câu có tham số**. Chẩn đoán biên dịch/runtime mới dịch
các mẫu đã có `MsgId` (37 mẫu; 104 điểm phát runtime theo `docs/cli.md`), phần còn lại khi non-Vi dùng câu ngắn sổ mã (mất chi tiết), còn `vi` giữ câu tiếng Việt gốc —
lý do ổn định thông điệp/golden và lộ trình ở [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md). Mã `VSxxxx` không đổi theo ngôn ngữ, nên script
của bạn có thể bắt mã thay vì so chuỗi. `vis check --json` còn phát `suggestion`
(`title`/`replacement`/vị trí) khi có gợi ý sửa máy đọc được — script/editor dùng trực tiếp,
không phải so chuỗi thông điệp.

## 10. Duyệt map và dựng map từ danh sách cặp thế nào?

`m.entries()` trả `list[tuple[K, V]]` theo **thứ tự chèn** (method, không phải `std.map.entries`),
nên `for (k, v) in m.entries()` là cách duyệt gọn. Nghịch đảo là `map.from_entries(pairs)`:
khoá trùng **last-wins** (giữ vị trí chèn đầu), dựng một lần O(n) — đừng `m = m.insert(k, v)`
trong vòng lặp vì mỗi lần trả map mới (COW, O(n²) cho n phần tử).

```python
use std/map

fn main():
    let m = {"b": 2, "a": 1}
    for (k, v) in m.entries():
        print(k, v)                       # b 2 / a 1 — thứ tự chèn
    let m2 = map.from_entries([("x", 1), ("x", 2), ("y", 3)])
    print(m2)                             # {"x": 2, "y": 3} — last-wins
    print(m2.get("x"))                    # Some(2)
```

Chi tiết: [`phuong-thuc-loi.md`](phuong-thuc-loi.md) §3, [`thu-vien-chuan.md`](thu-vien-chuan.md) §4.2.

## 11. Có chế độ tự chạy lại khi sửa tệp không?

Có — `vis watch` quét metadata rồi chạy lại `check`/`test`/`run` sau mỗi thay đổi (debounce),
thông báo watcher ra stderr:

```sh
vis watch check app.vis          # sửa ⇒ chạy lại vis check
vis watch test test/sem          # theo dõi cả thư mục test
vis watch run app.vis -- --port 8080
vis watch --once check app.vis   # CI: chạy một lần, trả mã thoát
```

`test` nhận thư mục; `check`/`run` cần tệp (thư mục ⇒ exit 2 nêu rõ). `--poll` mặc định 300 ms
(tối thiểu 50), Ctrl-C để dừng. Chi tiết: [`cli.md`](cli.md) §2b.

## 12. `vis bundle` / tệp `.visb` là gì?

Là cách gói **cả đồ thị module** (tệp chính + mọi `use`, kể cả `use pkg/...` thì kèm `vis.toml`,
`vis.lock` và `vendor/<name>@<ver>/…`) thành **một** tệp để copy/phát hành (bundle v2, header `VISB`
v1 `PHIEN_BAN=1`, payload `kind=1`):

```sh
vis bundle app.vis -o dist/app.visb
vis run dist/app.visb -- --port 8080
```

Gói có `sha256` toàn khối; khi chạy, `vis` kiểm toàn vẹn, giải nén vào thư mục tạm `0700` rồi chạy
lại chính nó với **nguyên** cờ/argv/cwd/stdio — nên `--interp`, `--workers`, `--dry`, `--tap`,
`--max-budget`, đối số sau `--` và chẩn đoán vẫn như chạy nguồn (nhãn hiện `<gói>!<tệp>`). Đóng
gói từ chối khi chương trình còn lỗi hoặc có đường dẫn không an toàn (`..`, tuyệt đối, trùng tên,
tên thiết bị Windows). Hiện gói mang **nguồn** (`kind = 1`); `kind = 2` dành cho bytecode ở phase
sau. Chi tiết: [`cli.md`](cli.md) §2c, [`xu-ly-du-an.md`](xu-ly-du-an.md) §8.

## 13. Có cách tự sửa lỗi không?

Có, khi chẩn đoán kèm **gợi ý máy đọc được**: `vis check --fix app.vis` áp gợi ý vào tệp chính
(vd `set.contains` → `has`) rồi kiểm lại. Xem trước bằng `--dry-run` (thoát 1 nếu còn gợi ý):

```sh
vis check --fix --dry-run app.vis
vis check --fix app.vis
```

Sửa **mọi tệp của chương trình** (tệp chính + module được `use`), kể cả chèn `use std/<module>`
còn thiếu; tệp phải ở dạng **NFC/LF** (CRLF bị từ chối). `--fix` không đi với `--json`/`--stdin`.
Chi tiết: [`cli.md`](cli.md) §2.

## 14. Làm sao trả JSON từ server?

Handler của `http.serve`/`http.serve_once` trả `HttpResp`; dùng `http.json(status, value)` để
mã hoá JSON compact và tự đặt `Content-Type: application/json`:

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

Nhiều trường khác kiểu (`bool` + `int`) thì dựng bản ghi `type KQ derives Json` rồi truyền vào —
map literal của ViScript phải đồng nhất kiểu. Hướng dẫn đầu-cuối:
[`huong-dan-webhook.md`](huong-dan-webhook.md); chi tiết trần/kết nối:
[`xu-ly-http.md`](xu-ly-http.md) §8 — §8.3 có mẫu bọc handler để log `method path -> status ms`;
trả **HTML** thì thoát mọi dữ liệu người dùng bằng `str.escape_html` (§8.4).

## 15. Nên đọc gì tiếp?

- Mới bắt đầu: [`xu-ly-lo-trinh.md`](xu-ly-lo-trinh.md) và [`getting-started.md`](getting-started.md).
- Tra nhanh cú pháp: [`xu-ly-cheat-sheet.md`](xu-ly-cheat-sheet.md).
- Theo ngôn ngữ cũ: [Python](xu-ly-tu-python.md) · [JavaScript](xu-ly-tu-javascript.md) ·
  [Rust](xu-ly-tu-rust.md) · [Java](xu-ly-tu-java.md) · [Go](xu-ly-tu-go.md) ·
  [C/C++](xu-ly-tu-c.md) · [Kotlin](xu-ly-tu-kotlin.md) · [C#](xu-ly-tu-csharp.md) ·
  [Swift](xu-ly-tu-swift.md).
- Việc thật đầu-cuối: [webhook JSON](huong-dan-webhook.md) · [ETL CSV → JSON](huong-dan-etl.md).
- Toàn bộ module: [`thu-vien-chuan.md`](thu-vien-chuan.md).
