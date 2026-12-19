<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Học theo từng bài - 23 bài chạy được ngay

**Tiếng Việt** · [English](../../en/guide/tour.md) · [日本語](../../ja/guide/tour.md) · [简体中文](../../zh/guide/tour.md) · [한국어](../../ko/guide/tour.md)

Lộ trình gồm 23 bài theo đúng thứ tự học: mỗi bài thêm một hoặc hai khái niệm mới, tái dùng khái niệm của các bài trước. Bấm **Chạy bài này trên playground** để nạp mã nguồn nguyên văn của bài vào ô soạn thảo rồi Chạy ngay tại chỗ, không cần cài đặt gì. Nếu gặp lỗi, xem trang **Lỗi thường gặp**.

Kết quả mong đợi ghi dưới mỗi bài là các chuỗi mà bài đó phải in ra; chỉ cần thấy các chuỗi đó trong khung stdout là bài đã chạy đúng.

## Bài 1 - Xin chào (cấp độ 1/5)

In ra màn hình một dòng chữ đầu tiên bằng print. Một dòng duy nhất, không biến, không hàm: đây là mốc để thấy nút Chạy hoạt động.

<!-- vis:example id="xin-chao" -->

Bạn sẽ thấy: `Xin chào, ViScript!`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=xin-chao)

## Bài 2 - Biến đổi được: var, const và vòng lặp khoảng (cấp độ 1/5)

`var` đổi được giá trị trong khi `let` thì không, `const` là hằng buộc ghi kiểu, và `for i in 0..4` chạy từ 0 tới 3 (không gồm 4) còn `0..=3` thì gồm cả 3.

<!-- vis:example id="var-vong-lap" -->

Bạn sẽ thấy: `tổng 0..4: 6`, `tổng 0..=3: 6`, `đếm ngược: 3`, `phí trái: 30000`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=var-vong-lap)

## Bài 3 - Số có đơn vị (cấp độ 1/5)

Khám phá số có đơn vị: cộng dung lượng và thời lượng khác đơn vị vẫn đúng kết quả. Đơn vị đo là một phần của kiểu: dung lượng và thời lượng cộng được với nhau theo cùng loại.

<!-- vis:example id="don-vi" -->

Bạn sẽ thấy: `2.02kb`, `2h30m`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=don-vi)


## Bài 4 - Đặt tên tiếng Việt có dấu (cấp độ 2/5)

ViScript cho đặt tên biến, tham số và hàm bằng tiếng Việt có dấu: viết tên sách, số lượng hay tổng tiền như vẫn gọi hằng ngày thay vì phải bỏ dấu. Bài này cũng chứng minh tên hàm và tham số có dấu dùng như tên thường.

<!-- vis:example id="ten-tieng-viet" -->

Bạn sẽ thấy: `Thành tiền: 255`, `Xin chào, Minh!`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=ten-tieng-viet)

## Bài 5 - Nhập dữ liệu từ bàn phím (cấp độ 2/5)

Đọc dữ liệu người dùng nhập bằng `io.eprint` để in câu hỏi và `io.read_line` để đọc một dòng, xử lý cả trường hợp chưa nhập gì bằng giá trị mặc định.

<!-- vis:example id="nhap-ban-phim" -->

Bạn sẽ thấy: `Xin chào, bạn!` khi ô nhập còn trống; gõ `Minh` và `18` vào ô dữ liệu đầu vào ở sân chơi thì kết quả là `Xin chào, Minh!` và `Tuổi: 18`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=nhap-ban-phim)

## Bài 6 - Hàm đầu tiên (cấp độ 2/5)

Định nghĩa hàm có kiểu rõ ràng và dùng hàm để chào một người và bình phương một số. Hàm khai báo kiểu rõ ràng; biểu thức cuối thân hàm là giá trị trả về, không cần return.

<!-- vis:example id="ham" -->

Bạn sẽ thấy: `Chào Minh, hẹn gặp lại!`, `49`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=ham)

## Bài 7 - Danh sách và biến đổi (cấp độ 2/5)

Dùng map, filter và sum để biến đổi và rút gọn một danh sách số. Ba dòng thực thi gồm hết ý tưởng: biến đổi từng phần tử, lọc theo điều kiện, rồi rút gọn.

<!-- vis:example id="danh-sach" -->

Bạn sẽ thấy: `[2, 4, 6, 8]`, `10`, `Some(1)`, `None`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=danh-sach)

## Bài 8 - Chuỗi Unicode (cấp độ 2/5)

Tách chuỗi thành từng ký tự Unicode, đảo ngược chuỗi và kiểm tra palindrome. Chuỗi được tách thành các scalar Unicode (ký tự), nên emoji và tiếng Việt có dấu đều xử lý đúng.

<!-- vis:example id="chuoi-unicode" -->

Bạn sẽ thấy: `tpircSiV`, `madam palindrome=true`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=chuoi-unicode)

## Bài 9 - Tổng hợp danh sách và map (cấp độ 3/5)

Tính tổng bằng reduce, sắp xếp giảm dần và đảo ngược map mã vùng. Hai kỹ năng trước hợp lại: gộp danh sách bằng reduce và dùng map với khoá chuỗi.

<!-- vis:example id="tong-hop" -->

Bạn sẽ thấy: `tổng: 305`, `đảo mã: {1: Bắc, 2: Nam, 3: Trung}`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=tong-hop)

## Bài 10 - Kiểm tra phiên bản (cấp độ 3/5)

So sánh các phiên bản với mốc tối thiểu và phân loại đạt, cũ hơn hay không hợp lệ. Điều kiện và vòng lặp trong một bài có kết quả đọc được: đạt, cũ hơn, hay không hợp lệ.

<!-- vis:example id="version-gate" -->

Bạn sẽ thấy: `1.10.0-rc.1 đạt`, `01.0.0 không hợp lệ`, `build bị bỏ qua: 0`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=version-gate)

## Bài 11 - Báo cáo doanh số (cấp độ 3/5)

Gom doanh số theo khu vực, đếm tần suất và dùng gcd, lcm và kiểm tra số nguyên tố. Dữ liệu nằm trong hai danh sách song song; bài gom theo khu vực và đếm tần suất xuất hiện.

<!-- vis:example id="bao-cao-so" -->

Bạn sẽ thấy: `Bắc: 240`, `tổng: 520`, `97 nguyên tố? true`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=bao-cao-so)

## Bài 12 - Báo cáo TSV trong bộ nhớ (cấp độ 4/5)

Đọc dữ liệu TSV từ một chuỗi, cộng doanh thu theo khu vực và ghi lại thành TSV. Dữ liệu nằm trong một chuỗi vẫn xử lý được như một bảng: tách dòng, cộng dồn theo khu vực, ghi lại.

<!-- vis:example id="tsv-report" -->

Bạn sẽ thấy: `Bắc	150`, `Nam	95`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=tsv-report)

## Bài 13 - Phân tích nhật ký (cấp độ 4/5)

Bóc tách từng dòng log bằng regex, đếm mức log và tính tổng thời gian cùng số lỗi. Mỗi dòng log được bóc bằng regex rồi đếm theo mức độ; đây là bài tách dữ liệu dài nhất trong lộ trình.

<!-- vis:example id="log-analyzer" -->

Bạn sẽ thấy: `lỗi=2 tổng_ms=145`, `INFO=3`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=log-analyzer)

## Bài 14 - Cấu hình TOML và JSON (cấp độ 4/5)

Đọc cấu hình TOML nền, ghi đè bằng JSON merge patch và in cấu hình đã hợp nhất. Cấu hình nền viết bằng TOML, bản ghi đè bằng JSON merge patch: hai định dạng gặp nhau trong một bài.

<!-- vis:example id="toml-config" -->

Bạn sẽ thấy: `port=9090`, `tls=true`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=toml-config)

## Bài 15 - Báo cáo lớp học (tổng hợp) (cấp độ 5/5)

Tổng hợp kiểu Student, điểm tuỳ chọn và kết quả có lỗi thành báo cáo lớp có xếp loại. Bài tổng hợp: kiểu bản ghi, điểm tuỳ chọn kiểu `int?`, `Result` kèm `?`, và dấu `??` lấy mặc định.

<!-- vis:example id="bao-cao-lop" -->

Bạn sẽ thấy: `An: 9 điểm (giỏi)`, `Em: 8 điểm (khá)`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=bao-cao-lop)

## Bài 16 - Bản ghi và cập nhật with (cấp độ 3/5)

Định nghĩa bản ghi ba trường, tạo giá trị bằng `{...}`, tính tổng tiền bằng hàm và tạo bản sao đã sửa một trường bằng `with` mà không đổi bản gốc; kèm so sánh bằng nhau của hai bản ghi và kiểu alias `type Id = int`.

<!-- vis:example id="ban-ghi-with" -->

Bạn sẽ thấy: `Áo thun: 120 x 3 = 360`, `Áo thun: 120 x 5 = 600`, `bản gốc còn 3 chiếc`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=ban-ghi-with)

## Bài 17 - Lỗi có kiểm soát bằng Result (cấp độ 3/5)

Dùng `Result[T, E]` để trả về `Ok` hoặc `Err` thay vì làm chương trình sập. Bài này cho thấy `match` xử lý từng nhánh và toán tử `?` đẩy lỗi lên hàm bao ngoài (chỉ dùng được trong hàm cũng trả `Result`).

<!-- vis:example id="ket-qua-result" -->

Bạn sẽ thấy: `10 / 2: Ok = 5`, `7 / 0: Err = không chia được cho 0 (tử số = 7)`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=ket-qua-result)

## Bài 18 - Enum và match có điều kiện (cấp độ 4/5)

Định nghĩa enum hình có variant mang dữ liệu (một variant hai trường), tính diện tích bằng `match`, mô tả bằng `match` có guard `if`, gộp hai variant cùng dữ liệu bằng or-pattern và dùng nhánh mặc định `_` khi `match` trên số nguyên.

<!-- vis:example id="enum-match" -->

Bạn sẽ thấy: `12.56`, `tròn lớn (r=20)`, `vuông 4 x 4`, `rỗng`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=enum-match)

## Bài 19 - Closure và hàm bậc cao (cấp độ 4/5)

Lambda có thể bắt biến ngoài phạm vi và truyền vào `map/filter/reduce` như giá trị hàm. Bài này còn dùng `set` để loại trùng rồi sắp xếp lại để in kết quả xác định.

<!-- vis:example id="closure-ham-bac-cao" -->

Bạn sẽ thấy: `nhân với factor=3: [3, 6, 9, 12, 15, 18]`, `tổng (reduce + lambda): 21`, `tần suất An=3, Bình=2, Chi=1`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=closure-ham-bac-cao)

## Bài 20 - Bất đồng bộ với async/await (cấp độ 4/5)

Tạo tác vụ bằng `spawn`, chờ kết quả bằng `await` để thấy luồng giá trị đi qua tác vụ. Ví dụ thuần tính toán (không I/O) để quan sát thứ tự chạy hợp tác FIFO.

<!-- vis:example id="bat-dong-bo-async" -->

Bạn sẽ thấy: `đã tạo 2 tác vụ`, `kết quả t1 = 10`, `tổng = 30`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=bat-dong-bo-async)

## Bài 21 - Trait và impl (cấp độ 5/5)

Khai báo trait một phương thức, hai kiểu khác nhau cùng cài trait bằng `impl Trait for Type` và cùng `derives Show`; gọi phương thức qua từng biến và qua hàm nhận giá trị cụ thể để thấy năng lực dùng chung mà mỗi kiểu tự định nghĩa.

<!-- vis:example id="trait-impl" -->

Bạn sẽ thấy: `An được 9 điểm`, `Lan dạy môn Toán`, `Học sinh: An được 9 điểm`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=trait-impl)

## Bài 22 - Đa hình động với dyn Trait (cấp độ 5/5)

Một danh sách `list[dyn Showable]` chứa cả học sinh lẫn giáo viên: vòng lặp gọi chung `render()` mà không cần phân biệt kiểu cụ thể, và một hàm nhận `dyn Showable` thay cho hai hàm riêng cho từng kiểu.

<!-- vis:example id="dyn-trait" -->

Bạn sẽ thấy: `An được 9 điểm`, `Lan dạy môn Toán`, `Giới thiệu: An được 9 điểm`, `sĩ số nhóm: 2`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=dyn-trait)

## Bài 23 - Kênh chan giữa các tác vụ (cấp độ 5/5)

Task `produce` gửi ba giá trị qua kênh `chan[int](4)` rồi `close()`; chương trình chính nhận theo FIFO bằng `recv()`, cộng dồn cho tới khi nhận `None`.

<!-- vis:example id="kenh-chan" -->

Bạn sẽ thấy: `nhận 10`, `đã nhận 3 giá trị, tổng = 60`.

[Chạy bài này trên playground](https://viscript.vifast.org/playground?lesson=kenh-chan)

---

## Ghi chú cho `v0.13.0` (phát hành 2026-12-19)

Ngoài các bài học trên, `v0.13.0` bổ sung (xem [`../../SPEC.md`](../../SPEC.md) và
[`../nang-cap-0.12-len-0.13.md`](../nang-cap-0.12-len-0.13.md)):

- `std/time` có `time.zone_offset(ms, tz)` / `time.format_rfc3339_zone(ms, tz)` cho IANA/DST (đọc TZif;
  thiếu tzdb/Windows/WASI ⇒ `Err`; chưa có kiểu `datetime`/`instant`/`timezone`).
- `stream[T]` có 22 phương thức lõi (thêm `flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`,
  `zip`, `fold`, `any`, `all`, `find`, `last`, `nth`; `ST-1415` thêm `try_collect`/`try_for_each` cho
  `stream[Result[T,E]]` dừng sớm ở `Err`; từ `ST-1423` `flat_map` nhận cả callback trả `stream[U]`, bung lười).
- `derives Default, Ord, Hash` cho `type`/`enum`: `T.default()`/`T.default[int]()`, `x.cmp(y)`, `x.hash()`,
  bound `[T: Ord]`/`[T: Hash]`; chưa có `#[default]`, `float`/`fn` bị chối cho `Ord`/`Hash`.
- `vis run --profile <tệp>` ghi hồ sơ JSON một dòng sau runtime (subset tối thiểu; chưa có DAP/coverage).
