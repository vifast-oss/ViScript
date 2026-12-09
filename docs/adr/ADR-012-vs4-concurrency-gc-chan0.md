<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-012 — Runtime Đồng thời M:N, Thu gom Chu trình 0 `unsafe` & Kênh Rendezvous `chan(0)` cho `v2.0.0` (VS4 · `#12`, `#71`, `#72`)

> **Tài liệu dẫn chiếu đã gộp/gỡ**: xem [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md).

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-475`, Agent 0 theo uỷ quyền toàn phần của chủ dự án, 2026-12-06)** |
| **Đích phát hành** | **Track `v2.0.0` (VS4)** — nhánh cách ly **`track/v2.0`** (KHÔNG trộn vào `main` `1.4.x`) |
| **Mục sổ nợ khép** | `#12` (Async đa luồng thật + GC chu trình `Rc`), `#71` (Rendezvous `chan(0)` + wait-set), `#72` (Wait-set drain tác vụ) |
| **Bất biến tuyệt đối** | `#![forbid(unsafe_code)]` (0 `unsafe`), **0 phụ thuộc Cargo bên thứ ba mới**, giữ `size_of::<Value>() == 32`, `R8 ≤ 40`, parity interp ↔ VM `VIS_DIFF_N=100000 lech=0` |

---

## 1. Bối cảnh & Hiện trạng Mã Nguồn Thực tế (`v1.4.1`)

Kiểm toán mã nguồn tại `v1.4.1` (`5c57c8b4`) cho thấy nền tảng runtime đã sẵn sàng hơn nhiều so với thời VS2:

1. **Giá trị & bộ nhớ ([`crates/vis-core/src/value/mod.rs`](../../crates/vis-core/src/value/mod.rs))**:
   - `Value` (dòng 113–170) đang nén gọn **32 byte** với các biến thể sở hữu `Rc`: `List(Rc<Vec<Value>>)`, `Map(Rc<VisMap>)`, `Record(Rc<VisRecord>)`, `Enum(Rc<VisEnum>)`, `Fn(Rc<Closure>)`, `Vm(Rc<VmFunc>)`, `Task(Rc<Task>)`, `Chan(Rc<RefCell<Chan>>)`, `Env = Rc<RefCell<HashMap<u32, Value>>>` (dòng 62), và `Name(Rc<str>)` dùng bảng thread-local `NameSet` (`crates/vis-core/src/value/ten.rs:41-60`).
   - Hệ quả: `Value` là `!Send + !Sync`; đồng thời hai đối tượng `Env`/`Chan` hoặc cấu trúc đệ quy tương lai có thể tạo chu trình `Rc` không tự thu hồi nếu không có cơ chế cắt chu trình.
2. **Kênh rendezvous & wait-set ([`crates/vis-runtime/src/rt/chan.rs`](../../crates/vis-runtime/src/rt/chan.rs), [`crates/vis-runtime/src/rt/sched/`](../../crates/vis-runtime/src/rt/sched/mod.rs))**:
   - Nền frame + wait-set **đã tồn tại sẵn** trong mã nguồn: `send_rendezvous` (`chan.rs:108`), `recv_rendezvous` (`chan.rs:156`), `close_rendezvous` (`chan.rs:182`), `Wait::Rendezvous` (`crates/vis-core/src/value/runtime.rs:146-147`), và 8 module scheduler (`frame_api`, `frame_huy`, `frame_ket_thuc`, `frame_next`, `frame_reactor`, `frame_su_kien`, `scheduler`, `trigger`).
   - Ở dòng `1.x`, để giữ hợp đồng `COMPATIBILITY-v1.md` §1, `tao_kenh` mặc định vẫn từ chối `chan(0)` bằng `VS0505` và đường non-frame vẫn chạy run-to-completion đơn luồng; đường frame mới bật trong các ca test chuyên biệt.
3. **Worker pool (`crates/vis-runtime/src/worker/`)**:
   - Đã có `pool.rs`, `fast.rs`, `board.rs`, `orchestrate.rs` (`ADR-002`, đạt `pool4_none 15,0 → 3,5 ms` = −77% ở Bước 1, chưa nối vào engine `vis-interp`/`vis-vm` để bảo vệ ổn định `1.x`).

---

## 2. Quyết định Kiến trúc

### 2.1 Pha 1 (Sóng 100 — `ST-409d`): Mở mặc định `chan(0)` Rendezvous & Wait-Set Drain (`#71`, `#72`)

- **Chuyển đường mặc định của `async`/kênh sang bộ lập lịch frame + wait-set** cho cả `vis-interp` và `vis-vm`:
  - `chan(0)` **được chấp nhận mặc định** thay vì báo `VS0505` ngay lúc tạo (thay đổi phá vỡ có chủ đích đã được `vis check --v2-compat` quy tắc `V2-CHAN0` cảnh báo từ `v1.3.0`).
  - `send` trên `chan(0)` treo task vào wait-set gửi cho đến khi có `recv` ghép đôi trực tiếp (hoặc kênh `close()` ⇒ đánh thức sender bằng `VS0504`, đánh thức receiver bằng `None`).
  - `drain` khi kết thúc tiến trình / chờ task dùng **wait-set** (`#72`): mọi task bị chặn trên kênh/task khác được đánh thức tức thì khi sự kiện xảy ra; khi toàn bộ hàng đợi sẵn sàng rỗng mà vẫn còn task đang chờ ⇒ trap tất định **`VS0505`** (deadlock, không bao giờ treo vô hạn).
  - Bảo toàn ngân sách thực thi (`SharedBudget` 40M bước + `Vm::deadline`) và parity byte-bằng interp ↔ VM (`VIS_DIFF_N=100000 lech=0`).

### 2.2 Pha 2 (Sóng 101): Bộ lập lịch M:N Work-Stealing An toàn 0 `unsafe` (`#12` phần 1)

Để đạt đồng thời đa nhân thật mà **không** phá vỡ hiệu năng đơn luồng của `Value` 32B (nếu đổi mọi `Rc` thành `Arc` sẽ chịu chi phí atomic refcount trên 100% phép toán đơn luồng và gãy bảng `NameSet` thread-local), ADR này chọn **Mô hình Task/Worker-Isolated Heap + Sendable Transfer Boundary**:

- **Mỗi luồng OS worker (`1..=N`) giữ nguyên `Value` 32B (`Rc`) + `NameSet` thread-local** cho mọi tác vụ chạy cục bộ — giữ nguyên tốc độ CoW `Rc::ptr_eq` O(1) và `size_of::<Value>() == 32`.
- **Biên trao đổi liên luồng (`SendValue` — `Send + Sync`, thuần Rust 0 `unsafe`)**:
  - Định nghĩa kiểu trung gian bất biến `SendValue` (số, bool, chuỗi `Arc<str>`, bytes `Arc<[u8]>`, `List`/`Map`/`Record`/`Enum` đệ quy bất biến, và `ChanHandle` / `TaskHandle` bọc `Arc<Mutex<...>>` hoặc id kênh toàn cục).
  - `spawn` sang worker pool đóng băng môi trường capture (đúng ngữ nghĩa by-value `SPEC` §4.7 đã khoá từ `ST-319a`!) thành `SendValue`; `chan.send(v)` xuyên luồng chuyển `Value → SendValue → Value` không sao chép thừa chuỗi/bytes nhờ `Arc<str>`/`Arc<[u8]>`.
  - Kết hợp đường nhanh `ADR-002` (`worker/fast.rs` + `worker/pool.rs`) cho các tác vụ thuần CPU không I/O (`P2b-4b` Bước 2).
- **Lập lịch work-stealing thuần `std`**: hàng đợi cục bộ `VecDeque<TaskId>` + hàng đợi chia sẻ `Mutex<VecDeque<TaskId>>` + `Condvar` (0 crate ngoài mới, 0 `unsafe`), hỗ trợ cấu hình `VIS_WORKERS` (mặc định tự chọn theo số nhân hợp lý, `VIS_WORKERS=1` ép tất định 1 luồng cho debug/diff).
- **KPI bắt buộc**: bài test benchmark đa nhân CPU-bound đo thật tăng tốc **`≥ 1,6×`** trên ≥ 2 core so với `VIS_WORKERS=1`, `worker_leak_it` 50k task **0 rò** FD/thread/RSS.

### 2.3 Pha 3 (Sóng 102): Quản lý Bộ nhớ An toàn Chu trình (`#12` phần 2)

- **Chẩn đoán nguồn tạo chu trình thật**: trong `vis-core`, các kiểu dữ liệu giá trị (`List`/`Map`/`Record`/`Enum`) là Copy-on-Write (tạo bản mới khi đột biến ⇒ **DAG không thể tự tạo chu trình**). Chỉ có **2 nguồn tạo chu trình thật**:
  1. `Env = Rc<RefCell<HashMap<u32, Value>>>` (closure đệ quy tương hỗ bắt cùng `Env`).
  2. `Value::Chan(Rc<RefCell<Chan>>)` chứa một `Value::Chan` khác hoặc closure bắt chính kênh đó.
- **Thiết kế 2 lớp (0 `unsafe`, 0 tạm dừng stop-the-world dài)**:
  1. **Đăng ký gốc có khả năng tạo chu trình (`CycleTracker` per-worker)**: chỉ theo dõi các `Env` (có `Weak<RefCell<...>>`) và `Chan` đang sống (bỏ qua 100% giá trị bất biến `Int`/`Str`/`List`/`Map`/`Record` ⇒ chi phí gần bằng 0!).
  2. **Thu gom thử-giảm Bacon–Rajan cục bộ (trial-deletion)**: kích hoạt khi số `Env`/`Chan` nghi ngờ vượt ngưỡng (ví dụ 1.024) hoặc khi một task/scope kết thúc ⇒ đánh dấu thành phần liên thông tự tham chiếu không còn tham chiếu ngoài và `clear()` `HashMap`/buffer để Rust thả sạch bộ nhớ tức thì.
  3. **Kiểm chứng bắt buộc**: bài test tạo 10.000 closure đệ quy tương hỗ + kênh tự chứa chính nó trong vòng lặp ⇒ bộ đếm đối tượng sống về `0` sau thu gom và RSS phẳng (không rò tuyến tính).

---

## 3. Rủi ro & Biện pháp Kiểm soát

| Rủi ro | Kiểm soát |
|---|---|
| `vis-diff` thay đổi kết quả với `chan(0)` | Cập nhật bộ sinh `vis-diff` trên `track/v2.0` phủ `chan(0)` + giữ `VIS_DIFF_N=100000 lech=0` giữa interp và VM. |
| Deadlock/race trong work-stealing | Mọi truy cập kênh/task dùng thứ tự khoá cố định (theo `id` tăng dần) để loại trừ ABBA deadlock; giữ chế độ `VIS_WORKERS=1` để tái lập lỗi tất định. |
| Phình `Value` vượt 32 B | Giữ `const _: () = assert!(std::mem::size_of::<Value>() == 32);` khoá cứng tại biên dịch. |
| Vượt trần R8 (`40/40`) | Mọi test mới đặt vào module con trong aggregator sẵn có (`crates/vis-cli/tests/lang_it/`, `crates/vis-runtime/src/` unit tests). |

---

## 4. Phê duyệt & Lộ trình Thực thi

- **Pha 1 (`ST-409d`, Sóng 100 trên `track/v2.0`)**: mở mặc định `chan(0)` rendezvous & wait-set drain (`#71`, `#72`) trên cả interp & VM + test E2E.
- **Pha 2 (Sóng 101 trên `track/v2.0`)**: `SendValue` + M:N work-stealing scheduler + nối `ADR-002` Bước 2 (`#12` phần 1).
- **Pha 3 (Sóng 102 trên `track/v2.0`)**: `CycleTracker` trial-deletion cho `Env`/`Chan` + stress test 10k chu trình 0 rò (`#12` phần 2).
