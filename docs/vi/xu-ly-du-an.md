<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tổ chức dự án ViScript trong thực hành

## Mục tiêu

Tài liệu này trình bày một cách có hệ thống cách tổ chức một dự án ViScript, từ khởi tạo cây thư mục đến kiểm thử, đóng gói và phát hành. Mục tiêu là giúp người đọc thiết lập một cấu trúc dự án nhất quán, có thể kiểm chứng bằng công cụ dòng lệnh (`vis`) và phù hợp với các quy ước của hệ sinh thái ViScript phiên bản `0.51.0`.

## Phạm vi

Tài liệu tập trung vào các nội dung sau:

- Khởi tạo dự án bằng `vis new` và `vis init`.
- Cấu trúc thư mục, vai trò của `vis.toml`, `vis.lock` và các tệp sinh kèm.
- Quy trình phát triển, chạy chương trình, kiểm thử, định dạng mã và đóng gói.
- Quy ước tổ chức module, khả năng hiển thị (`pub`), khai báo phụ thuộc và quyền truy cập tài nguyên.
- Các trường hợp biên, giới hạn hiện hành và lỗi dùng thường gặp.

Tài liệu không thay thế tài liệu tham chiếu lệnh chi tiết. Với các tùy chọn dòng lệnh đầy đủ, xem [`cli.md`](cli.md); với ngữ nghĩa ngôn ngữ, xem [`SPEC.md`](../SPEC.md).

## Cấu trúc dự án và tệp cấu hình

### Khởi tạo dự án

Lệnh `vis new` tạo một thư mục dự án mới theo mẫu (template). Nếu thư mục đích đã tồn tại (kể cả rỗng) hoặc tên mẫu không hợp lệ, lệnh kết thúc với mã thoát `2`.

```bash
vis new duan-demo                 # mẫu bin (mặc định): src/main.vis
vis new thu-vien --template lib   # src/lib.vis (facade) + src/greet.vis
vis new webhook --template http   # http.serve_once + http.resp (cổng từ argv)
vis new cong-cu --template cli    # std/args + proc.exit (mã thoát thật)
vis new bao-cao --template etl    # đọc stdin, tổng/trung bình
```

Các mẫu trên đều có thể qua `vis check` và `vis test` ở chế độ dự án ngay sau khi tạo. Mẫu `http` có thể chạy bằng `vis run -- 8080` rồi kiểm tra bằng `curl -i http://127.0.0.1:8080/health`. Mẫu `cli` và `http` dùng `proc.exit(2)` khi tham số hoặc khởi động không hợp lệ; giá trị `int` trả về từ `main` không được hiểu là mã thoát của tiến trình (xem mục "Quy ước tổ chức mã và phụ thuộc").

Ví dụ cấu trúc của mẫu `lib` (mẫu `bin` dùng `src/main.vis`; mẫu `lib` dùng `src/lib.vis` làm facade và `src/greet.vis` làm module con):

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

`vis new` sinh `vis.toml`, `.gitignore`, `README.md`, mã nguồn trong `src/` và một kiểm thử khói trong `tests/smoke.vis`.

Đối với thư mục đã có mã nguồn, `vis init` chỉ khởi tạo tệp cấu hình tối thiểu mà không ghi đè mã hiện có:

```bash
vis init [--lib|--bin]
```

Lệnh này tạo `vis.toml` và `.gitignore` tại thư mục hiện hành.

### Sinh tài liệu từ chú thích

ViScript hỗ trợ sinh tài liệu từ chú thích `##`:

```bash
vis doc .                        # Markdown
vis doc . --format html          # trang HTML tự chứa, có mục lục và liên kết `use ./`
vis doc . --format html --out site/  # bộ trang tĩnh (index.html + mỗi tệp một trang)
```

Đầu ra `--out site/` có thể đưa trực tiếp lên dịch vụ lưu trữ tĩnh.

### Tệp `vis.toml`

Tên tệp cấu hình bắt buộc là **`vis.toml`** (không phải `package.toml`). Hai trường bắt buộc trong `[package]` là `name` và `version`; các trường khác là tùy chọn.

```toml
[package]
name = "duan-demo"
version = "0.1.0"
entry = "src/main.vis"    # tùy chọn (mặc định dò: src/main.vis → main.vis → src/lib.vis → lib.vis)

[dependencies]            # chỉ cần khi có phụ thuộc gói
# util = "0.1"

[caps]                    # tùy chọn, xem cli.md
# net = ["api.example.com"]
```

Khi `entry` không được khai báo, công cụ dò theo thứ tự: `src/main.vis`, `main.vis`, `src/lib.vis`, `lib.vis`.

### Tệp khóa `vis.lock`

`vis.lock` (định dạng TOML phiên bản khóa v4) được `vis add`, `vis remove`, `vis sync` và `vis update` sinh ra. Tệp này ghi nhận kết quả phân giải phụ thuộc (bao gồm thông tin băm phục vụ kiểm toàn vẹn). Người dùng không nên chỉnh sửa thủ công `vis.lock`.

## Quy trình phát triển, chạy và kiểm thử

### Kiểm tra, định dạng và chạy

Các lệnh cơ bản trong vòng lặp phát triển:

```bash
vis check src/main.vis     # kiểm tra cú pháp và kiểu, không chạy
vis fmt --write .          # chuẩn hóa định dạng mã nguồn
vis fmt --check .          # kiểm tra định dạng (0: đúng, 1: cần sửa, 2: lỗi dùng)
vis run                    # chạy chương trình (theo entry của dự án)
vis run -- 8080            # truyền tham số cho chương trình sau dấu --
```

Lưu ý: `vis check` nhận một hoặc nhiều **tệp**, không nhận thư mục; `vis fmt` nhận cả tệp và thư mục (đệ quy).

### Kiểm thử

`vis test` (không đối số) vận hành theo ngữ cảnh:

- **Trong dự án có `vis.toml`**: chọn thư mục `tests/` (hoặc `test/`, hoặc `entry` nếu không có thư mục kiểm thử) của gói hiện hành. Mẫu khởi tạo sinh `tests/smoke.vis`.
- **Ngoài dự án** (ví dụ tại gốc kho mã nguồn): tìm `test/sem` theo chiều đi lên và chạy đệ quy các tệp `.vis`/`.vish`.

Quy ước nhận diện kiểm thử:

- Cặp fixture `<tên>.vis` + `<tên>.out`: so khớp byte-for-byte trên `stdout`; `<tên>.err`: kỳ vọng chương trình kết thúc lỗi với mã lỗi tương ứng.
- Ngoài thư mục kiểm thử của dự án hoặc `test/sem`, tệp không được tự động chọn nếu không truyền đường dẫn tường minh; hậu tố `_test` không mang ý nghĩa đặc biệt.
- Không tìm thấy thư mục kiểm thử: kết thúc với mã thoát `2`. Có thư mục nhưng tập chọn rỗng (`1..0`): kết thúc với mã thoát `0`. Cần phân biệt hai trường hợp này để tránh nhận định sai rằng đã có kiểm thử được thực thi.

Ví dụ kiểm thử dạng hàm trong tệp nguồn:

```python
test fn cong_dung():
    assert 1 + 1 == 2
```

Chi tiết về `test fn`, fixture, `--shard`, `--jobs` xem [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md).

### Tự chạy lại khi mã thay đổi

`vis watch` theo dõi thay đổi (dựa trên metadata: đường dẫn, thời gian sửa đổi, kích thước; quét đệ quy thư mục, bỏ qua `target/`, `.git/`, `.vis/`, `node_modules/`) và chạy lại cùng lệnh con bằng chính binary `vis`.

```sh
vis watch check src/app.vis          # khi tệp đổi, chạy lại vis check
vis watch test test/sem              # theo dõi cả thư mục kiểm thử
vis watch run app.vis -- --port 8080 # đối số sau -- chuyển cho chương trình
vis watch --once check src/app.vis   # chạy một lần rồi thoát (phù hợp CI)
```

Ghi chú vận hành:

- Thông báo của watcher in ra `stderr`; `stdout` thuộc về chương trình con.
- `--poll` mặc định 300 ms (tối thiểu 50 ms); `--once` tắt chế độ vòng lặp; `Ctrl-C` để dừng.
- Lệnh con `test` nhận thư mục; `check` và `run` yêu cầu tệp (truyền thư mục cho `check`/`run` sẽ bị báo lỗi dùng, mã thoát `2`).

### Cổng kiểm tra tối thiểu trong CI

Một cổng kiểm tra tối thiểu cho dự án ViScript có thể gồm:

```bash
vis fmt --check .        # 0: đúng định dạng, 1: cần sửa, 2: lỗi dùng
vis check src/*.vis      # kiểm tra cú pháp và kiểu, không chạy
vis test                 # fixture + test fn trong tests/ (hoặc test/sem tại gốc kho)
```

Khi phát hành, nên thực hiện đóng gói và kiểm toàn vẹn trong cùng một bước CI (không cần chạy chương trình):

```bash
vis bundle app.vis -o dist/app.visb
vis bundle --verify dist/app.visb    # kiểm tra sha256/định dạng; hỏng => exit 2
vis bundle --list dist/app.visb      # liệt kê <đường dẫn tương đối>\t<kích thước byte>
```

Tệp `dist/app.visb` là một artefact đơn lẻ; người nhận có thể chạy bằng:

```bash
vis run app.visb -- <đối số>
```

### Đóng gói một tệp để phát hành

`vis bundle` gói toàn bộ đồ thị module thành một tệp `.visb` (định dạng bundle v2, container `VISB` phiên bản `1`, payload `kind = 1` cho nguồn). Lệnh này phục vụ việc sao chép hoặc đính kèm bản phát hành:

```sh
vis bundle app.vis -o dist/app.visb
vis bundle                           # trong dự án có vis.toml: dùng entry, sinh <name>.visb
vis run dist/app.visb -- --port 8080
```

Gói giữ nguyên văn bản từng tệp nguồn và có thể kèm `vis.toml`, `vis.lock`, `vendor/<name>@<ver>/...` khi dự án dùng gói phụ thuộc; gói mang mã băm `sha256` cho toàn khối.

`vis bundle` từ chối đóng gói khi có lỗi cú pháp/kiểu, khi phát hiện đường dẫn tuyệt đối, thành phần `..`, tên trùng, hoặc khi tệp nằm ngoài gốc kho đã được khóa. Khi chạy một gói, công cụ giải nén vào thư mục tạm có quyền `0700` (có sentinel `.git` để tránh nạp nhầm `vis.lock` bên ngoài), sau đó chạy lại chính binary `vis` với cờ và đối số ban đầu; thông báo chẩn đoán hiển thị dạng `<gói>!<đường-dẫn-tương-đối>` để không lộ đường dẫn tạm.

Giới hạn hiện hành: gói mang **mã nguồn** (không phải bytecode), nên lần chạy đầu vẫn biên dịch như chạy từ nguồn. Hậu tố `.visb` đã dành `kind = 2` cho bytecode ở giai đoạn sau. Nếu tiến trình bị kết thúc cưỡng bức (`SIGKILL`) giữa chừng, có thể còn sót thư mục tạm.

## Quy ước tổ chức mã và phụ thuộc

### Module, `use` và khả năng hiển thị

Mỗi tệp `.vis` là một module cô lập. Lệnh `use` được giải quyết **tương đối theo thư mục của tệp đang nhập**, thử hậu tố `.vis` rồi `.vish`. Mỗi `use` phải ràng buộc đúng một namespace (đoạn cuối của đường dẫn, hoặc tên đặt sau `as`).

```text
# lib.vis
pub fn greeting() -> str:
    "hello from ViScript"

# main.vis
use ./lib

fn main():
    print(lib.greeting())
```

Các dạng khai báo nhập hợp lệ tiêu biểu:

```python
# doc-smoke: skip
use ./lib                 # gọi qua lib.greeting()
use ./lib as l            # gọi qua l.greeting()
use ./lib/sub             # namespace là sub
use ../lib/auth as a      # namespace là a
use pkg/util              # namespace là util
use std/fs                # namespace là fs
from ./lib use greeting   # đưa tên greeting vào phạm vi hiện tại
from std/math use sin, cos as c
use std: fs, str as s
use ./lib: db as d, util
```

Quy ước và ràng buộc:

- Không dùng `{}` và không dùng wildcard `*`.
- Không dùng `use ../` để thoát khỏi gốc dự án hoặc đi qua symlink ra ngoài gốc (`VS0701`).
- Không có cơ chế index thư mục; vì vậy `use ./sub/` không hợp lệ.
- Không ghi đuôi tệp trong `use` (ví dụ `use ./m.vis` hoặc `use ./m.vish` là không hợp lệ).
- Hai tên trùng namespace trong cùng một tệp gây lỗi `VS0703`; dùng `as` để đổi tên.

Mặc định mọi ký hiệu là **private**. Từ khóa `pub` đặt trước `fn`, `cmd`, `type`, `enum`, `trait`, `const`. Gọi một mục không `pub` từ module khác gây lỗi `VS0301`.

Ba mức khả năng hiển thị:

- Mặc định: chỉ trong cùng module (private).
- `pub(pkg)`: hiển thị trong cùng gói/workspace owner.
- `pub`: hiển thị công khai.

Truy cập xuyên gói theo dạng `pkg/<alias>/...` chỉ đi qua **cổng `entry`** và chỉ nhìn thấy chuỗi `pub use` công khai từ `entry`. Cơ chế `pub use`/`pub from` cho phép tạo facade (như `src/lib.vis` trong mẫu `lib`). Xem thêm [`SPEC.md`](../SPEC.md) §8.1.

Một số quy tắc bổ sung:

- Hai tệp cùng định nghĩa `main` trong cùng một đồ thị nhập gây lỗi `VS0302`.
- Một tệp cục bộ tên `./json` có thể cùng tồn tại với `std/json`; khi đó `use ./json` ràng namespace `json` tới tệp cục bộ.
- `SqlValue` và `RowSet` của `std/sqlite` chỉ có trong phạm vi khi khai báo `from std/sqlite use SqlValue, RowSet`; `use std/sqlite` chỉ ràng namespace `sqlite`.

### Quản lý phụ thuộc

ViScript quản lý phụ thuộc bằng `vis.toml` (nguồn sự thật) và `vis.lock` (khóa phiên bản/băm):

```bash
vis add util@0.1                # thêm phụ thuộc -> cập nhật vis.toml + vis.lock v4, tải vào Global Store
vis add util --path ../util     # phụ thuộc theo đường dẫn (đọc trực tiếp)
vis remove util
vis sync [--locked|--frozen|--offline]
vis update [util]
vis pkg lock [--offline]
vis pkg list|tree|outdated|verify|vendor|gc|pack|publish|keygen
```

Đặc điểm quan trọng:

- `vis.lock` v4 (TOML) ghi ghim phiên bản theo quy tắc MVS đa major cùng `archive_sha256`/`tree_sha256`.
- Gói được cài vào Global Store `$VIS_HOME/store/pkg` (mặc định `~/.vis/store/pkg`), không dùng `.vis/store` hay `.vis/pkg` trong dự án.
- `use pkg/util` được giải quyết theo khóa, đi qua cổng `entry` và được kiểm tra mã băm; nếu chưa cài, lỗi `VS0706`.
- Registry qua HTTPS yêu cầu khóa Ed25519; các cờ `--offline`, `--frozen`, `--locked` ngăn tải mạng theo mức độ tương ứng.

### Điểm vào chương trình, tham số và quyền

Quy ước điểm vào:

- Nếu có `fn main()`, hàm này là điểm vào.
- Nếu không có `main`, các câu lệnh cấp tệp được thực thi theo thứ tự.
- `main(argv: list[str])` nhận đối số sau `--`.
- `main(goc: cap[Dir] @ p".")` khai báo quyền truy cập tài nguyên.

Ví dụ nhận đối số:

```python
fn main(argv: list[str]):
    print("tham số: {len(argv)}")
```

Ví dụ khai báo quyền đọc theo thư mục gốc:

```python
use std/fs

fn main(goc: cap[Dir] @ p"."):
    print(fs.exists("vis.toml"))
```

Quy ước mã thoát và lỗi:

- Giá trị `int` trả về từ `main` **không** phải mã thoát của tiến trình.
- `Result.Err` dẫn đến kết thúc với mã thoát `1`.
- Lỗi bẫy (trap) dẫn đến kết thúc với mã thoát `101`.

Khi cần đặt mã thoát tường minh (đặc biệt trong mẫu `cli`/`http`), dùng `proc.exit(...)`.

## Trường hợp biên và giới hạn

### Lỗi dùng và tình huống thường gặp

- **Dùng `use` với thư mục hoặc có hậu tố tệp**: `use ./sub/` không hợp lệ vì không có index thư mục; `use ./m.vis`/`use ./m.vish` cũng không hợp lệ. Cần bỏ hậu tố và trỏ tới module cụ thể.
- **Thoát khỏi gốc dự án**: `use ../x` chỉ hợp lệ khi vẫn nằm trong gốc dự án (thư mục có `.git` hoặc `vis.lock`). Thoát biên hoặc đi qua symlink ra ngoài gốc bị từ chối (`VS0701`).
- **Quên `pub`**: ký hiệu mặc định là private; gọi từ module khác sẽ gặp `VS0301`.
- **Trùng điểm vào `main`**: nếu tệp chính và module được nhập cùng có `main`, trình biên dịch báo `VS0302`.
- **Nhầm lẫn kết quả kiểm thử rỗng**: không có thư mục kiểm thử là mã thoát `2`; có thư mục nhưng không có ca nào được chọn (`1..0`) là mã thoát `0`. Cần kiểm tra số lượng kiểm thử thực sự chạy.
- **Truyền thư mục cho `vis check`**: `vis check` chỉ nhận tệp/glob; hãy để shell mở rộng hoặc truyền danh sách tệp tường minh.
- **Thiếu cấu hình mạng cho thao tác gói**: thao tác phụ thuộc registry cần cấu hình phù hợp; không có `--registry` có thể dẫn đến `VS0704`. Trong môi trường ngoại tuyến, dùng registry cục bộ hoặc các cờ `--offline`/`--frozen`/`--locked` theo ngữ cảnh.
- **Bảo vệ quyền mặc định**: chế độ strict-caps bật mặc định. `vis check` thành công không đồng nghĩa chương trình có đủ quyền khi chạy; thiếu quyền có thể gây bẫy `VS0604`. Khi học hoặc thử nghiệm cục bộ có thể dùng `--no-strict-caps`, nhưng không nên dùng trong CI.

### Giới hạn vận hành cần lưu ý

- **Đóng gói mang mã nguồn**: `.visb` hiện mang nguồn, không phải bytecode; lần chạy đầu vẫn có bước biên dịch như chạy từ nguồn.
- **Thư mục tạm khi chạy bundle**: khi chạy `.visb`, dữ liệu được giải nén vào thư mục tạm quyền `0700`. Nếu tiến trình bị `SIGKILL` giữa chừng, thư mục tạm có thể còn sót.
- **Bộ nhớ đệm**: cache nằm ở `~/.cache/vifast/vis`; `vis new` và `vis init` sinh `.gitignore` có mục `.vis/` và `*.visb`.
- **Chọn kiểm thử ngoài ngữ cảnh dự án**: ngoài thư mục kiểm thử của dự án hoặc `test/sem`, tệp không được tự động nhận diện là kiểm thử nếu không truyền đường dẫn rõ ràng.

### Khuyến nghị tổ chức tối thiểu

Để giảm sai lệch giữa môi trường phát triển và CI, nên duy trì các thói quen sau:

- Giữ `vis.toml` là nguồn khai báo phụ thuộc duy nhất; coi `vis.lock` là tệp sinh tự động.
- Đặt mã nguồn trong `src/`, kiểm thử trong `tests/`, và giữ một ca kiểm thử khói có thể chạy ngay.
- Chạy `vis fmt --check`, `vis check` và `vis test` trước khi đóng gói.
- Khi phát hành, tạo `.visb` và kiểm tra bằng `vis bundle --verify` trong cùng quy trình.
- Khai báo quyền (`cap[...]`) tường minh thay vì phụ thuộc vào việc tắt strict-caps.

## Tham chiếu

- [Bắt đầu nhanh](guide/getting-started.md)
- [Tham chiếu CLI](cli.md)
- [Quy trình kiểm thử](xu-ly-kiem-thu.md)
- [Đặc tả ngôn ngữ](../SPEC.md)
- [Đặc tả từ vựng và cú pháp](../SPEC-lex.md)
- [Thư viện chuẩn](thu-vien-chuan.md)
- [Quản lý phiên bản và cài đặt công cụ](../VISUP.md)
