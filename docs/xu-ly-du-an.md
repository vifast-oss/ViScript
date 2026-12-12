<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tổ chức dự án ViScript thực hành

Trang này đi từ `vis new`, cây thư mục, tách module/`pub`, test fixture tới `vis.toml`, `pkg`
và bộ cổng CI tối thiểu. Các lệnh chi tiết đã có ở [`cli.md`](cli.md); ở đây chỉ nêu quy ước
dự án và bẫy.

## 1. Tạo dự án

```bash
vis new duan-demo                 # template bin (mặc định)
vis new thu-vien --template lib   # thêm lib.vis + use ./lib
vis new webhook --template http   # http.serve_once + http.resp (cổng từ argv)
vis new cong-cu --template cli    # std.args + proc.exit (mã thoát thật)
vis new bao-cao --template etl    # đọc stdin, tổng/trung bình
```

Năm khung đều qua `vis check`/`vis test` ngay; `http` chạy
`vis run main.vis -- 8080` rồi `curl -i http://127.0.0.1:8080/health`. Khung `cli`/`http` dùng
`proc.exit(2)` khi tham số/khởi động lỗi — `int` trả về của `main` **không** phải mã thoát (§7).

Cây `--template lib` (bin không có `lib.vis`, `main.vis` chỉ in `hello`):

```text
duan-demo/
├── main.vis
├── lib.vis
├── README.md
└── test/sem/
    ├── smoke.vis
    └── smoke.out
```

`vis new` **không** sinh `vis.toml`/`.gitignore`; thư mục đã tồn tại (kể cả rỗng) hoặc template
lạ ⇒ exit 2. Sinh tài liệu từ chú thích `##`: `vis doc .` (Markdown), `vis doc . --format html`
(trang tự chứa, có mục lục + liên kết `use ./`) hoặc `vis doc . --format html --out site/`
(bộ trang tĩnh `index.html` + mỗi tệp một trang, đưa lên hosting tĩnh được ngay).

## 2. `vis.toml` tối thiểu

Tên tệp là **`vis.toml`** (không có `package.toml`). Bắt buộc `[package] name`, `version`;
các khoá khác tuỳ chọn:

```toml
[package]
name = "duan-demo"
version = "0.1.0"
entry = "main.vis"        # tuỳ chọn
edition = "2026"

[dependencies]            # chỉ khi dùng vis pkg
# util = "0.1"

[caps]                    # tuỳ chọn, xem cli.md
# net = ["api.example.com"]
```

`vis.lock` do `vis pkg lock/add` sinh; đừng sửa tay.

## 3. Tách module, `use` và `pub`

`use` giải **tương đối theo thư mục của tệp đang nhập**, thử `.vis` rồi `.vish`; hỗ trợ
`use ./lib`, `use lib`, `use ./sub/tien`, `use pkg.util`. Không lên cấp cha (`use ../x`), không
có index thư mục. Mặc định **private**; `pub` đặt trước `fn`/`cmd`/`type`/`enum`/`trait`/`const`,
gọi mục không `pub` ⇒ `VS0301`.

```text
# lib.vis
pub fn greeting() -> str:
    "hello from ViScript"

# main.vis
use ./lib

fn main():
    print(greeting())
```

Hai tệp cùng có `main` (module được nhập) ⇒ `VS0302`. Tệp `./json` sống chung `std.json`;
`use json` trần lấy tệp cục bộ trước.

## 4. Test: fixture và `test fn`

`vis test` (không đối số) leo lên tìm `test/sem`, chạy đệ quy mọi `.vis/.vish`:

- Fixture `<tên>.vis` + `<tên>.out`: so **byte** stdout; `<tên>.err`: chờ đỏ đúng mã lỗi.
- Ngoài `test/sem` **không** được chọn nếu không truyền đường dẫn; `_test` không có ý nghĩa.
- Không có `test/sem` ⇒ **exit 2** (báo không tìm thấy); có thư mục nhưng bộ chọn rỗng ⇒ `1..0` exit 0 — đừng nhầm là đã test.

```python
test fn cong_dung():
    assert 1 + 1 == 2
```

`vis check` nhận nhiều **tệp**, không nhận thư mục; `vis fmt` nhận cả thư mục (đệ quy).

### 4.1. Tự chạy lại khi sửa: `vis watch`

```sh
vis watch check src/app.vis          # sửa tệp ⇒ chạy lại vis check
vis watch test test/sem              # theo dõi cả thư mục test
vis watch run app.vis -- --port 8080 # đối số sau -- chuyển cho chương trình
vis watch --once check src/app.vis   # CI: chạy một lần, trả mã thoát
```

Watcher quét **metadata** (đường dẫn + `mtime` + kích thước; thư mục đệ quy, bỏ
`target`/`.git`/`.vis`/`node_modules`), gộp thay đổi liên tiếp bằng debounce rồi chạy lại **cùng
binary `vis`**; thông báo watcher ra **stderr**, stdout thuộc chương trình con. `--poll` mặc định
300 ms (tối thiểu 50); `--once` không vòng lặp; Ctrl-C để dừng. `test` nhận thư mục, còn
`check`/`run` cần tệp (thư mục ⇒ watch báo lỗi dùng, exit 2).


## 5. Cổng CI tối thiểu

```bash
vis fmt --check .        # 0 đúng định dạng, 1 cần sửa, 2 lỗi dùng
vis check src/*.vis      # kiểm cú pháp + kiểu, không chạy
vis test                 # fixture + test fn trong test/sem
```

Chi tiết `test fn`/fixture/`--shard`/`--jobs`: [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md).

Khi phát hành, đóng gói + kiểm toàn vẹn trong **cùng** một bước CI (không cần chạy chương trình):

```bash
vis bundle app.vis -o dist/app.visb
vis bundle --verify dist/app.visb    # sha256/định dạng; hỏng ⇒ exit 2
vis bundle --list dist/app.visb      # <rel>\t<số byte> từng tệp
```

`dist/app.visb` là **một** tệp để upload làm artifact; người nhận chạy
`vis run app.visb -- <đối số>`.

Khi học/ETL cục bộ, nhớ strict-caps bật mặc định: `vis check` xanh nhưng chạy thiếu quyền vẫn
trap `VS0604` — dùng `--no-strict-caps` cho thử nghiệm, đừng dùng trong CI.

## 6. Gói: `vis pkg`

```bash
vis pkg lock                    # giải vis.toml -> vis.lock (không tải blob)
vis pkg add util@0.1            # tải vào .vis/store + .vis/pkg, KHÔNG sửa vis.toml
vis pkg list                    # đọc lock
vis pkg tree
vis pkg verify                  # kiểm blob + hash
vis pkg install                 # khôi phục offline từ store
vis pkg add util@0.1 --registry ./registry   # offline hoàn toàn
```

Không có `--registry` mà cần tải ⇒ `VS0704`; HTTPS cần khoá Ed25519. `use pkg.util` đọc
`.vis/pkg` theo lock và kiểm sha; chưa cài ⇒ `VS0706`.

## 7. Entrypoint, `cap` và bẫy

`fn main()` chạy khi có; không có `main` thì chạy câu lệnh cấp tệp. `main(argv: list[str])` nhận
đối số sau `--`; `main(goc: cap[Dir] @ p".")` khai quyền. `int` trả về **không** là mã thoát;
`Result.Err` ⇒ exit 1; trap ⇒ 101.

```python
fn main(argv: list[str]):
    print("tham số: {len(argv)}")
```

```python
use std.fs

fn main(goc: cap[Dir] @ p"."):
    print(fs.exists("vis.toml"))
```

Bẫy thường gặp:

- **`use ../x` / `use ./sub/`** không hợp lệ — `use` chỉ đi xuống, không có index thư mục.
- **Mặc định private** — quên `pub` là `VS0301` khi tệp khác gọi.
- **Hai `main`** (tệp chính + module nhập) ⇒ `VS0302`.
- **Test xanh rỗng** — thiếu `test/sem` là exit 2; bộ chọn rỗng (`1..0`) mới exit 0 — luôn kiểm số test.
- **`vis check` không nhận thư mục** — truyền tệp/glob (shell lo phần mở rộng).
- **`pkg` cần mạng** — không `--registry` là `VS0704`; môi trường offline dùng registry cục bộ.
- **Strict-caps mặc định** — `check` xanh ≠ chạy được; thiếu cap là `VS0604`.
- **Cache** ở `~/.cache/vifast/vis`; thư mục dự án `.vis/` nên thêm vào `.gitignore`.

## 8. Đóng gói một tệp để phát hành

`vis bundle` gói cả đồ thị module thành một tệp `.visb` (container `VISB` v1, kind = 1 = nguồn)
để copy sang máy khác hoặc đính kèm bản phát hành:

```sh
vis bundle app.vis -o dist/app.visb
vis run dist/app.visb -- --port 8080
```

Gói giữ nguyên văn bản từng tệp + `vis.lock`/`.vis/pkg/…` nếu dùng gói, có `sha256` toàn khối.
Đóng gói từ chối khi còn lỗi kiểu/cú pháp, khi có đường dẫn tuyệt đối/`..`/trùng tên, hoặc khi
tệp nằm ngoài gốc khoá. Khi chạy, gói được giải nén vào thư mục tạm `0700` (có sentinel `.git`
để không nạp nhầm `vis.lock` bên ngoài) rồi chạy lại chính binary `vis` với nguyên cờ và argv;
chẩn đoán hiện `<gói>!<rel>` nên không lộ đường tạm. `SIGKILL` giữa chừng có thể để lại thư mục
tạm — đây là giới hạn đã biết của phase 1.

Giới hạn hiện tại: gói mang **nguồn** (không phải bytecode) nên lần chạy đầu vẫn biên dịch như
chạy nguồn; đuôi `.visb` đã dành `kind = 2` cho bytecode ở phase sau.
