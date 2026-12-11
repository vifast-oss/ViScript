# 00 — Lộ trình học: 7 bài, đi từ “bài kiểm tra” tới “kiểm tra cả lớp”

**Mục tiêu của bài này (1 dòng):** Biết mình sẽ học 7 bài theo thứ tự nào, và ôn lại đủ vốn tối thiểu để đọc hiểu 6 bài sau mà không bị kẹt.

## Mở đầu bằng một câu hỏi đời thường

Bạn có từng nộp bài Toán mà thầy cô chỉ ghi “sai”, mà không ghi rõ là sai vì tính sai, vì chép đề sai, hay vì bài đó chưa làm?

Chương trình máy tính cũng vậy. Trước khi máy chạy chương trình, có một “thầy chấm” đứng ở giữa. Thầy đó đọc code (mã chương trình) và hỏi: “Chỗ này ghi `int`, chỗ kia lại nhét chữ, có ổn không?”

Thầy chấm đó tên là **trình kiểm kiểu tĩnh** (*static type checker* — “static” nghĩa là kiểm trước khi chạy, “type” nghĩa là kiểu dữ liệu như số nguyên hay chữ).

Đợt 2 ST-515 của dự án ViScript là đợt sửa cách thầy chấm này để thầy ít chấm oan người vô tội, mà cũng ít bỏ lọt kẻ gian.

Ba loại mã số bạn sẽ gặp trong bài: `ST-515a/b/c/d` là các lát việc (mỗi lát là một sửa nhỏ có kiểm tra riêng); `VD-nnn` là số thứ tự của một quyết định kiến trúc ghi trong tệp `agent/DECISIONS.md`; `#nnn` là số thứ tự của một việc còn nợ ghi trong `agent/SO-NO.md`.

## Bộ bài này kể một câu chuyện liền mạch

Đọc theo đúng thứ tự 00 → 01 → 02 → 03 → 04 → 05 → 06. Mỗi bài tự đứng được, nhưng bài sau dùng lại ý của bài trước.

| Bài | Câu hỏi chính | Học xong bạn sẽ trả lời được |
|---|---|---|
| 00 | Học gì, cần vốn gì trước? | Đọc được biến, hàm, `if`, danh sách |
| 01 | Vì sao cần nhãn `{error}`? | Phân biệt “đã báo lỗi” và “chưa suy ra được” |
| 02 | Hàm dùng chung cho nhiều kiểu là sao? | Hiểu `fn cong[T]`, `T`, và việc “xoá kiểu” |
| 03 | `Ok` / `Err` là gì? | Hiểu ô trống của `Err("e")` vẫn đúng |
| 04 | `await` / `spawn` là gì? | Hiểu vì sao `await` lồng bị chối oan |
| 05 | Lấy giá trị ra khỏi `Ok(x)` là sao? | Hiểu “nhãn dán lên biến” `pat_err_sym` |
| 06 | Sửa thầy chấm có làm hỏng cả lớp không? | Hiểu `Unknown` và ngân sách corpus |

*Corpus* (đọc là “co-pớt”) là kho chương trình mẫu để chấm thử. *Corpus* ở đây giống một lớp 549 học sinh làm bài mẫu. Thầy chấm mới phải được thử trên cả lớp đó trước khi dùng thật.

## Cách học để không bị lạc

1. Đọc mở đầu đời thường trước. Đừng vội nhìn code.
2. Khi gặp thuật ngữ mới, đọc dòng giải thích ngay ở lần đầu gặp. Ví dụ: **generic** = “dùng chung cho nhiều kiểu”, sẽ nói rõ ở Bài 02.
3. Đọc ví dụ ViScript từng dòng. Mỗi dòng có chú thích bên phải.
4. Làm 3 câu bài tập cuối bài rồi mới mở đáp án ở cuối cùng của bài đó.
5. Đọc đoạn “Phần này dùng ở đâu trong dự án thật” để thấy bài học không nằm trên trời, mà nằm trong tệp kiểm thử (`test`) thật của repo.

## Ôn nhanh vốn cần trước — chỉ 1 trang này thôi

### 1. Biến: đặt tên cho một hộp chứa giá trị

Biến là cái hộp có nhãn. Nhãn ghi tên hộp, bên trong để giá trị.

```vis
let diem: int = 7       # hộp tên là diem, kiểu int (số nguyên), chứa 7
let ten: str = "An"     # hộp ten, kiểu str (chữ), chứa chữ An
print(diem)             # in ra màn hình: 7
```

`let` nghĩa là “đặt hộp mới”. `int` nghĩa là số nguyên như `7`, `-2`. `str` nghĩa là chuỗi chữ như `"An"`. Dấu `:` đọc là “kiểu là”. Dấu `=` đọc là “chứa giá trị”.

### 2. Hàm: một cỗ máy nhỏ có đầu vào và đầu ra

Hàm (`fn`) là cỗ máy. Bạn bỏ nguyên liệu vào, máy trả ra thành phẩm.

```vis
fn cong(a: int, b: int) -> int:   # máy cong: lấy 2 số int, trả 1 số int
    a + b                          # thành phẩm là tổng a cộng b
print(cong(1, 2))                  # bỏ 1 và 2 vào, in kết quả: 3
```

`->` đọc là “trả về”. Dòng thụt lề (đầu dòng cách vào) cho máy biết việc thuộc về hàm nào.

### 3. `if`: rẽ nhánh theo đúng / sai

`if` là ngã ba đường. Điều kiện đúng thì đi lối trên, sai thì đi lối dưới.

```vis
fn chao(b: bool) -> str:           # bool là kiểu đúng/sai (true/false)
    if b:                          # nếu b đúng:
        "Chao"                     #   đi lối này
    else:                          # còn không (b sai):
        "Tam biet"                 #   đi lối kia
print(chao(true))                  # in: Chao
```

### 4. Danh sách: một dãy hộp xếp hàng

`list[int]` là danh sách toàn số nguyên. Dấu ngoặc vuông `[ ]` bao quanh các phần tử, cách nhau bằng dấu phẩy.

```vis
let xs: list[int] = [1, 2, 3]      # dãy 3 số: 1, rồi 2, rồi 3
print(xs.len())                    # len() đếm có mấy phần tử: in 3
```

Chỉ cần chắc 4 vốn trên. Nếu quên, quay lại trang này là đủ. Các khái niệm khó hơn đều được dạy từ đầu trong 6 bài sau.

## Một ví dụ nhỏ nối cả 7 bài

Hãy nhìn đoạn này. Chưa cần hiểu hết. Chỉ cần thấy nó chứa nhiều ý sẽ học sau.

```vis
fn main():
    let h = fn(x): Ok(x)           # hàm h gói giá trị vào Ok, chưa nói rõ kiểu
    let Ok(x) = h("s") else e:     # lấy chữ bên trong Ok ra, đặt tên x
        print(e)                   # nếu là Err thì in lỗi e rồi dừng
        return
    print(x)                       # in x: s
```

Trong đoạn trên:

- Thầy chấm phải suy ra kiểu của `x` (Bài 01).
- Hàm `h` chưa chú thích kiểu nên hơi “mù” (Bài 01, 06).
- `Ok(x)` là một trong hai dạng kết quả (Bài 03).
- `let Ok(x) = ...` là cách lấy ruột ra (Bài 05).
- Nếu sau đó ép `x` thành số `int`, thầy phải kịp thời chặn (Bài 05).

Đừng lo nếu chưa trả lời được câu hỏi đó. Đó chính là việc của bài sau.

## Hay bị hiểu nhầm

1. **“Học trình biên dịch là học chuyện rất khó.”** Không. Bài này chỉ học cách thầy chấm đọc hộp và cỗ máy. Phần khó nằm ở các trường hợp biên, sẽ được kể bằng ví dụ đời thường.
2. **“Phải biết lập trình giỏi mới học được.”** Không. Chỉ cần biết biến, hàm, `if`, danh sách ở trên. Mọi thuật ngữ khác đều được giải thích ngay lần đầu xuất hiện.
3. **“Đọc lướt lộ trình là đủ.”** Không. Hãy làm bài tập từng bài. Kiến thức dễ hiểu nhất khi bạn tự đoán trước rồi mới xem đáp án.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Trong `let diem: int = 7`, đâu là tên hộp, đâu là kiểu, đâu là giá trị?

**Câu 2.** Hàm `cong(1, 2)` ở phần ôn tập trả về số mấy? Vì sao?

**Câu 3.** Trong ví dụ nối bài, ý nào thuộc Bài 03 và ý nào thuộc Bài 05?

### Đáp án

**Đáp án 1.** Tên hộp là `diem`. Kiểu là `int` (số nguyên). Giá trị chứa trong hộp là `7`.

**Đáp án 2.** Trả về `3`. Vì máy `cong` cộng `a + b`, tức là `1 + 2`.

**Đáp án 3.** `Ok(x)` thuộc Bài 03 (dạng kết quả thành công). `let Ok(x) = ...` thuộc Bài 05 (lấy ruột ra bằng mẫu).

## Phần này dùng ở đâu trong dự án ViScript thật

Ba tệp mẫu dưới đây là “vốn cần trước” ở dạng thật trong repo. Bạn sẽ gặp lại chúng ở các bài sau.

- `test/sem/generic/cong-int.vis` — hàm `cong(1, 2)` in ra `3`. Đây là mẫu hàm ở mục 2.
- `test/sem/result/ok.vis` — hàm trả `Result[int, str]` rồi `match` để chia hai lối. Đây là mẫu hàm cộng `if`/`match` ở Bài 03.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs` — tệp kiểm thử lớn nhất của đợt này. Trong đó có hàm `ret_if_list_err_ok` dùng `if`, danh sách và `Result`. Hầu hết ví dụ ở Bài 01–06 đều trích từ tệp này.

Học xong bài 00, bạn đã sẵn sàng vào câu hỏi đầu tiên: vì sao thầy chấm cần một nhãn mang nghĩa “chưa biết”? Đó là Bài 01.
