# 05 — Mẫu `Ok(x)`, cờ dấu vết `pat_err_sym` và bí danh liên kết

## Mục tiêu học tập

Sau khi hoàn thành bài học này, người học có thể:

- Giải thích vai trò của mẫu (pattern) và thao tác tháo cấu trúc (destructure) khi làm việc với giá trị `Ok(x)`.
- Mô tả ngữ nghĩa của biểu thức `let ... else` trong trường hợp khớp mẫu và không khớp mẫu.
- Phân tích lý do một biến trích từ `Ok(x)` có thể mang kiểu `{error}` ở dạng "trần" và vì sao điều đó gây rủi ro sai lặng.
- Trình bày ý nghĩa của cờ dấu vết `pat_err_sym`: thời điểm gắn, thời điểm gỡ, và cách cổng kiểm tra kiểu cuối đọc cờ này.
- Phân biệt ba tình huống sử dụng biến có dấu vết: ép kiểu tường minh, gói qua hàm dựng `Ok(...)` có chú thích kiểu, và dùng tự do không ép kiểu.
- Giải thích vì sao dấu vết phải đi theo giá trị qua bí danh (`let y = x`) thay vì chỉ gắn với tên biến.

## Điều kiện tiên quyết

- Đã nắm khái niệm giá trị `Ok(...)` và `Err(...)` trong ViScript.
- Đã hiểu cách khai báo biến bằng `let`, chú thích kiểu cơ bản (`int`, `str`) và hàm có chú thích kiểu trả về `Result[...]`.
- Đã làm quen với thông báo lỗi kiểu (ví dụ mã `VS0412`) ở mức nhận biết.
- Có môi trường chạy được ví dụ ViScript phiên bản 0.12.0.

## Nội dung cốt lõi

### 1. Mẫu và thao tác tháo cấu trúc

**Mẫu** (pattern) là khuôn so khớp với hình dạng của giá trị. **Tháo cấu trúc** (destructure) là thao tác dùng mẫu để lấy phần bên trong của giá trị và gán cho tên biến mới.

Sơ đồ minh họa:

```
   giá trị:  Ok("s")
                │
          mẫu: Ok(x)
                │
                └──> x = "s"     (phần bên trong được lấy ra và đặt tên)
```

Đối chiếu khái niệm:

| Khái niệm trực quan | Thuật ngữ trong ViScript |
|---|---|
| Khuôn tháo hộp | Pattern (mẫu để so khớp) |
| Phần dữ liệu lấy ra | Phần bên trong (ruột) của giá trị |
| Đặt tên cho phần dữ liệu | Biến mới trong mẫu, chẳng hạn `x` |
| Tháo hộp theo khuôn | Destructure (tháo cấu trúc) |

Ví dụ:

```vis
fn main():
    let h = fn(x): Ok(x)              # hàm chưa chú thích, phần trả về chưa rõ kiểu
    let Ok(x) = h("s") else e:        # tháo Ok: lấy ruột đặt tên x
        print(e)                      # nếu là Err: in lỗi e rồi dừng
        return
    print(x)                          # dùng tự do: in x -> s
```

Nhận xét: khi giá trị khớp `Ok`, biến `x` nhận phần bên trong. Khi giá trị là `Err`, biến `e` nhận phần lỗi và nhánh `else` được thực thi.

### 2. Biểu thức `let ... else`: khớp thì tiếp tục, trượt thì đi nhánh phụ

`let ... else` biểu đạt quy tắc: thử khớp mẫu; nếu khớp thì tiếp tục thực thi; nếu không khớp thì chạy khối `else` rồi kết thúc luồng hiện tại.

Sơ đồ luồng điều khiển:

```
   let Ok(x) = h("s") else e:
        │
        ├─ khớp Ok  ──> x = "s", chạy tiếp các dòng sau
        │
        └─ khớp Err ──> e = lỗi, chạy khối else, rồi return
```

Ví dụ:

```vis
fn main():
    let h = fn(x): Ok(x)          # hàm chưa chú thích
    let Ok(x) = h("s") else e:    # thử tháo hộp Ok
        print(e)                  # nhánh trượt: in lỗi
        return                    # dừng hàm, không chạy tiếp
    print(x)                      # nhánh khớp: in ruột
```

Ràng buộc ngữ nghĩa quan trọng: khối `else` phải kết thúc hàm (thường bằng `return`). Nếu không kết thúc, chương trình sẽ tiếp tục trong trạng thái `x` chưa được gán hợp lệ.

### 3. Vấn đề: biến `x` có thể mang `{error}` ở dạng trần

Khi một hàm chưa được chú thích kiểu đầy đủ, phần ruột lấy ra từ `Ok(x)` có thể có kiểu `{error}`. Thuật ngữ "trần" ở đây chỉ `{error}` đứng một mình, không nằm lồng trong cấu trúc như `list[...]` hay `Result[...]`.

Sơ đồ so sánh:

```
   {error} trần          {error} lồng
   ┌──────────┐          ┌──────────────────┐
   │ {error}  │          │ list[{error}]    │
   └──────────┘          └──────────────────┘
   cổng cũ có thể bỏ sót  cổng cũ phát hiện được
   (do không có vỏ)       (do nằm trong vỏ)
```

Ví dụ minh họa rủi ro:

```vis
fn main():
    let h = fn(x): Ok(x)          # chưa chú thích
    let Ok(x) = h("s") else e:    # x nhận ruột, kiểu là {error} trần
        print(e)
        return
    let w: int = x                # ép x vào biến kiểu int
    print(w)                      # trong phiên bản hiện tại: bị chặn bởi VS0412
```

Diễn giải: cổng kiểm tra kiểu cuối trước đây tập trung chặn `{error}` nằm lồng trong cấu trúc, nhưng có thể bỏ sót `{error}` trần vì một số trường hợp trần là hợp lệ (chẳng hạn ô kiểu ảo đã được điền tên đích). Điều này tạo nguy cơ "sai lặng": giá trị chuỗi bị ép vào vị trí cần `int` mà không bị báo lỗi. Trong phiên bản hiện tại (0.12.0), trình kiểm tra đã chặn trường hợp này bằng lỗi `VS0412` thay vì cho in lặng.

### 4. `pat_err_sym`: cờ dấu vết nguồn gốc

`pat_err_sym` là cờ gắn trên biến để ghi nhận nguồn gốc: biến này được trích ra từ một mẫu mà phần tử mang `{error}` trần. Cờ này không mô tả "kiểu hiện tại trông như thế nào" mà trả lời câu hỏi "biến sinh ra từ đâu".

Sơ đồ khái niệm:

```
   biến x
   ┌─────────────────────────┐
   │ giá trị: "s"            │
   │ kiểu hiện tại: {error}  │
   │ nhãn: pat_err_sym = có  │  <-- dấu vết nguồn gốc
   └─────────────────────────┘
```

Giải thích tên gọi:

| Thành phần | Ý nghĩa |
|---|---|
| `pat` | pattern (mẫu) |
| `err` | error (lỗi/`{error}`) |
| `sym` | symbol (ký hiệu/biến) |

Có thể hiểu gọn: "cờ báo biến được trích từ mẫu có nguồn gốc `{error}`". Khi chủ thể đã được chú thích kiểu rõ ràng, không cần gắn cờ này.

### 5. Bốn bước gắn và đọc dấu vết

Cơ chế dấu vết vận hành qua bốn bước:

```
   let Ok(x) = h("s")
        │
        ├─ 1. Gắn cờ tại lá Bind (chỗ buộc tên x trong mẫu)
        │
        ├─ 2. Chụp ảnh môi trường biến (snapshot EnvSnap)
        │
        ├─ 3. Gỡ cờ nếu biến được gán lại giá trị "sạch"
        │
        └─ 4. Cổng kiểm tra kiểu cuối đọc cờ ở vế trần
```

Diễn giải từng bước:

1. **Gắn cờ tại lá `Bind`**: khi mẫu gán tên `x` cho phần ruột, trình kiểm tra gắn `pat_err_sym` nếu nguồn gốc còn `{error}` trần. "Lá `Bind`" là điểm tận cùng trong mẫu nơi tên biến được buộc.
2. **Chụp ảnh môi trường (`EnvSnap`)**: hệ thống lưu ảnh chụp trạng thái biến để sau khi ra khỏi phạm vi (ví dụ khối `if let Ok(x) = ...:`) vẫn biết biến nào còn dấu vết.
3. **Gỡ cờ khi gán lại sạch**: nếu biến được gán một giá trị mới đã xác định rõ, cờ cũ phải được gỡ để tránh phạt oan.
4. **Đọc cờ ở cổng cuối**: khi gặp phép ép kiểu ở vế trần, nếu biến còn dấu vết thì `{error}` trần được xem là bẩn và bị chặn.

Ví dụ minh họa bước gắn và tính bền vững của dấu vết trong phạm vi:

```vis
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:    # 1. gắn dấu vết cho x tại lá Bind
        print(e)
        return
    print(x)                      # 2. sau khối vẫn còn dấu vết nhờ snapshot
    # let x = 5                   # 3. nếu gán lại, dấu vết cũ phải được gỡ
```

### 6. Bí danh: dấu vết đi theo giá trị, không đi theo tên

**Bí danh** (alias) là tên khác trỏ tới cùng một giá trị, ví dụ `let y = x`. Nếu dấu vết chỉ gắn trên tên `x`, việc đổi tên sẽ làm mất dấu vết và tạo kẽ hở kiểm tra. Do đó, dấu vết phải đi theo giá trị.

Sơ đồ:

```
   x  ──── let y = x ────>  y
   │                        │
   └─ giá trị "s"           └─ vẫn là "s"
   └─ dấu vết pat_err_sym   └─ dấu vết đi theo giá trị
```

Ví dụ:

```vis
# (tiếp nối ví dụ Ok(x) ở trên — x đã có dấu vết pat_err_sym)
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let y = x                # y là bí danh của x, cùng giá trị "s"
    let w: int = y           # ép bí danh y vào vị trí cần int
    print(w)                 # bị chặn: dấu vết đi theo qua bí danh
```

Trong phiên bản hiện tại (0.12.0), trường hợp bí danh qua biến (`let y = x`) đã được kiểm soát. Trường hợp còn mở là bí danh được lưu qua cấu trúc chứa (container) như danh sách hoặc bản đồ, rồi đọc lại phần tử (ví dụ `let ys = [x]` rồi dùng `ys[0]`).

### 7. Ba hướng sử dụng của biến có dấu vết

Một biến có dấu vết không bị cấm sử dụng nói chung; điều bị cấm là **ép** nó vào vị trí có ràng buộc kiểu rõ ràng khi nguồn gốc còn bẩn.

Sơ đồ:

```
   x có dấu vết
      │
      ├─ 1. let w: int = x         ──> bị chặn (VS0412)
      │
      ├─ 2. Ok(x) vào Result[int]  ──> bị chặn (VS0412)
      │
      └─ 3. print(x), x.upper()    ──> được phép
```

Diễn giải:

- **Hướng 1 — Ép trực tiếp vào kiểu tường minh**: bị chặn vì cổng kiểm tra đọc được dấu vết ở vế trần.
- **Hướng 2 — Gói lại qua hàm dựng có biên kiểu rõ**: vẫn bị chặn, vì giá trị `x` mang dấu vết được đưa vào vị trí đòi hỏi `int`.
- **Hướng 3 — Dùng tự do**: được phép, vì không có phép ép vào biên kiểu tường minh; việc sử dụng diễn ra theo cơ chế kiểm tra tại thời điểm chạy.

### 8. Trường hợp đối chiếu sạch: chủ thể đã có chú thích kiểu

Khi hàm nguồn đã khai báo kiểu rõ ràng, phần ruột lấy ra từ `Ok(...)` có kiểu xác định và không cần gắn dấu vết.

Sơ đồ:

```
   h2(x: str) -> Result[str, str]
        │
        └─ chủ thể ghi rõ ruột là str
                │
                └─ Ok(x) cho x = str sạch, không cần dấu vết
```

Ví dụ:

```vis
fn h2(x: str) -> Result[str, str]:   # hàm ghi rõ: ruột là str
    Ok(x)

fn main():
    let Ok(x) = h2("s") else e:      # tháo ra thì x là str rõ ràng
        print(e)
        return
    let w: str = x                   # ép vào str -> đúng
    print(w)                         # in: s
```

Nhận xét: nếu ép `x` sang `int` trong trường hợp này, lỗi (nếu có) đến từ việc không tương thích kiểu `str` với `int`, chứ không phải từ cơ chế dấu vết `pat_err_sym`.

### 9. Những hiểu nhầm thường gặp

1. **"Biến có dấu vết `pat_err_sym` là biến sai."** Không chính xác. Biến vẫn có thể được dùng tự do (in ra, gọi phương thức phù hợp). Dấu vết chỉ khiến cổng kiểm tra kiểu cuối từ chối phép ép vào biên kiểu tường minh khi nguồn gốc còn bẩn.
2. **"Đổi tên qua `let y = x` sẽ xóa được dấu vết."** Không chính xác. Dấu vết đi theo giá trị qua bí danh.
3. **"Mẫu `Ok(x)` luôn tạo ra dấu vết."** Không chính xác. Dấu vết chỉ cần thiết khi chủ thể còn mang `{error}` trần. Nếu chủ thể đã có chú thích kiểu rõ ràng, biến nhận được có thể sạch ngay từ đầu.

## Ví dụ minh hoạ

### Ví dụ A — Ép trực tiếp vào kiểu tường minh (bị chặn)

```vis
# Hướng 1 — ép trần, bị chặn
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let w: int = x        # VS0412: cổng kiểm tra đọc dấu vết ở vế trần
    print(w)
```

### Ví dụ B — Gói lại qua hàm dựng có biên kiểu rõ (bị chặn)

```vis
# Hướng 2 — ép qua constructor, cũng bị chặn
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let r: Result[int, str] = Ok(x)   # gói x vào vị trí đòi hỏi int
    print(r)                           # vẫn VS0412, vì x còn dấu vết
```

### Ví dụ C — Dùng tự do, không ép kiểu (được phép)

```vis
# Hướng 3 — dùng tự do, được phép
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    print(x)           # chỉ in ra, không ép kiểu -> in s
    print(x.upper())   # gọi phương thức chuỗi trên x -> in S
```

### Ví dụ D — Bí danh mang theo dấu vết

```vis
# (tiếp nối ví dụ Ok(x) ở trên — x đã có dấu vết pat_err_sym)
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let y = x                # y là bí danh của x
    let w: int = y           # ép bí danh y vào vị trí cần int
    print(w)                 # phải bị chặn: dấu vết đi theo qua bí danh
```

### Ví dụ E — Nguồn đã có chú thích kiểu (không cần dấu vết)

```vis
fn h2(x: str) -> Result[str, str]:   # hàm ghi rõ: ruột là str
    Ok(x)

fn main():
    let Ok(x) = h2("s") else e:      # x là str rõ ràng
        print(e)
        return
    let w: str = x                   # ép vào str -> đúng
    print(w)                         # in: s
```

## Bài tập/kiểm chứng

### Câu hỏi tự kiểm tra

1. Trong `let Ok(x) = h("s") else e:`, biến `x` và `e` lần lượt tương ứng với phần nào của giá trị?
2. Vì sao `let w: int = x` bị chặn trong khi `print(x)` được phép, dù cùng một biến `x`?
3. Sau khi thực hiện `let y = x`, phép `let w: int = y` có được chấp nhận không? Vì sao?
4. Dấu vết `pat_err_sym` trả lời câu hỏi "kiểu hiện tại là gì" hay "biến sinh ra từ đâu"?
5. Nếu sau khi trích mẫu ta gán lại `x = 5`, dấu vết cũ nên còn hiệu lực hay phải được gỡ?

### Gợi ý đáp án

1. `x` là phần bên trong của nhánh `Ok` (trường hợp thành công). `e` là phần bên trong của nhánh `Err` (trường hợp lỗi), chỉ có ý nghĩa trong khối `else`.
2. `print(x)` không ép `x` vào một biên kiểu tường minh, nên không vi phạm ràng buộc kiểu đích. Ngược lại, `let w: int = x` ép `x` vào biên `int`; vì `x` còn dấu vết nguồn gốc `{error}` trần, cổng kiểm tra chặn phép gán này.
3. Không được chấp nhận. Dấu vết đi theo giá trị qua bí danh `y`, nên cổng kiểm tra vẫn nhận biết được nguồn gốc không an toàn.
4. Dấu vết trả lời câu hỏi "biến sinh ra từ đâu" (nguồn gốc của giá trị), không phải chỉ mô tả hình thức kiểu tại thời điểm quan sát.
5. Phải được gỡ. Khi biến được gán lại bằng giá trị sạch, việc giữ dấu vết cũ sẽ gây báo lỗi oan.

### Kiểm chứng thực hành

- Chạy Ví dụ A và xác nhận trình biên dịch/trình kiểm tra báo lỗi `VS0412`.
- Chạy Ví dụ C và xác nhận chương trình in `s` rồi `S`.
- Chạy Ví dụ E và xác nhận chương trình in `s`.
- Thử sửa Ví dụ A bằng cách thêm chú thích kiểu cho hàm nguồn (theo mẫu Ví dụ E) để quan sát dấu vết không còn cần thiết.

## Tham chiếu

- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs:513` — ca kiểm thử tương ứng với tình huống ép biến trích mẫu vào kiểu `int` (bị `VS0412`), đối chiếu với trường hợp có chú thích kiểu và trường hợp dùng tự do.
- `crates/vis-types/src/tyck/flow.rs:21` — cấu trúc ảnh chụp môi trường (`EnvSnap`) lưu dấu vết liên quan đến mẫu và các ký hiệu sinh ra trong quá trình kiểm tra luồng.
- `crates/vis-types/src/tyck/hop/coerce.rs` — hàm kiểm tra kiểu cuối (`kiem_kieu_cuoi`), nơi cổng kiểm tra đọc dấu vết ở vế trần.

### Ghi chú về phạm vi

- Bài học mô tả hành vi ở mức ngôn ngữ và cơ chế kiểm tra kiểu của ViScript 0.12.0.
- Trường hợp bí danh qua biến đã được kiểm soát; trường hợp truyền giá trị có dấu vết qua cấu trúc chứa (ví dụ danh sách/bản đồ) rồi truy xuất phần tử là tình huống cần tiếp tục theo dõi trong các phiên bản tiếp theo.
