<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tổ chức dự án ViScript thực hành

Trang này đi từ `vis new`, cây thư mục, tách module/`pub`, test fixture tới `vis.toml`, `pkg`
và bộ cổng CI tối thiểu. Các lệnh chi tiết đã có ở [`cli.md`](cli.md); ở đây chỉ nêu quy ước
dự án và bẫy.

## 1. Tạo dự án

```bash
vis new duan-demo                 # template bin (mặc định): src/main.vis
vis new thu-vien --template lib   # src/lib.vis (facade) + src/greet.vis
vis new webhook --template http   # http.serve_once + http.resp (cổng từ argv)
vis new cong-cu --template cli    # std.args + proc.exit (mã thoát thật)
vis new bao-cao --template etl    # đọc stdin, tổng/trung bình
```

Năm khung đều qua `vis check`/`vis test` (project mode) ngay; `http` chạy
`vis run -- 8080` rồi `curl -i http://127.0.0.1:8080/health`. Khung `cli`/`http` dùng
`proc.exit(2)` khi tham số/khởi động lỗi — `int` trả về của `main` **không** phải mã thoát (§7).

Cây `--template lib` (bin dùng `src/main.vis`; lib dùng `src/lib.vis` facade + `src/greet.vis`):

```text
duan-demo/
├── vis.toml
├── .gitignore
├── README.md
├── src/
│   ├── lib.vis           # pub use ./greet + pub from ./greet use greeting
│   └── greet.vis
└── tests/
    └── smoke.vis
```

`vis new` sinh `vis.toml`, `.gitignore`, `README.md`, mã nguồn trong `src/` và `tests/smoke.vis`;
thư mục đã tồn tại (kể cả rỗng) hoặc template lạ ⇒ exit 2. `vis init [--lib|--bin]` khởi tạo
`vis.toml` + `.gitignore` tại thư mục hiện có mà không ghi đè mã nguồn. Sinh tài liệu từ chú
thích `##`: `vis doc .` (Markdown), `vis doc . --format html` (trang tự chứa, có mục lục + liên
kết `use ./`) hoặc `vis doc . --format html --out site/` (bộ trang tĩnh `index.html` + mỗi tệp
một trang, đưa lên hosting tĩnh được ngay).

## 2. `vis.toml` tối thiểu

Tên tệp là **`vis.toml`** (không có `package.toml`). Bắt buộc `[package] name`, `version`;
các khoá khác tuỳ chọn:

```toml
[package]
name = "duan-demo"
version = "0.1.0"
entry = "src/main.vis"    # tuỳ chọn (mặc định dò src/main.vis → main.vis → src/lib.vis → lib.vis)
edition = "2026"

[dependencies]            # chỉ khi dùng gói (vis add)
# util = "0.1"

[caps]                    # tuỳ chọn, xem cli.md
# net = ["api.example.com"]
```

`vis.lock` (v4 TOML) do `vis add`/`remove`/`sync`/`update` sinh; đừng sửa tay.

## 3. Tách module, `use` và `pub`

`use` giải **tương đối theo thư mục của tệp đang nhập**, thử `.vis` rồi `.vish`; mọi `use` ràng
**đúng một namespace** (đoạn cuối đường dẫn hoặc tên sau `as`): `use ./lib` ⇒ `lib.greeting()`,
`use ./lib as l` ⇒ `l.greeting()`, `use ./lib/sub` ⇒ `sub.greeting()`, `use ../lib/auth as a` ⇒
`a.verify()`, `use pkg/util` ⇒ `util.*`, `use std/fs` ⇒ `fs.*`. Muốn gọi tên trần thì
`from ./lib use greeting` hoặc `from std/math use sin, cos as c`; gom nhóm bằng `:` hoặc dấu phẩy
(`use std: fs, str as s`, `use ./lib: db as d, util`). Cấm `{}`/wildcard `*`, cấm `use ../` thoát
gốc dự án/symlink (`VS0701`); không có index thư mục. Mặc định **private**; `pub` đặt trước
`fn`/`cmd`/`type`/`enum`/`trait`/`const`, gọi mục không `pub` ⇒ `VS0301`. Mỗi tệp là một module
cô lập: hai tệp được phép trùng tên hàm/kiểu riêng tư hay `pub`, trùng namespace trong cùng tệp
⇒ `VS0703` (dùng `as`).

```text
# lib.vis
pub fn greeting() -> str:
    "hello from ViScript"

# main.vis
use ./lib

fn main():
    print(lib.greeting())
```

Ba mức tầm nhìn: mặc định **private**; `pub(pkg)` chỉ thấy trong cùng gói/workspace owner;
`pub` công khai. Gọi xuyên `pkg/<alias>/...` đi qua **cổng `entry`** và chỉ thấy chuỗi `pub use`
công khai từ entry (`pub use`/`pub from` tạo facade như `src/lib.vis` của template lib) — xem
[`SPEC.md`](SPEC.md) §8.1.

Hai tệp cùng có `main` (module được nhập) ⇒ `VS0302`. Tệp `./json` sống chung `std.json`;
`use ./json` ràng namespace `json` trỏ tệp cục bộ. `SqlValue`/`RowSet` của `std.sqlite` chỉ hiện
khi `from std/sqlite use SqlValue, RowSet` (`use std/sqlite` chỉ ràng namespace `sqlite`).

## 4. Test: fixture và `test fn`

`vis test` (không đối số) chạy theo hai chế độ. Trong dự án có `vis.toml`: chọn `tests/` (hoặc
`test/`, entry nếu không có thư mục test) của gói — template sinh `tests/smoke.vis`. Ngoài dự án
(ví dụ gốc repo): leo lên tìm `test/sem` và chạy đệ quy mọi `.vis/.vish`:

- Fixture `<tên>.vis` + `<tên>.out`: so **byte** stdout; `<tên>.err`: chờ đỏ đúng mã lỗi.
- Ngoài thư mục test của dự án/`test/sem` **không** được chọn nếu không truyền đường dẫn; `_test` không có ý nghĩa.
- Không có thư mục test ⇒ **exit 2** (báo không tìm thấy); có thư mục nhưng bộ chọn rỗng ⇒ `1..0` exit 0 — đừng nhầm là đã test.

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
vis test                 # fixture + test fn trong tests/ (hoặc test/sem ở gốc repo)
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

## 6. Gói: `vis add` và `vis pkg`

```bash
vis add util@0.1                # thêm phụ thuộc -> vis.toml + vis.lock v4, tải vào Global Store
vis add util --path ../util     # phụ thuộc đường dẫn (đọc live)
vis remove util
vis sync [--locked|--frozen|--offline]
vis update [util]
vis pkg list|tree|outdated|verify|vendor|gc|pack|publish|keygen
```

`vis.toml` là nguồn sự thật duy nhất; `vis.lock` v4 TOML ghim MVS đa major +
`archive_sha256`/`tree_sha256`. Gói cài vào Global Store `$VIS_HOME/store/pkg` (mặc định
`~/.vis/store/pkg`), không còn `.vis/store`/`.vis/pkg` trong dự án. `use pkg/util` đọc theo lock
qua cổng `entry` và kiểm sha; chưa cài ⇒ `VS0706`. Registry HTTPS cần khoá Ed25519; `--offline`/
`--frozen`/`--locked` chặn tải mạng.

## 7. Entrypoint, `cap` và bẫy

`fn main()` chạy khi có; không có `main` thì chạy câu lệnh cấp tệp. `main(argv: list[str])` nhận
đối số sau `--`; `main(goc: cap[Dir] @ p".")` khai quyền. `int` trả về **không** là mã thoát;
`Result.Err` ⇒ exit 1; trap ⇒ 101.

```python
fn main(argv: list[str]):
    print("tham số: {len(argv)}")
```

```python
use std/fs

fn main(goc: cap[Dir] @ p"."):
    print(fs.exists("vis.toml"))
```

Bẫy thường gặp:

- **`use ./sub/`** không hợp lệ — `use` không có index thư mục; cấm `use ./m.vis`/`use ./m.vish`
  (bỏ đuôi), cấm `use std/*`/`use ./lib/*`/`{}`; từ Module v2.1 cho phép `pub use`/`pub from` facade chỉ re-export mục `pub`.
- **`use ../x`** hợp lệ khi vẫn nằm trong gốc dự án (chứa `.git`/`vis.lock`); thoát biên hoặc
  symlink ra ngoài là `VS0701`.
- **Mặc định private** — quên `pub` là `VS0301` khi tệp khác gọi.
- **Hai `main`** (tệp chính + module nhập) ⇒ `VS0302`.
- **Test xanh rỗng** — thiếu thư mục test (`tests/`/`test/` trong dự án, `test/sem` ở gốc repo) là exit 2; bộ chọn rỗng (`1..0`) mới exit 0 — luôn kiểm số test.
- **`vis check` không nhận thư mục** — truyền tệp/glob (shell lo phần mở rộng).
- **`pkg` cần mạng** — không `--registry` là `VS0704`; môi trường offline dùng registry cục bộ.
- **Strict-caps mặc định** — `check` xanh ≠ chạy được; thiếu cap là `VS0604`.
- **Cache** ở `~/.cache/vifast/vis`; `vis new`/`vis init` sinh `.gitignore` (`.vis/`, `*.visb`).

## 8. Đóng gói một tệp để phát hành

`vis bundle` gói cả đồ thị module thành một tệp `.visb` (bundle v2: container `VISB` v1
`PHIEN_BAN=1`, payload `kind = 1` = nguồn) để copy sang máy khác hoặc đính kèm bản phát hành:

```sh
vis bundle app.vis -o dist/app.visb
vis bundle                         # trong dự án có vis.toml: dùng entry, sinh <name>.visb
vis run dist/app.visb -- --port 8080
```

Gói giữ nguyên văn bản từng tệp + `vis.toml`/`vis.lock`/`vendor/<name>@<ver>/…` nếu dùng gói,
có `sha256` toàn khối.
Đóng gói từ chối khi còn lỗi kiểu/cú pháp, khi có đường dẫn tuyệt đối/`..`/trùng tên, hoặc khi
tệp nằm ngoài gốc khoá. Khi chạy, gói được giải nén vào thư mục tạm `0700` (có sentinel `.git`
để không nạp nhầm `vis.lock` bên ngoài) rồi chạy lại chính binary `vis` với nguyên cờ và argv;
chẩn đoán hiện `<gói>!<rel>` nên không lộ đường tạm. `SIGKILL` giữa chừng có thể để lại thư mục
tạm — đây là giới hạn đã biết của phase 1.

Giới hạn hiện tại: gói mang **nguồn** (không phải bytecode) nên lần chạy đầu vẫn biên dịch như
chạy nguồn; đuôi `.visb` đã dành `kind = 2` cho bytecode ở phase sau.
