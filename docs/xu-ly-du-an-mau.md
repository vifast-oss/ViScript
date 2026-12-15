<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Dự án mẫu: CSV điểm → JSON

Một dự án nhỏ end-to-end: CLI đọc CSV (`ten,diem`), tính số học sinh/trung bình/trung vị/điểm
cao nhất, ghi JSON. Dùng `main(argv, cap)`, `args.parse`, `fs`, `csv`, `list.mean/median`,
`Json.Obj`, `Result`/`?` và `test fn`. Các trang nền:
[`xu-ly-du-an.md`](xu-ly-du-an.md), [`xu-ly-csv.md`](xu-ly-csv.md),
[`xu-ly-json.md`](xu-ly-json.md), [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md).

## 1. Cấu trúc và kết quả

```text
du-an/
├── main.vis        # entrypoint: argv + cap + gọi thư viện
├── thongke.vis     # pub type/fn + test fn (không có main)
└── diem.csv        # dữ liệu vào
```

Chạy `vis run main.vis` trong thư mục dự án ghi `ket-qua.json`:

```json
{"so_hoc_sinh":3,"trung_binh":8.0,"trung_vi":8.0,"cao_nhat":"Bình","diem_cao_nhat":9.0}
```

## 2. `thongke.vis` — kiểu, đọc CSV, tính, test

- `pub type HocSinh` + `pub fn` để `main.vis` dùng được; tệp **không có `main`** nên đặt
  `test fn` thoải mái.
- `csv.parse` nhận **cả chuỗi**, `csv.records(rows)` biến header thành map; khoá header là
  **nguyên văn** (`ten`, `diem` — sai hoa/thường là trap `VS0503`).
- `str.parse_float` chặt (cấm khoảng trắng) — `trim` trước; dòng hỏng bị bỏ qua.
- `list.max_by` **hỗ trợ khoá `float`** từ `VD-728`; ví dụ vẫn dùng vòng lặp tay để minh hoạ
  cách làm không phụ thuộc API (và để thấy rõ bước so sánh).
- `list.mean/median` cần `list[float]`, trả `float?`; list rỗng ⇒ `None`.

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

## 3. `main.vis` — argv, cap, `args.parse`, `?`

- `main(argv, goc: cap[Dir] @ p"." (write))` gộp cả tham số dòng lệnh và quyền ghi.
- `args.parse(argv, spec)` — **argv trước, spec sau**; spec dạng `"long|short:kind=default"`.
- `fs.read`/`fs.write` trả `Result`; `?` lan truyền. Nhớ `(write)` và thư mục cha phải có sẵn.
- `main` trả `Err` thì exit **1 nhưng không in gì** — dạy người dùng `echo $?`.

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

Khối này cần chạy **trong thư mục dự án** (có `thongke.vis`); chạy đơn lẻ sẽ báo `VS0701`.

## 4. Chạy mặc định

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

Kỳ vọng stdout `đã ghi ket-qua.json: {"so_hoc_sinh":3,...}` và `ket-qua.json` đúng như §1.

## 5. Cờ tuỳ chọn và kiểm thử

```bash
vis run main.vis -- -i diem.csv -o out2.json   # đổi tệp vào/ra
vis test thongke.vis                           # 2 test xanh
vis run main.vis -- --loi; echo "exit=$?"      # exit=1, không in gì
```

`vis test` trần cần `test/sem` (exit 2 nếu thiếu); truyền thẳng tệp `thongke.vis` để chạy
`test fn`. Nếu để `test fn` chung tệp với `main`, `vis test` báo `VS0302`.

## 6. Bảng bẫy

| Bẫy | Triệu chứng / cách đúng |
|---|---|
| `list.sort_by(ds, r => r.diem)` | khoá `float` **đã hỗ trợ** từ VD-729; trộn int/float trong một lần gọi mới trap |
| Header sai hoa/thường | `map.get_or` trả `""` / trap `VS0503` — dùng đúng `ten`,`diem` |
| `list.mean(diems)` với `list[int]` | `VS0412` — `ds.map(h => h.diem)` để thành `list[float]` |
| `fs.write("bao-cao/kq.json", …)` | `Err` nếu thư mục cha chưa có — `fs.mkdir_all` trước |
| Thiếu `(write)` trên `cap[Dir]` | trap `VS0604` exit 2 |
| `main -> Result` trả `Err` | exit 1 **im lặng**; kiểm `echo $?`, tự in lỗi nếu cần |
| `test fn` chung tệp `main` | `vis test` đỏ `VS0302`; tách tệp |
| `fs.read("diem.csv")` sai cwd | `Err` — chạy trong thư mục dự án hoặc truyền đường dẫn |

## 7. Chọn nhanh

| Việc | API |
|---|---|
| Đọc cờ | `args.parse(argv, spec)` |
| Đọc tệp | `fs.read(path)?` (cần `cap[Dir]`) |
| CSV → map | `csv.parse(s)?` + `csv.records(rows)` |
| Số từ chuỗi | `str.parse_float(str.trim(s))` |
| Trung bình/trung vị | `list.mean` / `list.median` (`list[float]`) |
| Tìm max thủ công | vòng `for` + so sánh |
| Ghi JSON | `Json.Obj({...})` + `json.encode(v)?` + `fs.write` |
| Kiểm thử | `test fn` + `vis test <tệp>` |

Xem tiếp: [`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md) (dữ liệu lớn), [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md)
(đường dẫn/SQL/TLS), [`xu-ly-lo-trinh.md`](xu-ly-lo-trinh.md) (lộ trình).
