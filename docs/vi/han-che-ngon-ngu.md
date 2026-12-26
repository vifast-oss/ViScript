# Hạn chế ngôn ngữ & cách xử lý

Trang này tổng hợp **những chỗ người mới hay vấp** khi viết ViScript, kèm cách xử lý
hoặc workaround đang được hỗ trợ. Đây là tài liệu thực hành; đặc tả đầy đủ ở
[`SPEC.md`](../SPEC.md), danh sách hàm ở [`thu-vien-chuan.md`](thu-vien-chuan.md).

> Quy ước: mọi khối mã dưới đây là ViScript chạy được (`vis check` xanh), trừ khối có
> ghi rõ là giả mã.

## 1. Không có kiểu hợp `A | B`

ViScript **không** có union type. Viết `let x: int | str` sẽ báo `VS0201` kèm gợi ý.
Cách thay thế:

- Dùng `enum` khi tập giá trị hữu hạn.
- Dùng `dyn Trait` khi các kiểu cùng hành vi.
- Tách hàm nếu chỉ khác kiểu trả về.

```python
enum SoHoacChu:
    So(n: int)
    Chu(s: str)

fn doc(x: SoHoacChu) -> str:
    match x:
        SoHoacChu.So(n): str(n)
        SoHoacChu.Chu(s): s

fn main():
    print(doc(SoHoacChu.So(3)))
    print(doc(SoHoacChu.Chu("ba")))
```

## 2. `T` trong thân hàm generic

Chú thích `let y: T` / `Hop[T]` trong thân generic nay phân giải được (từ `VD-659`).
Lưu ý: `T` vẫn là kiểu **chưa xác định**, nên `let y: T = 1` bị `VS0412` — hãy để suy luận
hoặc dùng kiểu cụ thể.

```python
type Hop[T]:
    v: T

fn giu[T](x: T) -> T:
    let y: T = x
    return y

fn main():
    print(giu(5))
    print(giu("nam"))
```

Hàm generic trả `Hop[T]` rồi đọc trường **hoặc gọi method** nay chạy (`VD-662`/`VD-666`),
kể cả khi kết quả đi qua một hàm generic khác:

```python
type Hop[T]:
    v: T

impl Hop[T]:
    fn lay(self) -> T:
        return self.v

fn idh[T](h: Hop[T]) -> Hop[T]:
    return h

fn main():
    print(idh(Hop(v: 5)).v)
    print(idh(Hop(v: 5)).lay())
```

Bound `T: Trait` đã hỗ trợ từ `ST-810` (kiểm tại điểm gọi, sai ⇒ `VS0412`/`VS0403`);
upcast giá trị cụ thể hoặc `T` có bound sang `dyn Trait` (kể cả qua container/hàm generic) chạy
sạch từ `ST-872` (xem mục 9).

**HOF trong thân generic** (`ST-815`, `be1f29ed`): chú thích tham số closure/hàm được carve
khi phần tử còn là `T` trần (để không chối oan nhiều instantiation hợp lệ), và **không được
kiểm lại** khi `T` thành kiểu cụ thể. Ví dụ `fn f[T](xs: list[T]) -> list[int]: xs.map((x: int) => 1)`
với `f(["a"])` vẫn qua `check` và trả `[1]`; tương tự `Option[T]`/`Result[T,E]`. Hãy để closure
**không chú thích** (suy luận theo `T`) hoặc kiểm kiểu ở điểm gọi. Đây là giới hạn đã chốt
(SO-NO #237 đóng ở `ST-813`: kiểm xét-hết/tại instantiation không khả thi khi `T` là kiểu người
dùng/đệ quy), ghi nhận lại trong đợt audit `ST-871` (`docs/xu-ly-generic.md` §7).

## 3. Chuỗi `"..."` có nội suy `{expr}` — JSON inline dễ lỗi

`"{\"a\":1}"` báo `VS0412` vì `:` trong JSON bị hiểu là `{expr:spec}` và heuristic `ST-784`
coi spec **toàn chữ số** trên **literal chuỗi** là JSON (`{42:1}` thì chạy được từ `ST-819`).
Gợi ý của chẩn đoán nêu hai cách đúng:

```python
fn main():
    print("{{\"a\":1}}")
    print(r"""{"a":1}""")
```

Gợi ý: dùng chuỗi thô `r"""..."""` cho JSON/đường dẫn Windows; dùng `{{`/`}}` khi cần
in ngoặc nhọn trong chuỗi có nội suy.

## 4. `path(x)` — chuyển đổi tường minh (từ `v0.12.0`)

Từ `v0.12.0` (`ST-1292`/`VD-950`), `path(str) -> path` là chuyển đổi tường minh theo thiết kế
§3.5, bổ sung cho literal `p"..."`:

- `path("a/b")` hoặc `path(bien)` nhận `str` và trả `path`; tương đương `p"..."` (kể cả
  `p"…{expr}…"` có nội suy — vẫn là `path`).
- Không có chuyển ngầm `str → path` (kể cả tham số mặc định); sai kiểu báo `VS0412`, sai số đối
  số báo `VS0401`.
- `path` là tên dựng sẵn, dùng được như giá trị (ví dụ `xs.map(path)`); `use std/path` vẫn dùng
  `path.join`, `path.basename`, ... bình thường.
- Từ `ST-1297`/`VD-952`, các **đối số đường dẫn** của `std/path` và `std/fs` nhận
  `PathLike = str | path`: truyền `path(...)`/`p"..."` hoặc `str` đều được; các đối số không
  phải đường dẫn (đuôi/tên/stem, mẫu `fs.glob`, tiền tố `fs.temp_*`, nội dung ghi) vẫn phải
  `str`; `path.join_all` nhận `list[str | path]` (`ST-1304`). Sai kiểu (như `int`, `bool`, hoặc `path`
  lọt vào tham số `str` thường) báo `VS0412`.
- Từ `ST-1302`/`VD-952`, `csv.stream` và `json.decode_lines_stream` cũng nhận `PathLike` cho đối
  số đường dẫn (cùng quy tắc với `fs.read_lines_stream`).
- Từ `ST-1306`/`VD-953`, `sqlite.open` và `sqlite.open_with` cũng nhận `PathLike` cho đối số
  đường dẫn (nhận `str` hoặc `path`; sai kiểu ⇒ `VS0412`; chuỗi `":memory:"` vẫn dùng như trước).
- Từ `ST-1309`/`VD-954`, `cwd` của `proc.run_with` và `proc.run_with_out` cũng nhận `PathLike`
  (`str` hoặc `path`; `cwd=""` vẫn là không chỉ định; sai kiểu ⇒ `VS0412`).
- Từ `ST-1319`/`VD-960`, `cmd` (đối số đầu) của `proc.run`/`run_with`/`run_out`/`run_with_out`/
  `spawn`/`spawn_with` cũng nhận `PathLike` (`str` hoặc `path`; sai kiểu ⇒ `VS0412`).
- Từ `ST-1300`/`VD-952`, giá trị `path` gọi được method sugar của `std/path`: `p.basename()`,
  `p.dirname()`, `p.ext()`, `p.stem()`, `p.normalize()`, `p.is_absolute()`, `p.is_relative()`,
  `p.join("b")`, `p.relative(p"a/b")`, `p.strip_prefix("a")`, `p.with_extension("md")`,
  `p.with_file_name("x")`, `p.with_stem("y")`, `p.ancestors()`, `p.components()`. Đây là cùng
  ngữ nghĩa `path.<tên>(p, ...)` (đối số phụ vẫn kiểm `str | path`); `p.show()` vẫn trả chuỗi
  đường dẫn, còn `s.normalize()` trên `str` giữ nguyên như cũ.

```python
use std/path

fn main():
    let s = "a/b"
    print(path(s))
    print(path("a/b"))
    print(path.join("a", "b"))
    print(path.join(path("a"), "b"))
    print(path.basename(p"a/b"))
    let p = p"a/b.txt"
    print(p.basename())
    print(p.with_extension("md"))
```

## 5. Số học: `%`, `//`, tràn, float

- `%` theo dấu **số chia**: `-7 % 2 == 1`, `7 % -2 == -1`.
- `//` làm tròn **xuống**: `-7 // 2 == -4`.
- Tràn `int` lúc chạy là trap `VS0507`; literal tràn là lỗi biên dịch `VS0104`.
- `float` không có `Eq`; `NaN == NaN` là `false`. So sánh số thực nên dùng sai số.

```python
use std/math

fn main():
    print(-7 % 2)
    print(-7 // 2)
    let a = 0.1 + 0.2
    let b = 0.3
    print(math.abs(a - b) < 0.000001)
```

## 6. Khoá `map` không nhận `dyn`

`map[dyn Trait, V]` bị chối tại annotation vì khoá phải so sánh/băm được theo cấu trúc.
Dùng khoá cụ thể (`str`, `int`, bản ghi không chứa `fn/chan/task/cap/dyn/stream`) hoặc
gán một id ổn định.

```python
fn main():
    let diem: map[str, int] = {"an": 8, "binh": 9}
    print(diem["an"])
```

## 7. `if let` với bind trần

`if let v = x` (pattern bất khả bác) được chấp nhận nhưng phát **cảnh báo `VS0418`** (exit 0);
với `Option`/`Result` phải dùng pattern thật (`Some(v)`, `Ok(v)`, ...) — pattern đó không cảnh báo.
Khi chỉ cần đổi tên hoặc luôn khớp, dùng `let`.

```python
fn main():
    let x = 5
    if let v = x:
        print(v)

    let co: int? = Some(7)
    if let Some(n) = co:
        print(n)
```

## 8. `ref`/`weak`/`defer`, `Future`, `datetime`, derives, stream, profiler — trạng thái `v0.13.0` và non-goal

| Hạng mục | Trạng thái `v0.12.0` (lịch sử) | Trạng thái `v0.13.0` / non-goal (`VD-1006`) |
|---|---|---|
| `ref[T]`, `weak[T]` | Chưa có; kiểu `ref[T]`/`weak[T]` ⇒ `VS0303`; `ref(expr)` **hạ như chính `expr`** (identity, không có ô nhớ) | **Đã có trong `v0.13.0`** (`ST-1369/ADR-035`): ô nhớ heap thật `Value::Ref`/`Value::Weak`, `ref(expr)` tạo ô nhớ mới (**phá vỡ tương thích** với identity cũ), `ref[T]` có `get()/set(v)/replace(v)/weak()/is_alive()`, `weak[T]` có `upgrade() -> ref[T]?`/`is_alive()`, so sánh theo danh tính ô nhớ, `Show` in `<ref>`/`<weak>`, mượn xung đột ⇒ trap `VS0501` (`t0626`, không panic), `ref`/`weak` không `Sendable` ⇒ `VS0508`. **Giới hạn:** từ `ST-1425` `CycleTracker` đã thu vòng `ref`/`Env`/`Chan` tự động; `weak` vẫn là cách phá vòng tất định; `ref`/`weak` không `Sendable`; chưa có `std/sync` |
| `defer` | Chưa có | **Đã có trong `v0.13.0`** (`ST-1370/ADR-035`): từ khoá mềm đầu câu lệnh `defer <expr>` (chỗ khác vẫn là định danh), snapshot giá trị biến lúc gặp, chạy **LIFO** khi rời phạm vi lexical trên khối/`return`/`break`/`continue`/`?` (`Err`/`None`), parity interp ↔ VM ↔ frame; `return`/`break`/`continue`/`?` trong biểu thức `defer` bị từ chối tĩnh **`VS0412`**; `fmt`/`check`/`run` hỗ trợ. **Cập nhật `ST-1416` (0.15):** trap/`panic` chạy `defer` LIFO xuyên khối/hàm (trap gốc thắng, defer lỗi vẫn chạy tiếp defer còn lại; thoát thường thì defer trap đầu tiên thắng); `Pending` là treo nên không chạy defer; huỷ tác vụ ở frame purge sâu chưa gỡ defer. **Giới hạn:** chỉ một biểu thức, không có khối `defer { ... }` |
| `Future[T]`, `Iterator[T]` | Chưa có; chỉ có `async`/`Task[T]`/`await`, `stream[T]` (8 phương thức), `for` | **Đã có một phần trong `v0.13.0`** (`ST-1386/ADR-036`): `stream[T]` có **22** phương thức (8 gốc + 12 adapter/tiêu thụ `flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip`, `fold`, `any`, `all`, `find`, `last`, `nth` + `try_collect`/`try_for_each` cho `stream[Result[T,E]]` từ `ST-1415`). **Non-goal trong `v0.13.0`:** `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`Iterable`, `.lazy()`, `for await`; **giới hạn:** `flat_map` nhận callback trả `list[U]` hoặc `stream[U]` (bung lười từng phần tử, `ST-1423`); `try_*` chỉ bắt `Err` phần tử; `zip` không kéo thừa phía dài khi ước lượng được độ dài (`ST-1409`), còn 1 phần tử khi nguồn không ước lượng được |
| `datetime`, `instant` | Chưa có kiểu; `std/time` dùng epoch `int` ms UTC (`now_ms`, `format_utc`, `parse_utc`) | **Đã có một phần trong `v0.13.0`** (`ST-1375`, `ST-1385/ADR-037`): `std/time` thêm 6 hàm RFC 3339/số học (`parse_rfc3339`, `format_rfc3339`, `format_rfc3339_offset`, `add_ms`, `start_of_day`, `now_rfc3339`) và **2 hàm IANA/DST** `time.zone_offset(ms, tz) -> Result[int, Error]` (offset phút; `Asia/Tokyo` 540, `America/New_York` -300/-240, `UTC`/`utc`=0) / `time.format_rfc3339_zone(ms, tz) -> Result[str, Error]` (`YYYY-MM-DDTHH:MM:SS.mmm±HH:MM`, UTC `+00:00`); đọc TZif v1–v4 từ `/usr/share/zoneinfo` hoặc `VIS_TZDIR`/`TZDIR` tuyệt đối, chặn traversal/symlink/>1 MiB, cache nhỏ, thiếu tzdb/Windows/WASI ⇒ `Err`; `std/toml` offset date-time RFC 3339. **Non-goal trong `v0.13.0`:** kiểu hạng nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime`; TOML local date/time/local date-time; parser TZif chỉ subset (footer POSIX cơ bản) |
| Derives `Default` / `Ord` / `Hash` | Chưa có (chỉ `Eq`/`Show`/`Json`) | **Đã có trong `v0.13.0`** (`ST-1388/ADR-038`): `type`/`enum` concrete + generic nhận `Default`/`Ord`/`Hash`; `T.default()`/`T.default[int]()` (primitive/container/Option/Result/record/enum lồng nhau; enum chọn biến thể đầu tiên dựng được); `Ord` sinh `cmp(self, other) -> int` (-1/0/1 lexicographic theo thứ tự trường/variant); `Hash` sinh `hash(self) -> int` FNV-1a 64-bit trả int 63-bit không âm, set/map không phụ thuộc thứ tự chèn; thêm `x.cmp(y)`/`x.hash()`, bound `[T: Ord]`/`[T: Hash]`, impl người dùng ưu tiên. **Giới hạn:** `float`/`fn`/không so-băm được ⇒ `VS0403` (`t0628`/`t0629`), `Default` lỗi `t0630`/`t0631`; chưa có `#[default]`; generic lồng chưa dò sâu |
| `vis run --profile <tệp>` | Chưa có | **Đã có subset trong `v0.13.0`** (`ST-1390/ADR-040`): JSON một dòng sau runtime (`schema_version`, `engine`, `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions[{name,calls}]` sắp byte tên; lambda `<lambda>`); không đi `--dry`/`--dump-bytecode`/`--dump-deps`; lặp/rỗng/thiếu ⇒ exit 2; lỗi trước runtime không ghi; lỗi ghi ⇒ stderr + exit 2; không đổi stdout/stderr/exit. Từ `ST-1398`: đếm đủ worker và entry async (`async fn main`); debugger DAP/coverage lcov chưa có |
| `select` tổng quát | Chỉ có `chan.recv_timeout`/`send_timeout`, `select_recv*`/`select_send*` | **Đã có một phần trong `v0.15.0`** (`ST-1441`/`ST-1442`, `ADR-045`): cú pháp `select:` cho nhiều kênh `Chan[T]` khác kiểu (`recv`/`send`), `await` trên `Task[T]`, `timeout`, `else`, `guard`; deadlock `VS0505`, huỷ dọn sạch; **non-goal hiện tại:** nhánh `Future` lười trong `select` |
| `async` trait method | **Đã có** từ `ST-845`/`v0.6.0` (`async trait` + `spawn d.m()`) | Giữ nguyên; `Future`/`for await` là non-goal trong `v0.13.0` |

Kế hoạch `v0.13.0` (lịch sử; feature-complete hướng `1.0.0`, phá vỡ tương thích có kiểm soát, đã phát hành `v0.13.0` ngày 2026-12-19; không tag `1.0.0`): [`agent/KE-HOACH-0.13.0.md`](../../agent/KE-HOACH-0.13.0.md) (`VD-1006`); lịch sử `v0.12.0`: [`agent/KE-HOACH-0.12.0.md`](../../agent/KE-HOACH-0.12.0.md) (`VD-950`).

## 9. `T` → `dyn Trait`

Upcast ngầm **chạy sạch** (`ST-872`) cho: (a) giá trị kiểu **cụ thể** có `impl Trait`; (b) tham
số kiểu `T` có **bound** `[T: Trait]` (hoặc `T: Sub` kế thừa `Trait`); (c) đi qua container
`list`/`set`/`map`/`Option`/`Result`/tuple và tham số/return của hàm generic (kể cả `T:
Show` → `dyn Show`). Riêng `T` **không có bound** ép sang `dyn Trait` vẫn bị `VS0412` vì không
chứng minh được `impl` — thêm bound hoặc dùng `dyn` tại điểm gọi.

```python
trait Hien:
    fn hien(self) -> str

type Diem:
    x: int

impl Hien for Diem:
    fn hien(self) -> str: "Diem(" + str(self.x) + ")"

fn boc[T: Hien](x: T) -> dyn Hien:
    x

fn main():
    let d: dyn Hien = Diem(x: 3)
    print(d.hien())
    print(boc(Diem(x: 4)).hien())
    let ds: list[dyn Hien] = [Diem(x: 1), Diem(x: 2)]
    for x in ds:
        print(x.hien())
```

## 10. Nối chuỗi trong vòng lặp

`s = s + x` trong vòng lặp có thể tạo chuỗi mới mỗi lần ⇒ **O(n²)** với đầu ra lớn. VM đã có
fast-op nối tại chỗ cho đúng dạng `s = s + t` (t là biến), nhưng **engine thông dịch** và các
dạng khác (đích khác vế trái, nối qua hàm) vẫn chậm. Cách portable là gom vào `list[str]` rồi
`join` một lần (O(n)):

```python
fn main():
    let tu = ["vi", "script", "rat", "muot"]
    var phan: list[str] = []
    for w in tu:
        phan = phan.push(w.upper())
    print(phan.join("-"))
```

Với báo cáo nhiều dòng, gom từng dòng vào list rồi `fs.write` một lần cũng tránh mở/ghi tệp
lặp lại.

## 11. Đọc chẩn đoán

- `vis check file.vis` in TAP; `vis run file.vis` in lỗi kèm mã `VSxxxx`.
- `--lang vi|en|ja|zh|ko` đổi **câu chẩn đoán** của `check`/`run`/`repl`/`bundle`/`doc` cho 45 mẫu `MsgId` cấu trúc
  và **631 mẫu catalog Tier-1** (`MsgId::Catalog`, ST-1242), `vis doc --std --lang` sinh tài liệu 5 ngữ,
  `vis lsp` theo locale khởi tạo, và `cause`/`fix` khi `check --json --with-help`;
  `vis fmt` đã mang `MsgId`/`args` của chẩn đoán parser và dịch chi tiết qua catalog 5 ngữ (`ST-1294`); chẩn đoán từ vựng chưa có mẫu dùng câu ngắn sổ mã theo ngôn ngữ; tiêu đề gợi ý sửa/quick-fix (`ST-1254`) và nhãn hover/codeLens LSP (`ST-1261`) cũng theo ngôn ngữ; mặc định `vi` byte-identical. Thứ tự: `--lang` > `VIS_LANG` > `[diagnostics] lang` trong `vis.toml` > `vi` (`ST-825`).
- `vis explain VS0412` giải thích mã; `vis explain VS0412 --lang en|ja|zh|ko|all` đổi ngôn ngữ.
- **Trap runtime** (`VS05xx`): các điểm phát Tier-1 đã có mẫu 5 ngữ (`Trap::mau`/`trap_mau`, ST-1242; audit raw-string Tier-1 = 0). Chẩn đoán ngoài catalog hoặc thiếu tham số: ở ngôn ngữ khác `vi` in câu ngắn của mã theo ngôn ngữ (mất chi tiết), còn `vi` giữ nguyên câu gốc (fallback im lặng, `VD-858`);
  xem [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md).

## 12. Hạn chế công cụ/runtime đã biết (`v0.52.0` hiện hành)

- **REPL**: trạng thái cấp tệp (kể cả đột biến trong `if`/`for`/biểu thức/gọi hàm) được giữ qua
  lượt (`ST-839`, `ST-879`, hồi quy `ST-1372`); `fn main` chỉ là hàm thường, không tự chạy mỗi
  lượt; `use`/`from … use` sống qua lượt (`ST-1399`); chẩn đoán cú pháp/kiểu/runtime đều có
  `tệp:dòng:cột` thật (`-` cho văn bản REPL, xem [cli.md](cli.md) §6).
- **LSP quick-fix `VS0402`**: từ `ST-835`/`v0.5.1` chạy trên **CST** nên xử lý được arm nhiều dòng,
  comment/guard chứa `:`, record pattern, thụt lề 2 dấu cách và CRLF (`ST-829`, `VD-859`).
- **CSPRNG trên Windows**: đã hỗ trợ từ `ST-873`/`VD-897` bằng `ring::rand::SystemRandom` (feature
  `windows-csprng`); chỉ WASI/không bật feature còn trap `VS0604`.
- **`visup update [<spec>]`**: idempotent, nhận tên kênh/phiên bản; gọi trần dùng toolchain mặc định
  và không còn lỗi 404 trần (vá ở `ST-880c`/`VD-908`).
- **WASI**: `vis-targets --wasm` xanh với sem **390/390**, suite **30/30**, conformance **404×2**
  (`bin/vis-targets`); WASI runtime chưa được đo trên Windows.
- **Chẩn đoán đa ngữ**: sổ 59 mã × 5 ngữ và `long_help` 59 mã × 5 ngữ; `MsgId` 45 mẫu cấu trúc + catalog 631 mẫu Tier-1 (ST-1242); phần ngoài catalog/thiếu tham số ở non-Vi dùng câu ngắn sổ mã, `vi` giữ câu gốc (`VD-858`).
- **Trạng thái `v0.13.0`** (`VD-1006`/`VD-1008`): bản feature-complete theo nghĩa `1.0.0` nhưng **chỉ tag `v0.13.0`** (phát hành 2026-12-19), phá vỡ tương thích có kiểm soát, không `vis migrate`, không tag `1.0.0`. Đã phát hành: `ref[T]`/`weak[T]` thật, `defer`, `std/text`, `std/compress`, `std/coll`, `std/testing`, `std/shell`, `time` RFC 3339 + IANA/DST (`time.zone_offset`/`time.format_rfc3339_zone`), adapter lười `stream[T]` (20 phương thức), derives `Default`/`Ord`/`Hash`, `vis run --profile <tệp>`, `net` UDP/DNS, `crypto.blake3*`, `toml` offset date-time (`API-STD = 502/34`, mô hình lỗi `502 = 216 Result + 64 Option + 222 không kênh`), `vis lint`, `vis check --format`, `vis test` JUnit + snapshot `.snap`, REPL giữ trạng thái/`:load`/`await`, LSP auto-import, plugin ABI v3 (`ST-1384`: `VIS_PLUGIN_ABI_V3 = 3` nhận v1/v2, manifest v3 `timeout_ms`/`memory_max`/`fuel`), cưỡng chế `cap[Env]`/`cap[Term]` (`ST-1387`: thiếu quyền ⇒ trap `VS0604`) (xem [`nang-cap-0.12-len-0.13.md`](nang-cap-0.12-len-0.13.md)). Các hạng mục còn lại là **non-goal trong `v0.13.0`:** `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, `select {}`/`std/sync`, kiểu hạng nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` và TOML local date/time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`, ViShell job control, debugger DAP/coverage lcov; soak 24h/fuzz 8h chưa chạy trên bản này. Giới hạn của plugin ABI v3: `fuel` chưa cưỡng chế runtime, `memory_max` chỉ kiểm tĩnh trên wasm, bytes streaming chưa làm, WASI vẫn chỉ trao `cap[Dir]`; `time` chưa có kiểu hạng nhất `datetime`/`instant`/`timezone`; `stream[T]` chưa có `Iterator[T]`/`for await`/`.lazy()`. Không tuyên bố hoàn tất đóng băng dài hạn hay tag `1.0.0`.

Xem thêm: [`getting-started.md`](guide/getting-started.md), [`cli.md`](cli.md),
[`phuong-thuc-loi.md`](phuong-thuc-loi.md).
