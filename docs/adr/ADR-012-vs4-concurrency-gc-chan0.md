<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-012 — Kiến trúc thời gian chạy đồng thời M:N, cơ chế thu gom chu trình không dùng `unsafe`, và kênh hẹn gặp `chan(0)` cho nhánh `v2.0.0` (VS4 · `#12`, `#71`, `#72`)

> **Tài liệu dẫn chiếu đã gộp/gỡ**: xem [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md).

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-475`, Agent 0 theo uỷ quyền toàn phần của chủ dự án, 2026-12-06)** |
| **Đích phát hành** | **Track `v2.0.0` (VS4)** — nhánh cách ly **`track/v2.0`** (không trộn vào `main` `1.4.x`) |
| **Hạng mục công nợ được khép** | `#12` (Async đa luồng thực sự + thu gom chu trình cho `Rc`), `#71` (Rendezvous `chan(0)` + wait-set), `#72` (Giải phóng tác vụ theo wait-set) |
| **Bất biến bắt buộc** | `#![forbid(unsafe_code)]` (0 `unsafe`), **0 phụ thuộc Cargo bên thứ ba mới**, giữ `size_of::<Value>() == 32`, `R8 ≤ 40`, bảo toàn tính tương đương interp ↔ VM với `VIS_DIFF_N=100000 lech=0` |

---

## 1. Tóm tắt

Tài liệu này ghi nhận quyết định kiến trúc cho giai đoạn VS4 nhằm đưa ViScript lên mô hình thực thi đồng thời đa nhân thực sự trên nhánh `v2.0.0`, đồng thời bảo toàn các bất biến an toàn và tương thích nội bộ đã được xác lập. Quyết định bao gồm ba trụ cột: (i) kích hoạt mặc định ngữ nghĩa hẹn gặp (rendezvous) cho `chan(0)` cùng cơ chế giải phóng tác vụ dựa trên wait-set; (ii) áp dụng bộ lập lịch M:N theo mô hình work-stealing, nhưng cô lập heap theo worker và chỉ trao đổi dữ liệu xuyên luồng qua biên truyền có tính `Send + Sync`, thuần Rust và không dùng `unsafe`; (iii) bổ sung cơ chế quản lý bộ nhớ an toàn cho chu trình tham chiếu, tập trung vào hai nguồn chu trình thực sự là `Env` và `Chan`, thông qua theo dõi cục bộ và thu gom thử-giảm kiểu Bacon–Rajan. Quyết định này khép các hạng mục `#12`, `#71`, `#72` trên track `v2.0.0`.

## 2. Bối cảnh

Kết quả kiểm toán mã nguồn tại phiên bản `v1.4.1` (`5c57c8b4`) cho thấy nền tảng thời gian chạy đã có những tiền đề kỹ thuật quan trọng, tuy chưa đạt được mục tiêu đồng thời đa nhân và thu gom chu trình hoàn chỉnh.

### 2.1. Biểu diễn giá trị và mô hình sở hữu bộ nhớ

Tại [`crates/vis-core/src/value/mod.rs`](../../crates/vis-core/src/value/mod.rs), kiểu `Value` (dòng 113–170) được nén ở kích thước **32 byte**. Các biến thể mang dữ liệu sở hữu dùng `Rc`, bao gồm `List(Rc<Vec<Value>>)`, `Map(Rc<VisMap>)`, `Record(Rc<VisRecord>)`, `Enum(Rc<VisEnum>)`, `Fn(Rc<Closure>)`, `Vm(Rc<VmFunc>)`, `Task(Rc<Task>)`, `Chan(Rc<RefCell<Chan>>)`. Ngoài ra, `Env = Rc<RefCell<HashMap<u32, Value>>>` (dòng 62) và `Name(Rc<str>)` dùng bảng thread-local `NameSet` (`crates/vis-core/src/value/ten.rs:41-60`).

Hệ quả trực tiếp là `Value` hiện có tính `!Send + !Sync`. Đồng thời, hai đối tượng có nội biến (`Env`, `Chan`) hoặc các cấu trúc đệ quy trong tương lai có thể tạo chu trình `Rc` mà bộ đếm tham chiếu thuần túy không thể tự giải phóng.

### 2.2. Kênh hẹn gặp và wait-set

Tại [`crates/vis-runtime/src/rt/chan.rs`](../../crates/vis-runtime/src/rt/chan.rs) và [`crates/vis-runtime/src/rt/sched/`](../../crates/vis-runtime/src/rt/sched/mod.rs), khung thực thi dựa trên frame cùng cơ chế wait-set đã tồn tại trong mã nguồn: `send_rendezvous` (`chan.rs:108`), `recv_rendezvous` (`chan.rs:156`), `close_rendezvous` (`chan.rs:182`), `Wait::Rendezvous` (`crates/vis-core/src/value/runtime.rs:146-147`), cùng 8 mô-đun lập lịch (`frame_api`, `frame_huy`, `frame_ket_thuc`, `frame_next`, `frame_reactor`, `frame_su_kien`, `scheduler`, `trigger`).

Tuy nhiên, ở dòng `1.x`, nhằm bảo toàn hợp đồng tương thích nêu tại `COMPATIBILITY-v1.md` §1, lời gọi `tao_kenh` mặc định vẫn từ chối `chan(0)` bằng mã lỗi `VS0505`, và đường thực thi không-frame vẫn vận hành theo mô hình run-to-completion đơn luồng. Đường frame mới chỉ được kích hoạt trong các ca kiểm thử chuyên biệt.

### 2.3. Worker pool hiện có

Thành phần `crates/vis-runtime/src/worker/` đã có `pool.rs`, `fast.rs`, `board.rs`, `orchestrate.rs` (theo `ADR-002`), đạt mức cải thiện `pool4_none 15,0 → 3,5 ms` (−77%) ở Bước 1. Tuy vậy, thành phần này chưa được nối vào động cơ `vis-interp`/`vis-vm` để tránh ảnh hưởng đến tính ổn định của dòng `1.x`.

## 3. Quyết định

### 3.1. Pha 1 (Sóng 100 — `ST-409d`): Mở mặc định `chan(0)` rendezvous và giải phóng theo wait-set (`#71`, `#72`)

Quyết định chuyển đường mặc định của `async`/kênh sang bộ lập lịch frame + wait-set cho cả `vis-interp` và `vis-vm`, với các quy tắc sau:

- `chan(0)` được chấp nhận theo mặc định, thay vì báo `VS0505` ngay tại thời điểm tạo kênh. Đây là thay đổi phá vỡ có chủ đích, đã được cơ chế `vis check --v2-compat` phát cảnh báo từ `v1.3.0` thông qua quy tắc `V2-CHAN0`.
- Thao tác `send` trên `chan(0)` làm tác vụ gửi chuyển sang trạng thái chờ trong wait-set cho đến khi có thao tác `recv` ghép đôi trực tiếp. Khi kênh bị `close()`, bên gửi đang chờ được đánh thức bằng `VS0504`, còn bên nhận đang chờ được đánh thức bằng `None`.
- Cơ chế `drain` khi kết thúc tiến trình hoặc khi chờ tác vụ sử dụng wait-set (`#72`): mọi tác vụ bị chặn trên kênh/tác vụ khác được đánh thức ngay khi sự kiện tương ứng xảy ra. Trường hợp hàng đợi sẵn sàng rỗng nhưng vẫn còn tác vụ đang chờ được xác định là bế tắc và phải phát sinh trap tất định **`VS0505`** (deadlock), thay vì treo vô hạn.
- Quyết định này phải bảo toàn ngân sách thực thi (`SharedBudget` 40M bước + `Vm::deadline`) và bảo toàn tính tương đương byte-bằng-byte giữa interp ↔ VM (`VIS_DIFF_N=100000 lech=0`).

### 3.2. Pha 2 (Sóng 101): Bộ lập lịch M:N work-stealing an toàn, không `unsafe` (`#12`, phần 1)

Để đạt được tính đồng thời đa nhân thực sự mà không làm suy giảm đặc tính hiệu năng đơn luồng của `Value` 32B, ADR lựa chọn **mô hình heap cô lập theo task/worker kết hợp biên truyền trao đổi an toàn**. Phương án thay thế hiển nhiên là chuyển toàn bộ `Rc` sang `Arc`; phương án này bị loại vì sẽ áp chi phí đếm tham chiếu nguyên tử lên 100% phép toán đơn luồng và làm gãy giả định bảng `NameSet` thread-local.

Các quyết định cụ thể:

- **Cô lập thực thi theo worker**: mỗi luồng OS worker (`1..=N`) giữ nguyên `Value` 32B (`Rc`) và `NameSet` thread-local cho các tác vụ chạy cục bộ, qua đó bảo toàn tốc độ CoW `Rc::ptr_eq` O(1) và bất biến `size_of::<Value>() == 32`.
- **Biên trao đổi liên luồng (`SendValue`, `Send + Sync`, thuần Rust, 0 `unsafe`)**: định nghĩa kiểu trung gian bất biến `SendValue` (số, bool, chuỗi `Arc<str>`, bytes `Arc<[u8]>`, các cấu trúc đệ quy bất biến `List`/`Map`/`Record`/`Enum`, cùng `ChanHandle`/`TaskHandle` bọc `Arc<Mutex<...>>` hoặc định danh kênh toàn cục). Khi `spawn` sang worker pool, môi trường bị capture được đóng băng (phù hợp ngữ nghĩa by-value tại `SPEC` §4.7 đã được khóa từ `ST-319a`) thành `SendValue`. Với thao tác `chan.send(v)` xuyên luồng, dữ liệu được chuyển theo chuỗi `Value → SendValue → Value`, tránh sao chép thừa chuỗi/bytes nhờ `Arc<str>`/`Arc<[u8]>`. Đồng thời tận dụng đường nhanh `ADR-002` (`worker/fast.rs` + `worker/pool.rs`) cho tác vụ thuần CPU không I/O (`P2b-4b` Bước 2).
- **Lập lịch work-stealing thuần `std`**: sử dụng hàng đợi cục bộ `VecDeque<TaskId>` kết hợp hàng đợi chia sẻ `Mutex<VecDeque<TaskId>>` và `Condvar` (không thêm crate bên thứ ba, không dùng `unsafe`). Hệ thống hỗ trợ cấu hình `VIS_WORKERS` (mặc định chọn theo số nhân hợp lý; `VIS_WORKERS=1` ép chế độ 1 luồng tất định để phục vụ gỡ lỗi và diff).
- **Chỉ tiêu kiểm chứng bắt buộc**: bài benchmark CPU-bound đa nhân phải đạt mức tăng tốc **`≥ 1,6×`** trên ≥ 2 core so với `VIS_WORKERS=1`; bài `worker_leak_it` với 50k task phải cho kết quả **0 rò rỉ** FD/thread/RSS.

### 3.3. Pha 3 (Sóng 102): Quản lý bộ nhớ an toàn cho chu trình (`#12`, phần 2)

- **Chẩn đoán nguồn tạo chu trình**: trong `vis-core`, các kiểu dữ liệu giá trị (`List`/`Map`/`Record`/`Enum`) tuân theo copy-on-write (đột biến tạo bản mới), do đó về nguyên tắc không tự hình thành chu trình và vẫn là đồ thị phi chu trình (DAG). Chỉ có **hai nguồn chu trình thực sự**: (1) `Env = Rc<RefCell<HashMap<u32, Value>>>` trong trường hợp closure đệ quy tương hỗ bắt cùng `Env`; (2) `Value::Chan(Rc<RefCell<Chan>>)` chứa một `Value::Chan` khác hoặc chứa closure bắt chính kênh đó.
- **Thiết kế hai lớp (0 `unsafe`, không dừng thế giới kéo dài)**:
  1. **Đăng ký gốc có khả năng tạo chu trình (`CycleTracker` theo từng worker)**: chỉ theo dõi các `Env` (thông qua `Weak<RefCell<...>>`) và `Chan` còn sống; bỏ qua toàn bộ giá trị bất biến như `Int`/`Str`/`List`/`Map`/`Record`, do đó chi phí giám sát tiệm cận 0.
  2. **Thu gom thử-giảm cục bộ kiểu Bacon–Rajan (trial-deletion)**: kích hoạt khi số `Env`/`Chan` nghi ngờ vượt ngưỡng (ví dụ 1.024) hoặc khi một task/scope kết thúc. Cơ chế này đánh dấu thành phần liên thông tự tham chiếu nhưng không còn tham chiếu từ bên ngoài, sau đó `clear()` `HashMap`/buffer để bộ thu gom của Rust giải phóng bộ nhớ ngay.
  3. **Kiểm chứng bắt buộc**: bài kiểm thử tạo 10.000 closure đệ quy tương hỗ và kênh tự chứa chính nó trong vòng lặp phải cho thấy bộ đếm đối tượng sống trở về `0` sau thu gom, đồng thời RSS phẳng (không tăng tuyến tính).

## 4. Lý do lựa chọn và phương án thay thế

### 4.1. Giữ `Rc` cục bộ, không chuyển toàn cục sang `Arc`

Phương án chuyển mọi `Rc` trong `Value` sang `Arc` có ưu điểm đơn giản về mô hình chia sẻ liên luồng, nhưng bị loại vì chi phí đếm tham chiếu nguyên tử sẽ áp lên toàn bộ đường thực thi đơn luồng, trong khi phần lớn giá trị không vượt biên worker. Ngoài ra, cách tiếp cận đó xung đột với giả định `NameSet` thread-local hiện hữu. Vì vậy, phương án được chọn là cô lập heap theo worker và chỉ materialize dữ liệu xuyên biên dưới dạng `SendValue`.

### 4.2. Ưu tiên wait-set và deadlock tất định thay vì cơ chế chờ mơ hồ

Việc mở mặc định `chan(0)` đòi hỏi ngữ nghĩa chặn/đánh thức rõ ràng. Thay vì duy trì hành vi từ chối sớm (`VS0505` tại thời điểm tạo) hoặc cho phép treo vô hạn, quyết định chọn wait-set làm cơ chế điều phối trung tâm: tác vụ chỉ chờ khi thực sự thiếu đối tác ghép đôi, và khi hệ thống rơi vào trạng thái không còn tác vụ sẵn sàng nhưng vẫn còn tác vụ bị chặn thì phát `VS0505` như một deadlock tất định. Cách tiếp cận này tăng khả năng quan sát, kiểm thử và bảo toàn tính tất định của hệ thống.

### 4.3. Thu gom chu trình cục bộ, có mục tiêu, thay vì GC dừng thế giới tổng quát

Do phân tích cho thấy chỉ `Env` và `Chan` mới có khả năng tạo chu trình thực sự, phương án theo dõi toàn bộ đồ thị đối tượng sẽ tạo chi phí không cần thiết. Vì vậy, thiết kế chọn `CycleTracker` theo worker và cơ chế trial-deletion cục bộ kiểu Bacon–Rajan, kích hoạt theo ngưỡng hoặc khi kết thúc task/scope. Phương án này tránh stop-the-world kéo dài, không yêu cầu `unsafe`, và phù hợp với mục tiêu kiểm soát chi phí trên đường nóng.

## 5. Hệ quả

### 5.1. Tác động tích cực

- Cho phép tiến tới mô hình đồng thời M:N thực sự trên `v2.0.0` mà vẫn giữ được bất biến hiệu năng và bố cục bộ nhớ của `Value` 32B trên đường đơn luồng.
- Làm rõ ngữ nghĩa `chan(0)` rendezvous, giảm tính mơ hồ của cơ chế chờ và tạo điều kiện cho parity interp ↔ VM ở các ca đồng thời.
- Giải quyết có chủ đích hai nguồn chu trình tham chiếu thực sự (`Env`, `Chan`) mà không phá vỡ ràng buộc `0 unsafe` và không đưa thêm phụ thuộc bên thứ ba.

### 5.2. Chi phí và rủi ro cần kiểm soát

| Rủi ro | Biện pháp kiểm soát |
|---|---|
| Khác biệt kết quả `vis-diff` khi mở `chan(0)` | Cập nhật bộ sinh `vis-diff` trên `track/v2.0` để phủ `chan(0)`; đồng thời giữ `VIS_DIFF_N=100000 lech=0` giữa interp và VM. |
| Bế tắc hoặc tranh chấp trong work-stealing | Mọi truy cập kênh/task dùng thứ tự khóa cố định (theo `id` tăng dần) để loại trừ deadlock kiểu ABBA; giữ chế độ `VIS_WORKERS=1` để tái lập lỗi một cách tất định. |
| Phình kích thước `Value` vượt 32 B | Khóa cứng tại biên dịch bằng `const _: () = assert!(std::mem::size_of::<Value>() == 32);`. |
| Vượt trần R8 (`40/40`) | Mọi kiểm thử mới phải đặt trong module con của aggregator sẵn có (ví dụ `crates/vis-cli/tests/lang_it/`, hoặc unit test trong `crates/vis-runtime/src/`). |

### 5.3. Hệ quả tương thích và vận hành

- Đây là thay đổi phá vỡ có chủ đích đối với hành vi `chan(0)` ở dòng `1.x`; tuy nhiên, tín hiệu cảnh báo đã được chuẩn bị trước thông qua `vis check --v2-compat` với quy tắc `V2-CHAN0` từ `v1.3.0`.
- Việc triển khai được giới hạn trên nhánh cách ly `track/v2.0` cho track `v2.0.0` (VS4), không trộn vào `main` `1.4.x`.
- Các chỉ tiêu kiểm chứng (deadlock tất định `VS0505`, parity interp ↔ VM, benchmark đa nhân, kiểm thử rò rỉ tài nguyên/bộ nhớ) là điều kiện kỹ thuật bắt buộc để xác nhận tính chấp nhận được của quyết định khi hiện thực hóa.

## 6. Trạng thái

Quyết định này có trạng thái **`ACCEPTED`** (theo `VD-475`, do Agent 0 phê chuẩn theo uỷ quyền toàn phần của chủ dự án, ngày 2026-12-06).

Phạm vi áp dụng là track **`v2.0.0` (VS4)** trên nhánh cách ly **`track/v2.0`**; quyết định này không được trộn vào nhánh `main` của dòng `1.4.x`.

Lộ trình thực thi được phân pha như sau:
- **Pha 1 (`ST-409d`, Sóng 100 trên `track/v2.0`)**: mở mặc định `chan(0)` rendezvous và wait-set drain (`#71`, `#72`) trên cả interp và VM, kèm kiểm thử E2E.
- **Pha 2 (Sóng 101 trên `track/v2.0`)**: triển khai `SendValue`, bộ lập lịch M:N work-stealing, và nối `ADR-002` Bước 2 (`#12`, phần 1).
- **Pha 3 (Sóng 102 trên `track/v2.0`)**: triển khai `CycleTracker` trial-deletion cho `Env`/`Chan`, kèm stress test 10k chu trình với yêu cầu 0 rò rỉ (`#12`, phần 2).

## 7. Tham chiếu

- Tài liệu dẫn chiếu gộp/gỡ: [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md)
- Mã nguồn liên quan:
  - [`crates/vis-core/src/value/mod.rs`](../../crates/vis-core/src/value/mod.rs)
  - [`crates/vis-core/src/value/ten.rs`](../../crates/vis-core/src/value/ten.rs)
  - [`crates/vis-core/src/value/runtime.rs`](../../crates/vis-core/src/value/runtime.rs)
  - [`crates/vis-runtime/src/rt/chan.rs`](../../crates/vis-runtime/src/rt/chan.rs)
  - [`crates/vis-runtime/src/rt/sched/`](../../crates/vis-runtime/src/rt/sched/mod.rs)
  - [`crates/vis-runtime/src/worker/`](../../crates/vis-runtime/src/worker/) (`pool.rs`, `fast.rs`, `board.rs`, `orchestrate.rs`)
- Quyết định/liên kết liên quan: `VD-475`, `ADR-002`, `ST-409d`, `ST-319a`, `COMPATIBILITY-v1.md` §1, quy tắc `V2-CHAN0` của `vis check --v2-compat`.
- Hạng mục công nợ: `#12`, `#71`, `#72`.
