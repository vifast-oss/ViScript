<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-027: Bổ sung API byte thô cho hệ thống tệp, bản ghi `ProcOut` cho tiến trình và CSPRNG trên Windows

## Tóm tắt

Văn bản này ghi nhận quyết định thiết kế nhằm mở rộng thư viện chuẩn ViScript theo hướng bổ sung, không phá vỡ tương thích. Quyết định bao gồm ba nhóm thay đổi: (1) bổ sung cặp hàm `fs.read_raw`/`fs.write_raw` để thao tác dữ liệu byte thô kiểu `bytes`; (2) bổ sung bản ghi dựng sẵn `ProcOut` cùng hai hàm `proc.run_out`/`proc.run_with_out` trả về kết quả tiến trình có cấu trúc; và (3) kích hoạt nguồn ngẫu nhiên an toàn mật mã (CSPRNG) trên Windows thông qua `ring`.

Phạm vi thay đổi được giới hạn như sau: `API-STD` tăng từ **420 lên 424** (bổ sung 4 hàm), số module giữ nguyên **27**; bổ sung **1** bản ghi dựng sẵn `ProcOut` (`RecId(3)`) và **2** biến thể `Ty` (`ProcOut`, `ResultProcOutErr`); không bổ sung mã `API-CODES` mới (giữ **59**); không thêm gói Cargo mới (đã có `ring` trong workspace/lock), không sử dụng `unsafe`; giữ nguyên `VBC1 VERSION = 2` và `Value = 32 B`.

## Bối cảnh

Quyết định này thuộc Pha 4B của `VD-892` (thi công `ST-873`) và được chốt bởi `VD-897` (Agent 0, 2026-12-15). Bối cảnh kỹ thuật bao gồm các điểm sau.

1. **Hệ thống tệp (`std.fs`)**: Các API hiện hữu `fs.read_bytes`/`fs.write_bytes` biểu diễn dữ liệu nhị phân dưới dạng `list[int]`, phù hợp cho tương thích di sản nhưng không phản ánh trực tiếp kiểu `bytes` của ngôn ngữ. Nhu cầu thực tiễn đòi hỏi một cặp API làm việc trực tiếp với `bytes` để tránh chuyển đổi trung gian và giảm mơ hồ kiểu.

2. **Tiến trình (`std.proc`)**: Các API `proc.run`/`proc.run_with` trả kết quả dưới dạng `map[str,str]`, trong đó trường mã thoát được mã hóa bằng chuỗi. Cách biểu diễn này không tận dụng được hệ kiểu trường của bản ghi và làm suy yếu tính tường minh của giao diện.

3. **CSPRNG trên Windows**: Theo định hướng PA-B gọn đã nêu trong [`ADR-015`](ADR-015-csprng-crypto-random.md), nền tảng Windows chưa có đường dẫn CSPRNG tương đương với Unix trong triển khai hiện tại. Cần một phương án bổ sung nguồn ngẫu nhiên an toàn mật mã cho Windows mà không mở rộng bề mặt phụ thuộc một cách không kiểm soát.

4. **Ràng buộc tương thích**: Kho API chuẩn đang ở trạng thái đóng băng theo `VD-129`/`R10` (`agent/API-STD.txt`), do đó mọi bổ sung phải được ghi nhận rõ ràng, có kiểm đếm và tuân thủ quy trình regen được ủy quyền.

## Quyết định

### 1. Bổ sung API byte thô cho `std.fs`

| `StdId` | Tên và chữ ký (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `FsReadRaw` | `fs.read_raw(str) -> Result[bytes, Error]` | Đọc toàn bộ nội dung tệp thành giá trị `bytes` thực (`Value::Bytes`, không phải `list[int]`). Trường hợp thiếu tệp hoặc lỗi I/O trả về `Err(Error)` ở mức dữ liệu; truy cập ngoài `cap` hoặc vi phạm symlink gây trap `VS0604`. |
| `FsWriteRaw` | `fs.write_raw(str, bytes) -> Result[(), Error]` | Ghi hoặc cắt tệp và ghi đúng nội dung `bytes`. Lỗi I/O trả về `Err(Error)`; truy cập ngoài `cap` gây `VS0604`. |

Hai hàm mới liên kết trực tiếp với `HostFs::read_bytes`/`write_bytes` (lớp host đã sử dụng `Vec<u8>`), do đó không phát sinh syscall hay năng lực (`cap`) mới. Lỗi host được chuẩn hóa qua `hop_nhat_fs`: `DAU_QUYEN` được ánh xạ thành trap `VS0604`, các lỗi còn lại được chuyển thành `Result.Err`.

Các API `fs.read_bytes`/`fs.write_bytes` (dạng `list[int]`) được giữ nguyên như giao diện di sản.

### 2. Bổ sung bản ghi dựng sẵn `ProcOut` và hai hàm trả bản ghi cho `std.proc`

| `StdId` | Tên và chữ ký (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `ProcRunOut` | `proc.run_out(str, list[str], str) -> Result[ProcOut, Error]` | Cùng ngữ nghĩa với `proc.run` (truyền argv trực tiếp, không qua shell; exit code khác 0 vẫn là `Ok`), nhưng trả về bản ghi `ProcOut`. |
| `ProcRunWithOut` | `proc.run_with_out(str, list[str], str, str, map[str,str]) -> Result[ProcOut, Error]` | Cùng ngữ nghĩa với `proc.run_with` (bổ sung `cwd` và `env`), nhưng trả về bản ghi `ProcOut`. |

`ProcOut` là bản ghi dựng sẵn, không thuộc prelude toàn cục, với cấu trúc:
`ProcOut { code: int, stdout: str, stderr: str }` (`code == 0` tương đương ngữ nghĩa `ok` trước đây; trường chuỗi `ok` bị loại bỏ).

Thứ tự đăng ký bản ghi dựng sẵn được cố định: sau `Error`/`RowSet`/`Span`, do đó `ProcOut` nhận `RecId(3)` trên `.vis`. Trên `.vish` (có prelude `FileEntry`/`FileEntryLong`/`ProcEntry`), `declare_kieu_dung_san` được gọi **trước** `dang_ky_prelude` để bảo đảm `Error`/`RowSet`/`Span`/`ProcOut` giữ `RecId(0..=3)` nhất quán với `Ty::sang_type()`.

Các hàm `proc.run`/`proc.run_with` trả `map[str,str]` được giữ nguyên. Hai hàm mới yêu cầu `cap[Proc]`/host (thiếu gây `VS0604`); khi ở frame `async` trả `Err` dữ liệu (không fallback blocking); khi chạy với `--no-extern` sẽ tắt host và gây `VS0604`; các lỗi trap khác `VS0604` được chuyển thành `Err(Error)` dữ liệu.

### 3. CSPRNG trên Windows

- Bổ sung feature tùy chọn `windows-csprng = ["dep:ring"]` trong `vis-runtime`; phụ thuộc `ring` chỉ bật với target `cfg(windows)` và ở dạng tùy chọn (không kéo vào build Linux/macOS/WASI). `vis-cli` bật `windows-csprng` trong default features để binary phát hành có CSPRNG Windows; kiểm tra chéo `vis-targets` xác nhận không kéo `ring` ngoài phạm vi dự kiến.
- `doc_ngau_nhien` sử dụng `ring::rand::SystemRandom` khi `cfg(all(windows, feature = "windows-csprng"))`, giữ `/dev/urandom` trên Unix; các nền tảng còn lại (WASI/không bật feature) giữ trap `VS0604`.
- `ring` đã có trong `Cargo.lock` của workspace (phục vụ kiểm chữ ký gói), do đó không phát sinh gói mới và không phát sinh `unsafe` trong mã dự án. Ngữ nghĩa ba hàm `crypto.random_bytes`/`random_token`/`uuid_v4` không thay đổi: miền `1..=65536`, lỗi nguồn trả `Err`, nền không hỗ trợ trả `VS0604`.
- Gỡ skip `crypto_random.vis` trên Windows trong `stdlib_it/stdlib.rs`; test parity CLI chạy trên cả hai engine.

### 4. Tác động đến đóng băng API và tài liệu

- `agent/API-STD.txt`: tăng từ **420 lên 424** dòng, số module giữ nguyên **27** (`fs`, `proc` đã tồn tại). Việc regen thực hiện bởi Agent 0 hoặc người được ủy quyền theo `VD-129` (`VIS_FREEZE_REGEN=1 cargo test -p vis-conformance --test lib_api_it api_dong_bang`).
- `agent/API-CODES.txt`: **không đổi** (59); không thêm mã lỗi mới (sử dụng `Error` dữ liệu và `VS0604` sẵn có).
- Các khóa đếm được cập nhật cùng commit mã: `stdid_tests.rs`/`stdlib_ty.rs` (424), `host_parity` `HOST_69` (105 → 107, bổ sung `fs.read_raw`/`fs.write_raw` và ca parity tương ứng).

## Lý do và phương án thay thế

### Lựa chọn bổ sung `fs.read_raw`/`fs.write_raw` thay vì thay đổi `read_bytes`/`write_bytes`

Phương án được chọn là bổ sung cặp API mới, giữ nguyên `fs.read_bytes`/`fs.write_bytes` (`list[int]`) như giao diện di sản. Cách tiếp cận này bảo toàn tương thích ngược, đồng thời cung cấp đường dẫn làm việc trực tiếp với `bytes` cho mã mới, tránh chi phí chuyển đổi và giảm mơ hồ kiểu.

Phương án thay thế bị bác bỏ là thay đổi ngữ nghĩa hoặc kiểu trả về của `read_bytes`/`write_bytes`. Phương án đó có lợi về tính gọn bề mặt API nhưng gây rủi ro phá vỡ mã hiện hữu phụ thuộc vào biểu diễn `list[int]`.

### Lựa chọn bổ sung bản ghi `ProcOut` thay vì thay đổi `proc.run`/`proc.run_with`

Phương án được chọn là giữ nguyên `proc.run`/`proc.run_with` trả `map[str,str]` và bổ sung hai biến thể trả bản ghi `ProcOut`. Bản ghi cho phép biểu diễn `code` với kiểu `int` tường minh, cải thiện tính an toàn kiểu ở điểm gọi mà không phá vỡ mã cũ.

Đánh đổi được chấp nhận là phải bổ sung một bản ghi dựng sẵn (`RecId` mới trong nhóm builtin) và phải bảo toàn thứ tự đăng ký tương thích với `.vish`. Phương án thay thế bị bác bỏ là thay đổi trực tiếp kiểu trả về của `proc.run`/`proc.run_with`, vì sẽ phá vỡ tương thích.

### Lựa chọn PA-B gọn cho CSPRNG Windows (`ring` chỉ bật trên Windows)

Phương án được chọn là dùng `ring` dưới dạng phụ thuộc tùy chọn, chỉ bật trên `cfg(windows)`, và chỉ bật mặc định ở `vis-cli`. Phương án này đáp ứng nhu cầu thực tế trên Windows nhưng không kéo phụ thuộc vào Linux/macOS/WASI, đồng thời không vi phạm ràng buộc "không thêm phụ thuộc ngoài mới" vì `ring` đã tồn tại trong `Cargo.lock` của workspace.

Phương án thay thế (bật `ring` rộng rãi cho mọi nền tảng hoặc thêm phụ thuộc khác) bị bác bỏ do làm tăng bề mặt phụ thuộc và rủi ro build không cần thiết.

## Hệ quả

### Tương thích và hành vi

- Tương thích ngược được bảo toàn cho `fs.read_bytes`/`fs.write_bytes` và `proc.run`/`proc.run_with`.
- `read_raw`/`write_raw` dùng cùng ranh giới host/cap với đường dẫn byte hiện có; không mở rộng syscall hay năng lực mới.
- `ProcOut` là bản ghi dựng sẵn nhưng không phải prelude toàn cục; thứ tự `RecId` phải được giữ ổn định giữa `.vis` và `.vish`.
- Trên nền tảng không hỗ trợ CSPRNG theo cấu hình hiện tại (WASI/không bật feature), hành vi trap `VS0604` được giữ nguyên.

### Rủi ro và biện pháp giảm thiểu

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| `ProcOut` lệch `RecId` trên `.vish` do prelude | Dựng builtin trước `dang_ky_prelude` và xác minh bằng test `vis check` với tệp `.vish` |
| `ring` bị kéo vào build không phải Windows | Khai báo optional + target `cfg(windows)`; chỉ bật mặc định ở `vis-cli`; có kiểm tra chéo cross-check |
| Windows thiếu nguồn ngẫu nhiên khi không bật feature | `co_csprng()` giữ trap `VS0604`, nhất quán với WASI |
| Lệch sổ cập nhật khi tăng 420 → 424 | `vis-state-check` khóa các anchor và `api_dong_bang` khóa trạng thái freeze |

### Kế hoạch xác minh

Các ca kiểm thử được xác định để xác nhận quyết định:

1. `st873_read_raw_write_raw_parity`: ghi byte `\x00\xffAB`, đọc lại hex/độ dài/starts_with, cắt tệp khi ghi đè, đọc tệp thiếu trả `Err`, parity `--interp` ≡ `--vm`.
2. `st873_proc_out_parity`: `proc.run_out` với exit 0/≠0, `proc.run_with_out` với cwd/env, truy cập `o.code`/`o.stdout`/`o.stderr`, truyền tham số `ProcOut`, và parity hai engine.
3. `st873_crypto_random_parity`: `random_bytes` 16, `random_token`, `uuid_v4` trên cả hai engine; chạy trên Windows với `windows-csprng`.
4. `st873_vish_procout_thu_tu_record_dung_san`: `vis check` tệp `.vish` có `cmd` dùng `proc.run_out` + `o.stdout` (chống lệch `RecId` do prelude).
5. `host_parity::fs`: bổ sung lời gọi thực `fs.write_raw`/`fs.read_raw` và cập nhật kỳ vọng `walk_n`.

## Trạng thái

**ACCEPTED** — quyết định đã được chốt bởi `VD-897` (Agent 0, 2026-12-15); phạm vi thi công tương ứng là `ST-873`.

## Tham chiếu

- [`ADR-015`](ADR-015-csprng-crypto-random.md) — CSPRNG/crypto random (PA-B gọn).
- `VD-892` §Pha 4B (`ST-873`) — căn cứ kế hoạch thi công.
- `VD-897` — quyết định chốt ADR này.
- `VD-129`/`R10` — quy tắc đóng băng và quy trình regen `API-STD.txt`.
- `agent/API-STD.txt` — danh mục API chuẩn (420 → 424).
- `agent/API-CODES.txt` — danh mục mã lỗi (không đổi, 59).
