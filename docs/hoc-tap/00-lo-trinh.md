# 00 — Lộ trình học: 7 bài, đi từ một bài kiểm tra tới kiểm tra cả lớp

**Mục tiêu của bài này (1 dòng):** Biết cần học 7 bài theo thứ tự nào, và ôn đủ 4 vốn nhỏ để đọc 6 bài sau không bị kẹt.

## Câu hỏi mở đầu

Bạn nộp bài Toán. Thầy chỉ ghi một chữ: “sai”.

Thầy không ghi rõ sai vì đâu. Sai vì tính sai? Sai vì chép đề sai? Hay vì bài đó bạn chưa làm?

Chương trình máy tính cũng có một người như vậy. Người đó đứng ở giữa, trước khi máy chạy chương trình.

Người đó đọc mã chương trình. Rồi hỏi: “Chỗ này ghi là số, chỗ kia lại nhét chữ. Có ổn không?”

Tự kiểm tra: Nếu thầy chỉ ghi “sai” mà không ghi lý do, bạn có biết phải sửa chỗ nào không?

## Người đứng ở giữa là ai?

Người đó tên là **trình kiểm kiểu tĩnh**.

Tiếng Anh là *static type checker*. Đọc là “sờ-tá-tíc tai chéc-kờ”.

- *static*, tức là “kiểm trước khi chạy”.
- *type*, tức là “kiểu của dữ liệu”, như số nguyên hay chữ.
- *checker*, tức là “người kiểm tra”.

Nói ngắn gọn: thầy chấm đứng ngay ở cổng trường. Bài ghi “số” mà nộp chữ là bị chặn ở cổng. Không phải đợi thi xong mới phát hiện.

```text
Bạn viết mã
    |
    v
+-------------------+      sai kiểu      +------------+
| Thầy kiểm kiểu    | -----------------> | Dừng ở cổng |
| (trước khi chạy)  |                    +------------+
+-------------------+
    | đúng kiểu
    v
Máy mới chạy chương trình
```

Tự kiểm tra: Thầy kiểm kiểu tĩnh làm việc trước khi chạy, hay sau khi chạy?

### Ba mã số bạn sẽ gặp hoài

Ba mã này chỉ là cách đánh số để tìm việc cho nhanh. Giống số báo danh vậy.

| Mã trong bài | Đọc là | Tức là |
|---|---|---|
| `ST-515a` tới `ST-515i` | “Sờ-Tê năm một năm” | Các lát sửa nhỏ của Đợt 2. Mỗi lát sửa đúng một việc |
| `VD-601`, `VD-602` | “Vê-Đê…” | Số thứ tự của một quyết định. Tra trong `agent/DECISIONS.md` |
| `#242`, `#243`, `#244` | “số hai bốn hai…” | Số thứ tự của một việc còn nợ. Tra trong `agent/SO-NO.md` |

Đợt 2 ST-515 là đợt sửa cách thầy chấm. Mục tiêu rất dễ nhớ: ít chấm oan người vô tội hơn, mà cũng ít bỏ lọt người làm sai hơn.

Tự kiểm tra: `ST-515a-e` là năm mã máy tính chạy, hay năm lát sửa nhỏ?

## Bộ bài này kể một câu chuyện liền mạch

Hãy đọc đúng thứ tự: 00 rồi 01, 02, 03, 04, 05, 06.

Mỗi bài tự đứng được. Nhưng bài sau dùng lại ý của bài trước. Giống các chương của một cuốn truyện vậy.

| Bài | Câu hỏi của bài | Học xong, bạn trả lời được |
|---|---|---|
| 00 | Học gì trước, cần vốn gì? | Đọc được biến, hàm, `if`, danh sách |
| 01 | Vì sao cần nhãn `{error}`? | Phân biệt “đã báo lỗi” và “chưa suy ra được” |
| 02 | Hàm dùng chung nhiều kiểu là sao? | Hiểu `fn cong[T]`, chữ `T`, và việc “xoá kiểu” |
| 03 | `Ok` / `Err` là gì? | Hiểu ô trống của `Err("e")` vẫn đúng |
| 04 | `await` / `spawn` là gì? | Hiểu vì sao `await` lồng từng bị chối oan |
| 05 | Lấy giá trị ra khỏi `Ok(x)` là sao? | Hiểu “nhãn dán lên biến” `pat_err_sym` |
| 06 | Sửa thầy chấm có làm hỏng cả lớp không? | Hiểu `Unknown` và ngân sách trên 549 mẫu |

*Corpus*, đọc là “co-pớt”, tức là “kho chương trình mẫu để chấm thử”.

Kho mẫu ở đây giống một lớp có 549 học sinh làm bài mẫu. Thầy chấm mới phải được thử trên cả lớp đó. Chỉ khi qua được cả lớp, thầy mới được dùng thật.

Tự kiểm tra: *Corpus* 549 mẫu là một học sinh, hay cả một lớp học sinh?

## Cách học để không bị lạc

Làm theo 5 bước này. Khỏi cần đọc một mạch dài.

1. Đọc phần đời thường trước. Đừng vội nhìn mã.
2. Gặp chữ tiếng Anh mới, đọc dòng giải thích ngay tại chỗ. Ví dụ: **generic**, đọc là “gê-nê-ríc”, tức là “dùng chung cho nhiều kiểu”. Sẽ học kỹ ở Bài 02.
3. Đọc ví dụ ViScript từng dòng. Mỗi dòng có chú thích bên phải.
4. Sau mỗi đoạn ngắn, dừng lại trả lời câu “Tự kiểm tra”. Chỉ cần trả lời trong đầu.
5. Làm 3 câu bài tập cuối bài. Rồi mới mở đáp án.
6. Đọc đoạn cuối “Phần này dùng ở đâu trong dự án thật”. Để thấy bài học nằm trong tệp thật, không nằm trên trời.

Tự kiểm tra: Khi gặp một chữ mới, bạn nên bỏ qua đọc tiếp, hay dừng lại đọc giải thích ngay?

## Ôn nhanh vốn cần trước — chỉ cần 1 trang này

Chỉ cần chắc 4 vốn dưới đây. Quên thì quay lại trang này là đủ.

### Vốn 1: Biến là hộp có dán nhãn

Đời thường: biến giống một chiếc hộp. Trên hộp ghi tên. Bên trong để một giá trị.

```vis
let diem: int = 7       # hộp tên diem, kiểu int, bên trong chứa số 7
let ten: str = "An"     # hộp tên ten, kiểu str, bên trong chứa chữ An
print(diem)             # in ra màn hình số 7
```

Đọc từng dấu:

- `let`, tức là “đặt một hộp mới”.
- `int`, tức là “số nguyên”, như `7` hay `-2`.
- `str`, tức là “chuỗi chữ”, như `"An"`.
- Dấu `:`, tức là “kiểu là”.
- Dấu `=`, tức là “bên trong chứa”.

| Đời thường | Trong mã |
|---|---|
| Tên ghi trên hộp | `diem` |
| Loại đồ trong hộp | `int` |
| Đồ thật trong hộp | `7` |

Tự kiểm tra: Trong `let diem: int = 7`, đâu là tên hộp, đâu là kiểu, đâu là giá trị?

### Vốn 2: Hàm là cỗ máy nhỏ

Đời thường: hàm giống một cỗ máy. Bạn bỏ nguyên liệu vào. Máy trả ra thành phẩm.

```vis
fn cong(a: int, b: int) -> int:   # máy cong: lấy 2 số int, trả về 1 số int
    a + b                          # thành phẩm là tổng của a và b
print(cong(1, 2))                  # bỏ số 1 và số 2 vào máy, in kết quả ra: 3
```

Đọc từng dấu:

- `fn`, tức là “định nghĩa một hàm”.
- `->`, đọc là “trả về”.
- Dòng thụt vào, tức là “dòng này thuộc về hàm”.

```text
        bỏ vào              lấy ra
   cong(1, 2)   -------->        3
          1 + 2 = 3
```

Tự kiểm tra: Máy `cong(1, 2)` trả về số mấy? Vì sao?

### Vốn 3: `if` là ngã ba đường

Đời thường: `if` giống ngã ba. Điều kiện đúng thì đi lối trên. Sai thì đi lối dưới.

```vis
fn chao(b: bool) -> str:           # bool là kiểu đúng / sai: true / false
    if b:                          # nếu b đúng thì:
        "Chao"                     #   đi lối này
    else:                          # còn không, tức là b sai thì:
        "Tam biet"                 #   đi lối kia
print(chao(true))                  # cho b là true, in ra chữ: Chao
```

- `true`, tức là “đúng”.
- `false`, tức là “sai”.
- `else`, tức là “còn không thì”.

```text
        b đúng?
       /       \
   có            không
    |              |
 "Chao"       "Tam biet"
```

Tự kiểm tra: Nếu `b` là `false`, hàm `chao` trả về chữ gì?

### Vốn 4: Danh sách là dãy hộp xếp hàng

Đời thường: danh sách giống một dãy hộp xếp hàng. Mỗi hộp chứa một món.

```vis
let xs: list[int] = [1, 2, 3]      # dãy gồm 3 số: 1, rồi 2, rồi 3
print(xs.len())                    # len() đếm có mấy phần tử, in ra số 3
```

- `list[int]`, tức là “danh sách toàn số nguyên”.
- Dấu `[ ]`, tức là “bao quanh các phần tử”.
- Dấu phẩy `,`, tức là “ngăn cách giữa các phần tử”.
- `len()`, tức là “hàm đếm có bao nhiêu phần tử”.

Tự kiểm tra: Danh sách `[1, 2, 3]` có mấy phần tử? `xs.len()` in ra số mấy?

## Một ví dụ nhỏ nối cả 6 bài sau

Đoạn dưới chứa nhiều ý sẽ học sau. Chưa cần hiểu hết đâu.

Chỉ cần thấy nó “quen mặt” là được. Các bài sau sẽ mổ từng ý một.

```vis
fn main():
    let h = fn(x): Ok(x)           # hàm h gói giá trị vào Ok, chưa nói rõ kiểu
    let Ok(x) = h("s") else e:     # lấy chữ bên trong Ok ra, đặt tên là x
        print(e)                   # nếu là Err thì in lỗi e, rồi dừng
        return
    print(x)                       # in x ra màn hình, kết quả là: s
```

Ý chính trong đoạn trên:

- Thầy chấm phải suy ra kiểu của `x`. Việc này ở Bài 01.
- Hàm `h` chưa ghi kiểu, nên hơi “mù”. Việc này ở Bài 01 và Bài 06.
- `Ok(x)` là một trong hai dạng kết quả. Việc này ở Bài 03.
- `let Ok(x) = ...` là cách lấy ruột ra. Việc này ở Bài 05.
- Nếu sau đó ép `x` thành số `int`, thầy phải kịp chặn. Việc này ở Bài 05.

Tự kiểm tra: Trong đoạn trên, ý nào thuộc Bài 03 và ý nào thuộc Bài 05?

## Hay bị hiểu nhầm

1. **“Học trình biên dịch là học chuyện rất khó.”** Không phải vậy. Bài này chỉ học cách thầy đọc hộp và cỗ máy. Phần khó nằm ở các trường hợp biên, sẽ kể bằng ví dụ đời thường.
2. **“Phải biết lập trình giỏi mới học được.”** Không cần. Chỉ cần biết biến, hàm, `if`, danh sách ở trên. Mọi chữ khó khác đều được giải thích ngay lần đầu gặp.
3. **“Đọc lướt lộ trình là đủ.”** Chưa đủ đâu. Hãy làm bài tập từng bài. Bạn nhớ lâu nhất khi tự đoán trước, rồi mới xem đáp án.

## Nhớ nhanh 3 ý

> 1. Thầy kiểm kiểu tĩnh là người đứng ở cổng, kiểm trước khi chạy.
> 2. Chỉ cần ôn 4 vốn: biến, hàm, `if`, danh sách.
> 3. Đọc 00 tới 06 theo thứ tự, mỗi bài dừng lại trả lời “Tự kiểm tra”.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Trong `let diem: int = 7`, đâu là tên hộp, đâu là kiểu, đâu là giá trị?

**Câu 2.** Hàm `cong(1, 2)` ở phần ôn tập trả về số mấy? Vì sao?

**Câu 3.** Trong ví dụ nối bài, ý nào thuộc Bài 03 và ý nào thuộc Bài 05?

### Đáp án

**Đáp án 1.** Tên hộp là `diem`. Kiểu là `int`, tức là số nguyên. Giá trị trong hộp là `7`.

**Đáp án 2.** Trả về `3`. Vì máy `cong` làm phép `a + b`, tức là `1 + 2`.

**Đáp án 3.** `Ok(x)` thuộc Bài 03, tức là dạng kết quả thành công. `let Ok(x) = ...` thuộc Bài 05, tức là lấy ruột ra bằng mẫu.

## Phần này dùng ở đâu trong dự án ViScript thật

Ba tệp mẫu dưới đây là “vốn cần trước” ở dạng thật. Bạn sẽ gặp lại chúng ở các bài sau.

- `test/sem/generic/cong-int.vis` — hàm `cong(1, 2)` in ra `3`. Đây là mẫu hàm ở Vốn 2.
- `test/sem/result/ok.vis` — hàm trả `Result[int, str]` rồi `match` để chia hai lối. Đây là mẫu sẽ học ở Bài 03.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs` — tệp kiểm thử lớn của đợt này. Trong đó có hàm `ret_if_list_err_ok` dùng `if`, danh sách và `Result`. Hầu hết ví dụ ở Bài 01 tới Bài 06 đều trích từ tệp này.

Học xong bài này, bạn sẵn sàng vào câu hỏi đầu tiên: vì sao thầy chấm cần một nhãn mang nghĩa “chưa biết”? Đó là Bài 01.
