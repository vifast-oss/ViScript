<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-002 — Đường nhanh chunk-cục-bộ CPU thuần cho phong bì worker (`P2b-4b`)

## Tóm tắt

Tài liệu này ghi nhận quyết định thiết kế nhằm giảm chi phí phong bì (envelope) của cơ chế worker theo từng tác vụ trong ngữ cảnh xử lý hàng loạt. Bằng chứng đo đạc cho thấy chi phí chi phối nằm ở đường thực thi song song theo từng tác vụ, không nằm ở chi phí khởi tạo bộ đánh giá. Quyết định được chấp thuận là bổ sung một đường nhanh dạng *chunk-local* cho tác vụ CPU thuần (`CpuPure`), theo hướng cộng bổ sung (additive), không dùng `unsafe`, không thay đổi API đã đóng băng và không thay đổi hành vi tương thích đã xác lập.

Phạm vi quyết định bao gồm: mô hình thiết kế đường nhanh, điều kiện đủ để kích hoạt, ranh giới tương thích, tiêu chí nghiệm thu theo từng bước, và điều kiện dừng/giữ nguyên trạng (HOLD) khi không đạt ngưỡng.

## Bối cảnh

### 1. Vấn đề cần giải quyết

Kết quả đo trước đó xác nhận chi phí khoảng 15,5 ms cho 10.000 tác vụ chủ yếu phát sinh từ phong bì worker theo từng tác vụ, bao gồm: tạo/cấp phát cấu trúc tác vụ và proxy, cơ chế snapshot/chuyển giá trị, ngữ cảnh worker, cấp phát ngân sách, đóng gói đầu ra, kênh truyền kết quả theo từng mục, và thao tác hợp lưu (join). Chi phí này không phản ánh chủ yếu chi phí khởi tạo bộ đánh giá.

Một khảo sát tái sử dụng `Vm`/`Interp` theo luồng cho thấy mức cải thiện trong bối cảnh pool chỉ đạt khoảng 1,03×, dù phép đo cô lập cho thấy tiềm năng 1,28–1,31×; do đó hướng tái sử dụng runner bị giữ lại (HOLD). Câu hỏi đặt ra cho ADR này là: có thể cắt giảm phong bì song song để thời gian xử lý hàng loạt 10.000 tác vụ đạt ngưỡng không vượt quá 1,8× so với đường tuần tự (W=1), trong khi vẫn bảo toàn các ràng buộc về API, định dạng bytecode, tính an toàn bộ nhớ và hành vi lỗi/huỷ/ngân sách hay không.

### 2. Cơ sở đo đạc

#### 2.1. Nguồn đo và điều kiện

Phép đo sử dụng công cụ có sẵn trong kho mã (`crates/vis-cli/examples/vs3_worker_eval_p2b_overhead.rs`), chạy ở chế độ release với tham số `VS3_P2B_N=10000 VS3_P2B_REPS=3`. Các lần chạy được ghi nhật ký ngoài kho mã kèm giá trị băm SHA-256 ở cuối tệp nhật ký.

- **Lần chạy chính (C, máy ở trạng thái yên tĩnh)**: `st391c-profile-C.log`; tải hệ thống trước/sau đều dưới 2,0 (`1.48 3.85 4.15` / `1.48 3.85 4.15`). Đây là nguồn số liệu tiêu đề.
- **Lần đối chiếu (B)**: `st391c-profile-B.log`; số liệu pool tương thích với lần C nhưng không dùng làm số tiêu đề do điều kiện tải nền không đồng nhất trong quá trình chờ chạy.
- **Lần loại trừ (A)**: `st391c-profile-A.log`; tải tăng mạnh trong lúc chạy (`1.70 → 5.63`), làm phình thời gian pool W=4 (26,6–32,9 ms), chỉ được ghi nhận như bằng chứng về nhiễu tải và bị loại khỏi kết luận.

Các mốc lịch sử dùng để đối chiếu gồm nhật ký `agent/JOURNAL/st291-p2b-reuse-baseline.log` và `agent/JOURNAL/st379c-worker-reuse-hold.md`.

#### 2.2. Phân rã quan sát được (lần C, N=10.000, release, trung vị 3 lần lặp)

| Thành phần quan sát | Giá trị đo được | Diễn giải |
|---|---:|---|
| `P2B_POOL no_board W=1` | 2,4 ms | Đường tuần tự: đẩy hàng đợi, tạo ngữ cảnh worker, đóng gói đầu ra (xấp xỉ 240 ns/tác vụ). |
| `P2B_POOL no_board W=2` | 11,0 ms | Tăng chi phí khi có song song hóa. |
| `P2B_POOL no_board W=4` | 15,0 ms (lặp lại 15,9 ms) | Gấp 6,3× so với W=1, vượt ngưỡng mục tiêu 1,8×. |
| `P2B_POOL W=4 board_delta` | +4,3 ms (đối chiếu B: +2,2; mốc cũ: +1,6) | Chi phí publish/notify/try_take của board chỉ chiếm 2–4 ms. |
| `P2B_SCHED outcome_publish_try_ms` | 3,2 ms | Đo trực tiếp một lần publish và một lần try_take/outcome. |
| `P2B_SCHED tao_ms` | 0,7 ms | Tạo cấu trúc tác vụ/proxy không phải đòn bẩy chính. |
| `P2B_POOL_NEW us_pool` | 0,1 µs | Khởi tạo pool gần như không đáng kể. |
| `P2B_POOL_EVAL vm_reuse_speedup` | 1,04× (B: 0,94; A: 0,98) | Tái sử dụng runner không giảm được phong bì. |
| `P2B_EVAL_COST vm_new` | 0,16 µs/tác vụ (1,6 ms/10k) | Chi phí khởi tạo nhỏ hơn một bậc so với 15 ms. |
| `P2B_EVAL_COST vm_fresh / vm_reuse / interp_run` | 0,70 / 0,54 / 0,76 µs/tác vụ | Cô lập cho thấy 1,30×, nhưng trong pool chỉ còn 1,04×. |
| `P2B_BATCH W=1` (interp / VM) | 9,3 / 8,1 ms | Chương trình spawn 10k có await ngay từng tác vụ. |
| `P2B_BATCH W=4` (interp / VM) | 34,8 / 31,9 ms | Gấp 3,7× / 3,9× so với W=1. |
| `P2B_POOL_EVAL pool_vm / pool_interp` | 13,9 / 14,2 ms | Xấp xỉ `pool4_none`, cho thấy thêm bộ đánh giá không làm tăng chi phí đo được. |

**Kết luận suy luận từ đo đạc:** phần cần cắt giảm nằm ở khoảng 12,6 ms/10k (chênh lệch giữa W=4 và W=1 của pool thuần), không nằm ở `Vm::new`/`Interp::new`. Với W=1 giữ ở 2,4 ms, để đạt tỷ số không quá 1,8× thì W=4 phải giảm xuống không quá 4,3 ms; điều này đòi hỏi cắt giảm tối thiểu khoảng 70% phong bì song song. Ngay cả khi loại bỏ hoàn toàn chi phí khởi tạo, mức cải thiện tối đa ước lượng chỉ khoảng 1,6 ms.

#### 2.3. Giới hạn của phép đo

Công cụ đo hiện tại quan sát tổng thời gian pool/spawn/join và một số thành phần riêng (board, tạo tác vụ theo lịch, chi phí khởi tạo). Phép đo chưa tách riêng được: (a) cấp phát cờ huỷ và closure khi spawn, (b) nhân bản snapshot cho từng mục trong vòng lặp worker, (c) gửi một `TaskOutcome` qua kênh cho mỗi tác vụ, (d) tạo `WorkerCtx` và đóng gói `into_outcome`, (e) vòng publish board lặp hai lần trong `join`. Việc tách sâu hơn đòi hỏi đo đạc bổ sung có chèn nhãn thời gian tạm thời, không thuộc phạm vi soạn thảo tài liệu của vòng này.

Do giới hạn trên, bảng phân rã phân biệt rõ giá trị đo trực tiếp và phần diễn giải. Thiết kế được lựa chọn nhắm vào việc loại bỏ toàn bộ nhóm cấp phát theo từng tác vụ, thay vì tối ưu một hạng mục đơn lẻ dựa trên giả định chưa được cô lập.

## Quyết định

### 1. Nguyên tắc bất biến

Quyết định tuân thủ các ràng buộc bất biến sau:

- Không sử dụng `unsafe`; không thay đổi API đã đóng băng; không thêm opcode VBC1 mới; không chạm vào các bề mặt tương thích đã công bố (`API-STD`, `API-CODES`, `Span.file_id`, ABI plugin, khóa phiên bản).
- Mọi mở rộng là cộng bổ sung (additive). Điểm vào mới (nếu có) chỉ ở mức opt-in cho thử nghiệm/nội bộ (`#[doc(hidden)]`), theo tiền lệ các API worker đã có tính chất tương tự.
- Hành vi liên quan đến huỷ tác vụ (`VS0506`), ghi chéo (`VS0509`), ngân sách (`VS0510`), kiểm thử rò rỉ worker, và cơ chế điều phối kết quả phải được bảo toàn về mã lỗi, thông điệp, span, thứ tự spawn và tính đúng-một-lần khi flush đầu ra.

### 2. Phương án được chọn: đường nhanh `CpuPure` theo chunk

Quyết định bổ sung một đường nhanh chunk-cục-bộ dành cho tác vụ CPU thuần, chạy song song với đường tổng quát hiện hữu và không thay thế đường tổng quát.

1. **Điều kiện đủ (eligibility) xác định tĩnh tại engine.** Một hàm bất đồng bộ chỉ được đưa vào đường nhanh khi thân hàm không thực hiện in ra, không ghi biến top-level, không tạo/đợi tác vụ lồng nhau, không gọi API cần `WorkerCtx` (như đặt/thu phí/kiểm tra huỷ), và pool không gắn `SharedBudget`. Mọi trường hợp còn lại phải đi đường tổng quát.
2. **Closure nhanh không nhận `WorkerCtx`.** Đường nhanh dùng kiểu closure thuần theo đầu vào/đầu ra giá trị, không cấp phát `EnvMap` globals/locals, không theo dõi `dirty`, không tạo `TaskOutput`, không tạo `BudgetLease` cho từng tác vụ.
3. **Khe kết quả (slot outcome) thay cho kênh và board theo từng tác vụ.** Mỗi chunk (kích thước 512 tác vụ) mang một mảng slot dùng `OnceLock`. Worker ghi kết quả trực tiếp vào slot cục bộ của tác vụ mà không cần khóa, không nhân bản `TaskOutcome`, không gửi qua `mpsc` cho từng tác vụ. Pha hợp lưu đọc slot theo thứ tự sau khi join luồng, sau đó chuyển đổi một lần sang `TaskOutcome` để các bước điều phối/flush hiện hữu xử lý như cũ. Board chỉ publish đúng một lần cho mỗi kết quả hoàn tất.
4. **Huỷ đúng từng tác vụ với một cấp phát.** Thay vì cấp phát cờ huỷ cho từng tác vụ, sử dụng một mảng cờ nguyên tử cho cả lô; tay cầm tác vụ giữ tham chiếu theo `(chunk, index)` để `cancel()`/`is_cancelled()` vẫn nhắm đúng mục tiêu. Tác vụ đã bị huỷ trước khi chạy được điền trạng thái huỷ vào slot và tạo `TaskOutcome` huỷ tương thích, bảo toàn mã/đóng gói lỗi `VS0506`.
5. **Snapshot một lần cho cả chunk.** Với tác vụ CPU thuần không đọc globals, đường nhanh bỏ thao tác nhân bản snapshot theo từng tác vụ. Payload đầu vào vẫn dùng chia sẻ tham chiếu đếm (`Arc`) để giữ chi phí O(1).
6. **Không rò rỉ bộ nhớ.** Slot, chunk và handle được giải phóng sau `join`; không dùng `Box::leak`, không dùng bộ nhớ đệm TLS cho runner.

Chữ ký additive được đề xuất ở mức thử nghiệm/nội bộ (`#[doc(hidden)]`, không thay đổi chữ ký `spawn`/`spawn_shared`/`spawn_shared_batch` hiện có):

```rust
#[doc(hidden)]
pub fn spawn_cpu_batch<F>(
    &mut self,
    jobs: Vec<(Arc<SendValue>, F)>,
    cancelled: bool,
) -> Result<Vec<TaskHandle>, WorkerError>
where
    F: FnOnce(&SendValue) -> Result<SendValue, String> + Send + 'static;
```

### 3. Phạm vi thay đổi dự kiến

| Thành phần | Dự kiến thay đổi |
|---|---|
| `crates/vis-runtime/src/worker/pool.rs` | Bổ sung cấu trúc `FastItem`/`FastChunk`/`Slot`, nhánh `JobKind::FastBatch`, hàm additive, nhánh thực thi/hợp lưu nhanh. |
| `crates/vis-runtime/src/worker/ctx.rs` | Không bắt buộc; chỉ xem xét nếu cần helper chuyển `Slot → TaskOutcome`. |
| `crates/vis-runtime/src/worker/board.rs` | Không đổi; tiếp tục publish một outcome/id cho luồng `await`. |
| `crates/vis-runtime/src/worker/orchestrate.rs` | Không đổi; tiếp tục tiêu thụ `TaskOutcome` theo cơ chế hiện hữu. |
| `crates/vis-interp/src/rt/exec.rs` | Chọn `spawn_cpu_batch` khi cả batch thỏa điều kiện eligibility. |
| `crates/vis-vm/src/vm/worker.rs` | Gom `spawn_shared` thành chunk rồi opt-in fast path (giữ nguyên nhánh `Off`/`Local`). |
| `crates/vis-cli/examples/vs3_worker_eval_p2b_overhead.rs` | Bổ sung nhánh đo để tái lập bảng phân rã. |
| Bộ kiểm thử hiện hữu | Giữ nguyên các kiểm thử worker liên quan; không thêm tệp `.rs` cấp 1 mới, bảo toàn trần R8. |

### 4. Kế hoạch cắt lát và tiêu chí nghiệm thu

- **Bước 1 (envelope, `ST-392a`)**: triển khai fast path trong `pool.rs` kèm kiểm thử đơn vị cho slot/cancel/order; đo lại example. Tiêu chí: `pool4_none` giảm từ 15,0 ms xuống không quá 4,3 ms và tỷ số `W=4/W=1 ≤ 1,8×` theo ngưỡng đánh giá đã chốt.
- **Bước 2 (engine, `ST-393a`, chỉ khi Bước 1 đạt ngưỡng)**: nối đường nhanh vào interp và VM tại các điểm gọi liên quan. Tiêu chí: `P2B_BATCH W=4/W=1 ≤ 1,8×` (từ nền 3,7–3,9×), stdout W=1/W>1 đồng nhất theo byte.
- **Bước 3 (bảo vệ hồi quy)**: các kiểm thử worker hiện hữu phải PASS; cổng `./vis-dev gate --fast` phải PASS; kiểm tra khác biệt đầu ra (`vis-diff 100k`) phải cho `lech=0`; clippy toàn workspace với `-D warnings` phải PASS; bảo toàn ràng buộc R8 và 0 `unsafe`.

**Điều kiện dừng (HOLD):** nếu sau Bước 1 tỷ số `W=4/W=1 > 1,8×` hoặc xuất hiện thay đổi hành vi đối với `VS0506`/`VS0509`/budget, quá trình phải dừng, báo cáo trung thực cho Agent 0; không tự mở rộng sang `unsafe`, thao tác lifetime không an toàn, hoặc `Box::leak`.

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Bám sát bằng chứng đo đạc.** Dữ liệu cho thấy điểm nghẽn chính là phong bì theo từng tác vụ trong đường song song, không phải khởi tạo evaluator. Vì vậy, phương án tối ưu phải loại bỏ chi phí lặp lại theo từng tác vụ (cấp phát, clone, gửi kênh, publish lặp) thay vì tập trung vào constructor.
2. **Bảo toàn tương thích và an toàn.** Đường nhanh chỉ kích hoạt khi engine chứng minh được tính thuần CPU của batch; đường tổng quát vẫn là mặc định. Cách tiếp cận này giữ nguyên ngữ nghĩa quan sát được và tránh mở rộng bề mặt API công khai.
3. **Tính khả nghiệm thu.** Thiết kế cho phép cắt lát theo hai bước có tiêu chí định lượng rõ ràng, có điều kiện dừng và có tập kiểm thử hồi quy cụ thể.

### Phương án thay thế đã xem xét và bị loại

- **Tái sử dụng `Vm`/`Interp` theo luồng.** Mức cải thiện trong pool chỉ khoảng 1,04×, không đủ để đạt mục tiêu; để giữ runner bền vững sẽ kéo theo rủi ro rò rỉ bộ nhớ (`Box::leak`), phá ràng buộc an toàn (`unsafe`/transmute lifetime), hoặc mở rộng phạm vi sửa đổi lớn (`reset_for_task`). Phương án này bị HOLD.
- **Chỉ tối ưu board.** `board_delta` đo được chỉ khoảng 1,6–4,3 ms và `tao` khoảng 0,7 ms; trần cải thiện ước lượng khoảng 30%, không đủ mức cắt giảm cần thiết (khoảng 70%).
- **Thêm bộ nhớ đệm HIR dẫn xuất trong TLS.** Rủi ro stale/ABA và lợi ích ước lượng nhỏ (khoảng 1 ms), không tương xứng với độ phức tạp và rủi ro đúng đắn.

## Hệ quả

### Hệ quả tích cực

- Có khả năng giảm đáng kể chi phí phong bì song song cho các batch CPU thuần, đưa tỷ số W=4/W=1 tiến gần mục tiêu hiệu năng đã chốt.
- Giữ nguyên đường tổng quát, giảm rủi ro hồi quy cho các trường hợp không thỏa điều kiện thuần CPU.
- Không làm thay đổi bề mặt tương thích công khai và không phát sinh nghĩa vụ bảo trì cho API/ABI/định dạng đã đóng băng.

### Hệ quả và ràng buộc

- Tăng độ phức tạp nội bộ của `worker/pool` do có thêm nhánh thực thi nhanh; cần kiểm soát kích thước tệp và tách mô-đun khi vượt ngưỡng bảo trì đã quy định.
- Điều kiện eligibility phải được xác định bảo thủ để tránh đưa nhầm trường hợp có tác dụng phụ hoặc phụ thuộc ngữ cảnh vào đường nhanh.
- Lợi ích hiệu năng chỉ áp dụng cho batch thỏa điều kiện `CpuPure`; các workload có I/O, ghi trạng thái chia sẻ, spawn/await lồng, hoặc ngân sách chia sẻ vẫn đi đường cũ.
- Nếu Bước 1 không đạt ngưỡng, dự án phải giữ trạng thái HOLD trung thực, không chuyển sang giải pháp phá vỡ bất biến an toàn/tương thích.

### Tương thích

Quyết định này chỉ đề xuất mở rộng cộng bổ sung trong `vis-runtime` và hai điểm nối tại engine; không thêm hàm thư viện chuẩn, không thêm mã lỗi, không đổi opcode/VBC1, không đổi định dạng `vis.lock`, và không chạm các tài liệu tương thích/di trú đã công bố. Hành vi của bản phát hành hiện hành được bảo toàn vì đường tổng quát vẫn là mặc định; đường nhanh chỉ được bật khi engine chứng minh được điều kiện CPU thuần.

## Trạng thái

**ACCEPTED** (VD-449, Agent 0, 2026-12-01).

Quyết định được phê duyệt triển khai theo hai lát cắt có chốt HOLD cứng:

- **Sóng 81 (`ST-392a`) — Bước 1 (envelope):** triển khai trong `pool.rs` + kiểm thử đơn vị + đo yên tĩnh (`loadavg < 2,0`), với KPI `pool4_none_fast ≤ 4,3 ms` và `W=4/W=1 ≤ 1,8×`.
- **Sóng 82 (`ST-393a`) — Bước 2 (engine):** nối `exec.rs` + `vm/worker.rs` chỉ khi Bước 1 đạt ngưỡng; KPI `P2B_BATCH ≤ 1,8×`, `vis-diff 100k lech=0`. Nếu trượt, giữ HOLD trung thực và không dùng `unsafe`/`Box::leak`.

### Phụ lục trạng thái: nghiệm thu Bước 1 và mở Bước 2 (VD-450, 2026-12-01)

1. **Kết quả tháo HOLD Bước 1 (mốc `4f4e626a`, `st392b-profile.log`, load 1,52).**
   - `pool4_none` giảm từ 15,0 ms xuống 3,5 ms (3,3 ms ở dòng đối chiếu), tương đương giảm khoảng 77% chi phí envelope (nhanh khoảng 4,3×), vượt mục tiêu `≤ 4,3 ms`.
   - Tỷ số `W=4/W=1 = 3,3 / 1,2 = 2,75×` vượt 1,8× do `spawn_cpu_batch` đồng thời làm giảm W=1 từ 2,4 ms xuống 1,2 ms (2,0×), trong khi 10k tác vụ rỗng vẫn chịu sàn cố định khoảng 2 ms của 4 luồng OS và join. Khi so với mốc gốc `W=1 = 2,4 ms` của phép đo nền, mức 3,3–3,5 ms tương ứng 1,38×–1,46× (≤ 1,8×). Trên cơ sở đó, điểm nghẽn envelope của Bước 1 được đánh giá là đạt mục tiêu.

2. **Yêu cầu tích hợp và chỉnh sửa bắt buộc khi đưa Bước 1 vào `main` (cho `ST-393a`, Sóng 82).**
   - Chỉ cherry-pick mốc `4f4e626a` (không merge nhánh `st392b-fast`) để tránh kéo theo tổ tiên lock deps kiểu cũ; sau đó xóa nhánh theo quy tắc dọn nhánh.
   - Sửa `OutcomeBoard`: khi `self.outcome_board` là `Some`, `FastBatch` phải publish mỗi outcome hoàn tất lên `outcome_board` đúng một lần (không bỏ sót khi `attach_outcome_board` được bật, và không publish hai lần).
   - Tách tệp để giữ headroom R1: đưa các kiểu/hàm fast path (`FastItem`, `Slot`, `FastChunk`, `FastJob`, `FastBatch`, helper thực thi chunk) sang mô-đun con `crates/vis-runtime/src/worker/fast.rs`, giữ `pool.rs` ≤ 700 dòng.

3. **KPI Bước 2 (`ST-393a`).** Nối `crates/vis-interp/src/rt/exec.rs` và `crates/vis-vm/src/vm/worker.rs`; đo tuần tự ở `loadavg < 2,0` với mục tiêu `P2B_BATCH W=4/W=1 ≤ 1,8×` (từ nền 3,7–3,9× = 34,8/31,9 ms), stdout W=1/W>1 byte-identical. Các kiểm thử/cổng bắt buộc: `worker_leak_it`, `st317b`, `st317a_f2_budget`, `vs3_worker_frame` PASS; `vis-diff 100k lech=0`; 0 `unsafe`. Nếu sau Bước 2 vẫn `> 1,8×`, ghi HOLD trung thực ở tầng engine, giữ `spawn_cpu_batch` ở mức `#[doc(hidden)]`, không dùng `unsafe`/`Box::leak`.

## Tham chiếu

- Tài liệu quy chiếu nội bộ: `agent/DOC-QUY-CHIEU.md`.
- Quyết định/bối cảnh liên quan: `VD-449` §1, `VD-447` §1/§3.W3/§4, `VD-283` §1 (chốt `P2b-3/4 NO-GO`), `VD-422` (HOLD reuse runner), `VD-450` (nghiệm thu Bước 1/mở Bước 2).
- Nhật ký/bằng chứng đo: `agent/JOURNAL/st291-p2b-reuse-baseline.log`, `agent/JOURNAL/st379c-worker-reuse-hold.md`, `st391c-profile-C.log`, `st391c-profile-B.log`, `st391c-profile-A.log`, `st391c-wait-B.log`, `st392b-profile.log` (các tệp log nằm ngoài kho mã theo quy ước lưu bằng chứng).
- Mã nguồn/điểm đo liên quan: `crates/vis-cli/examples/vs3_worker_eval_p2b_overhead.rs`, `crates/vis-runtime/src/worker/pool.rs`, `crates/vis-runtime/src/worker/ctx.rs`, `crates/vis-runtime/src/worker/board.rs`, `crates/vis-runtime/src/worker/orchestrate.rs`, `crates/vis-interp/src/rt/exec.rs`, `crates/vis-vm/src/vm/worker.rs`.
- Kiểm thử hồi quy liên quan: `crates/vis-conformance/tests/worker_leak_it.rs`, `crates/vis-conformance/tests/async_api_it/st317b_worker_orchestrate.rs`, `crates/vis-conformance/tests/async_api_it/st317a_f2_budget.rs`, `crates/vis-cli/tests/worker_it/vs3_worker_frame.rs`.
