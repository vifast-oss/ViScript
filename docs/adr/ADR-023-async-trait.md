<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-023 — `async fn` trong trait và cơ chế phân phối động (`dyn Trait`) cho phương thức bất đồng bộ

## Tóm tắt

Tài liệu này ghi nhận quyết định thiết kế cho phép khai báo `async fn` trong thân `trait`, đồng thời xác lập cơ chế kiểm tra chữ ký và cơ chế phân phối động khi gọi phương thức bất đồng bộ qua `dyn Trait`. Quyết định được chốt bởi `VD-875` và được hiện thực thông qua `ST-845` (bao gồm `ST-845b` cho trường hợp `spawn d.m()`). Phạm vi thay đổi không bổ sung API mới, không thêm phụ thuộc, không dùng `unsafe`, đồng thời giữ nguyên các ràng buộc tương thích đã có: `VBC1 VERSION = 2`, `Value = 32B`, `API-STD = 420/27`, `API-CODES = 57`.

## Bối cảnh

Trước quyết định này, ViScript đã hỗ trợ `async` cho hàm cấp tệp, phương thức trong `impl` và `cmd` (theo `VD-284`/`ST-302`). Đồng thời, cơ chế `dyn Trait` đã tồn tại trong hệ thống (theo `ST-412c`/`ADR-014`). Khoảng trống còn lại là việc biểu diễn phương thức bất đồng bộ ngay trong hợp đồng `trait`, bảo đảm quy tắc khớp chữ ký giữa `trait` và `impl`, và bảo đảm đường đi thực thi (interpreter/VM) trả về giá trị có ngữ nghĩa đúng khi gọi động.

Bài toán cần giải quyết không chỉ là chấp nhận cú pháp, mà còn phải bảo toàn tính tương thích của định dạng artifact/module hiện hành. Cụ thể, lời giải không được làm thay đổi bố cục artifact (`VBC1 VERSION = 2`) và không được làm thay đổi biểu diễn giá trị chạy (`Value = 32B`). Ngoài ra, hành vi giữa interpreter và VM cần giữ tương đương quan sát được đối với các trường hợp được quy định.

## Quyết định

### 1. Cú pháp được chấp nhận

- Cho phép `async fn` trong thân `trait`, bao gồm cả phương thức không có thân mặc định và phương thức có thân mặc định bất đồng bộ.
- Không mở cú pháp `async trait T:`; dạng khai báo này vẫn bị từ chối với `VS0415`.
- Quy tắc `async` ở cấp tệp/`impl`/`cmd` giữ nguyên như hiện trạng `ST-302`.
- Bộ phân tích cú pháp cho mục `trait` chấp nhận vòng lặp tiền tố `pub`/`async` trước `fn` theo cùng mẫu với cấp tệp; cấu trúc HIR hiện có (`HFn.is_async`) được tái sử dụng, không thay đổi cấu trúc dữ liệu.

### 2. Biểu diễn chữ ký và quy tắc khớp

- `TraitMethodSig` được bổ sung trường `is_async: bool` (`vis-hir/src/ty.rs`).
- `PhuongThucTrait` được bổ sung phần tử cuối `is_async: bool`; các điểm thu thập/kiểm tra/lan truyền tương ứng (`collect_trait`, `kiem`, `sieu` khi làm phẳng, `co_so` cho `Show`/`Error` với giá trị `false`, và bộ nạp xuyên module) được cập nhật đồng bộ.
- Khi kiểm tra kiểu cho lời gọi qua `dyn Trait` hoặc qua ràng buộc `[T: Trait]`, nếu phương thức là bất đồng bộ thì kiểu trả về được bọc thành `Task[ret]`.
- Chặn `VS0415` cho `FnKind::TraitMethod` được gỡ bỏ trong phạm vi cho phép `async fn` trong trait.
- Sự lệch pha `async` giữa trait và impl được xem là lệch chữ ký và báo `VS0412` (không thêm mã chẩn đoán mới):
  - trait khai báo `async`, impl khai báo đồng bộ: báo thiếu `async` như trait tương ứng;
  - trait khai báo đồng bộ, impl khai báo `async`: báo thừa `async` so với khai báo đồng bộ của trait.
- Đối số gọi theo tên (`--tên`) trên lời gọi phương thức async áp dụng cùng quy tắc với hàm async cấp tệp (đã được mở ở `ST-844`).

### 3. Cơ chế thực thi khi gọi động (`call_dyn_method`)

- **Interpreter**: khi hàm đích có `HFn.is_async`, interpreter tạo tác vụ thông qua `Scheduler::tao(sym, all, ten, span)` và trả về `Value::Task`, không thực thi trực tiếp thân hàm theo đường đồng bộ.
- **VM**: do `Module` không mang cờ async và bố cục artifact không được thay đổi (`VBC1 = 2`), siêu dữ liệu async được mã hóa bằng **hậu tố `$async` trong `Func.name`**:
  - bộ sinh mã đặt tên `ImplMethod`/wrapper mặc định bất đồng bộ thành `{Type}::{method}$async`;
  - `fmap_ten`/compiler vẫn dùng tên trơn, nên lời gọi tĩnh không đổi;
  - `Vm::new` bóc hậu tố khi dựng `dyn_methods` và ghi cờ vào bảng RAM `dyn_async`;
  - `call_dyn_method` khi gặp cờ async sẽ tạo tác vụ (`sched.tao(fi, all, ten, span)`);
  - `ten_than` bóc `$async` để thông điệp `VS0506` giữ dạng tên sạch.
- `encode_func` đã tuần tự hóa `Func.name`, do đó siêu dữ liệu này đi qua cache mà không cần thêm trường vào `Module`/`Func`, không đổi `MAGIC`/`VERSION`/bảng thẻ.
- Nhãn cache/`PHIEN_BAN` được đổi để artifact cũ (tên trơn) tự vô hiệu. Hệ quả tương thích đã được ghi nhận: binary cũ đọc artifact mới có thể không khớp `dyn_methods` đối với method async (bẫy lỗi rõ ràng), nhưng không tạo hành vi chạy sai ngầm.

### 4. Thân mặc định bất đồng bộ và siêu trait

- Wrapper cho thân mặc định sao chép nguyên `HFn` từ `trait_defaults` (bao gồm `is_async` và `self: dyn Trait`); bộ sinh mã nhận diện async qua `HItem::Impl` như với phương thức thông thường.
- Quá trình làm phẳng siêu trait sao chép `TraitMethodSig` (đã chứa `is_async`), không yêu cầu cơ chế bổ sung.
- Lời gọi tĩnh `d.m()` trên giá trị kiểu `dyn Trait` trả về `Task[ret]`; biểu thức `await d.m()` thực thi đúng thân phương thức tương ứng.

### 5. `spawn d.m()`

- Trước khi hoàn tất `ST-845b`, `spawn` chỉ nhận biểu thức gọi có callee là `Var` (tên hàm async).
- `ST-845b` bổ sung đường `$spawn_dyn` cùng `Host::spawn_dyn_method` và nhánh khung đánh giá tương ứng, xuyên qua parser/tyck/lower/codegen/interp/VM. Nhờ đó, `spawn d.m()` được hỗ trợ đầy đủ.
- `ST-845` chốt ADR và hiện thực async trait + `await` trên `dyn`; `ST-845b` hoàn tất phần `spawn d.m()`.
- Đối số theo tên (`--tên`) cho `spawn d.m()` vẫn báo `VS0412` rõ ràng (trường hợp closure đã được hỗ trợ ở `ST-844c2`).

### 6. Trường hợp kiểm thử làm cơ sở chấp nhận

Các trường hợp kiểm thử đỏ-trước được dùng làm tiêu chí xác nhận hành vi:

1. `trait` async + `impl` async; `await d.m()` qua `dyn` trả kết quả đúng; hành vi interpreter tương đương VM.
2. Trait async nhưng impl đồng bộ (hoặc ngược lại) bị chẩn đoán `VS0412`.
3. Thân mặc định async trong trait (không override) thực thi đúng.
4. Phương thức async của siêu trait được gọi đúng qua `dyn Sub`.
5. `async trait T:` vẫn bị từ chối bởi `VS0415`.
6. Cache-hit: chạy `--vm` hai lần không có `--no-cache`, lần hai vẫn tạo `Task` (chứng minh hậu tố `$async` sống qua encode/decode).
7. `spawn d.m()` chạy đúng và tương đương interpreter/VM (đã xác nhận ở `ST-845b`).

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Tính nhất quán ngữ nghĩa**: mở rộng `async` vào trait theo cùng mô hình đã có ở hàm/method/cmd giúp giảm phân mảnh quy tắc ngôn ngữ; việc bọc `Task[ret]` ở ngữ cảnh gọi động giữ đúng mô hình bất đồng bộ hiện hành.
2. **Tương thích định dạng thực thi**: việc mã hóa trạng thái async bằng hậu tố tên hàm (`$async`) cho phép truyền tải siêu dữ liệu cần thiết qua `Func.name` đã được serialize sẵn, từ đó tránh thay đổi bố cục `Module`/`Func` và giữ nguyên `VBC1 VERSION = 2`.
3. **Khả năng chẩn đoán và bảo trì**: quy tắc lệch `async` được quy về `VS0412` (lệch chữ ký) giúp người dùng nhận thông điệp nhất quán; việc bóc hậu tố khi dựng thông điệp lỗi tránh lộ chi tiết mã hóa nội bộ.
4. **Tương đương thực thi**: cùng một quyết định được áp cho cả interpreter và VM, với kiểm thử tương đương interp ≡ VM cho các đường đi chính.

### Phương án thay thế đã cân nhắc hoặc bị loại

1. **Cho phép `async trait T:` ở mức khai báo trait**: không được chọn; cú pháp này vẫn bị giữ ở trạng thái bị từ chối (`VS0415`) để không mở rộng bề mặt ngôn ngữ ngoài phạm vi cần thiết.
2. **Thêm trường async vào `Module`/`Func`**: không được chọn vì làm thay đổi biểu diễn/định dạng và tạo áp lực tương thích artifact; phương án hậu tố `$async` trong `Func.name` được chọn do tận dụng đường serialize hiện có.
3. **Giữ giới hạn `spawn` chỉ với callee dạng `Var`**: đây là trạng thái trước `ST-845b`; phương án cuối cùng đã mở rộng sang `spawn d.m()` bằng đường đi chuyên biệt (`$spawn_dyn`) để đạt tính đầy đủ cho trường hợp phân phối động.
4. **Chấp nhận lệch `async` trait/impl như một mã lỗi mới**: không được chọn; quyết định hiện hành ánh xạ về `VS0412` để thống nhất với nhóm lỗi lệch chữ ký.

## Hệ quả

### Hệ quả tích cực

- Người dùng có thể mô tả hợp đồng bất đồng bộ trực tiếp ở mức trait và sử dụng thống nhất qua `impl`, ràng buộc generic, và `dyn Trait`.
- Đường gọi động cho phương thức async hoạt động nhất quán giữa interpreter và VM, bao gồm trường hợp `await d.m()` và `spawn d.m()`.
- Thân mặc định async và phương thức async kế thừa qua siêu trait tiếp tục hoạt động mà không đòi hỏi cơ chế riêng.

### Hệ quả và đánh đổi

- Hậu tố `$async` là chi tiết mã hóa nội bộ có thể lộ ra nếu không được chuẩn hóa ở tầng chẩn đoán; rủi ro này được giảm thiểu bằng việc bóc hậu tố trong `ten_than` và kiểm thử `VS0506`.
- Việc thay đổi nhãn cache/`PHIEN_BAN` làm vô hiệu artifact cũ. Trường hợp binary cũ đọc artifact mới có thể gặp lỗi không khớp `dyn_methods` đối với method async (trap rõ), nhưng không phát sinh chạy sai ngầm; đây là đánh đổi tương thích đã được ghi nhận.
- Cần bảo đảm mọi đường gọi qua bound `T: Trait` đều bọc `Task` đúng cách cho phương thức async; rủi ro này được kiểm soát bằng kiểm thử chuyên biệt.
- Cần giữ tính đúng cho các trường hợp thân mặc định async và gọi `self.m` trong ngữ cảnh động; các kiểm thử tương ứng là bắt buộc.

## Trạng thái

**ACCEPTED** — quyết định đã được chốt bởi `VD-875`; phần async trait và `await` trên `dyn` được hiện thực trong `ST-845`, và phần `spawn d.m()` được hoàn tất trong `ST-845b`.

## Tham chiếu

- Tài liệu quyết định nguồn: `docs/adr/ADR-023-async-trait.md`
- Căn cứ quyết định và hiện thực: `VD-875`, `VD-284`/`ST-302`, `ST-412c`/`ADR-014`, `ST-844`, `ST-844c2`, `ST-845`, `ST-845b`
- Tài liệu liên quan: `docs/xu-ly-trait.md`
- Mã chẩn đoán được nhắc đến trong quyết định: `VS0412`, `VS0415`, `VS0506`, `VS0508`
- Ràng buộc tương thích nêu trong quyết định: `VBC1 VERSION = 2`, `Value = 32B`, `API-STD = 420/27`, `API-CODES = 57`
