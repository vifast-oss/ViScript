<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hiệu năng thực hành trong ViScript

## Mục tiêu

Tài liệu này trình bày một khung hướng dẫn thực nghiệm về hiệu năng khi chạy chương trình ViScript trên máy ảo (VM) ở phiên bản v0.12.0 và bổ sung hồ sơ tối thiểu `vis run --profile <tệp>` trên `main` (`0.13.0` chưa phát hành). Trọng tâm là ba câu hỏi: (i) đo lường thời gian chạy như thế nào để kết quả có ý nghĩa so sánh, (ii) những thao tác nào có đường thực thi nhanh trên VM, và (iii) những mẫu mã nào tạo ra chi phí bậc hai hoặc nhân bản dữ liệu ngầm.

Các số liệu trong tài liệu mang tính định tính theo thứ tự độ lớn, dùng để minh hoạ xu hướng; chúng không phải chuẩn tuyệt đối cho mọi môi trường.

## Phạm vi

- Đối tượng áp dụng: chương trình ViScript chạy trên VM mặc định của v0.12.0.
- Các ví dụ sử dụng cú pháp và thư viện chuẩn (`std/str`, `std/list`, `std/map`) hiện có; tài liệu không giả định API ngoài những gì được minh hoạ.
- Không bàn sâu về tối ưu hoá ở tầng trình biên dịch hay kiến trúc nội bộ; phần "ca quan sát" chỉ nêu kết quả đo được để hỗ trợ quyết định thực hành.

## Mô hình hiệu năng và đo lường

### 1. Phân biệt động cơ thực thi

VM là động cơ mặc định (tuỳ chọn `--vm` đã được loại bỏ từ v0.7.0). Bộ thông dịch (`--interp`) chậm hơn đáng kể. Do đó, không nên so sánh số đo giữa hai động cơ rồi suy ra kết luận về độ nhanh của cùng một đoạn mã.

### 2. Chọn đại lượng đo phù hợp

- `--time` đo phần chạy, không gồm thời gian phân tích cú pháp, nạp bộ nhớ đệm hay chuẩn bị đầu vào. Thời gian tường (wall-clock) còn bao gồm khởi động và I/O.
- `--no-cache` nên được dùng khi so sánh thời gian chạy; bộ nhớ đệm chỉ làm giảm chi phí phân tích, không làm giảm thời gian thực thi.
- Nên chạy lặp ít nhất 5 lần và lấy trung vị (median). Khi cần giảm nhiễu do lập lịch CPU, có thể ghim lõi (ví dụ `taskset -c 2`). Chênh lệch dưới 5% thường nằm trong biên nhiễu đo.

### 3. Điều kiện báo cáo số liệu tham chiếu

Các số liệu tham chiếu ở phần sau được ghi nhận trên một máy cấu hình i5-1235U, bản dựng release, VM mặc định với `--no-cache`. Chúng chỉ dùng để so sánh thứ tự độ lớn giữa các mẫu trong cùng điều kiện.

### 4. Hồ sơ hiệu năng tối thiểu: `vis run --profile <tệp>` (`ST-1390`, trên `main`)

`0.13.0` chưa phát hành thêm cờ `--profile <tệp>` (hoặc `--profile=<tệp>`) ghi **một dòng JSON +
newline** sau khi runtime chạy:

```json
{"schema_version":1,"engine":"vm","steps":12345,"elapsed_us":840,"exit_code":0,"stdout_bytes":3,"stderr_bytes":0,"functions":[{"name":"main","calls":1},{"name":"tang","calls":4}]}
```

- Khoá cố định đúng thứ tự: `schema_version` (= 1), `engine` (`vm`/`interp`), `steps` (bước thật của
  engine), `elapsed_us` (micro-giây đồng hồ tường quanh đúng lời gọi runtime), `exit_code`, `stdout_bytes`,
  `stderr_bytes` (chỉ dòng chẩn đoán/trap của engine — không đếm TAP, `--time`, cảnh báo quyền),
  `functions` (mảng `{name, calls}` đếm lời gọi hàm người dùng thật, sắp theo **byte tên**; bỏ tiền tố
  module/kiểu và hậu tố `$async`; closure/lambda ẩn danh ghi `<lambda>`). Không timestamp.
- Cờ lặp, đường dẫn rỗng/thiếu giá trị ⇒ exit 2; không đi với `--dry`/`--dump-bytecode`/`--dump-deps`
  (exit 2); dùng được với `--interp`, `--stdin`, `-e`, `--tap`, `--time`, `--sandbox`. Lỗi nạp/parse/
  tyck/codegen trước runtime **không ghi** tệp; lỗi ghi tệp ⇒ stderr + exit 2; khi thành công không đổi
  stdout/stderr/mã thoát chương trình. Bộ đếm tắt mặc định theo luồng (thread-local), không đổi `VBC1`
  hay cache key.
- **Giới hạn:** `--workers > 1` có thể không cộng lời gọi worker vào `functions`; entry async đặc biệt
  có thể thiếu `main`; đây là subset tối thiểu (chưa có debugger DAP hay coverage lcov).

## Kỹ thuật tối ưu hoá thực dụng

### 1. Nối chuỗi: tận dụng đường nhanh của VM

VM có đường thực thi nhanh cho các dạng cập nhật chuỗi tại chỗ khi đích gán trùng với vế trái và không phát sinh ghi ngược (writeback), gồm:

- `s = s + t` (hai biến),
- `s = s + "hằng"`,
- `s += ...` (biến hoặc hằng).

Trong các trường hợp này, VM nối trực tiếp vào bộ đệm chuỗi hiện có (`push_str` tại chỗ) thay vì cấp phát một chuỗi mới cho mỗi bước. Vì vậy, nối chuỗi tích luỹ tới khoảng 1 MB trong vòng lặp có thể chỉ mất vài mili-giây trên VM.

```python
fn main():
    var s = ""
    let t = "ab"
    for i in 0..20000:
        s = s + t
        s += "cd"
    print(s.len())
```

### 2. Tránh mẫu nối chuỗi có độ phức tạp bậc hai

Các dạng sau **không** đi theo đường nhanh nêu trên; mỗi lần lặp cấp phát chuỗi mới, dẫn đến tổng chi phí tăng theo bậc hai theo kích thước dữ liệu tích luỹ:

- nội suy chuỗi như `s = "{s}{t}"`;
- nối với biểu diễn chuỗi của giá trị khác, ví dụ `s = s + str(i)`;
- đảo thứ tự toán hạng, ví dụ `s = t + s`;
- nối thông qua hàm hoặc giá trị bị bắt giữ (capture), khi giá trị không còn là biến cục bộ đơn giản;
- mọi dạng trên khi chạy bằng `--interp`.

```python
fn main():
    var s = ""
    for i in 0..2000:
        s = s + str(i)
    print(s.len())
```

Với dữ liệu lớn, một chiến lược có tính di động là gom các mảnh vào `list` rồi nối một lần bằng `str.join`. Cách này chạy ổn trên cả VM lẫn bộ thông dịch, dù trên VM đường nhanh của phép nối tại chỗ đôi khi vẫn nhanh hơn `join`.

```python
use std/str

fn main():
    var xs: list[str] = []
    for i in 0..5:
        xs.push(str(i))
    print(str.join(xs, ","))
```

### 3. Danh sách và ngữ nghĩa sao chép khi ghi (COW)

- Với biến `var`, thao tác như `xs.push(v)` cập nhật tại chỗ. Với biến `let`, `xs.push(v)` trả về một danh sách mới; nếu không gán lại kết quả, thay đổi sẽ bị mất.
- Các thao tác như `sort`, `insert`, `remove_at` trả về danh sách mới; danh sách gốc không đổi (trừ các phương thức cập nhật tại chỗ trên `var`).
- Khi nhiều biến cùng trỏ tới một ảnh chụp (snapshot) lớn rồi liên tiếp thực hiện thao tác gây ghi, cơ chế COW có thể nhân bản dữ liệu ở mỗi bước, tạo chi phí \(O(n)\) cho từng thao tác. Mẫu này cần tránh trong vòng lặp lớn.

```python
use std/list

fn main():
    var ys = [5, 3, 1, 4]
    print(list.sort(ys))
    print(ys)
```

### 4. Bản đồ (map): cập nhật, dựng hàng loạt và thứ tự

- `map.insert` tuân theo ngữ nghĩa COW. Mẫu cập nhật `m = map.insert(m, k, v)` trong vòng lặp 100000 phần tử vẫn cho thời gian khả quan trên VM (khoảng 31 ms trong điều kiện tham chiếu), nhưng bắt buộc phải gán lại kết quả vào biến đích.
- Khi dựng bản đồ từ nhiều cặp khoá–giá trị, `map.from_entries(pairs)` thực hiện một lần với chi phí \(O(n)\), thường nhanh hơn cách gọi `m = m.insert(...)` lặp lại (mỗi vòng có chi phí COW). Đo thực nghiệm trên bản dựng release với 20000 cặp (trung vị 7 lần): 2 ms so với 16 ms (xấp xỉ 8 lần).
- Khi in bản đồ, thứ tự khoá theo thứ tự chèn.

```python
use std/map

fn main():
    var m = {}
    for i in 0..1000:
        m = map.insert(m, "k{i}", i)
    print(m.len())
    print(map.get(m, "k999"))
    let n = map.from_entries([("a", 1), ("b", 2), ("a", 3)])
    print(n)   # {"a": 3, "b": 2} — khoá trùng lấy giá trị cuối, O(n)
```

### 5. Lựa chọn giữa xử lý lười và xử lý tức thì

`list.map` và `list.filter` duyệt toàn bộ dữ liệu và tạo danh sách trung gian. Ngược lại, chuỗi xử lý dạng `stream()` cho phép dừng sớm, ví dụ `zs.stream().map(x => x * x).take(3).collect()` chỉ tính những phần tử cần thiết.

Nguyên tắc lựa chọn:

- dùng `stream` khi chỉ cần một số phần tử đầu;
- dùng cách xử lý tức thì khi kết quả sẽ được tái sử dụng nhiều lần.

```python
fn main():
    var zs: list[int] = []
    for i in 0..1000:
        zs.push(i)
    print(zs.stream().map(x => x * x).take(3).collect())
```

## Benchmark và diễn giải kết quả

### 1. Bảng số đo tham chiếu

| Mẫu đo (release, VM mặc định, `--no-cache`) | Thời gian quan sát |
|---|---:|
| Nối 1 MB: `s = s + t`, `s = s + "hằng"`, `s += t`, `s += "hằng"` | 2–3 ms |
| Nội suy `s = "{s}{t}"` với 10k → 20k → 40k vòng | 31 → 148 → ~800 ms (tăng bậc hai) |
| `s = s + str(i)` với 10k → 20k → 40k vòng | 6 → 48 → 178 ms |
| Gom danh sách + `join("")` cho 1 MB | ~29 ms |
| `var` + `push` 100000 phần tử / gán lại `xs = xs.push(...)` 100000 phần tử | 3 / 4 ms |
| `map.insert` 100000 phần tử (gán lại đích) | ~31 ms |
| `list.sort` 100000 số nguyên | ~14 ms |
| Vòng `for 0..1e6` rỗng | ~24 ms |
| `str.split` trên chuỗi 1 MB | ~14 ms |
| COW: 2000 lần `push` từ snapshot 100000 phần tử dùng chung | ~1,9 s (nhân bản mỗi lần) |

### 2. Diễn giải

- Các mẫu nối chuỗi đi theo đường nhanh cho thấy chi phí gần tuyến tính theo khối lượng dữ liệu trong thí nghiệm này.
- Các mẫu nội suy hoặc chuyển đổi `str(i)` trong vòng lặp lớn thể hiện xu hướng tăng bậc hai, phù hợp với việc cấp phát chuỗi mới ở mỗi bước.
- Chi phí của vòng lặp rỗng (khoảng 24 ms cho một triệu vòng) đặt ra một ngưỡng thực dụng: tối ưu vi mô dưới ngưỡng này khó mang lại lợi ích có ý nghĩa thống kê.
- `map.from_entries` cho thấy lợi ích của thao tác dựng hàng loạt so với cập nhật COW lặp lại khi dữ liệu đầu vào đã có sẵn dưới dạng cặp.

### 3. Ca quan sát: thử tối ưu `str.split` nhưng không đạt ngưỡng chấp nhận

Một thử nghiệm tối ưu hoá cho đường tách chuỗi (`str.split`) được đánh giá bằng kịch bản `str_transform` (2000 vòng, ghim CPU, trung vị 5 lần):

- đường cơ sở: 2.999–3.026 ms;
- cấp dung lượng đúng bằng `Vec::with_capacity(s.split(sep).count())`: 2.881 ms (−4,0%);
- cấp sẵn 16 phần tử: 2.955 ms (−1,5%);
- đối chiếu Python: 1,35 ms.

Mức cải thiện dưới ngưỡng 5% nên không được chấp nhận là tối ưu có ý nghĩa. Với đầu vào gồm 9 chuỗi ngắn, chi phí cấp phát `String` cho từng phần tử chi phối, lớn hơn lợi ích giảm tái cấp phát của bộ chứa. Kết quả âm này được ghi nhận để tránh lặp lại thử nghiệm cùng hướng mà không có giả thuyết mới.

## Trường hợp biên/giới hạn

- **Sai lệch do phương pháp đo**: đo một lần, không ghim CPU, hoặc trộn lẫn thời gian khởi động/I/O có thể dẫn đến kết luận sai. Chỉ nên so sánh khi cùng động cơ, cùng cấu hình và dùng trung vị của nhiều lần chạy.
- **Nhầm lẫn giữa bộ nhớ đệm và thời gian chạy**: bộ nhớ đệm làm giảm chi phí phân tích, không làm thuật toán chậm trở nên nhanh.
- **Ngữ nghĩa gán với `let` và `var`**: với kiểu dữ liệu có thao tác trả về giá trị mới (ví dụ danh sách hoặc bản đồ theo ngữ nghĩa COW), việc quên gán lại kết quả sẽ làm mất cập nhật.
- **Nhân bản ngầm do COW**: giữ chung một snapshot lớn rồi sửa đổi lặp lại trên các biến khác nhau có thể tạo chi phí bộ nhớ và thời gian lớn.
- **Giới hạn của suy luận từ vi benchmark**: kết quả phụ thuộc phần cứng, dữ liệu đầu vào và phiên bản chạy. Một cải thiện dưới biên nhiễu hoặc dưới ngưỡng ý nghĩa thực hành không nên được xem là tối ưu thành công.
- **Tính đúng trước tính nhanh**: sau khi thay đổi mã nhằm cải thiện hiệu năng, cần bảo đảm đầu ra chuẩn (stdout) không đổi theo byte và xác nhận bằng kiểm thử/đối chiếu tương ứng.

## Tham chiếu

- [Bắt đầu nhanh](guide/getting-started.md) — cách chạy chương trình và làm quen môi trường.
- [CLI](cli.md) — các tuỳ chọn dòng lệnh liên quan như `--time`, `--profile`, `--no-cache`, `--interp`.
- [Nâng cấp 0.12 → 0.13](nang-cap-0.12-len-0.13.md) — chi tiết `vis run --profile`, stream adapter, derives và IANA/DST trên `main`.
- [Hạn chế của ngôn ngữ](han-che-ngon-ngu.md) — các giới hạn ngữ nghĩa và hành vi cần lưu ý khi thiết kế chương trình.
- [FAQ](faq.md) — các câu hỏi thường gặp khi sử dụng ViScript.