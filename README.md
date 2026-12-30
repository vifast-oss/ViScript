<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <strong>Tiếng Việt</strong> · 🇬🇧 <a href="README.en.md">English</a> · 🇯🇵 <a href="README.ja.md">日本語</a> · 🇨🇳 <a href="README.zh.md">简体中文</a> · 🇰🇷 <a href="README.ko.md">한국어</a>
</p>

# ViScript

**Ngôn ngữ lập trình hiện đại, an toàn và dễ dùng ngay - cú pháp gọn như Python, kiểm kiểu tĩnh như Rust, hỗ trợ đặt tên và chẩn đoán lỗi bằng tiếng Việt.**

Phiên bản: **`0.91.0`** (phát hành công khai hiện hành 2026-12-30) · bản trước <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.90.0" target="_blank" rel="noopener noreferrer"><code>v0.90.0</code></a> · Không con trỏ, không `unsafe`, không kế thừa lớp · Chạy một lệnh `vis run`.

Chạy thử ngay trên web (sân chơi, REPL, mini-game và lộ trình 23 bài): <a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · Tải bản phát hành mới nhất tại <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a>.

---

## 1. Cài đặt

Cách nhanh nhất là cài bộ quản lý phiên bản **`visup`** - tự tải bản phát hành chính thức, xác thực SHA-256 bắt buộc và cài lệnh `vis` (không cần cài Rust hay tự biên dịch).

### Linux và macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

Installer tự cài `visup`, tải toolchain mới nhất của kênh stable và đặt làm mặc định.
Mở lại terminal mới để nhận `PATH` mới (installer tự chọn tệp profile theo `$SHELL`: `~/.zshrc` cho
zsh, `~/.bashrc`/`~/.profile` cho bash và in rõ lệnh nạp), hoặc thêm
`export PATH="$HOME/.vis/bin:$PATH"` cho terminal hiện tại. Chạy lại đúng một dòng trên bất cứ lúc nào
để cập nhật cả `visup` lẫn toolchain (`visup self update` + `visup update stable`).

### Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*(Mở lại PowerShell sau khi chạy `install.ps1` để nhận `PATH` mới, hoặc thêm `$env:USERPROFILE\.vis\bin` vào `PATH`. Chạy lại hai dòng trên để cập nhật.)*

> **Mới dùng ViScript?** Đọc [Bắt đầu nhanh](docs/vi/guide/getting-started.md) - 5 phút từ cài đặt
> tới chương trình đầu tiên, kèm bảng mã thoát và giới hạn thật cần biết.

### Kiểm tra sau khi cài

```sh
vis --version     # vis 0.91.0
visup --version   # visup 0.91.0 (+net-sig) (+embedded-key 6b8cd006…)
```

### Tiện ích VS Code (tuỳ chọn)

Tải tệp `viscript-0.91.0.vsix` từ <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.91.0</code></a> rồi cài để có tô màu cú pháp, tự động gợi ý (kể cả sau dấu `.`), đi tới định nghĩa và báo lỗi tức thì qua `vis lsp`:

```sh
code --install-extension viscript-0.91.0.vsix
```

> **Cài ngoại tuyến hoặc tải binary trực tiếp:** xem tệp phát hành tại <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.91.0</code></a>, hướng dẫn [`docs/VISUP.md`](docs/VISUP.md), hoặc [Biên dịch từ mã nguồn](#biên-dịch-từ-mã-nguồn). Binary macOS chưa được Apple ký số chính thức; nếu Gatekeeper chặn khi tải bằng trình duyệt, gỡ cách ly bằng `xattr -d com.apple.quarantine <đường-dẫn-vis>`.

---

## 2. Dùng ngay trong 60 giây

### Cách 1 - Chạy ngay một tệp `.vis`

Tạo tệp `chao.vis`:

```python title="ViScript"
let ten = "ViScript"
print("Xin chào, {ten}!")
```

Chạy:

```sh
vis run chao.vis
```

```text
Xin chào, ViScript!
```

### Cách 2 - Thử trực tiếp trong REPL

```sh
vis repl
```

Gõ biểu thức để chạy ngay; dùng `:type <biểu-thức>` để xem kiểu, `:help` để xem lệnh, `:quit` để thoát.

**Thử trên trình duyệt, không cần cài đặt**: đóng gói bản playground bằng
`bin/vis-web-build --apply` rồi mở `web/dist/` trong trình duyệt (playground chạy
WASM ngay trong tab, kèm các bài học có sẵn trong [`web/server/static/examples.json`](web/server/static/examples.json)).

### Cách 3 - Tạo một dự án hoàn chỉnh

```sh
vis new ung-dung
cd ung-dung
vis run               # chạy chương trình (entry `src/main.vis` trong vis.toml)
vis check             # kiểm tra cú pháp và kiểu mà không chạy
vis test              # chạy bộ kiểm thử (tests/smoke.vis)
vis bench             # đo các bench fn
vis fmt --write .     # chuẩn hoá định dạng mã nguồn
```

---

## 3. Hướng dẫn dùng hằng ngày

### Truyền tham số dòng lệnh

Đặt tham số cho chương trình sau dấu `--` và nhận qua `main(args: list[str])`:

```python title="ViScript"
fn main(args: list[str]):
    let ten = args.get(0) ?? "bạn"
    print("Xin chào, {ten}!")
```

```sh
vis run chao.vis -- Minh
vis chao.vis -- Minh            # tự định tuyến: tương đương `vis run chao.vis -- Minh`
```

### Chạy nhanh một đoạn mã

`vis run -e '<mã>'` chạy mã nguồn inline, không cần tạo tệp và không dùng cache bytecode:

```sh
vis run -e 'print("Xin chào, ViScript!")'
vis run --interp -e 'print(1 + 2)'   # engine thông dịch HIR (tham chiếu/debug)
```

Dòng đầu `#!...` trong tệp script được bỏ qua như chú thích `#`, nên có thể dùng shebang:

```python title="ViScript"
#!/usr/bin/env vis
fn main():
    print("chạy trực tiếp")
```

```sh
chmod +x chao.vis
./chao.vis
```

### Máy ảo bytecode (mặc định) và `--interp`

Mặc định `vis run`/`vis test`/`vis bench` chạy trên **máy ảo bytecode** (nhanh hơn engine thông dịch 4–19×, tự động lưu cache bytecode cho lần chạy sau). Thêm `--interp` để chạy bằng trình thông dịch HIR (engine tham chiếu/debug). Cờ legacy `--vm` đã bị gỡ (bị từ chối như cờ lạ, exit 2).

```sh
vis run chao.vis
vis run --interp chao.vis   # engine tham chiếu (chậm hơn)
```

### Đọc / ghi tệp an toàn với quyền `cap[...]`

Từ `v0.1.0`, ViScript **bật bảo vệ quyền mặc định (`--strict-caps`)**: chương trình không thể tự ý đọc/ghi tệp hay gọi mạng nếu chưa khai báo quyền `cap[...]` trên `main`:

```python title="ViScript"
use std/fs

fn main(du_lieu: cap[Dir] @ p"./data") -> Result[(), Error]:
    let noi_dung = fs.read("./data/ghi-chu.txt")?
    print(noi_dung)
    Ok(())
```

Chạy khi đã có `./data/ghi-chu.txt`, hoặc mở rộng gốc quyền `du_lieu` bằng `--grant`
(ở đây là `.` để đường dẫn `./data/...` trong mã vẫn nằm trong cap):

```sh
vis run doc.vis
vis run doc.vis --grant du_lieu=.
```

- Muốn kiểm tra chương trình đòi những quyền gì trước khi chạy: `vis run --dry doc.vis`.
- Muốn tắt tạm cơ chế kiểm quyền khi viết script thử nghiệm nhanh: thêm `--no-strict-caps` (hoặc `--audit-caps` để chỉ in cảnh báo).
- Từ `v0.13.0`, `cap[Env]`/`cap[Term]` được cưỡng chế: `env.get/has/get_or/require` cần `cap[Env] @ "TÊN"` (hoặc trần/`@ "*"`), `env.vars` lọc theo allowlist, `std/term.*` + `io.is_tty`/`read_line`/`read_stdin` cần `cap[Term]`; thiếu ⇒ trap `VS0604` (chỉ nêu tên biến).
- Trên Linux, thêm `--sandbox` để bật lớp cách ly hệ tệp bằng Landlock của nhân Linux.

### Hiểu và sửa lỗi tức thì

Mọi lỗi biên dịch hay runtime đều có mã `VSxxxx` rõ ràng:

```text
bai.vis:3:7: error VS0414: toán tử `+`: `str` và `int` không cùng kiểu/đơn vị
```

Tra cứu giải thích chi tiết (hỗ trợ tiếng Việt, English, 日本語, 中文, 한국어):

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

### Quản lý gói (`vis add`, `vis pkg`) & phiên bản (`visup`)

```sh
vis add <ten>[@<phien-ban>]     # thêm gói vào vis.toml + vis.lock rồi tải vào kho
vis add github:user/repo@v0.2.0 # gói trực tiếp từ GitHub (không cần registry)
vis remove <ten>                # gỡ gói và cập nhật vis.lock
vis sync                        # đồng bộ vis.toml + vis.lock vào $VIS_HOME/store
vis update                      # cập nhật trong phạm vi ràng buộc hiện có
vis pkg vendor                  # chép gói vào ./vendor cho môi trường ngoại tuyến
vis pkg verify                  # kiểm toàn vẹn manifest/tree (và chữ ký nếu có)
vis pkg pack | publish | keygen # đóng gói, xuất bản Sparse Index, sinh khoá

visup install stable            # cài toolchain từ kênh visup-channel2
visup check                     # kiểm tra bản mới trên kênh
visup update                    # cập nhật (idempotent nếu đã mới nhất)
visup update --allow-downgrade  # chỉ khi cố ý hạ cấp
visup self update               # tự cập nhật chính visup
visup self update --allow-downgrade # chỉ khi cố ý hạ cấp visup
visup doctor                    # chẩn đoán VIS_HOME/toolchain/shim
visup show                      # xem phiên bản vis đang dùng
```

Dữ liệu `visup` nằm trong một gốc `$VIS_HOME` (mặc định `~/.vis`); ghim phiên bản theo dự án bằng
`[toolchain] vis = "..."` trong `vis.toml`. `visup update`/`self update` mặc định chặn hạ cấp; chỉ dùng `--allow-downgrade` khi cố ý. Kênh `visup-channel2` dùng manifest ký Ed25519 (fail-closed khi thiếu/sai chữ ký). Cờ `--require-sign` thuộc `bin/vis-release-assets` (không phải cờ `visup`), dùng cùng `--sign` khi phát hành chính thức. Chi tiết: [`docs/VISUP.md`](docs/VISUP.md).

### Tóm tắt các lệnh hay dùng

| Lệnh | Công dụng |
|---|---|
| `vis run [cờ] <tệp.vis> [-- args…]` | Chạy chương trình (mặc định **VM**; `-e <mã>`, `--interp`, `--stdin`, `--time`, `--grant`, `--dry`, `--sandbox`, `--workers N`) |
| `vis <tệp.vis\|.vish\|.visb> [-- args…]` | Tự định tuyến như `vis run` |
| `vis check [--stdin] [--json] <tệp…>` | Kiểm tra cú pháp và kiểu mà không chạy |
| `vis test [--interp] [--filter <tên>] [đường-dẫn]` | Chạy các hàm `test fn` và bộ fixture (mặc định **VM**) |
| `vis bench [--interp] [--filter <tên>] [--list] [--json] [đường-dẫn]` | Đo micro-benchmark các hàm `bench fn` (mặc định **VM**, đo trong tiến trình) |
| `vis add <spec> … \| vis remove <tên> \| vis sync \| vis update` | Thêm/gỡ/đồng bộ/cập nhật gói (`vis.toml` + `vis.lock` v4) |
| `vis fmt [--write\|--check [--diff\|--stat\|--json\|--list]] <tệp\|thư-mục>` | Định dạng mã nguồn (hỗ trợ `--normalize-space`, `--normalize-use`) |
| `vis new <thư-mục> [--template bin\|lib\|http\|cli\|etl]` | Tạo nhanh cấu trúc dự án mẫu (kèm `vis.toml`, `.gitignore`, `src/`, `tests/smoke.vis`) |
| `vis init [--lib\|--bin]` | Khởi tạo `vis.toml` + `.gitignore` trong thư mục hiện có (không ghi đè mã nguồn) |
| `vis watch [--once] <check\|run\|test> <tệp> [-- args…]` | Tự chạy lại khi tệp đổi (polling, debounce) |
| `vis bundle <tệp.vis> [-o ra.visb] [--force]` | Đóng gói cả đồ thị module thành một tệp `.visb` |
| `vis repl` | Mở môi trường chạy tương tác từng dòng |
| `vis explain [--lang vi\|en\|ja\|zh\|ko\|all] <VSxxxx>` | Giải thích chi tiết mã lỗi (5 ngôn ngữ) |
| `vis doc <đường-dẫn\|--std> [--format md\|json\|html] [--out <thư-mục>] [--module <tên>] [--public-only]` | Sinh tài liệu Markdown/JSON/HTML từ chú thích `##` hoặc tra cứu `std.*` |
| `vis pkg <lệnh>` | Xuất bản & quản trị kho (`pack`, `publish`, `vendor`, `list`, `tree`, `outdated`, `verify`, `keygen`, `gc`) |
| `vis cache [--path\|--clear]` | Xem hoặc xoá bộ đệm bytecode |
| `vis version [--json]` | In phiên bản `vis`/toolchain (JSON cho CI) |
| `vis plugin check\|run <plugin.wasm>` | Kiểm/chạy plugin WASI |
| `vis lsp --stdio` | Khởi chạy Language Server cho trình soạn thảo |
| `vis doctor [--json]` | Kiểm tra thông tin môi trường & tính năng bản dựng |

---

## 4. Học nhanh cú pháp trong 5 phút

Mọi đoạn mã dưới đây đều là chương trình ViScript hoàn chỉnh (được kiểm tra tự động bằng `test/readme-examples.py`) - copy vào tệp `.vis` rồi chạy `vis run`.

### Biến (`let`, `var`), hàm và điều kiện

```python title="ViScript"
let ten = "Minh"      # let: bất biến (không gán lại được)
var tuoi = 17         # var: có thể thay đổi
tuoi += 1

fn xep_loai(diem: float) -> str:
    if diem >= 8.0:
        "Giỏi"
    elif diem >= 6.5:
        "Khá"
    else:
        "Cần cố gắng"

print("Chào {ten} ({tuoi} tuổi) - {xep_loai(8.5)}")
```

```text
Chào Minh (18 tuổi) - Giỏi
```

> Dòng cuối trong thân hàm tự động là giá trị trả về (không cần `return`). Thụt lề bằng 4 dấu cách.

### Vòng lặp, danh sách, tập hợp `set`, `map` và `stream`

```python title="ViScript"
for i in 0..3:
    print("lần {i}")

let ds = [1, 2, 3, 4]
print(ds.map(x => x * 2))
print(ds.filter(x => x > 2).sum())

let tap = set{1, 2, 2, 3}
print(tap.len(), tap.has(2))

let diem = {"An": 8.5, "Bình": 7.0}
print(diem["An"], diem.keys())

# stream[T] xử lý kéo lười (không tạo danh sách trung gian)
let kq = ds.stream().filter(x => x % 2 == 0).map(x => x * 10).collect()
print(kq)
```

```text
lần 0
lần 1
lần 2
[2, 4, 6, 8]
7
3 true
8.5 [An, Bình]
[20, 40]
```

> `0..3` là `0, 1, 2`; muốn gồm cả `3` thì viết `0..=3`.

### Bản ghi (`type`), `enum`, `match` và `trait` / `dyn Trait`

```python title="ViScript"
type HocSinh:
    ten: str
    diem: float = 0.0

enum Hinh:
    Tron(r: float)
    Vuong(canh: float)

fn dien_tich(h: Hinh) -> float:
    match h:
        Hinh.Tron(r): 3.14 * r * r
        Hinh.Vuong(c): c * c

trait Hien:
    fn hien(self) -> str

impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten}: {self.diem}"

let hs = HocSinh(ten: "An", diem: 8.5)
let hs2 = hs with diem: 9.0
let muc: list[dyn Hien] = [hs, hs2]
for x in muc:
    print(x.hien())
print(dien_tich(Hinh.Tron(2.0)))
```

```text
An: 8.5
An: 9
12.56
```

> Không có `class` hay kế thừa. `with` tạo bản ghi mới mà không sửa bản cũ; `match` bắt buộc xét đủ mọi nhánh.

### Giá trị có thể thiếu (`T?`) và xử lý lỗi (`Result`)

```python title="ViScript"
fn chia(a: int, b: int) -> Result[int, str]:
    if b == 0:
        return Err("chia cho 0")
    Ok(a // b)

fn main():
    let ds = [10, 20, 30]
    let o = ds.get(1)            # Some(20)
    if let Some(v) = o:
        print("có {v}")
    print(ds[9]? ?? -1)          # chỉ số an toàn trả T?, mặc định -1

    print(chia(10, 2))
    print(chia(10, 0))

    let r = chia(10, 0)
    let kq = r else err:
        print("lỗi: {err}")
        return
    print(kq)
```

```text
có 20
-1
Ok(5)
Err(chia cho 0)
lỗi: chia cho 0
```

> `/` luôn trả `float` (`7 / 2 == 3.5`); `//` chia lấy nguyên (`7 // 2 == 3`). Dùng `int(x)` / `float(x)` để ép kiểu số hoặc `str.parse_int` / `str.parse_float` cho chuỗi.

### Đơn vị đo tích hợp & JSON

```python title="ViScript"
use std/json

type Khoan:
    ten: str
    so_tien: int

print(1kb + 1kib)     # dung lượng: cộng sai đơn vị (vd 1kb + 1h) là lỗi biên dịch
print(2h + 30m)       # thời lượng

let k = Khoan(ten: "Sách", so_tien: 80000)
let chuoi = json.encode(k) else err:
    print("lỗi mã hoá: {err}")
    return
print(chuoi)
print(json.decode(chuoi))
```

```text
2.02kb
2h30m
{"ten":"Sách","so_tien":80000}
Ok(Obj({"ten": Str(Sách), "so_tien": Num(80000)}))
```

### Đồng thời với `async`, `spawn` và kênh `chan`

```python title="ViScript"
async fn gui(c: Chan[int], v: int) -> ():
    let _ = c.send(v)

fn main():
    let c = chan[int](0)        # kênh rendezvous (không đệm)
    let w = spawn gui(c, 42)
    let nhan = c.recv() ?? 0
    let _ = await w
    print(nhan)
```

```text
42
```

### Viết test ngay trong tệp

```python title="ViScript"
fn cong(a: int, b: int) -> int:
    a + b

test fn cong_so_duong():
    assert cong(1, 2) == 3

test fn cong_so_am():
    assert cong(-1, -2) == -3
```

Chạy `vis test cong.vis`:

```text
TAP version 13
1..2
ok 1 - cong_so_duong
ok 2 - cong_so_am
```

### Lưu ý nhanh cho người mới

| Dễ nhầm | Cách đúng trong ViScript |
|---|---|
| Gán lại biến `let` | `let` bất biến; muốn đổi giá trị dùng `var` |
| `1 < x < 10` | Viết tường minh `1 < x and x < 10` |
| `7 / 2` ra số nguyên | `/` luôn ra `float` (`3.5`); dùng `//` để chia nguyên (`3`) |
| `ds[9]` ngoài phạm vi | Dùng `ds[9]?` hoặc `ds.get(9)` trả `T?` thay vì trap |
| `match` thiếu nhánh | Phải liệt kê đủ mọi nhánh hoặc thêm `_` |
| Truy cập tệp báo `VS0604` | `--strict-caps` bật mặc định - khai `cap[Dir]` trên `main` hoặc dùng `--no-strict-caps` khi thử nhanh |

### Tra cứu nhanh: ViScript ↔ Python ↔ Rust

| Tác vụ | ViScript | Python | Rust |
|---|---|---|---|
| Biến không đổi / đổi được | `let x = 1` / `var x = 1` | `x = 1` | `let x = 1;` / `let mut x = 1;` |
| Hàm | `fn f(x: int) -> int:` | `def f(x):` | `fn f(x: i64) -> i64 { }` |
| Điều kiện | `if` / `elif` / `else:` | y hệt | `if` / `else if` / `else` |
| Vòng lặp | `for i in 0..3:` | `for i in range(3):` | `for i in 0..3 { }` |
| Tập hợp | `[1, 2]` / `set{1, 2}` / `{"a": 1}` | `[1, 2]` / `{1, 2}` / `{"a": 1}` | `vec![]` / `HashSet` / `HashMap` |
| Kiểu dữ liệu | `type U:` / `enum S:` | `@dataclass` / `Enum` | `struct U` / `enum S` |
| Thiếu giá trị & Lỗi | `int?`, `None`, `??` / `Result[T, E]`, `?` | `int \| None` / `try/except` | `Option<i64>` / `Result<T, E>` |
| Định dạng chuỗi | `"Chào {ten}, {x:.2}"` | `f"Chào {ten}, {x:.2f}"` | `format!("Chào {ten}, {x:.2}")` |

---

## 5. Nền tảng hỗ trợ & Thư viện chuẩn

| Nền tảng | Mức hỗ trợ (`v0.37.0`) |
|---|---|
| **Linux `x86_64`** | **Tier 1** - có gói `.tar.gz`, `visup`, Landlock `--sandbox` |
| **Windows `x86_64`** | **Tier 1** - có gói `.zip`, `visup.exe` (kiểm quyền theo đường dẫn `FsGuard`, không Landlock); CSPRNG `crypto.*` dùng `ring::rand::SystemRandom` (feature `windows-csprng`, từ `v0.7.0`; bản cũ hơn trap `VS0604`) |
| **macOS `arm64` và `x86_64`** | **Tier 1** - có gói `.tar.gz`, `visup` (không Landlock; bản x86_64 đã smoke qua Rosetta) |
| **WASI (`wasm32-wasip1`)** | Runner có phạm vi preopen (`vis-host-wasm`) |

**Thư viện chuẩn (`API-STD = 685`, 36 module tại `v0.91.0` (không đổi API); lịch sử `v0.90.0`: 665/35; `v0.89.0`: `665/35`, `v0.88.0`: `665/35`, `v0.87.0`: `665/35`, `v0.86.0`: `665/35`, `v0.85.0`: `665/35`, `v0.84.0`: `665/35`, `v0.83.0`: `665/35`, `v0.82.0`: `665/35`, `v0.81.0`: `665/35`, `v0.80.0`: `665/35`, `v0.79.0`: `665/35`, `v0.78.0`: `665/35`, `v0.77.0`: `665/35`, `v0.76.0`: `665/35`, `v0.75.0`: `665/35`, `v0.74.0`: `665/35`, `v0.73.0`: `665/35`, `v0.72.0`: `665/35`, `v0.71.0`: `665/35`, `v0.70.0`: `665/35`, `v0.69.0`: `665/35`, `v0.68.0`: `665/35`, `v0.67.0`: `665/35`, `v0.66.0`: `665/35`, `v0.65.0`: `665/35`, `v0.64.0`: `665/35`, `v0.63.0`: `665/35`, `v0.62.0`: `665/35`, `v0.61.0`: `665/35`, `v0.60.0`: `665/35`, `v0.59.0`: `665/35`, `v0.58.0`: `665/35`, `v0.57.0`: `665/35`, `v0.56.0`: `665/35`, `v0.55.0`: `665/35`, `v0.54.0`: `665/35`, `v0.53.0`: `665/35`, `v0.52.0`: `665/35`, `v0.51.0`: `665/35`, `v0.50.0`: `665/35`, `v0.49.0`: `665/35`, `v0.48.0`: `665/35`, `v0.43.0`: `665/35`, `v0.42.0`: `663/35`, `v0.41.0`: `661/35`, `v0.40.0`: `657/35`, `v0.39.0`: `654/35`, `v0.38.0`: `648/35`, `v0.37.0`: `643/35`, `v0.36.0`: `642/35`, `v0.35.0`: `641/35`, `v0.34.0`: `640/35`, `v0.33.0`: `639/35`, `v0.32.0`: `637/35`, `v0.31.0`: `635/35`, `v0.30.0`: `632/35`, `v0.29.0`: `630/35`, `v0.28.0`: `627/35`, `v0.27.0`: `624/35`, `v0.26.0`: `621/35`, `v0.25.0`: `618/35`, `v0.24.0`: `615/35`, `v0.23.0`: `612/35`, `v0.22.0`: `610/35`, `v0.21.0`: `608/35`, `v0.20.0`: `605/35`, `v0.19.0`: `603/35`, `v0.18.0`: `601/35`, `v0.17.0`: `599/35`, `v0.16.0`: `597/35`, `v0.15.0`: `594/35`, `v0.14.0`: `565/34`, `v0.13.0`: `502/34`, `v0.12.0`: `461/29`)** — `vis doc --std` hoặc [`docs/vi/thu-vien-chuan.md`](docs/vi/thu-vien-chuan.md).

| Module | Điểm chính |
|---|---|
| `std/fs` | đọc/ghi tệp, `read_json`/`write_json`/`write_lines`, `remove_dir`/`remove_all`, `copy_all`/`replace`, `read_raw`/`write_raw` (`bytes`), `read_lines_stream`, `temp_dir`/`temp_file` |
| `std/path` | join/normalize/parts, `is_absolute`/`extension`/`file_name` |
| `std/str` | tìm/cắt/thay, `parse_*_or`, `remove_prefix`/`remove_suffix`, `slice` theo scalar Unicode, `is_alphabetic`, `escape_html` |
| `std/list` | `map/filter/reduce/sort/group_by/partition`, `insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`/`slice`, `min_max`/`first`/`last`/`stdev`/`count`/`get_or` |
| `std/map` | `get`/`insert`/`remove`/`keys`/`values`/`entries`, `invert`/`filter`/`from_entries`/`values_sorted` |
| `std/json` | `decode`/`encode`, `get_path`/`set_path`/`remove_path`/pointer, `merge_patch`, `decode_lines`/`encode_lines` (NDJSON) |
| `std/time` | 85 hàm: UTC ISO-8601, `format`/`parse_with`, `sleep_ms` (sync), `parse_duration`/`format_duration`, `weekday`/`add_days`/`parts`, `monotonic_ns`; từ `v0.13.0`: RFC 3339 và IANA/DST `zone_offset`/`format_rfc3339_zone` (TZif v1–v4, `VIS_TZDIR`/`TZDIR`); từ `v0.14.0`: 7 kiểu hạng nhất `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime` + 63 hàm, DST gap/fold `reject\|earlier\|later\|compatible`, fallback tzdb 33 múi giờ native (WASM không nhúng), method sugar `d.format()`/`i.epoch_ms()`… |
| `std/crypto` | SHA-256/512, HMAC-SHA256/512, `ct_eq`, hex, `random_bytes`/`random_token`/`uuid_v4` (CSPRNG: Unix `/dev/urandom`, Windows `ring`; WASI trap `VS0604`); từ `v0.13.0`: `blake3`/`blake3_bytes`, `blake3_keyed`/`blake3_keyed_bytes` (32 byte hex thuần Rust, khóa 32 byte; chưa derive/XOF/SIMD) |
| `std/hash` | CRC-32 IEEE |
| `std/net` | TCP connect/listen/read/write (theo cap); từ `v0.13.0`: UDP `udp_bind`/`udp_local_addr`/`udp_send_to`/`udp_recv_from`/`udp_close` và `resolve` DNS (handle `U<n>`, `cap[Net]`, max_bytes 1..=65507, timeout 0 = chặn, non-UTF8 ⇒ `Err`) |
| `std/http` | client HTTP/1.1 keep-alive + HTTP/2, TLS, `gzip`; `request/get_json/...`; server `serve`/`serve_once`/`resp`/`resp_bytes`/`sse`/`json`; `parse_multipart`, `get_bytes`/`get_bytes_timeout` (từ `v0.16.0`), `request_bytes`/`request_bytes_timeout` (từ `v0.17.0`), `get_resp_bytes`/`get_resp_bytes_timeout` (từ `v0.19.0`) |
| `std/sqlite` | truy vấn tham số hoá, `row_maps`/`row_map`/`as_*`, `transaction` |
| `std/math` | f64/i64, `gcd/lcm/is_prime`, `signum`/`clamp_int`/`min_int`/`max_int`, trig/hyperbolic |
| `std/base64` | chuẩn + URL-safe; `encode_bytes`/`decode_bytes`; `encode_url_bytes`/`decode_url_bytes` (từ `v0.19.0`); `encode_url_str`/`decode_url_str` (từ `v0.22.0`) |
| `std/env` | `get`/`has`/`vars`/`os`/`arch`/`home_dir`/`temp_dir`/`get_or`/`require`/`parse` |
| `std/io` | `eprint`/`eprintln`/`is_tty`/`read_stdin` |
| `std/rand` | PRNG có seed (tất định, không CSPRNG): `int`/`float`/`bool`/`bytes`/`uuid`/`choice`/`shuffle` |
| `std/url` | `encode`/`decode`/`parse`/`parse_query`/`build_query`/`join` |
| `std/csv` | parse/encode RFC 4180, `column`/`records`/`encode_records`, delimiter tuỳ chỉnh, `stream` |
| `std/regex` | `is_match`/`find`/`replace_*`/`split`/`captures`/`captures_all`/`escape` (`regex-lite`) |
| `std/proc` | `run`/`run_with`/`run_out`/`run_with_out` (`ProcOut`), `spawn`/`spawn_with` (timeout/idle/stderr), `pid`/`exit` |
| `std/bytes` | `bytes` thật: `len/slice/concat/from_*`/`to_str`/`hex`/`list`, endian `read/write_u16/32/64_le/be`, `get`, `split`/`replace` (từ `v0.23.0`), `join`/`split_once`/`rsplit_once` (từ `v0.24.0`), `rsplit`/`replace_first`/`replace_last` (từ `v0.25.0`), `trim`/`trim_start`/`trim_end` (từ `v0.26.0`), `last_index_of`/`contains`/`count` (từ `v0.27.0`), `trim_matches`/`trim_start_matches`/`trim_end_matches` (từ `v0.28.0`), `trim_ascii`/`trim_ascii_start`/`trim_ascii_end` (từ `v0.29.0`), `splitn`/`replace_n` (từ `v0.30.0`), `eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` (từ `v0.31.0`), `starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` (từ `v0.32.0`), `find_ignore_ascii_case`/`contains_ignore_ascii_case` (từ `v0.33.0`), `count_ignore_ascii_case` (từ `v0.34.0`), `rsplitn` (từ `v0.35.0`), `split_inclusive` (từ `v0.36.0`), `split_terminator` (từ `v0.37.0`), `is_ascii`/`is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace` (từ `v0.38.0`), `is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation` (từ `v0.39.0`), `is_empty`/`repeat`/`reverse` (từ `v0.40.0`), `remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` (từ `v0.41.0`), `chunks`/`windows` (từ `v0.42.0`), `chunks_exact`/`rchunks` (từ `v0.43.0`) |
| `std/toml` | decode/encode subset (bảng, dotted key, mảng bảng, inline table); từ `v0.13.0`: offset date-time RFC 3339 dạng chuỗi chuẩn hoá; từ `v0.14.0`: local date/time/local date-time dạng chuỗi canonical (`1979-05-27`, `07:32:00`, `1979-05-27T07:32:00.123`) |
| `std/args` | parse CLI spec `long|short:kind=default` → `Json`, hỗ trợ `--`/`--k=v`/gộp cờ |
| `std/log` | `debug/info/warn/error/with_fields`, lọc `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json` |
| `std/ini` | parse/encode INI phẳng `section.key`, comment `;`/`#` |
| `std/semver` | `is_valid`/`compare` (SemVer 2.0.0, bỏ build metadata) |
| `std/bit` | `band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr` |
| `std/term` | `supports_color`/`paint`/`table`/`width` |
| `std/text` | từ `v0.13.0`: `normalize` (NFC/NFD/NFKC/NFKD), `casefold` xấp xỉ, `graphemes` xấp xỉ UAX #29, `word_count` |
| `std/compress` | từ `v0.13.0`: gzip/zlib trên `bytes` (`gzip_encode`/`gzip_decode`/`zlib_encode`/`zlib_decode`; `MultiGzDecoder`, trần 64 MiB); từ `v0.20.0`: DEFLATE thô RFC 1951 (`deflate_encode`/`deflate_decode`, trần 64 MiB); từ `v0.21.0`: `gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` (mức 0..=9, ngoài khoảng ⇒ `Err`) |
| `std/coll` | từ `v0.13.0`: `sorted_insert`/`sorted_remove`/`merge_sorted` (`Result[list[T], Error]`, lỗi khi chưa sắp/`NaN`), `rotate_left`/`rotate_right` (`list[T]`) |
| `std/testing` | từ `v0.13.0`: `assert_eq`/`assert_ne`/`assert_true`/`assert_false`/`assert_ok`/`assert_err` (`Result[(), Error]`, không panic) |
| `std/shell` | từ `v0.13.0`: quote/join/split argv POSIX & Windows thuần (`Result[..., Error]`, NUL ⇒ `Err`, không expansion, không phải `cmd.exe`) |

> Ghi chú bản phát hành: **`v0.91.0`** (2026-12-30) là bản **tính năng lớn**: `std/decimal` 16 hàm số thập phân chính xác (`Decimal { mantissa, scale }`, scale `0..=18`, chuẩn hoá, làm tròn nửa ra xa 0, lỗi dữ liệu/tràn/chia 0 ⇒ `Err`), HTTP multipart nhị phân `http.parse_multipart_bytes`/`http.multipart_encode` (`MultipartPart`, giữ nguyên byte), GET bytes theo redirect `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout` (tối đa 5 redirect, trả mã cuối kể cả 4xx/5xx/304, gzip 2xx, sync H1/H2 + async), nhãn vòng lặp `ten: for/while/loop` + `break ten`/`continue ten` (kiểm tĩnh nhãn, parity interp ≡ VM, giữ `defer`/`scope`). **API-STD = 685/36** (`685 = 286 Result + 70 Option + 329 không kênh`); `API-CODES = 59`, `VBC1 = 2`, ABI v3, lock v4, `Value` 32B, 0 `unsafe`, không dependency Cargo mới, không `vis migrate`; chỉ tag `v0.91.0`, không `1.0.0`; chi tiết [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md).

> Ghi chú bản phát hành (bản trước): **`v0.90.0`** (2026-12-26) là bản **kiến trúc & hiệu năng: mở rộng đường nhanh `bytes` cho so khớp/affix và hoa-thường ASCII** (**không đổi API/ABI/format**, không `vis migrate`, chỉ tag `v0.90.0`, không `1.0.0`): `bytes_contains_nhanh` thêm `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`, `coll_nhanh` thêm `bytes.to_ascii_lowercase`/`to_ascii_uppercase` — eval arg một lần, đúng semantics stdlib, bỏ hai `format!` R5c + `Vec` args + dispatch; VM không đổi. Đo A/B binary release (`taskset -c 3`, 21 cặp, `--interp --time --no-cache --unlimited-budget`): bytesaffix 293→148 ms (−49,49%, 145 ms), strreplace −3,57% (2 ms), collops +4,55% (3 ms), strmisc +2,11% (2 ms), strsplit −1,68% (3 ms), strlookup +1,35% (3 ms), listmap +1,17% (2 ms), bytesidx +0,89% (1 ms), bytesops 0,00%, strparse −1,32% (2 ms), strmeta 0,00%, strupplow −1,89% (1 ms), strtrims −2,17% (1 ms), strpreds/strascii/strstarts 0,00%, strends −1,82% (1 ms), strcontains 0,00%, listbench47 −0,93% (1 ms), showbench46 −1,11% (4 ms layout), pushbench +1,28% (1 ms), setaddbench 0,00%, mapinsbench +2,99% (2 ms), opt-bench −4,17% (1 ms), mapbench 0,00%, stdout khớp. Bất biến: `API-STD 665`/35 module, `API-CODES = 59`, `VBC1 = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ngoại lệ dep ADR-043, ghim `rusqlite =0.37.0`; lịch sử `v0.89.0 = 665/35`, `v0.88.0 = 665/35`; nhãn cache `0.90.0+v090-2026-12-26-0.90-bytes-affix-case-fast-path`; non-goal không thêm API/không đổi semantics, soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md).

---

## 6. Học tiếp & Tài liệu

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md) - bảng tra cứu chi tiết ViScript ↔ Python ↔ Rust ↔ TS/JS.
- [`web/server/static/content/examples/`](web/server/static/content/examples/) - các ví dụ chạy được: `xin-chao.vis`, `var-vong-lap.vis` (var/range), `ham.vis`, `danh-sach.vis`, `danh-sach-nang-cao.vis` (min_by/max_by/count/remove_at), `don-vi.vis`, `test.vis`, `bao-cao-lop.vis`, `cli-chao.vis`, `csv-join.vis`, `args-log.vis` (args+log+env), `toml-config.vis` (TOML+merge_patch), `tsv-report.vis` (CSV delimiter TSV), `etl-sqlite.vis` (CSV→SQLite), `log-analyzer.vis` (regex captures), `version-gate.vis` (SemVer gate), `bao-cao-so.vis` (group_by + math), `json-cau-hinh.vis` (fs/JSON), `chuoi-unicode.vis` (scalar Unicode), `tong-hop.vis` (reduce + sort_desc + map.invert), `ten-tieng-viet.vis` (tên tiếng Việt có dấu), `ban-ghi-with.vis` (type + with), `enum-match.vis` (enum/match), `ket-qua-result.vis` (Result + ?), `closure-ham-bac-cao.vis` (closure/set), `bat-dong-bo-async.vis` (async/await + spawn), `trait-impl.vis` (trait/impl), `dyn-trait.vis` (dyn Trait), `kenh-chan.vis` (chan), `duong-dan.vis` (path), `chuoi-bao-cao.vis` (str), `json-sua.vis` (JSON patch), `csv-tong-hop.vis` (CSV), `url-truy-van.vis` (URL), `thoi-gian.vis` (time), `bytes-bam.vis` (bytes/SHA-256/base64), `thong-ke.vis` (list/map), `mang-echo.vis` (net loopback), `tep-walk.vis` (fs walk/glob), `don-thu-muc.vis` (fs remove_dir/remove_all), `http-get.vis` (http client + mock), `sqlite-giao-dich.vis` (transaction + NULL). Mục lục theo tác vụ: [`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md).
- [`docs/VISUP.md`](docs/VISUP.md) - hướng dẫn đầy đủ cài đặt, chuyển phiên bản, xác thực chữ ký và dùng ngoại tuyến với `visup`.
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) - kết quả đo so sánh ViScript (interp/VM) với Python 3 và Rust trên 12 bài micro-benchmark, kèm cách tái lập.
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) - hợp đồng ổn định công khai `v0.91.0` (phát hành 2026-12-30; SemVer `0.x`).
- [`docs/vi/nang-cap-0.16-len-0.17.md`](docs/vi/nang-cap-0.16-len-0.17.md) - hướng dẫn nâng cấp 0.16 → 0.17.0 (bản trước, 2026-12-25; bản tiếng Việt; `http.request_bytes`/`http.request_bytes_timeout` sync H1/H2 + async reactor, map `{status, headers, body: bytes}`, `599/35` (lịch sử); additive, không breaking).
- [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md) - hướng dẫn nâng cấp 0.90 → 0.91.0 (2026-12-30; bản phát hành; `std/decimal`, multipart nhị phân, GET bytes theo redirect, nhãn vòng lặp; `API-STD 685/36`; additive, không breaking).
- [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md) - hướng dẫn nâng cấp 0.89 → 0.90.0 (2026-12-26; bản phát hành; mở rộng đường nhanh `bytes` cho `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.88-replace-0.89.md`](docs/vi/nang-cap-0.88-replace-0.89.md) - hướng dẫn nâng cấp 0.88 → 0.89.0 (2026-12-26; bản trước; đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.87-coll-0.88.md`](docs/vi/nang-cap-0.87-coll-0.88.md) - hướng dẫn nâng cấp 0.87 → 0.88.0 (2026-12-26; bản trước; đường nhanh không đối số `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.86-misc-0.87.md`](docs/vi/nang-cap-0.86-misc-0.87.md) - hướng dẫn nâng cấp 0.86 → 0.87.0 (2026-12-26; bản trước; gom đường nhanh `str` vào `goi_ham_str.rs`, thêm `split`/`trim_matches`/`lines`/`split_whitespace`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.85-split-0.86.md`](docs/vi/nang-cap-0.85-split-0.86.md) - hướng dẫn nâng cấp 0.85 → 0.86.0 (2026-12-26; bản trước; mở rộng đường nhanh `str` cho `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.84-str-0.85.md`](docs/vi/nang-cap-0.84-str-0.85.md) - hướng dẫn nâng cấp 0.84 → 0.85.0 (2026-12-26; bản trước; mở rộng đường nhanh `str` một đối số `find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.83-lookup-0.84.md`](docs/vi/nang-cap-0.83-lookup-0.84.md) - hướng dẫn nâng cấp 0.83 → 0.84.0 (2026-12-26; bản trước; đường nhanh tra cứu một đối số `list`/`map`/`bytes`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.82-bidx-0.83.md`](docs/vi/nang-cap-0.82-bidx-0.83.md) - hướng dẫn nâng cấp 0.82 → 0.83.0 (2026-12-26; bản trước; đường nhanh 4 phương thức `bytes` `index_of`/`count` (mở rộng đường nhanh `bytes`), `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.81-bytes-0.82.md`](docs/vi/nang-cap-0.81-bytes-0.82.md) - hướng dẫn nâng cấp 0.81 → 0.82.0 (2026-12-26; bản trước; đường nhanh vị từ `bytes` một đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.80-parse-0.81.md`](docs/vi/nang-cap-0.80-parse-0.81.md) - hướng dẫn nâng cấp 0.80 → 0.81.0 (2026-12-26; bản trước; đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.79-meta-0.80.md`](docs/vi/nang-cap-0.79-meta-0.80.md) - hướng dẫn nâng cấp 0.79 → 0.80.0 (2026-12-26; bản trước; đường nhanh `str.byte_len`/`str.char_count`/`str.reverse` không đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.78-upper-0.79.md`](docs/vi/nang-cap-0.78-upper-0.79.md) - hướng dẫn nâng cấp 0.78 → 0.79.0 (2026-12-26; bản trước; đường nhanh `str.upper`/`str.lower` không đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.77-trim-0.78.md`](docs/vi/nang-cap-0.77-trim-0.78.md) - hướng dẫn nâng cấp 0.77 → 0.78.0 (2026-12-26; bản trước; đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.76-pred-0.77.md`](docs/vi/nang-cap-0.76-pred-0.77.md) - hướng dẫn nâng cấp 0.76 → 0.77.0 (2026-12-26; bản trước; đường nhanh họ vị từ `str` không đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.75-isascii-0.76.md`](docs/vi/nang-cap-0.75-isascii-0.76.md) - hướng dẫn nâng cấp 0.75 → 0.76.0 (2026-12-26; bản trước; đường nhanh `str.is_ascii()` không đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.74-prefix-0.75.md`](docs/vi/nang-cap-0.74-prefix-0.75.md) - hướng dẫn nâng cấp 0.74 → 0.75.0 (2026-12-26; bản trước; đường nhanh `str.starts_with`/`ends_with` một đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.73-contains-0.74.md`](docs/vi/nang-cap-0.73-contains-0.74.md) - hướng dẫn nâng cấp 0.73 → 0.74.0 (2026-12-26; bản trước; đường nhanh `str.contains(sub)` một đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.72-std-lookup-0.73.md`](docs/vi/nang-cap-0.72-std-lookup-0.73.md) - hướng dẫn nâng cấp 0.72 → 0.73.0 (2026-12-26; bản trước; tra `sig_of(std/*)` O(1) qua `StdId::from_name`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.71-set-add-0.72.md`](docs/vi/nang-cap-0.71-set-add-0.72.md) - hướng dẫn nâng cấp 0.71 → 0.72.0 (2026-12-26; bản trước; đường nhanh `set.add(v)`/`set.remove(v)` một đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.70-push-0.71.md`](docs/vi/nang-cap-0.70-push-0.71.md) - hướng dẫn nâng cấp 0.70 → 0.71.0 (2026-12-26; bản trước; đường nhanh `list.push(v)` một đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.69-pool-0.70.md`](docs/vi/nang-cap-0.69-pool-0.70.md) - hướng dẫn nâng cấp 0.69 → 0.70.0 (2026-12-26; bản trước; pool `Vec` tạm cho `call_hfn_than`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.68-set-0.69.md`](docs/vi/nang-cap-0.68-set-0.69.md) - hướng dẫn nâng cấp 0.68 → 0.69.0 (2026-12-26; bản trước; đường nhanh `set.union/intersect/diff` một đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.67-len-0.68.md`](docs/vi/nang-cap-0.67-len-0.68.md) - hướng dẫn nâng cấp 0.67 → 0.68.0 (2026-12-26; bản trước; đường nhanh `set.has(k)` một đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.66-len-0.67.md`](docs/vi/nang-cap-0.66-len-0.67.md) - hướng dẫn nâng cấp 0.66 → 0.67.0 (2026-12-26; bản trước; đường nhanh `.is_empty()` không đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.65-len-0.66.md`](docs/vi/nang-cap-0.65-len-0.66.md) - hướng dẫn nâng cấp 0.65 → 0.66.0 (2026-12-26; bản trước; `.len()` chuỗi ASCII nhanh, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.64-len-0.65.md`](docs/vi/nang-cap-0.64-len-0.65.md) - hướng dẫn nâng cấp 0.64 → 0.65.0 (2026-12-26; bản trước; đường nhanh `map.get`/`has` một đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.63-len-0.64.md`](docs/vi/nang-cap-0.63-len-0.64.md) - hướng dẫn nâng cấp 0.63 → 0.64.0 (2026-12-26; bản trước; đường nhanh `.len()` không đối số, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.62-len-0.63.md`](docs/vi/nang-cap-0.62-len-0.63.md) - hướng dẫn nâng cấp 0.62 → 0.63.0 (2026-12-26; bản trước; đường nhanh gán ghép `x += rhs` biến đơn, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.61-len-0.62.md`](docs/vi/nang-cap-0.61-len-0.62.md) - hướng dẫn nâng cấp 0.61 → 0.62.0 (2026-12-26; bản trước; đường nhanh literal nguyên thập phân + bỏ cấp phát float không `_`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.60-len-0.61.md`](docs/vi/nang-cap-0.60-len-0.61.md) - hướng dẫn nâng cấp 0.60 → 0.61.0 (2026-12-26; bản trước; ghi trực tiếp ô env `xs[i]=v`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.59-len-0.60.md`](docs/vi/nang-cap-0.59-len-0.60.md) - hướng dẫn nâng cấp 0.59 → 0.60.0 (2026-12-26; bản trước; ước lượng sức chứa O(1) `HExpr::Interp`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.58-len-0.59.md`](docs/vi/nang-cap-0.58-len-0.59.md) - hướng dẫn nâng cấp 0.58 → 0.59.0 (2026-12-26; bản trước; fast path so sánh + `%` int, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.57-len-0.58.md`](docs/vi/nang-cap-0.57-len-0.58.md) - hướng dẫn nâng cấp 0.57 → 0.58.0 (2026-12-26; bản trước; cấp phát sẵn bộ đệm `HExpr::Interp`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.56-len-0.57.md`](docs/vi/nang-cap-0.56-len-0.57.md) - hướng dẫn nâng cấp 0.56 → 0.57.0 (2026-12-26; bản trước; guard `worker_tick` inline + `worker_tick_cham`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.55-len-0.56.md`](docs/vi/nang-cap-0.55-len-0.56.md) - hướng dẫn nâng cấp 0.55 → 0.56.0 (2026-12-26; bản trước; tách `charge` fast path inline + `charge_cham`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.54-len-0.55.md`](docs/vi/nang-cap-0.54-len-0.55.md) - hướng dẫn nâng cấp 0.54 → 0.55.0 (2026-12-26; bản trước; bỏ `charge` khi ngân sách tắt, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.53-len-0.54.md`](docs/vi/nang-cap-0.53-len-0.54.md) - hướng dẫn nâng cấp 0.53 → 0.54.0 (2026-12-26; bản trước; đường nhanh `x = x + rhs`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.52-len-0.53.md`](docs/vi/nang-cap-0.52-len-0.53.md) - hướng dẫn nâng cấp 0.52 → 0.53.0 (2026-12-26; bản trước; kiến trúc & hiệu năng assign-var fast path + inline value-ops, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.51-len-0.52.md`](docs/vi/nang-cap-0.51-len-0.52.md) - hướng dẫn nâng cấp 0.51 → 0.52.0 (2026-12-26; bản trước; kiến trúc & hiệu năng đường nhanh `int op int` trong `HExpr::Bin`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.50-len-0.51.md`](docs/vi/nang-cap-0.50-len-0.51.md) - hướng dẫn nâng cấp 0.50 → 0.51.0 (2026-12-26; bản trước; kiến trúc & hiệu năng đường nhanh `assign_depth`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.49-len-0.50.md`](docs/vi/nang-cap-0.49-len-0.50.md) - hướng dẫn nâng cấp 0.49 → 0.50.0 (2026-12-26; bản trước; kiến trúc & hiệu năng băm FNV bảng ký hiệu nội bộ interpreter, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.48-len-0.49.md`](docs/vi/nang-cap-0.48-len-0.49.md) - hướng dẫn nâng cấp 0.48 → 0.49.0 (2026-12-26; bản trước; kiến trúc & hiệu năng đường nóng interpreter, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.47-len-0.48.md`](docs/vi/nang-cap-0.47-len-0.48.md) - hướng dẫn nâng cấp 0.47 → 0.48.0 (2026-12-26; bản trước; kiến trúc & hiệu năng fast-path ngân sách tắt, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.46-len-0.47.md`](docs/vi/nang-cap-0.46-len-0.47.md) - hướng dẫn nâng cấp 0.46 → 0.47.0 (2026-12-26; bản trước; kiến trúc & hiệu năng băm FNV cho `EnvMap` interpreter, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.45-len-0.46.md`](docs/vi/nang-cap-0.45-len-0.46.md) - hướng dẫn nâng cấp 0.45 → 0.46.0 (2026-12-26; bản trước; kiến trúc & hiệu năng định dạng `Show`/JSON không cấp phát tạm, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.44-len-0.45.md`](docs/vi/nang-cap-0.44-len-0.45.md) - hướng dẫn nâng cấp 0.44 → 0.45.0 (2026-12-26; bản trước; kiến trúc & hiệu năng nội suy `show_into`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.43-len-0.44.md`](docs/vi/nang-cap-0.43-len-0.44.md) - hướng dẫn nâng cấp 0.43 → 0.44.0 (2026-12-26; bản trước; kiến trúc & hiệu năng refactor `stream_pull`, `API-STD 665/35` không đổi; không breaking).
- [`docs/vi/nang-cap-0.42-len-0.43.md`](docs/vi/nang-cap-0.42-len-0.43.md) - hướng dẫn nâng cấp 0.42 → 0.43.0 (2026-12-26; bản trước; `bytes.chunks_exact`/`bytes.rchunks`, `API-STD 665/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.41-len-0.42.md`](docs/vi/nang-cap-0.41-len-0.42.md) - hướng dẫn nâng cấp 0.41 → 0.42.0 (2026-12-26; bản trước; `bytes.chunks`/`bytes.windows`, `API-STD 663/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.40-len-0.41.md`](docs/vi/nang-cap-0.40-len-0.41.md) - hướng dẫn nâng cấp 0.40 → 0.41.0 (2026-12-26; bản trước; `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` nhị phân, `API-STD 661/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.39-len-0.40.md`](docs/vi/nang-cap-0.39-len-0.40.md) - hướng dẫn nâng cấp 0.39 → 0.40.0 (bản trước, 2026-12-26; `bytes.is_empty`/`repeat`/`reverse` nhị phân, `API-STD 657/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.38-len-0.39.md`](docs/vi/nang-cap-0.38-len-0.39.md) - hướng dẫn nâng cấp 0.38 → 0.39.0 (bản trước, 2026-12-25; `bytes.is_ascii_*` lớp phân loại nhị phân, `API-STD 654/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.37-len-0.38.md`](docs/vi/nang-cap-0.37-len-0.38.md) - hướng dẫn nâng cấp 0.37 → 0.38.0 (bản trước, 2026-12-25; `bytes.is_ascii*` nhị phân, `API-STD 648/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.36-len-0.37.md`](docs/vi/nang-cap-0.36-len-0.37.md) - hướng dẫn nâng cấp 0.36 → 0.37.0 (bản trước, 2026-12-25; `bytes.split_terminator` nhị phân, `API-STD 643/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.35-len-0.36.md`](docs/vi/nang-cap-0.35-len-0.36.md) - hướng dẫn nâng cấp 0.35 → 0.36.0 (bản trước, 2026-12-25; `bytes.split_inclusive` nhị phân, `API-STD 642/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.34-len-0.35.md`](docs/vi/nang-cap-0.34-len-0.35.md) - hướng dẫn nâng cấp 0.34 → 0.35.0 (bản trước, 2026-12-25; `bytes.rsplitn` nhị phân, `API-STD 641/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.33-len-0.34.md`](docs/vi/nang-cap-0.33-len-0.34.md) - hướng dẫn nâng cấp 0.33 → 0.34.0 (bản trước, 2026-12-25; `bytes.count_ignore_ascii_case` nhị phân, `API-STD 640/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.32-len-0.33.md`](docs/vi/nang-cap-0.32-len-0.33.md) - hướng dẫn nâng cấp 0.32 → 0.33.0 (bản trước, 2026-12-25; `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` nhị phân, `API-STD 639/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.31-len-0.32.md`](docs/vi/nang-cap-0.31-len-0.32.md) - hướng dẫn nâng cấp 0.31 → 0.32.0 (bản trước, 2026-12-25; `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` nhị phân, `API-STD 637/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.30-len-0.31.md`](docs/vi/nang-cap-0.30-len-0.31.md) - hướng dẫn nâng cấp 0.30 → 0.31.0 (bản trước, 2026-12-25; `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` nhị phân, `API-STD 635/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.29-len-0.30.md`](docs/vi/nang-cap-0.29-len-0.30.md) - hướng dẫn nâng cấp 0.29 → 0.30.0 (bản trước, 2026-12-25; `bytes.splitn`/`bytes.replace_n` nhị phân, `API-STD 632/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.28-len-0.29.md`](docs/vi/nang-cap-0.28-len-0.29.md) - hướng dẫn nâng cấp 0.28 → 0.29.0 (bản trước, 2026-12-25; `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` nhị phân, `API-STD 630/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.27-len-0.28.md`](docs/vi/nang-cap-0.27-len-0.28.md) - hướng dẫn nâng cấp 0.27 → 0.28.0 (bản trước, 2026-12-25; `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` nhị phân, `API-STD 627/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.26-len-0.27.md`](docs/vi/nang-cap-0.26-len-0.27.md) - hướng dẫn nâng cấp 0.26 → 0.27.0 (bản trước, 2026-12-25; `bytes.last_index_of`/`contains`/`count` nhị phân, `API-STD 624/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.25-len-0.26.md`](docs/vi/nang-cap-0.25-len-0.26.md) - hướng dẫn nâng cấp 0.25 → 0.26.0 (bản trước, 2026-12-25; `bytes.trim`/`trim_start`/`trim_end` nhị phân, `API-STD 621/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.24-len-0.25.md`](docs/vi/nang-cap-0.24-len-0.25.md) - hướng dẫn nâng cấp 0.24 → 0.25.0 (bản trước, 2026-12-25; `bytes.rsplit`/`replace_first`/`replace_last` nhị phân, `API-STD 618/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.23-len-0.24.md`](docs/vi/nang-cap-0.23-len-0.24.md) - hướng dẫn nâng cấp 0.23 → 0.24.0 (bản trước, 2026-12-25; `bytes.join`/`split_once`/`rsplit_once` nhị phân, `API-STD 615/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.22-len-0.23.md`](docs/vi/nang-cap-0.22-len-0.23.md) - hướng dẫn nâng cấp 0.22 → 0.23.0 (bản trước, 2026-12-25; `bytes.split`/`bytes.replace` nhị phân, `API-STD 612/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.21-len-0.22.md`](docs/vi/nang-cap-0.21-len-0.22.md) - hướng dẫn nâng cấp 0.21 → 0.22.0 (bản trước, 2026-12-25; `base64.encode_url_str`/`decode_url_str` URL-safe không padding cho `str`, UTF-8 nghiêm ngặt, `API-STD 610/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.20-len-0.21.md`](docs/vi/nang-cap-0.20-len-0.21.md) - hướng dẫn nâng cấp 0.20 → 0.21.0 (bản trước, 2026-12-25; `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` mức 0..=9, `API-STD 608/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.19-len-0.20.md`](docs/vi/nang-cap-0.19-len-0.20.md) - hướng dẫn nâng cấp 0.19 → 0.20.0 (bản trước, 2026-12-25; `compress.deflate_encode`/`deflate_decode` DEFLATE thô RFC 1951, `API-STD 605/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.18-len-0.19.md`](docs/vi/nang-cap-0.18-len-0.19.md) - hướng dẫn nâng cấp 0.18 → 0.19.0 (bản trước, 2026-12-25; `base64.encode_url_bytes`/`decode_url_bytes`, tối ưu mã hoá base64/hex, `API-STD 603/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.17-len-0.18.md`](docs/vi/nang-cap-0.17-len-0.18.md) - hướng dẫn nâng cấp 0.17 → 0.18.0 (bản trước, 2026-12-25; bản tiếng Việt; `http.get_resp_bytes`/`get_resp_bytes_timeout` GET nhị phân status+headers+body, tối ưu giải mã `base64` −76%, `601/35`; additive, không breaking).
- [`docs/vi/nang-cap-0.15-len-0.16.md`](docs/vi/nang-cap-0.15-len-0.16.md) - hướng dẫn nâng cấp 0.15 → 0.16.0 (bản trước, 2026-12-25; `http.get_bytes*` sync+async, `http.parse_multipart` (`filename*`/obs-fold/CTL), tối ưu json/toml/stream, sửa INI, lint `--fix` L003, khoá hằng đóng băng, fuzz/soak; additive, không breaking).
- [`docs/vi/nang-cap-0.14-len-0.15.md`](docs/vi/nang-cap-0.14-len-0.15.md) - hướng dẫn nâng cấp 0.14 → 0.15.0 (bản cũ, 2026-12-21; `select:`, `Error.kind`/`code`, `std/sync` 26 hàm, HTTP SSE/drain, tín hiệu/huỷ, plugin stress, wasm; additive, không breaking).
- [`docs/vi/nang-cap-0.13-len-0.14.md`](docs/vi/nang-cap-0.13-len-0.14.md) - hướng dẫn nâng cấp 0.13 → 0.14.0 (phát hành 2026-12-19; bản tiếng Việt; 7 kiểu thời gian hạng nhất, 63 hàm `std/time`, `v0.14.0: 565/34`, DST gap/fold, tzdb IANA + fallback 33 múi giờ native, method sugar, TOML local date-time; additive, không breaking).
- [`docs/vi/nang-cap-0.12-len-0.13.md`](docs/vi/nang-cap-0.12-len-0.13.md) - lịch sử: hướng dẫn nâng cấp 0.12 → 0.13.0 (phát hành 2026-12-19; `ref[T]`/`weak[T]` thật, `defer`, API-STD 502/34, `vis lint`, JUnit/SARIF/snapshot, REPL/LSP auto-import, plugin ABI v3, cưỡng chế `cap[Env]`/`cap[Term]`, IANA/DST `std/time`, stream adapter lười, derives `Default`/`Ord`/`Hash`, `vis run --profile`).
- [`docs/SPEC.md`](docs/SPEC.md) & [`docs/SPEC-lex.md`](docs/SPEC-lex.md) - đặc tả chuẩn tắc đầy đủ về từ vựng, cú pháp, hệ kiểu, quyền và CLI.
- [`editors/vscode/README.md`](editors/vscode/README.md) - cài đặt và cấu hình extension VS Code.

---

## Biên dịch từ mã nguồn

Nếu bạn muốn build trực tiếp từ kho mã nguồn (cần **Rust `1.100.1`** - repo ghim qua [`rust-toolchain.toml`](rust-toolchain.toml), cài tại <a href="https://rustup.rs" target="_blank" rel="noopener noreferrer">rustup.rs</a>):

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run web/server/static/content/examples/xin-chao.vis
```

Trên Windows, chạy các lệnh `sh` ở mục này trong **Git Bash** hoặc **WSL** (PowerShell không
hiểu `./` script sh trực tiếp).

Đóng gói binary phát hành (không kèm binary test nội bộ):

```sh
./bin/vis-release
```

### Cấu trúc kho & Đóng góp

- `crates/` - 24 crate Rust trong workspace chính (`0.91.0` phát hành 2026-12-30), kiến trúc 5 tầng DAG, 0 `unsafe`.
- `vis-host-wasm/` - workspace độc lập cho runner WASI (`wasm32-wasip1`).
- `bin/` - bộ công cụ phát triển và phát hành (`vis`, `vis-dev`, `vis-release`, `vis-targets`, …).
- `docs/`, `web/server/static/content/examples/`, `test/`, `editors/vscode/` - đặc tả, ví dụ, bộ kiểm thử và extension VS Code.

Trước khi gửi PR, chạy cổng bắt buộc `./vis-dev gate --fast` và đọc [`CONTRIBUTING.md`](CONTRIBUTING.md) cùng [`AGENTS.md`](AGENTS.md). Các khối mã ViScript trong README dùng fence `python title="ViScript"` để GitHub tô màu tạm thời (xem [`infra/linguist/`](infra/linguist/)) và được kiểm tự động bằng `python3 test/readme-examples.py`.

## Giấy phép

Mã nguồn phát hành theo giấy phép kép **MIT OR Apache-2.0**.

Logo, wordmark và tài nguyên thương hiệu trong [`resources/brand/`](resources/brand/) **không** thuộc phạm vi hai giấy phép đó - xem [`TRADEMARKS.md`](TRADEMARKS.md).
