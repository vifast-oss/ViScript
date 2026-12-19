<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-035 — Bộ nhớ, `ref[T]`/`weak[T]` và `defer`

- **Trạng thái**: `ACCEPTED` (2026-12-19, triển khai `v0.13.0`, theo chỉ thị chủ dự án và `VD-1006`/`VD-1007`).
- **Bối cảnh**: `v0.12.0` hạ `ref(expr)` thành identity; `ref[T]`/`weak[T]` báo `VS0303`; cần mô hình ô nhớ chia sẻ có chu trình/weak và cleanup xác định cho hướng `1.0`.

## Quyết định

1. **Phương án A — ô nhớ heap + borrow động**: `ref[T]` là handle tới `Rc<RefCell<Value>>` (hoặc ô nhớ tương đương trong runtime); `weak[T]` là `Weak<RefCell<Value>>`. `ref(expr)` tạo ô nhớ thật, **bỏ hẳn identity cũ**; phá vỡ tương thích `v0.12.0` được phép (`VD-1006`).
2. **Thao tác**: `ref[T]` có `get() -> T`, `set(v: T)`, `replace(v: T) -> T`; `weak[T]` có `upgrade() -> ref[T]?`. Borrow đụng nhau trả trap/chẩn đoán rõ (`VS0501`) thay vì panic Rust; không giữ khóa/borrow qua `await` hay tái nhập.
3. **Định danh & hiển thị**: `ref` so sánh theo **danh tính ô nhớ**; `weak` không giữ đối tượng sống; `Show` in `<ref>`/`<weak>`; dữ liệu `Json`/`Send`/worker/WASM từ chối hoặc hỗ trợ an toàn theo kiểm tra tĩnh, không rò rỉ chu trình. `Show`/derive phải chống chu trình.
4. **Bố cục `Value`**: ưu tiên giữ `size_of::<Value>() == 32`; nếu buộc tăng phải ghi số đo, cập nhật VBC1/cache/ABI/WASM trong cùng sóng.
5. **`defer`**: cú pháp `defer <expr>` là từ khoá mềm đầu câu lệnh; thực thi LIFO khi rời lexical scope (bình thường/`return`/`break`/`continue`/`Err` nếu đi qua khối); cấm dùng `return`/`break`/`continue` bên trong thân `defer`; thứ tự với `scope`/cancel/`ref` được đặc tả và test.
6. **Rò rỉ/chu trình**: test lặp dài + kiểm tra cycle/weak; `defer` dọn tài nguyên tất định; không GC dừng toàn cục (giữ non-goal).

## Hệ quả & kiểm chứng

- `Value` thêm biến thể `Ref`/`Weak`; interp/VM/WASM parity; tyck nhận `ref[T]`/`weak[T]`, `ref(expr)` trả `ref[T]`.
- Test bắt buộc: get/set qua hai alias, weak Some/None, borrow conflict, chu trình weak, `defer` LIFO + return/break/continue/Err, `vis-diff 100k lech=0`.
- Breaking: code dựa vào `ref(x)` identity hoặc `ref[T]` lỗi cũ không còn tương thích; không có `vis migrate`.

## Cập nhật `ST-1416` (0.15-1A, 2026-12-19; theo `VD-1014`)

- **Ngữ nghĩa `defer` khi trap/`panic`**: mọi `defer` còn treo của các khối/hàm đang mở được chạy
  **LIFO** xuyên khối và khung gọi (khung trong trước), ở cả interp non-frame, frame evaluator và VM.
  Trap gốc (`T0`) được giữ nguyên và thắng; nếu một `defer` trap trong lúc dọn trap, trap của nó bị bỏ
  qua nhưng các `defer` còn lại vẫn chạy tiếp (defer lồng bên trong vẫn gỡ scope của chính nó).
- **Thoát thường + defer trap**: các `defer` còn lại vẫn chạy tiếp; trap **đầu tiên** theo LIFO thay thế
  kết quả thường (như trước nhưng không bỏ các defer sau).
- **`Abort::Pending` là treo, không phải thoát**: không chạy `defer`; trạng thái frame/VM trap-cleanup
  được giữ nguyên để resume (nếu defer đang chạy trong lúc dọn mà yield `Pending`).
- **VM**: không thêm opcode/`VBC1 VERSION`; codegen phát hai builtin nội bộ `$defer_push`/`$defer_pop`
  (stack defer nằm trong `FrameExtras.defer` của `vis-vm`), nhãn cache thêm `-st1416defertrap`.
  Frame evaluator dùng `IFrame.trap: Option<TrapCleanup>`; non-frame dùng `chay_defer_va_trap`.
- **Giới hạn ghi nhận**: huỷ tác vụ ở tầng frame purge sâu chưa gỡ `defer` (non-frame worker trap `t0558`
  đi đường trap nên có chạy).

## Cập nhật `ST-1425` (0.15-1A, 2026-12-19; theo `VD-1014`, `VD-1022`)

- **`CycleTracker` theo dõi thêm `ref[T]`**: `TrackedNode/StrongNode::Ref(Weak/Rc<VisRef>)`, `track_ref`
  đăng ký trong `Value::new_ref` (ngưỡng 1024 như Env/Chan); `with_node_values` đọc ô nhớ, `ext_rc` tính
  `Rc::strong_count`, sweep đặt ô về `Value::Unit` để cắt vòng; `visit_edges` xem `Value::Ref` là nút được
  theo dõi riêng (trừ `ext_rc` cho mọi cạnh tới `Ref` live, không đi xuyên ô để tránh trừ chéo; ref không
  theo dõi gặp trong đồ thị thì duyệt bảo thủ `may_subtract=false`).
- **Kiểm chứng**: `value::gc` 25/25 gồm self-cycle, 100 vòng 2 nút, 10k vòng `ref` 2 nút `live_after=0`,
  và âm thanh: `ref` giữ từ ngoài / vòng có gốc ngoài không bị xoá nhầm; `Value` vẫn 32B, 0 `unsafe`.
- Không đổi API/`VBC1`/cache; không có GC dừng toàn cục; `weak` vẫn là cách phá vòng tất định.
