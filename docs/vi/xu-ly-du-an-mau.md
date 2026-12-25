<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Dự án mẫu: xử lý CSV điểm và xuất JSON

## Mục tiêu

Tài liệu này trình bày một dự án nhỏ mang tính đầu-cuối (end-to-end) nhằm minh họa cách tổ chức chương trình ViScript ở mức mô-đun, kết hợp đọc dữ liệu CSV, tính toán thống kê cơ bản và ghi kết quả ra JSON. Thông qua ví dụ, người đọc có thể quan sát cách sử dụng các thành phần thường gặp trong một chương trình thực tế: hàm `main(argv, cap)`, phân tích tham số dòng lệnh bằng `std/args`, thao tác tệp bằng `std/fs`, xử lý CSV/JSON, tính trung bình và trung vị bằng `std/list`, cũng như cơ chế lan truyền lỗi bằng `Result` và toán tử `?`.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.20.0 và sử dụng các mô-đun thư viện chuẩn có tiền tố `std/*` cùng các lệnh CLI `vis run`, `vis test`.

Nội dung tập trung vào:

- cấu trúc dự án tối thiểu gồm tệp điểm vào và tệp thư viện;
- đọc và chuẩn hóa dữ liệu CSV có tiêu đề;
- tính các chỉ số thống kê đơn giản trên danh sách bản ghi;
- ghi kết quả có cấu trúc ra tệp JSON;
- kiểm thử đơn vị bằng `test fn` cho phần logic tách khỏi `main`.

Tài liệu không bao quát xử lý dữ liệu quy mô lớn, cơ chế đồng thời, hay các vấn đề bảo mật nâng cao; các chủ đề đó được dẫn chiếu ở phần cuối.

## Mẫu dự án tham chiếu

### Cấu trúc thư mục và kết quả kỳ vọng

```text
du-an/
├── main.vis        # điểm vào: nhận argv + cap, gọi thư viện
├── thongke.vis     # khai báo pub type/fn và test fn (không có main)
└── diem.csv        # dữ liệu đầu vào
```

Khi chạy `vis run main.vis` trong thư mục dự án, chương trình ghi tệp `ket-qua.json` với nội dung tương đương:

```json
{"so_hoc_sinh":3,"trung_binh":8.0,"trung_vi":8.0,"cao_nhat":"Bình","diem_cao_nhat":9.0}
```

### Mô-đun `thongke.vis`: mô hình dữ liệu, đọc CSV, tính toán và kiểm thử

Mô-đun này định nghĩa kiểu `HocSinh` và các hàm công khai để `main.vis` có thể sử dụng. Vì tệp không chứa `main`, có thể đặt các hàm `test fn` trong cùng tệp.

Một số điểm cần lưu ý về ngữ nghĩa API:

- `csv.parse` nhận toàn bộ nội dung CSV dưới dạng chuỗi; `csv.records(rows)` chuyển các dòng dữ liệu (có tiêu đề) thành ánh xạ khóa-giá trị.
- Tên cột trong tiêu đề được đối chiếu theo nguyên văn (ví dụ `ten`, `diem`); sai khác chữ hoa/thường sẽ dẫn đến kết quả không như mong đợi hoặc lỗi tra cứu khóa.
- `str.parse_float` yêu cầu chuỗi số hợp lệ và không chấp nhận khoảng trắng bao quanh; do đó cần `trim` trước khi phân tích.
- `list.max_by` hỗ trợ khóa kiểu `float` ở phiên bản hiện hành; ví dụ dưới đây vẫn dùng vòng lặp thủ công để làm rõ bước so sánh và giảm phụ thuộc vào API.
- `list.mean` và `list.median` nhận `list[float]` và trả về `float?`; khi danh sách rỗng, kết quả là `None`.

```python
use std/csv
use std/json
use std/list
use std/map
use std/str

pub type HocSinh:
    ten: str
    diem: float

pub fn doc_luc(s: str) -> list[HocSinh]:
    let rows = match csv.parse(s):
        Ok(v): v
        Err(e): []
    var ds: list[HocSinh] = []
    for rec in csv.records(rows):
        let ten = map.get_or(rec, "ten", "")
        let diem = str.parse_float(str.trim(map.get_or(rec, "diem", ""))) ?? 0.0
        if ten != "":
            ds.push(HocSinh(ten: ten, diem: diem))
    ds

pub fn tinh(ds: list[HocSinh]) -> Json:
    let diems = ds.map(h => h.diem)
    var cao = HocSinh(ten: "", diem: 0.0)
    for h in ds:
        if h.diem > cao.diem:
            cao = h
    Json.Obj({
        "so_hoc_sinh": Json.Num(ds.len()),
        "trung_binh": Json.Num(list.mean(diems) ?? 0.0),
        "trung_vi": Json.Num(list.median(diems) ?? 0.0),
        "cao_nhat": Json.Str(cao.ten),
        "diem_cao_nhat": Json.Num(cao.diem),
    })

test fn tinh_dung():
    let ds = doc_luc("ten,diem\nAn,8\nBinh,9\nChi,7\n")
    let v = tinh(ds)
    assert json.get_path_float(v, "trung_binh") ?? 0.0 == 8.0

test fn danh_sach_rong_khong_trap():
    let ds = doc_luc("ten,diem\n")
    let v = tinh(ds)
    assert json.get_path_int(v, "so_hoc_sinh") ?? -1 == 0
```

### Mô-đun `main.vis`: tham số dòng lệnh, quyền truy cập và lan truyền lỗi

Điểm vào khai báo `main(argv, goc: cap[Dir] @ p"." (write))` để vừa nhận tham số dòng lệnh, vừa nhận quyền ghi trên thư mục làm việc hiện tại.

Các điểm cần lưu ý:

- `args.parse(argv, spec)` nhận đối số theo thứ tự `argv` trước, `spec` sau; mỗi phần tử đặc tả có dạng `"long|short:kind=default"`.
- `fs.read` và `fs.write` trả về `Result`; toán tử `?` dùng để lan truyền lỗi. Để ghi tệp, cần quyền `(write)` và thư mục cha phải tồn tại.
- Khi `main` trả về `Err`, tiến trình kết thúc với mã thoát `1` nhưng không tự in thông báo lỗi; vì vậy cần kiểm tra mã thoát hoặc tự in thông báo khi cần.

```python
# doc-smoke: skip
use std/args
use std/fs
use std/json
use ./thongke

fn main(argv: list[str], goc: cap[Dir] @ p"." (write)) -> Result[(), Error]:
    let spec = ["input|i:str=diem.csv", "output|o:str=ket-qua.json"]
    let opts = args.parse(argv, spec)?
    let vao = json.get_path_str(opts, "values.input") ?? "diem.csv"
    let ra = json.get_path_str(opts, "values.output") ?? "ket-qua.json"
    let s = fs.read(vao)?
    let ds = thongke.doc_luc(s)
    let v = thongke.tinh(ds)
    let chu = json.encode(v)?
    fs.write(ra, chu)?
    print("đã ghi {ra}: {chu}")
    Ok(())
```

Khối mã trên cần được chạy trong thư mục dự án có chứa `thongke.vis`; nếu chạy tách rời ngoài ngữ cảnh mô-đun, trình biên dịch/bộ nạp có thể báo lỗi không tìm thấy mô-đun.

## Quy trình triển khai và kiểm chứng

### 1. Chuẩn bị dữ liệu và chạy với cấu hình mặc định

```bash
mkdir -p du-an && cd du-an
cat > diem.csv <<'CSV'
ten,diem
An,8
Bình,9
Chi,7
CSV
vis run main.vis
cat ket-qua.json
```

Kỳ vọng quan sát được:

- dòng xuất chuẩn có dạng `đã ghi ket-qua.json: {"so_hoc_sinh":3,...}`;
- nội dung `ket-qua.json` tương ứng với kết quả ở phần "Mẫu dự án tham chiếu".

### 2. Chạy với tham số tùy chọn

```bash
vis run main.vis -- -i diem.csv -o out2.json
```

Lệnh trên chỉ định tệp đầu vào và tệp đầu ra thông qua cờ dòng lệnh.

### 3. Kiểm thử đơn vị cho mô-đun logic

```bash
vis test thongke.vis
```

Lệnh này thực thi các `test fn` trong `thongke.vis`. Trong ví dụ, kỳ vọng có 2 kiểm thử thành công.

Lưu ý vận hành:

- `vis test` yêu cầu thư mục ngữ nghĩa kiểm thử tương ứng (cây `test/sem`); nếu thiếu, lệnh kết thúc với mã thoát `2`.
- Nên truyền trực tiếp tệp `thongke.vis` khi kiểm thử mô-đun không có `main`.
- Nếu đặt `test fn` trong cùng tệp có `main`, `vis test` sẽ báo lỗi (mã chẩn đoán `VS0302`).

### 4. Kiểm chứng trường hợp lỗi tham số

```bash
vis run main.vis -- --loi
echo "exit=$?"
```

Kỳ vọng mã thoát là `1` và không có thông báo lỗi in ra mặc định. Đây là hành vi cần được tính đến khi thiết kế trải nghiệm dòng lệnh.

## Biến thể và mở rộng

- **Thay đổi nguồn dữ liệu và đích xuất**: dùng các cờ `-i/--input` và `-o/--output` để tái sử dụng chương trình cho tệp khác.
- **Mở rộng chỉ số thống kê**: bổ sung các trường như giá trị nhỏ nhất, độ lệch, hoặc số bản ghi bị bỏ qua do dữ liệu không hợp lệ; khi đó nên cập nhật cả hàm `tinh` và các kiểm thử tương ứng.
- **Tách bước xác thực dữ liệu**: thay vì bỏ qua dòng lỗi một cách im lặng, có thể thu thập và trả về thông tin lỗi để `main` quyết định cách báo cáo.
- **Tái sử dụng mô-đun**: giữ `thongke.vis` không phụ thuộc I/O để thuận lợi cho kiểm thử; `main.vis` chỉ đóng vai trò điều phối I/O và tham số.

## Trường hợp biên và giới hạn

| Tình huống | Hệ quả hoặc cách xử lý đúng |
|---|---|
| Dùng khóa sắp xếp kiểu `float` với `list.max_by`/`list.sort_by` | Khóa `float` được hỗ trợ ở phiên bản hiện hành; tuy nhiên, việc trộn `int` và `float` trong cùng một lần gọi sẽ gây lỗi lúc chạy. |
| Tiêu đề CSV sai hoa/thường | `map.get_or` có thể trả giá trị mặc định, dẫn đến dữ liệu bị hiểu sai; cần dùng đúng tên cột như `ten`, `diem`. |
| Gọi `list.mean(diems)` với `list[int]` | Gây lỗi kiểu (ví dụ `VS0412`); cần ánh xạ sang `list[float]` như `ds.map(h => h.diem)`. |
| Ghi tệp vào thư mục cha chưa tồn tại | `fs.write("bao-cao/kq.json", ...)` trả `Err`; cần tạo thư mục trước bằng `fs.mkdir_all`. |
| Thiếu quyền `(write)` trên `cap[Dir]` | Chương trình bị chặn bởi kiểm soát quyền (ví dụ `VS0604`, mã thoát `2`). |
| `main` trả `Err` | Tiến trình thoát với mã `1` nhưng không in thông báo; cần kiểm tra `echo $?` hoặc tự in lỗi. |
| Đặt `test fn` chung tệp với `main` | `vis test` báo lỗi `VS0302`; nên tách logic sang tệp mô-đun riêng. |
| Đọc `fs.read("diem.csv")` khi sai thư mục làm việc | Thao tác trả `Err`; cần chạy trong thư mục dự án hoặc truyền đường dẫn phù hợp. |

Các giới hạn cần ghi nhận từ ví dụ:

- Hàm `doc_luc` hiện bỏ qua dòng không có `ten` hoặc không phân tích được `diem` (gán về `0.0` theo cách viết hiện tại), nên phù hợp cho minh họa hơn là cho đường ống dữ liệu nghiêm ngặt.
- Thống kê trên danh sách rỗng được xử lý theo kiểu "giá trị mặc định" (`0.0` hoặc chuỗi rỗng) để tránh lỗi; tùy bối cảnh, cách tiếp cận này có thể cần được thay bằng báo lỗi tường minh.

## Tham chiếu

- [Xử lý dự án](xu-ly-du-an.md)
- [Xử lý CSV](xu-ly-csv.md)
- [Xử lý JSON](xu-ly-json.md)
- [Kiểm thử](xu-ly-kiem-thu.md)
- [Xử lý dữ liệu lớn](xu-ly-du-lieu-lon.md)
- [Xử lý bảo mật](xu-ly-bao-mat.md)
- [Lộ trình](xu-ly-lo-trinh.md)
