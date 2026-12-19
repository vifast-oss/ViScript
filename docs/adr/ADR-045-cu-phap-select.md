<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-045 — Cú pháp `select:` cho nhiều kênh/timer/else

- **Trạng thái**: `ACCEPTED` (2026-12-20, `v0.15.0`, `VD-1037`/`ST-1441`).

## Quyết định

1. **Cú pháp** (khối thụt lề như `match:`, không dùng `{}` vì ViScript không có khối ngoặc nhọn):
   `select:` nhận một hoặc nhiều nhánh, mỗi nhánh là một trong:
   `recv <kênh> [as <pattern>] [if <guard>]:`, `send <kênh>, <giá trị> [if <guard>]:`,
   `await <Task[T]> [as <pattern>] [if <guard>]:`, `timeout <ms> [if <guard>]:`, `else:`. `select` là **soft keyword**: chỉ nhận ở đầu câu khi
   theo sau trực tiếp bởi `:`; `select`/`select(...)` còn là định danh/hàm lệnh bình thường.
2. **Ngữ nghĩa**:
   - Khi vào `select`, đánh giá **một lần** kênh, giá trị gửi, `ms` và guard theo thứ tự nhánh nguồn;
     nhánh có guard false bị loại khỏi lượt chọn.
   - Quét các nhánh kênh đang hoạt động theo thứ tự xoay vòng tất định (`select_turn` tăng mỗi lượt
     chọn) — fairness giữa các kênh luôn sẵn sàng.
   - `recv` trên kênh có giá trị/đã đóng là sẵn sàng; `recv ... as <pattern>` nhận `T?` (`Some(v)` hoặc
     `None` khi kênh đã đóng) qua builtin nội bộ `$select_take`, không tiêu thụ hai lần.
   - `send` chỉ sẵn sàng trên kênh còn mở nhận được giá trị ngay; kênh đã đóng bị bỏ qua (không trap).
   - `await <Task[T]>`: nhánh sẵn sàng khi task đã `Xong`/`Huy` (hoặc đã xong trước khi vào `select`);
     thân nhánh `await` lại task từ cache (lan `VS0506` kèm mã gốc nếu task lỗi); `as <pattern>` bind `T`.
     Khi chờ, scheduler đăng ký `Wait::Task`/`Wait::Event` và gỡ waiter khi thắng/huỷ.
   - Không nhánh kênh nào sẵn sàng: `else` thắng (mặc định); nếu không có `else`, `timeout ms`
     (`ms=0` thăm dò tức thời, `ms>0` hẹn timer reactor; nhiều timeout chọn `ms` nhỏ nhất) rồi mới
     chờ/suspend. Không còn nhánh nào có thể thức và không timeout/else ⇒ deadlock `VS0505`.
   - `select` cần đường frame async; runtime đồng bộ từ chối bằng `VS0501` giống `select_*`.
   - Khi nhánh thắng/trừ khi huỷ: mọi waiter kênh, timer và trạng thái claim được gỡ đúng một lần;
     huỷ task dọn sạch wait-set/result.
3. **Hạ tầng**: tầng hạ sinh HIR hiện có (`let`/`if`/`call`) gọi hai builtin nội bộ tên `$...`
   (`$select_wait` trả chỉ số nhánh thắng; `$select_take` trả `T?`), không thêm HIR variant/opcode/
   `VBC1`, không đổi `API-STD`/`Value` 32B; tyck đặc cách hai tên này và kiểm kiểu từng nhánh. Cả
   interp, VM và CLI (`hir_can_frame`) dùng chung đường frame/runtime; `fmt` giữ nguyên cú pháp.
4. **Giới hạn/non-goal trong lát này**: nhánh `Future` lười trong `select` chưa hỗ trợ (chưa có kiểu
   `Future` công khai; `Task[T]` đã hỗ trợ qua `await`); `WASI` đơn luồng dùng tất định; chưa có
   `select` làm biểu thức; `guard` đánh giá một lần lúc vào, không đánh giá lại khi guard đổi trong lúc chờ.

## Hệ quả & kiểm chứng

- Tương thích ngược với mã dùng `select` như định danh/`select_*` cũ; thêm cú pháp là additive.
- Test `vis-conformance/tests/async_api_it/vs3_select.rs` phủ: chọn kênh recv khác kiểu, `as` bind
  `T?`, send rendezvous với task, timeout khi chờ, timeout-only, else, guard, kênh đóng → `None`,
  fairness 3 kênh/6 lượt, deadlock `VS0505`, huỷ task giữa `select`, `break` trong vòng, chẩn đoán
  kiểu `VS0412` và `select` vẫn là định danh; từ `ST-1442`: `await <Task[T]>` đã xong, chọn giữa
  task và kênh cùng lúc, timeout khi task đang chờ, task lỗi lan `VS0506` và sai kiểu `await 1` ⇒
  `VS0412` — parity byte stdout/exit/diagnostics/snapshot/log interp↔VM.
