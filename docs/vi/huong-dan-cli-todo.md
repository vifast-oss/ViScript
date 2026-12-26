<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Xây dựng CLI quản lý công việc với tệp JSON

Tài liệu này trình bày cách xây dựng một chương trình dòng lệnh (CLI) tối giản nhưng đủ dùng trong thực tế để quản lý danh sách công việc. Chương trình hỗ trợ các thao tác `add`, `list`, `done`, `rm`, lưu trữ dữ liệu trong tệp `todo.json` và trả về mã thoát phù hợp cho bối cảnh tự động hóa (CI).

## Mục tiêu

- Minh họa cách tổ chức một CLI con (subcommand) trong ViScript v0.54.0 bằng khung dự án `vis new --template cli`.
- Minh họa mô hình hóa dữ liệu bằng `type ... derives Json` và cơ chế đọc/ghi dữ liệu JSON có kiểm soát kiểu.
- Làm rõ quy ước mã thoát của chương trình (`proc.exit`) và cách xử lý lỗi đầu vào/tệp.
- Cung cấp một ví dụ có thể chạy, kiểm chứng và mở rộng.

## Phạm vi

Tài liệu tập trung vào một CLI cục bộ, một người dùng, với một tệp dữ liệu JSON trong thư mục làm việc hiện tại.

Trong phạm vi:

- Phân tích đối số dòng lệnh theo vị trí (`argv`) để chọn lệnh và tham số.
- Đọc, giải mã, cập nhật và ghi lại danh sách công việc.
- Kiểm thử thủ công và kiểm chứng bằng lệnh shell.

Ngoài phạm vi:

- Đồng thời nhiều tiến trình/người dùng (không có khóa tệp).
- Lưu trữ bền vững có giao dịch (cơ sở dữ liệu).
- Phân tích đối số nâng cao (cờ dài/ngắn, trợ giúp tự sinh) ngoài khung tối thiểu của ví dụ.

## Điều kiện tiên quyết

- Bộ công cụ ViScript v0.54.0 đã được cài đặt và có thể chạy các lệnh `vis new`, `vis check`, `vis run`.
- Kiến thức cơ bản về cấu trúc dự án ViScript và cách chạy chương trình với `vis run -- <args>`.
- Nên đọc trước các tài liệu liên quan:
  - [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md) (`args`, `env`, `io`, `proc`).
  - [`xu-ly-json.md`](xu-ly-json.md) (`derives Json`, `from_json`, mã hóa/giải mã).
  - [`huong-dan-etl.md`](huong-dan-etl.md) (đọc/ghi dữ liệu).
  - [`thu-vien-chuan.md`](thu-vien-chuan.md) §4.

## Thiết kế dữ liệu và quy trình

### Mô hình dữ liệu

Mỗi công việc được biểu diễn bằng một bản ghi có ba trường:

```python
type Viec derives Json:
    id: int
    ten: str
    xong: bool
```

Việc khai báo `derives Json` cho phép chuyển đổi qua lại giữa giá trị `Viec` và biểu diễn JSON. Khi đọc tệp, chương trình giải mã JSON rồi chuyển từng phần tử bằng `Viec.from_json(x)` để bảo đảm đúng kiểu (`id: int`, `xong: bool`).

### Lưu trữ

- Tệp dữ liệu mặc định: `todo.json` (hằng `TEP`).
- Nội dung tệp là một mảng JSON các đối tượng `Viec`.
- Khi tệp không tồn tại hoặc nội dung không giải mã/chuyển kiểu được theo cách xử lý của ví dụ, hàm `doc()` trả về danh sách rỗng (`[]`) để chương trình vẫn chạy được.

### Quy trình xử lý lệnh

Chương trình nhận `argv: list[str]` (các đối số sau `--` khi chạy bằng `vis run`):

| Lệnh | Tham số | Hành vi | Mã thoát lỗi |
|---|---|---|---|
| `add` | `<nội dung...>` | Tạo việc mới với `id = max(id hiện có) + 1`, `xong = false`, nối nội dung bằng khoảng trắng, ghi tệp | `2` nếu thiếu nội dung; `1` nếu ghi tệp thất bại |
| `list` | (không) | In danh sách; nếu rỗng in `chưa có việc nào` | (không) |
| `done` | `<id>` | Đánh dấu việc có `id` tương ứng là `xong = true`, ghi tệp | `2` nếu thiếu `id`; `1` nếu không tìm thấy hoặc ghi thất bại |
| `rm` | `<id>` | Loại bỏ việc có `id` tương ứng, ghi tệp | `2` nếu thiếu `id`; `1` nếu không tìm thấy hoặc ghi thất bại |
| (khác) | — | Báo lỗi "lệnh lạ" | `2` |

Quy ước mã thoát:

- `0`: thực hiện thành công (trả về `0` từ `main`).
- `1`: lỗi nghiệp vụ/hệ thống trong quá trình xử lý (ví dụ không tìm thấy `id`, không ghi được tệp).
- `2`: lỗi cách dùng (thiếu đối số, lệnh không hợp lệ).

### Quyết định thiết kế chính

- **Cấp `id` theo `max + 1`**: chịu được trường hợp danh sách bị xóa phần tử ở giữa; không phụ thuộc chỉ số mảng.
- **Tách hàm `doc()`/`ghi()`**: cô lập thao tác đọc/ghi, giúp `main` tập trung vào điều phối và quyết định mã thoát.
- **`ghi()` trả `bool`**: cho phép người gọi quyết định `proc.exit(1)` khi ghi tệp thất bại (ví dụ hết dung lượng hoặc thiếu quyền).
- **Dùng `proc.exit(...)` cho mã thoát**: `proc.exit(2)`/`proc.exit(1)` đặt mã thoát tiến trình thật sự; giá trị `return` của `main` không phải là mã thoát tiến trình (xem `xu-ly-du-an.md` §7).
- **Cập nhật danh sách bằng gán lại**: `push` trả về danh sách mới; do đó cần gán `ds = ds.push(...)` trên biến `var`.

## Triển khai

### 1. Khởi tạo dự án

```bash
vis new so-viec --template cli
cd so-viec
```

Mẫu `cli` cung cấp khung có sẵn `args.parse` + `proc.exit`. Trong ví dụ này, thay nội dung `src/main.vis` bằng triển khai CLI con và thao tác tệp JSON dưới đây.

### 2. Mã nguồn `src/main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/fs
use std/io
use std/json
use std/list
use std/proc
use std/str

type Viec derives Json:
    id: int
    ten: str
    xong: bool

const TEP: str = "todo.json"

fn doc() -> list[Viec]:
    match fs.read(TEP):
        Ok(s):
            match json.decode(s):
                Ok(j):
                    let xs = json.as_list(j) ?? []
                    var ds: list[Viec] = []
                    for x in xs:
                        match Viec.from_json(x):
                            Ok(v): ds = ds.push(v)
                            Err(_): ()
                    ds
                Err(_): []
        Err(_): []

fn ghi(ds: list[Viec]) -> bool:
    match fs.write_json(TEP, ds):
        Ok(_): true
        Err(e):
            io.eprintln("ghi " + TEP + ": " + e.message)
            false

fn main(argv: list[str]) -> int:
    if argv.len() == 0:
        io.eprintln("dùng: todo add <việc> | list | done <id> | rm <id>")
        proc.exit(2)
    let lenh = argv[0]
    var ds = doc()
    if lenh == "add":
        if argv.len() < 2:
            io.eprintln("thiếu nội dung việc")
            proc.exit(2)
        let ten = str.join(list.slice(argv, 1, argv.len()), " ")
        var maxid = 0
        for v in ds:
            if v.id > maxid:
                maxid = v.id
        ds = ds.push(Viec(id: maxid + 1, ten: ten, xong: false))
        if not ghi(ds):
            proc.exit(1)
        print("thêm #{maxid + 1}: {ten}")
    elif lenh == "list":
        if ds.len() == 0:
            print("chưa có việc nào")
        for v in ds:
            let dau = if v.xong: "x" else: " "
            print("{v.id} [{dau}] {v.ten}")
    elif lenh == "done" or lenh == "rm":
        if argv.len() < 2:
            io.eprintln("thiếu id")
            proc.exit(2)
        let id = str.parse_int_or(argv[1], 0)
        var moi: list[Viec] = []
        var thay = false
        for v in ds:
            if v.id != id:
                moi = moi.push(v)
            elif lenh == "done":
                thay = true
                moi = moi.push(Viec(id: v.id, ten: v.ten, xong: true))
            else:
                thay = true
        if not thay:
            io.eprintln("không thấy việc #{id}")
            proc.exit(1)
        ds = moi
        if not ghi(ds):
            proc.exit(1)
        if lenh == "done":
            print("xong #{id}")
        else:
            print("xoá #{id}")
    else:
        io.eprintln("lệnh lạ: " + lenh)
        proc.exit(2)
    proc.exit(0)
    0
```

### 3. Ghi chú triển khai

- **`type Viec derives Json` và `Viec.from_json(x)`**: cách tiếp cận này đọc lại dữ liệu với kiểu tường minh, thay vì thao tác trực tiếp trên cấu trúc JSON không có kiểu.
- **`var ds` và `ds = ds.push(...)`**: phương thức `push` trả về danh sách mới. Do đó, cần biến `var` và phép gán lại để giữ kết quả. Với `let`, biểu thức `xs.push(x)` không làm thay đổi `xs` (giá trị mới bị bỏ qua); xem thêm `phuong-thuc-loi.md` §1.
- **`proc.exit(2)` / `proc.exit(1)`**: dùng khi cần kết thúc tiến trình với mã thoát cụ thể. Cần phân biệt với `return 2` từ `main`, vì `return` không đặt mã thoát tiến trình (`xu-ly-du-an.md` §7).
- **Chiến lược `id = max + 1`**: phù hợp với danh sách nhỏ và cho phép xóa phần tử ở giữa mà không làm trùng `id` hiện có.
- **Hàm `ghi()` trả `bool`**: tách việc báo lỗi I/O (`io.eprintln`) khỏi quyết định kết thúc chương trình, giúp `main` kiểm soát luồng lỗi nhất quán.

## Kiểm thử và kiểm chứng

### Kiểm tra tĩnh và chạy thử thủ công

```bash
vis check src/main.vis
rm -f todo.json
vis run --no-strict-caps src/main.vis -- add mua sua
# thêm #1: mua sua
vis run --no-strict-caps src/main.vis -- add hoc bai
# thêm #2: hoc bai
vis run --no-strict-caps src/main.vis -- list
# 1 [ ] mua sua
# 2 [ ] hoc bai
vis run --no-strict-caps src/main.vis -- done 1
# xong #1
vis run --no-strict-caps src/main.vis -- rm 2
# xoá #2
vis run --no-strict-caps src/main.vis -- list
# 1 [x] mua sua
```

Sau chuỗi lệnh trên, nội dung `todo.json` kỳ vọng:

```json
[{"id":1,"ten":"mua sua","xong":true}]
```

Lưu ý về quyền truy cập: `--no-strict-caps` cho phép chương trình đọc/ghi `todo.json` mà không khai báo capability tường minh. Khi chạy ở chế độ strict-caps, cần khai báo `cap[Dir] @ p"."` cho `main` (xem `xu-ly-du-an.md` §7).

### Kiểm chứng tự động bằng shell

`vis test` chỉ chạy các ca kiểm thử trong `tests/**` và không truyền đối số dòng lệnh. Vì vậy, với CLI dạng này, có thể kiểm chứng hành vi đầu-cuối bằng shell:

```bash
rm -f todo.json
vis run --no-strict-caps src/main.vis -- add test > /dev/null
vis run --no-strict-caps src/main.vis -- list | grep -q '1 \[ \] test'
vis run --no-strict-caps src/main.vis -- done 1 > /dev/null
vis run --no-strict-caps src/main.vis -- list | grep -q '1 \[x\] test'
vis run --no-strict-caps src/main.vis -- khong-co; test $? -eq 2
```

Nếu cần đưa logic vào `vis test`, nên tách các hàm xử lý (`doc`, `ghi`, hoặc các hàm thao tác danh sách) sang `src/lib.vis`, để `src/main.vis` chỉ đóng vai trò điều phối I/O và mã thoát.

## Giới hạn và lưu ý

- **`push` trên `let` không cập nhật biến**: cần dùng `var` và gán lại (`xs = xs.push(x)`). Đây là lỗi thường gặp khi xây dựng danh sách tích lũy.
- **Ghi tệp không nguyên tử**: `fs.write_json` ghi trực tiếp vào đích. Nếu cần giảm rủi ro hỏng tệp khi quá trình ghi bị gián đoạn, có thể ghi vào `todo.json.tmp` rồi dùng `fs.replace` (cùng thư mục). Không dùng `fs.rename` cho trường hợp đích đã tồn tại, vì `fs.rename` từ chối đích tồn tại. Cần lưu ý: `fs.replace` nguyên tử trên Unix; trên Windows cơ chế là xóa rồi đổi tên.
- **Không có khóa đồng thời**: hai tiến trình cùng ghi có thể gây mất cập nhật. Mô hình này chấp nhận được cho CLI cá nhân; với nhu cầu đa người dùng, nên dùng cơ sở dữ liệu như SQLite (`huong-dan-api-sqlite.md`).
- **Tệp JSON hỏng hoặc không đọc được**: hiện tại `doc()` trả về `[]` và lần ghi tiếp theo sẽ ghi đè tệp. Hành vi này đơn giản nhưng có thể làm mất dữ liệu cũ. Nếu cần an toàn hơn, nên xử lý lỗi `json.decode`/đọc tệp như một lỗi nghiêm trọng và kết thúc với mã thoát `1`.
- **`id` không nên được suy diễn từ chỉ số mảng**: sau khi xóa phần tử hoặc khi người dùng chỉnh sửa tệp thủ công, chỉ số mảng không còn tương ứng ổn định với định danh. Chiến lược `max + 1` chỉ phù hợp khi `id` là số hợp lệ.

## Tài liệu liên quan

- [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md) — xử lý `args`, biến môi trường, I/O và tiến trình.
- [`xu-ly-json.md`](xu-ly-json.md) — làm việc với JSON, `derives Json`, `from_json`.
- [`huong-dan-etl.md`](huong-dan-etl.md) — đọc/ghi dữ liệu theo quy trình ETL.
- [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) — hướng lưu trữ khi cần đồng thời/truy vấn mạnh hơn.
- [`phuong-thuc-loi.md`](phuong-thuc-loi.md) — các lỗi thường gặp với phương thức/cú pháp (bao gồm hành vi `push` trên `let`).
- [`xu-ly-du-an.md`](xu-ly-du-an.md) — cấu trúc dự án, mã thoát `main`/`proc.exit`, strict-caps.
- [`thu-vien-chuan.md`](thu-vien-chuan.md) — tổng quan thư viện chuẩn (`std/*`).
