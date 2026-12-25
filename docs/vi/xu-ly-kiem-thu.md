<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kiểm thử trong ViScript

## Mục tiêu

Tài liệu này trình bày mô hình kiểm thử của ViScript ở mức thực hành, nhằm giúp người dùng viết ca kiểm thử có thể lặp lại, đọc được kết quả một cách nhất quán và tích hợp kiểm thử vào quy trình phát triển. Trọng tâm của tài liệu là cơ chế `vis test`, quy ước fixture và các tham số điều khiển việc thực thi.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.39.0 (gồm `vis test` JUnit XML, snapshot `.snap`, `--update-snapshots`, module `std/testing`, `vis lint`/SARIF). Nội
dung bao gồm kiểm thử bằng hàm `test fn`, kiểm thử bằng fixture đầu ra, cách chạy và diễn giải kết quả, cùng
các lưu ý khi đưa kiểm thử vào CI. Tài liệu không mô tả chi tiết cấu trúc dự án tổng quát; phần đó được trình
bày trong [Xử lý dự án](xu-ly-du-an.md).

## Mô hình kiểm thử trong ViScript

ViScript hỗ trợ hai hình thức kiểm thử bổ trợ cho nhau:

- **Kiểm thử đơn vị trong tệp nguồn**: khai báo bằng `test fn`, dùng `assert` (builtin, sai ⇒ trap `VS0501`)
  hoặc từ `v0.13.0` `use std/testing` với `testing.assert_eq/assert_ne/assert_true/
  assert_false/assert_ok/assert_err` trả `Result[(), Error]` (không panic/trap; dùng `?`/`match` nếu cần báo
  lỗi mềm).
- **Kiểm thử theo fixture**: đặt một chương trình `.vis` cạnh tệp kỳ vọng `.out`/`.snap`/`.err`/`.trap`/
  `.out_prefix`, sau đó so sánh kết quả thực thi với kỳ vọng.

Lệnh `vis test` thực thi cả hai loại ca này và mặc định xuất báo cáo theo định dạng TAP phiên bản 13. Đường chạy mặc định là máy ảo (VM); có thể chọn bộ thông dịch HIR bằng `--interp` để đối chiếu hành vi.

### 1. Kiểm thử bằng `test fn` và `assert`

`test fn <tên>():` định nghĩa một ca kiểm thử độc lập trong tệp nguồn. Bên trong thân hàm, `assert <điều_kiện>` hoặc `assert <điều_kiện>, "<thông điệp>"` được dùng để kiểm tra bất biến. Khi điều kiện sai, trình chạy phát sinh lỗi `VS0501`.

Tệp có đồng thời `fn main` và `test fn` vẫn hợp lệ: `vis test` chạy các `test fn` mà không trùng `VS0302`
(`vis run` chỉ chạy `main`). Dù vậy, tách kiểm thử sang tệp riêng vẫn là thói quen gọn gàng.

```python
test fn cong_dung():
    assert 1 + 1 == 2

test fn chuoi_dung():
    let s = "ViScript"
    assert s.len() == 8
    assert s.starts_with("Vi")
```

### 2. Fixture setup/teardown: `before_each()` / `after_each()`

Từ `ST-1402`, trong một tệp có `test fn`, bạn có thể khai báo hàm thường cấp tệp tên đúng
`before_each()` và/hoặc `after_each()` (không `async`, gọi không đối số). Mỗi `test fn` được chạy
trong tiến trình riêng theo thứ tự `before_each()` → thân test → `after_each()`; trạng thái dùng
chung qua biến cấp tệp `var` hoặc `let`:

```python
var state = 0

fn before_each():
    state = state + 1

fn after_each():
    assert state == 2

test fn mot():
    assert state == 1
    state = 2
```

- Chỉ áp dụng cho `test fn` trong tệp khai hook; tệp fixture không có `test fn` giữ nguyên hành vi.
- `--filter`/`--list` không chạy hook của ca bị loại hoặc chỉ liệt kê; hook chạy lại mỗi lần `--repeat`.
- Hook lỗi (trap) làm ca `not ok`; `--timeout` bao gồm cả setup + test + teardown.
- Từ `ST-1426`, `after_each()` được sinh dạng `defer after_each()`: vẫn chạy khi thân test trap/`panic`
  (trap gốc thắng nên ca vẫn đỏ); trap trong `before_each` (setup thất bại) vẫn bỏ qua `after_each`.
- **Giới hạn:** chưa có `before_all`/`after_all`. Không khai hook nào ⇒ đầu ra/hành vi giữ nguyên byte-identical.

### 2. Kiểm thử bằng fixture `.out` và `.err`

Fixture là một cặp (hoặc một nhóm) tệp cùng tên gốc:

- `<tên>.vis` (hoặc `.vish`) là chương trình cần chạy.
- `<tên>.out` chứa đầu ra chuẩn kỳ vọng. Kết quả được so khớp **theo byte** (bỏ dòng SPDX đầu của `.out`);
  khác biệt nhỏ như thiếu ký tự xuống dòng cuối tệp cũng làm ca thất bại.
- `<tên>.snap` (`ST-1383`, từ `v0.13.0`) là **snapshot stdout thô**: so **byte-chính-xác** toàn bộ stdout,
  **không** bỏ dòng SPDX đầu, kể cả newline cuối; khi cả `.snap` lẫn `.out` tồn tại thì `.snap` được ưu tiên.
  `.err`/`.trap`/`.out_prefix` giữ hành vi cũ và không dùng `.snap`.
- `<tên>.err` dùng cho ca kỳ vọng chương trình thất bại với một mã lỗi xác định (ví dụ `VS0501`). Với ca
  `.err`, đầu ra chuẩn không phải là tiêu chí khớp.

Chương trình trong thư mục fixture chạy như chương trình ViScript thông thường (có thể có `fn main` hoặc câu lệnh cấp tệp).

Ví dụ fixture thành công:

```python
print("xin chào")
```

```text
# test/sem/chao.out
xin chào
```

Ví dụ fixture kỳ vọng lỗi:

```python
assert 1 == 2
```

```text
# test/sem/loi.err
VS0501
```

## Viết test/fixture/chạy test

### 1. Quy ước tổ chức fixture

Theo quy ước mặc định, `vis test` tìm các ca trong `test/sem` (từ thư mục làm việc hiện tại trở lên). Mỗi fixture nên có tên gốc rõ nghĩa, phản ánh hành vi cần kiểm chứng. Khi một ca có `.err`, ca đó được coi là đạt khi chương trình kết thúc với mã lỗi phù hợp.

Một cấu trúc tối thiểu có thể như sau:

```text
duan/
├── test/sem/
│   ├── chao.vis        # print("xin chào")
│   ├── chao.out        # xin chào\n
│   ├── loi.vis         # assert 1 == 2
│   ├── loi.err         # VS0501
│   └── tinh.vis        # chứa các test fn
```

### 2. Chạy kiểm thử và chọn tập ca

```bash
vis test                  # chạy các ca mặc định (VM), xuất TAP 13
vis test --interp         # chạy bằng bộ thông dịch HIR để đối chiếu
vis test --list           # liệt kê các ca sẽ chạy, không thực thi
vis test --filter cong    # chọn ca theo tên test/đường dẫn (không phân biệt hoa/thường, nhiều từ AND)
vis test --fail-fast      # dừng sau ca thất bại đầu tiên
vis test --timeout 5000   # giới hạn thời gian mỗi ca (mili giây)
```

Các tham số chọn lọc được áp dụng trước khi thực thi, do đó ca bị loại không phát sinh tác dụng phụ. `--filter` so khớp không phân biệt hoa/thường; nhiều từ cách nhau bởi khoảng trắng là AND, mỗi từ khớp tên `test fn` hoặc đường dẫn hiển thị.

### 3. Đọc kết quả

Đầu ra TAP có dạng:

- dòng kế hoạch `1..N`;
- `ok i - tên` cho ca đạt;
- `not ok i - tên` cho ca thất bại, kèm dòng chú thích dạng `# tệp:dòng:cột: mã lỗi`.

Quy ước mã thoát của `vis test`:

- `0`: tất cả ca được chọn đều đạt.
- `1`: có ít nhất một ca thất bại.
- `2`: cách dùng không hợp lệ hoặc không tìm thấy thư mục `test/sem`.

Trường hợp bộ lọc không khớp ca nào là một trường hợp đặc biệt: kết quả là `1..0` và mã thoát là `0`. Vì vậy, khi chạy trong CI, cần quan sát cả số lượng ca được thực thi, không chỉ mã thoát.

### 4. Lặp, xáo trộn, chia mảnh và song song hóa

Các tham số sau hỗ trợ khảo sát độ ổn định và rút ngắn thời gian chạy:

```bash
vis test --repeat 3                  # lặp mỗi ca đã chọn N lần
vis test --shuffle --seed 20261212   # xáo thứ tự ca với hạt giống tái lập được
vis test --shard 1/4                 # chia tập ca thành 4 phần, chạy phần 1
vis test --jobs 4                    # chạy song song 4 đơn vị
vis test --slowest 10                # in 10 ca chậm nhất ra stderr
vis test --json                      # xuất một dòng JSON cho công cụ tự động
vis test --reporter junit            # xuất JUnit XML (một testsuite) cho CI
vis test --junit                     # bí danh của --reporter junit
vis test --junit-out kq.xml          # ghi JUnit XML ra tệp (stdout vẫn theo reporter/TAP)
vis test --update-snapshots          # cập nhật/ghi đè .snap (bí danh --snapshot-update)
```

Lưu ý về ngữ nghĩa tổ hợp:

- `--seed` chỉ có ý nghĩa khi đi cùng `--shuffle`; nếu dùng riêng, lệnh kết thúc với mã thoát `2`.
- `--repeat N` tạo `N` lần chạy cho mỗi ca đã chọn; tên ca lặp có dạng `<tên> [k/N]`.
- `--shard <I>/<N>` chia tập ca sau bước lọc và (nếu có) xáo trộn; các phần là rời nhau và hợp lại cho đúng tập đã chọn.
- `--jobs N` chạy song song nhưng vẫn báo cáo theo thứ tự ca gốc.
- `--slowest N` in thống kê thời gian ra `stderr` sau báo cáo chính, không làm thay đổi `stdout`.
- `--list` liệt kê ca theo tập đã chọn (và theo thứ tự đã xáo nếu có), nhưng không thực thi.
- `--reporter tap|json|junit` chọn định dạng stdout (mặc định `tap`); `--reporter junit`/`--junit` in JUnit XML một `<testsuite name="viscript" tests="N" failures="F" errors="0" skipped="0" time="…">`, mỗi ca một `<testcase name="…" time="…">` (giây, 3 chữ số lẻ), ca đỏ có `<failure message="…">…</failure>`; `--junit-out <tệp>` ghi XML ra tệp độc lập stdout (không đi với `--list`; `--junit`/`--reporter junit` không đi với `--json`, exit 2).
- `--update-snapshots` (bí danh `--snapshot-update`) ghi đè `.snap` đã có bằng stdout thô khi exit khớp, hoặc
  tạo `.snap` mới cho fixture chưa có `.out/.snap/.err/.trap/.out_prefix`; ghi nguyên tử, từ chối symlink/
  đích ngoài gốc test, báo `# snapshots: đã ghi N tệp .snap` ra stderr; **không đi với `--list` hoặc
  `--jobs > 1`** (exit 2); fixture chỉ có `.out` không tự chuyển sang `.snap`. Lệch `.snap` ⇒ ca đỏ kèm gợi ý
  dùng `--update-snapshots`. **Giới hạn:** stdout được đọc dạng UTF-8 lossy nên byte không hợp lệ có thể bị
  thay — không dùng `.snap` để khoá output nhị phân thô.

## Kiểm thử tích hợp và CI

### 1. Cổng kiểm tra tối thiểu

Một chuỗi kiểm tra cơ bản trước khi hợp nhất thay đổi có thể gồm:

```bash
set -e
vis fmt --check .
vis check src/*.vis
vis test --shard 1/4 --jobs 2
```

Chuỗi lệnh trên kiểm tra định dạng, kiểm tra tĩnh và thực thi kiểm thử. Trong CI, có thể chia `--shard` thành nhiều công việc song song để giảm thời gian chờ.

### 2. Đối chiếu hai engine thực thi

`vis run` mặc định dùng VM; bộ thông dịch HIR là đường tham chiếu để đối chiếu. Khi cần kiểm tra tính tương đương hành vi giữa hai đường thực thi trên cùng tập fixture, có thể chạy riêng từng chế độ:

```bash
vis test --interp
vis test
```

Nên so sánh kết quả của hai lần chạy độc lập, thay vì trộn các tùy chọn theo cách làm thay đổi ngữ nghĩa so sánh.

### 3. Kiểm tra tương đương trên toàn bộ fixture ngữ nghĩa

Kho mã nguồn cung cấp công cụ `bin/vis-parity-sem` để chạy cùng một fixture trên cả hai engine và so sánh kết quả. Công cụ này hữu ích khi thay đổi trình biên dịch, bộ sinh mã hoặc runtime, nhưng không nằm trong cổng kiểm tra nhanh vì chi phí thực thi cao.

```bash
cargo build -p vis-cli
./bin/vis-parity-sem --jobs 8
./bin/vis-parity-sem --with-conformance --jobs 8
```

Nguyên tắc so khớp của công cụ:

- với ca `.out`: so khớp mã thoát và toàn bộ `stdout` theo byte;
- với ca `.err`: so khớp mã thoát và mã lỗi `VSxxxx` cuối cùng;
- nếu có khác biệt, công cụ in ca lệch và kết thúc với mã thoát `1`;
- nếu không có ca nào khớp bộ lọc, công cụ kết thúc với mã thoát `2` để tránh kết luận "đạt" rỗng.

## Trường hợp biên/giới hạn

- **`fn main` cùng `test fn`**: tệp chứa cả hai vẫn chạy test bình thường qua `vis test` (không còn `VS0302`); `vis run` chỉ chạy `main`.
- **Không tìm thấy `test/sem`**: lệnh trả mã thoát `2`. Đây là lỗi thiết lập môi trường kiểm thử, không phải kết quả "không có ca thất bại".
- **Bộ lọc rỗng**: nếu `--filter` không khớp ca nào, TAP báo `1..0` và mã thoát là `0`. Cần kiểm tra số ca thực tế trước khi tin vào kết quả xanh.
- **Phụ thuộc thứ tự hoặc trạng thái chung**: ca kiểm thử phụ thuộc thứ tự chạy, thư mục làm việc hiện tại, hoặc tệp dùng chung có thể thất bại ngẫu nhiên khi dùng `--shuffle` hoặc `--jobs`. Mỗi ca nên tự thiết lập và tự dọn trạng thái của mình.
- **So khớp byte của `.out`/`.snap`**: chỉ khác ký tự xuống dòng cuối hoặc khác kiểu xuống dòng (`LF`/`CRLF`) cũng đủ làm lệch kết quả. `.out` bỏ dòng SPDX đầu còn `.snap` so thô nên cẩn thận khi chuyển đổi; với `.err`, tiêu chí là mã lỗi. `.snap` đọc stdout UTF-8 lossy, không phù hợp output nhị phân.
- **`assert` không phải trang trí**: `assert` là câu lệnh thực thi; điều kiện sai cho `VS0501`, còn điều kiện có kiểu không phải `bool` bị chặn ở pha kiểm tra tĩnh.
- **Lặp không thay thế xáo trộn**: `--repeat` phát hiện lỗi lặp lại trong cùng thứ tự; lỗi chỉ xuất hiện khi đổi thứ tự cần được kiểm tra bằng `--shuffle` (thường kết hợp `--seed`).
- **Song song hóa**: với `--jobs > 1`, tránh ghi cùng một tệp hoặc dựa vào đầu ra chung giữa các ca. Khi dùng `--fail-fast` cùng `--jobs > 1`, hệ thống ngừng lập lịch ca mới sau ca đỏ đầu tiên nhưng vẫn có thể hoàn tất các ca đã được lập lịch.
- **Ca treo**: theo mặc định, lệnh không áp giới hạn thời gian cho ca kiểm thử. Với ca có nguy cơ treo, nên đặt `--timeout`.

## Tham chiếu

- [Xử lý dự án](xu-ly-du-an.md) — quy ước cấu trúc dự án, module và thư mục kiểm thử.
- [Sổ tay CLI](cli.md) — tham chiếu lệnh `vis test`, `vis check`, `vis fmt` và các tham số liên quan.
- [Xử lý lỗi](xu-ly-loi.md) — cách đọc chẩn đoán và mã lỗi `VSxxxx`.
