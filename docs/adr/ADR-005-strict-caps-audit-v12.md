<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-005 — Kiểm toán quyền opt-in cho cơ chế `strict-caps` (`#43`, `#120`, `#33` pha 1) trong nhánh `v1.2.0`

## Tóm tắt

Văn bản này ghi nhận quyết định kiến trúc đối với ba hạng mục liên quan cơ chế siết quyền truy cập tài nguyên của ViScript: (1) hoàn thiện hành vi nhận cờ `--strict-caps` trong các nhánh `--sandbox-check` và `--dry` (`#43`); (2) hoàn thiện công bố và kiểm chứng hồi quy cho `vis test --strict-caps` (`#120`); và (3) bổ sung chế độ kiểm toán chỉ ghi nhận, không chặn (`--audit-caps`) như pha 1 của `#33`.

Quyết định được phê duyệt với trạng thái `ACCEPTED` (`VD-452`, Agent 0, 2026-12-01), có hiệu lực triển khai cho Track `v1.2.0` (Sóng 85+) và chỉ được mở mã sau khi nhãn `v1.1.0` đã được cắt. Phạm vi thay đổi bị ràng buộc nghiêm ngặt bởi nguyên tắc bổ sung tương thích của dòng `1.x`: giữ nguyên hành vi mặc định `1.0`, không bật `--strict-caps` toàn cục ngoài ngữ cảnh `use pkg.*`, không sử dụng `unsafe`, không thay đổi 167 mục `API-STD`, 56 mục `API-CODES`, hay các mã thoát CLI hiện hành.

## Bối cảnh

### 1. Hiện trạng mã nguồn và bằng chứng đối chiếu

Đối chiếu trực tiếp với mã nguồn tại thời điểm lập quyết định cho thấy cơ chế `strict-caps` đã tồn tại một phần, nhưng còn ba khoảng trống cần xử lý trước khi có thể dùng làm đường di trú an toàn cho `v2.0.0`.

| Hạng mục | Hiện trạng thực tế trong mã nguồn | Dẫn chứng (`tệp:dòng`) |
|---|---|---|
| `vis run --strict-caps` / `--no-strict-caps` | Đã có; cơ chế opt-in cho kịch bản thường; mặc định bật khi đồ thị nhập có `use pkg.*` (`VD-124`). | `crates/vis-cli/src/cli/run_cmd.rs:42-46,90-91,195-198,326-341`, `crates/vis-host-native/src/quyen/mod.rs:64-66,293-294,390-391,511-536` |
| `vis test --strict-caps` | Đã có; nhận cờ `--strict-caps` và truyền xuống tiến trình con cho cả `test fn` lẫn fixture `.out/.err`. | `crates/vis-cli/src/vistest/run.rs:11,56`, `crates/vis-cli/src/vistest/tien_trinh.rs:67`, `crates/vis-cli/src/vistest/ca.rs:68` |
| Khoảng trống #1 (`#43`) — `--sandbox-check` / `--dry` | Cả hai nhánh trả về sớm trước khi phân tích đồ thị nhập `co_pkg` và bỏ qua hoàn toàn cờ `strict_caps`/`no_strict_caps`; do đó không phản ánh chế độ siết quyền hiệu lực. | `crates/vis-cli/src/cli/run_cmd.rs:247-262`, `crates/vis-cli/src/cli/run.rs:138-167` |
| Khoảng trống #2 (`#120`) — Usage và kiểm toán corpus | Dòng usage cấp cao của `vis` chưa liệt kê `[--strict-caps]` của `vis test`; chưa có kiểm toán định kỳ corpus/host suite dưới `--strict-caps`. | `crates/vis-cli/src/main.rs:24`, `agent/SO-NO.md:208` |
| Khoảng trống #3 (`#33` pha 1) | Chưa có chế độ chỉ ghi nhận, không chặn (audit-only) để người dùng `1.x` phát hiện các vị trí thiếu `cap[...]` trước khi `v2.0.0` siết mặc định toàn cục. | `crates/vis-host-native/src/quyen/mod.rs:390,514,535`, `crates/vis-host-native/src/quyen/mo.rs:113`, `agent/SO-NO.md:120` |

### 2. Đo đạc corpus thực nghiệm

Số liệu đo trên corpus thật (`ST-393g`, `ps`, 2026-12-01) cung cấp cơ sở thực nghiệm cho quyết định:

- `vis test --strict-caps test/conformance`: **573 / 573 PASS (100%)**.
- `vis test --strict-caps test/sem`: **518 / 525 PASS (98,7%)**; chỉ còn **7 ca** truy cập hệ thống mà không khai báo `cap`.

Kết quả này cho thấy việc chuyển sang mặc định siết quyền ở `v2.0.0` là khả thi về mặt kỹ thuật, nhưng đồng thời xác nhận rằng việc bật mặc định trong `1.x` sẽ gây phá vỡ tương thích ngược và vì vậy không được chấp nhận trong phạm vi SemVer hiện hành.

## Quyết định

### Quyết định A — Hoàn thiện `#43`: `--sandbox-check` và `--dry` phải nhận biết `--strict-caps`

- Tại `crates/vis-cli/src/cli/run_cmd.rs:247-262`:
  - Kiểm tra mâu thuẫn `strict_caps && no_strict_caps` (đã thực hiện tại `:195-198`) được giữ nguyên.
  - Truyền trạng thái `strict_caps` (và, nếu là tệp, cảnh báo rõ khi có `use pkg.*` hay `--no-strict-caps`) vào `in_sandbox_check` (`cli/run.rs:138`) và `run_dry` (`cli/run.rs:167`) để in thêm một dòng thể hiện rõ chế độ cưỡng chế quyền (`strict-caps: bat|tat`).
  - Không thay đổi mã thoát `0`/`3`/`4` của `--sandbox-check` và `0`/`2` của `--dry`; khi không truyền `--strict-caps`, giữ nguyên dòng đầu ra cốt lõi cũ nhằm bảo toàn tương thích với các kiểm thử hiện có.

### Quyết định B — Hoàn thiện `#120`: công bố và kiểm chứng `vis test --strict-caps`

- Cập nhật dòng usage tại `crates/vis-cli/src/main.rs:24` để bổ sung `[--strict-caps]`, bảo đảm đồng nhất với `vistest/run.rs:11`.
- Bổ sung kiểm chứng hồi quy cho `vis test --strict-caps` trên `test/conformance` (đã đạt **573/573**) trong kiểm thử tích hợp hiện có (`crates/vis-cli/tests/cli_it/**`, **0 tệp `.rs` cấp 1 mới**, giữ nguyên ràng buộc R8 ở mức 39/40), đồng thời ghi nhận danh sách 7 ca `test/sem` cần khai báo `cap` cho lộ trình di trú `v2.0.0`.

### Quyết định C — `#33` pha 1 (bổ sung tương thích): thêm `--audit-caps` ở chế độ không chặn

- Bổ sung cờ opt-in **`--audit-caps`** trên `vis run` (`cli/run_cmd.rs` + `quyen::Quyen { audit: bool }` tại `crates/vis-host-native/src/quyen/mod.rs:64`) với ngữ nghĩa sau:
  - **Hành vi**: khi `audit == true` và `siet == false`, tại ba điểm kiểm tra (`quyen/mod.rs:390` cho FS, `:514` cho Proc, `:535` cho Net, và `quyen/mo.rs:113`), nếu chương trình truy cập tài nguyên nhưng chưa khai báo `cap[...]` tương ứng thì hệ thống **ghi một dòng cảnh báo có cấu trúc ra `stderr`** (`[audit-caps] thiếu cap[...]: ...`) nhưng **không chặn thực thi** (không trả `VS0604`, không thay đổi mã thoát `0`).
  - **Xung đột cờ**: trường hợp `--audit-caps` đi cùng `--strict-caps` được xem là mâu thuẫn cấu hình và phải trả lỗi dùng với mã thoát `2` một cách tường minh (không suy đoán ý định người dùng).
  - **Bảo toàn mặc định `1.x`**: khi không truyền cờ mới, `audit = false`; các chương trình `v1.0.0`/`v1.1.0` phải chạy tương đương hành vi trước đó.
  - **Phạm vi hoãn lại**: phần mang tính phá vỡ tương thích của `#33` (bật `--strict-caps` làm mặc định toàn cục) tiếp tục bị hoãn sang `v2.0.0` / VS4 theo [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3.

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Bảo toàn tương thích ngược dòng `1.x`**: bằng chứng corpus cho thấy còn 7/525 ca trong `test/sem` chưa khai báo `cap`; do đó, siết quyền mặc định toàn cục trong `1.x` sẽ tạo ra đứt gãy hành vi không được phép theo chính sách bổ sung tương thích.
2. **Khép kín tính nhất quán giao diện vận hành**: các nhánh `--sandbox-check`/`--dry` và `vis test` đã thuộc bề mặt chức năng liên quan `strict-caps`; việc không phản ánh đúng trạng thái cờ làm suy giảm giá trị quan sát và khả năng kiểm toán của người dùng.
3. **Tạo đường di trú thực nghiệm cho `v2.0.0`**: chế độ `--audit-caps` cung cấp tín hiệu thiếu quyền có cấu trúc nhưng không chặn thực thi, cho phép người dùng và bộ kiểm thử rà soát thiếu sót trước thời điểm chuyển mặc định ở nhánh phá vỡ tương thích.

### Phương án thay thế đã xem xét

| Phương án | Mô tả | Đánh giá |
|---|---|---|
| PA1 — Bật `--strict-caps` mặc định toàn cục trong `1.x` | Siết quyền ngay trong dòng hiện hành. | Bị bác bỏ: mâu thuẫn với nguyên tắc additive-only của `1.x` và phá vỡ tương thích ngược (đối chiếu 7 ca thất bại trên `test/sem` khi siết quyền). |
| PA2 — Chỉ bổ sung tài liệu/usage, không thêm cơ chế audit | Khắc phục công bố nhưng không cung cấp cơ chế quan sát thiếu quyền ở runtime. | Bị bác bỏ: không tạo được đường di trú thực nghiệm cho `#33` và không giảm rủi ro chuyển đổi ở `v2.0.0`. |
| PA3 — Opt-in audit + hoàn thiện strict-caps trên các nhánh liên quan (được chọn) | Bổ sung `--audit-caps` không chặn, đồng thời làm cho `--sandbox-check`/`--dry`/`vis test` phản ánh đúng chế độ quyền. | Được chọn: đáp ứng nhu cầu kiểm toán và nhất quán giao diện, trong khi vẫn bảo toàn hành vi mặc định của `1.x`. |

## Hệ quả

### Hệ quả tích cực

- Người dùng `1.x` có thêm cơ chế quan sát thiếu `cap[...]` ở mức cảnh báo, không bị gián đoạn thực thi.
- Các bề mặt lệnh liên quan quyền (`run`, `--sandbox-check`, `--dry`, `test`) trở nên nhất quán hơn về ngữ nghĩa cờ và thông tin phản hồi.
- Tạo cơ sở dữ liệu thực nghiệm (corpus + cảnh báo audit) cho quyết định bật mặc định ở `v2.0.0`.

### Hệ quả và ràng buộc

- Quyết định này **không** thay đổi mặc định bảo mật/chính sách quyền của `1.x`; phần breaking của `#33` vẫn bị hoãn sang `v2.0.0` / VS4.
- Việc triển khai phải tuân thủ các bất biến tương thích: 0 `unsafe` (R2); 0 thay đổi `API-STD` (167), `API-CODES` (56), VBC1, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`; không đổi mã thoát CLI `0/1/2/101/130`.
- Khi không truyền cờ mới, hành vi của chương trình `v1.0.0`/`v1.1.0` phải được giữ nguyên.

### Điều kiện nghiệm thu

- Bổ sung kiểm thử đơn vị và kiểm thử tích hợp CLI cho:
  - `--sandbox-check --strict-caps`;
  - `--dry --strict-caps`;
  - `--audit-caps` (FS/Net/Proc ghi cảnh báo ra `stderr` nhưng vẫn thoát `0`);
  - mâu thuẫn `--audit-caps --strict-caps` trả mã thoát `2`;
  - `vis test --strict-caps` trên tập conformance.
- Ràng buộc cấu trúc kiểm thử: giữ R8 ở mức 39/40 (0 tệp `.rs` cấp 1 mới trong kiểm thử tích hợp CLI).
- Cổng kiểm chứng bắt buộc: `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0`) + `cargo clippy --workspace --all-targets -- -D warnings`.

## Trạng thái

- **Trạng thái quyết định**: `ACCEPTED` (`VD-452`, Agent 0, 2026-12-01).
- **Hiệu lực triển khai**: Track `v1.2.0` (Sóng 85+).
- **Điều kiện mở mã**: chỉ triển khai sau khi nhãn `v1.1.0` đã được cắt.
- **Phạm vi tương thích**: 100% bổ sung tương thích trong dòng `1.x` (Additive-Only); không bật mặc định strict toàn cục.

## Tham chiếu

- Quyết định và ngữ cảnh quản trị: `VD-452`, `VD-451`, `VD-449`, `VD-124` (được nêu trong văn bản nguồn).
- Tài liệu liên quan:
  - [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1.7/§3
  - [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §2–§3
- Dẫn chứng mã nguồn:
  - `crates/vis-cli/src/cli/run_cmd.rs:42-46,90-91,195-198,247-262,326-341`
  - `crates/vis-cli/src/cli/run.rs:138-167`
  - `crates/vis-cli/src/main.rs:24`
  - `crates/vis-cli/src/vistest/run.rs:11,56`
  - `crates/vis-cli/src/vistest/tien_trinh.rs:67`
  - `crates/vis-cli/src/vistest/ca.rs:68`
  - `crates/vis-host-native/src/quyen/mod.rs:64-66,293-294,390-391,511-536`
  - `crates/vis-host-native/src/quyen/mo.rs:113`
- Theo dõi nội bộ:
  - `agent/SO-NO.md:120`
  - `agent/SO-NO.md:208`
- Số liệu corpus thực nghiệm: `ST-393g`, `ps`, 2026-12-01 (`vis test --strict-caps test/conformance`: 573/573 PASS; `vis test --strict-caps test/sem`: 518/525 PASS, 7 ca còn thiếu `cap`).