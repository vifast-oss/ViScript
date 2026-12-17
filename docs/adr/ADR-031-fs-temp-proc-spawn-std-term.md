<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-031 — Bổ sung `fs.temp_dir`/`fs.temp_file`, `proc.spawn` dạng luồng và mô-đun `std/term`

## Tóm tắt

Tài liệu này ghi nhận quyết định thiết kế nhằm mở rộng thư viện chuẩn ViScript theo ba hướng bổ trợ cho kịch bản công cụ dòng lệnh và tự động hóa: (i) cung cấp cơ chế tạo thư mục/tệp tạm an toàn trong không gian tạm của hệ điều hành; (ii) cung cấp giao diện khởi tạo tiến trình con có trả về luồng dòng (`stream[str]`) để xử lý đầu ra theo lối lười; và (iii) chuẩn hóa mô-đun `std/term` dựa trên hạ tầng `vish-term` đã có. Quyết định có tính chất bổ sung (additive), không phá vỡ tương thích nhị phân/ABI ở mức định dạng đã chốt: không thêm gói Cargo mới, không dùng `unsafe`, giữ `VBC1 VERSION = 2` và `Value = 32 B`.

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — được chốt bởi `VD-901` (Agent 0, 2026-12-15); thi công tại `ST-877` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-877`); `VD-580` (`tao_thu_muc_tam_rieng`, quyền `0700`); `vish-term` (`ST-308`/`ST-310b`) |
| **Phạm vi** | Bổ sung `API-STD` từ **449 → 456** (thêm 7 hàm), tăng số mô-đun từ **28 → 29** (thêm `std/term`); **0** mã `API-CODES` mới (giữ `59`); **0** gói Cargo mới, **0** `unsafe`; giữ `VBC1 VERSION = 2`, `Value = 32 B` |

## Bối cảnh

Trong quá trình phát triển ViScript cho các tác vụ vận hành và công cụ dòng lệnh (Pha 4B, `VD-892`/`ST-877`), ba nhu cầu thực tiễn nổi lên:

1. **Không gian tạm an toàn**: người dùng cần tạo thư mục/tệp tạm với đặc tính độc quyền và đặt tên khó đoán, nhưng không được phép thoát khỏi thư mục tạm của hệ điều hành thông qua tiền tố do người dùng cung cấp. Quyết định trước đó về tạo thư mục tạm riêng (`VD-580`, `tao_thu_muc_tam_rieng`, `0700`) đặt nền tảng cho yêu cầu này.
2. **Thu thập đầu ra tiến trình theo luồng**: `proc.run` đã đáp ứng trường hợp chạy xong rồi nhận kết quả; tuy nhiên, các kịch bản xử lý đầu ra lớn hoặc cần phản ứng sớm theo từng dòng đòi hỏi một giao diện trả về `stream[str]` lười, đồng thời vẫn phải tuân thủ cùng mô hình kiểm soát quyền và kiểm toán với `proc.run`.
3. **Trừu tượng hóa đầu cuối**: khả năng tô màu, dựng bảng và đo độ rộng hiển thị đã tồn tại trong `vish-term` (`ST-308`/`ST-310b`), nhưng chưa được chuẩn hóa thành API thư viện chuẩn cho chương trình ViScript. Việc đưa vào `std/term` giúp tái sử dụng logic hiện có, tránh nhân đôi phụ thuộc và bảo đảm hành vi nhất quán.

Các ràng buộc thiết kế xuyên suốt là: giữ tính additive, không mở rộng bề mặt không an toàn (`unsafe`), không thêm gói Cargo, không thay đổi định dạng bytecode/giá trị đã ổn định, và bảo toàn mô hình quyền (`cap`), kiểm toán, cũng như tính tất định trong môi trường mô phỏng (`--fs-mock`/WASI).

## Quyết định

### 1. Cơ chế tạo thư mục và tệp tạm: `fs.temp_dir` và `fs.temp_file`

Hai hàm mới được đưa vào không gian tên `fs`:

- `fs.temp_dir(str) -> Result[str, Error]`
- `fs.temp_file(str) -> Result[str, Error]`

Quy tắc và ngữ nghĩa được chốt như sau:

- **Xác thực tiền tố**: tiền tố rỗng được chuẩn hóa thành `"vis"`; các giá trị chứa `/`, `\`, NUL hoặc `..` bị từ chối với `Err(Error)` dữ liệu (nhằm ngăn thoát khỏi thư mục tạm).
- **`temp_dir`**: tạo thư mục độc quyền trong thư mục tạm của hệ điều hành bằng `DirBuilder::create` (quyền `0700` trên Unix), thử tối đa 64 ứng viên tên theo sơ đồ `<prefix>-<pid>-<counter>-<entropy16hex>` (entropy lấy từ `/dev/urandom` khi có, fallback `RandomState`); trả về đường dẫn tuyệt đối dạng UTF-8.
- **`temp_file`**: tạo tệp rỗng độc quyền bằng `OpenOptions::create_new` (quyền `0600` trên Unix) theo cùng sơ đồ đặt tên; trả về đường dẫn tuyệt đối dạng UTF-8.
- **Tái sử dụng hạ tầng**: dùng chung helper tại `vis-core::host::temp`; phía plugin-host WASI chuyển sang dùng lại helper này và loại bỏ bản sao cục bộ.
- **Mô hình quyền và môi trường mô phỏng**: do lời gọi tạo temp không nhận đường dẫn người dùng, `FsGuard` **không** kiểm tra `cap` cho chính thao tác tạo. Mọi thao tác tiếp theo trên đường dẫn trả về vẫn phải đi qua `FsGuard`/`openat2` như với mọi đường dẫn khác (trong chế độ strict-caps, mặc định vẫn cần `cap` tương ứng nếu muốn đọc/ghi/xóa). Với `--fs-mock`/WASI, thao tác tạo temp trả `Err` dữ liệu một cách tất định.
- **Vòng đời**: hệ thống không tự xóa; bên gọi chịu trách nhiệm dọn dẹp bằng `fs.remove`/`fs.remove_all`.

### 2. Khởi tạo tiến trình dạng luồng: `proc.spawn`

Hàm mới được đưa vào không gian tên `proc`:

- `proc.spawn(str, list[str], str) -> Result[stream[str], Error]`

Quy tắc và ngữ nghĩa được chốt như sau:

- **Mô hình thực thi**: khởi tạo tiến trình theo argv-only (**không** thông qua shell) qua `Ngoai::chay_dong`; dùng chung đúng một helper kiểm tra `cap[Proc]`, danh sách cho phép `--grant` (canonicalize cả lệnh lẫn argv), `audit_proc`, trần stdin 8 MiB và ghi log `EXEC` với `proc.run`.
- **Dòng dữ liệu**: stdin được ghi ở luồng riêng rồi đóng; stderr được kế thừa; stdout trả về `stream[str]` lười theo từng dòng (loại bỏ `\r\n`/`\n`; dòng cuối không có ký tự xuống dòng vẫn được nhận).
- **Xử lý lỗi và ngữ cảnh thực thi**: thiếu host ⇒ `VS0604`; bị từ chối quyền (`VS0604`) ⇒ trap; lỗi spawn ⇒ `Err(Error)` dữ liệu; lời gọi trong frame async ⇒ `Err(Error)` (không chặn scheduler).
- **Giới hạn thời gian**: không áp dụng hạn sống toàn phiên như `run`; mỗi lần kéo dòng chờ tối đa `timeout_ms` (lấy từ biến môi trường `VIS_CMD_TIMEOUT_MS`, cùng ngưỡng với `run`) khi không có dòng mới, sau đó tiến trình con bị kết thúc và báo lỗi — đây là hạn idle giữa hai dòng (theo `VD-915`, bổ sung cho ADR này). Sau EOF, tiến trình con được cho tối đa thêm `timeout_ms` để tự thoát rồi mới bị kết thúc cưỡng bức; stream vẫn kết thúc khi EOF/drop và trường hợp `take(2)` không để lại tiến trình con mồ côi. (Ngữ nghĩa được chốt tại `VD-915`; thi công tại `ST-950b`.)
- **Chẩn đoán nguồn luồng**: `StreamSrc::Lines` mang nhãn nguồn (`fs.read_lines_stream`/`proc.spawn`) để thông báo trap lỗi giữa luồng nêu đúng tên gọi.

#### Bổ sung ST-950b (VD-927): biến thể `proc.spawn_with`

Bổ sung giao diện mở rộng:

- `proc.spawn_with(cmd, args, stdin, timeout_ms, idle_timeout_ms, stderr)`

với các ngữ nghĩa bổ sung:

- Thêm hạn **tổng** (tính từ lúc spawn), hạn **idle** cho mỗi lần kéo dòng (`0` = không giới hạn), và tham số `stderr` với các chế độ `inherit`/`discard`/`pipe` (chế độ `pipe` đưa stderr vào thông điệp trap).
- Kết thúc cả **process group** rồi reap trên Unix (`process_group(0)` + gọi trực tiếp `/bin/kill -s TERM/KILL -- -pgid` có TERM grace, **không qua `/bin/sh`**), và dùng `taskkill /T /F` trên Windows; tham số sai là `Err` dữ liệu `[proc.spawn.bad-arg]`.
- **ST-1243**: lỗi giữa luồng mang tag ổn định: quá hạn tổng `[proc.spawn.timeout]`, quá hạn idle giữa hai dòng `[proc.spawn.idle-timeout]`, dòng stdout vượt trần 8 MiB `[proc.spawn.output-limit]` (cùng kiểu tag với `[proc.spawn.bad-arg]`).
- `proc.spawn` giữ nguyên chữ ký và ngữ nghĩa idle mặc định (`VIS_CMD_TIMEOUT_MS`, stderr inherit); do dùng chung đường spawn mới, `proc.spawn` cũng chạy trong process group riêng và kết thúc cả nhóm khi Drop/timeout để tránh rò rỉ tiến trình con cháu.

### 3. Mô-đun `std/term` (mô-đun thứ 29)

Mô-đun `std/term` được thêm vào thư viện chuẩn như mô-đun thứ 29, tái sử dụng `vish-term` và không thêm phụ thuộc mới.

| Hàm | Ngữ nghĩa |
|---|---|
| `term.supports_color() -> bool` | Trả về kết quả của `ColorMode::supports_color()` theo `Host::env`: `NO_COLOR` hiện diện (kể cả rỗng), `CLICOLOR=0`, `TERM=dumb` ⇒ tắt; `COLORTERM=truecolor/24bit` ⇒ TrueColor; `TERM` chứa `256color` ⇒ Ansi256; còn lại Ansi16. |
| `term.paint(text, spec) -> Result[str, Error]` | `spec` gồm token phân tách bởi khoảng trắng/phẩy: `bold|dim|italic|underline|reverse`, màu `black..white`/`bright_*`, nền `bg_<màu>`/`on_<màu>`; token lạ ⇒ `Err(Error)`. Kết xuất qua `AnsiPosix::with_writer(Vec).with_color(mode)`; khi tắt màu ⇒ trả nguyên `text`. |
| `term.table(headers, rows) -> str` | `list[str]` + `list[list[str]]` → `vish_term::Table` (có đường kẻ dưới header, header `Style::BOLD`), độ rộng tính theo `display_width` NFC, kết thúc bằng `\n`; khi tắt màu ⇒ không có mã ESC. |
| `term.width(text) -> int` | Trả về độ rộng hiển thị theo `vish_term::display_width` (NFC). |

Quyết định bổ trợ về kiến trúc: `vish_term::caps::color_mode_from(...)` được công khai để backend mặc định và `std/term` dùng chung một nguồn quyết định; runtime đọc biến môi trường thông qua `Host::env` (không đọc `std::env` trực tiếp) nhằm bảo đảm khả năng kiểm thử và khả năng mô phỏng.

## Lý do và phương án thay thế

1. **Tạo temp bằng API chuyên biệt thay vì ghép thủ công từ đường dẫn tạm**.
   - *Lý do chọn*: cần đảm bảo tính độc quyền (permission `0700`/`0600`), đặt tên khó đoán, và kiểm tra tiền tố để ngăn thoát thư mục tạm. Helper dùng chung (`vis-core::host::temp`) còn loại bỏ trùng lặp với plugin-host WASI.
   - *Phương án thay thế bị loại trừ*: để người dùng tự ghép tên dưới thư mục tạm; phương án này làm tăng nguy cơ va chạm tên, suy đoán đường dẫn và lỗi kiểm soát tiền tố.

2. **Không tự động xóa tài nguyên tạm**.
   - *Lý do chọn*: vòng đời tài nguyên tạm phụ thuộc ngữ cảnh sử dụng (có thể cần tồn tại sau khi hàm trả về); việc tự xóa ngầm dễ gây hành vi khó đoán.
   - *Phương án thay thế bị loại trừ*: tự xóa khi ra khỏi phạm vi hoặc khi stream kết thúc; bị loại vì làm mất quyền kiểm soát rõ ràng của bên gọi. Trách nhiệm dọn dẹp được giao cho caller (`fs.remove`/`fs.remove_all`).

3. **Không kiểm tra `cap` tại thời điểm tạo temp, nhưng vẫn kiểm tra ở các thao tác tiếp theo**.
   - *Lý do chọn*: lời gọi tạo temp không nhận đường dẫn do người dùng chỉ định, nên rủi ro vượt quyền truy cập đường dẫn ở bước tạo là không phát sinh; đồng thời vẫn giữ nguyên mô hình `FsGuard`/`openat2` cho mọi thao tác hậu kỳ trên đường dẫn trả về.
   - *Phương án thay thế bị loại trừ*: ép kiểm tra `cap` ngay khi tạo; phương án này không phù hợp vì chưa có đường dẫn người dùng để kiểm, và có thể tạo gánh nặng không cần thiết. Phương án ngược lại (không kiểm ở thao tác hậu kỳ) bị loại vì phá vỡ mô hình quyền.

4. **`proc.spawn` dùng argv-only, không qua shell**.
   - *Lý do chọn*: giảm bề mặt tiêm lệnh và giữ ngữ nghĩa thực thi tường minh, đồng thời tái sử dụng đúng một helper kiểm quyền/allowlist/audit với `proc.run`.
   - *Phương án thay thế bị loại trừ*: cho phép chuỗi lệnh shell; bị loại vì làm mờ ranh giới argv và tăng rủi ro diễn giải lệnh.

5. **Trả `stream[str]` lười và giới hạn theo idle-timeout, không block scheduler**.
   - *Lý do chọn*: phù hợp với dữ liệu đầu ra lớn và xử lý gia tăng; tránh giữ toàn bộ stdout trong bộ nhớ; trong frame async trả `Err(Error)` để không chặn scheduler.
   - *Phương án thay thế bị loại trừ*: thu toàn bộ stdout rồi trả một lần (kém phù hợp với luồng lớn) hoặc chặn vô hạn khi tiến trình im lặng (nguy cơ treo tài nguyên). Vì vậy chọn mô hình idle-timeout theo mỗi lần kéo dòng (`VIS_CMD_TIMEOUT_MS`) và cơ chế kill/reap có kiểm soát.

6. **`std/term` dựa trên `vish-term` và đọc môi trường qua `Host::env`**.
   - *Lý do chọn*: tái sử dụng hạ tầng sẵn có, không thêm phụ thuộc, bảo đảm một nguồn quyết định màu (`color_mode_from`) và cho phép kiểm thử/mô phỏng môi trường.
   - *Phương án thay thế bị loại trừ*: tự cài đặt lại logic terminal trong stdlib (dễ phân kỳ hành vi) hoặc đọc `std::env` trực tiếp (khó kiểm thử và phá vỡ tính trừu tượng host).

## Hệ quả

### Tác động tích cực

- Mở rộng khả năng thực dụng của stdlib cho kịch bản CLI/DevOps mà vẫn giữ bề mặt thay đổi nhỏ gọn (7 hàm, 1 mô-đun).
- Tăng tính an toàn mặc định cho tài nguyên tạm (`0700`/`0600`, tên có entropy, từ chối tiền tố nguy hiểm, không thoát thư mục tạm).
- Bảo toàn tính nhất quán mô hình bảo mật: `proc.spawn` dùng chung kiểm tra `cap[Proc]`, allowlist `--grant`, canonicalize, audit và trần stdin với `proc.run`.
- Cải thiện khả năng xử lý tiến trình dài/đầu ra lớn nhờ `stream[str]` lười; cơ chế idle-timeout và dọn process group giảm nguy cơ rò rỉ tiến trình con.
- `std/term` chuẩn hóa hành vi terminal trên cùng một logic với `vish-term`, hỗ trợ kiểm thử tất định thông qua `Host::env`.

### Chi phí và ràng buộc

- Bề mặt API tăng (`API-STD` 449 → 456, module 28 → 29), kéo theo nghĩa vụ cập nhật tài liệu/đặc tả liên quan (`[ST-00]` regen API-STD sau `VD-901`).
- Người gọi phải chủ động dọn dẹp tài nguyên tạm; đây là đánh đổi có chủ đích để giữ quyền kiểm soát vòng đời.
- `proc.spawn` không áp dụng trong frame async (trả `Err(Error)`) để tránh chặn scheduler; các kịch bản async cần thiết kế luồng xử lý phù hợp.
- Trong `--fs-mock`/WASI, tạo temp trả `Err` dữ liệu tất định, nên hành vi này cần được xem là một phần của hợp đồng môi trường mô phỏng.

### Khả năng tương thích và kiểm chứng

- Không có mã `API-CODES` mới (giữ `59`), không có gói Cargo mới, không có `unsafe`, giữ `VBC1 VERSION = 2`, `Value = 32 B`.
- Kiểm chứng chính được ghi nhận tại `crates/vis-cli/tests/stdlib_it/st877_cli_devops.rs`: 3 ca parity interp ≡ VM (temp dir/file: độc quyền, tệp rỗng, ghi/đọc, từ chối prefix nguy hiểm, prefix rỗng, cleanup; `proc.spawn` `take(2)`/`count=2000`/lệnh thiếu `Err` + strict-caps thiếu `cap[Proc]` trap `VS0604`; `term` bật màu ANSI/`NO_COLOR` tắt màu/width/table/spec sai `Err`).
- Kiểm chứng đơn vị `vis-core::host::temp` xác nhận mode `0700`/`0600`, tính duy nhất, xử lý prefix rỗng/nguy hiểm.
- `host_parity/fs.rs` gọi thật `fs.temp_dir`/`fs.temp_file` (`HOST_69` 111→113); `stdid_tests`/`stdlib_ty` khóa `456/29`; cổng `gate --fast`, `vis-diff 100k` (`lech=0`), clippy workspace, `vis-targets --wasm`.

## Trạng thái

- **`ACCEPTED`** — chốt bởi `VD-901` (Agent 0, 2026-12-15); thi công `ST-877`.
- Bổ sung ngữ nghĩa/chữ ký mở rộng cho spawn được ghi nhận tại **ST-950b (VD-927)** (bổ sung cho ADR này), trong đó `proc.spawn` giữ nguyên chữ ký và hành vi mặc định đã công bố.

## Tham chiếu

- Tài liệu quyết định/ngữ cảnh: `VD-901`, `VD-892` (§Pha 4B, `ST-877`), `VD-580` (`tao_thu_muc_tam_rieng`, `0700`), `ST-308`/`ST-310b` (`vish-term`), `VD-915`, `ST-950b`, `VD-927`.
- Mã/kiểm thử gắn với quyết định: `vis-core::host::temp`, `crates/vis-cli/tests/stdlib_it/st877_cli_devops.rs`, `host_parity/fs.rs` (`HOST_69` 111→113), `stdid_tests`, `stdlib_ty`.
- Hằng/đặc tả liên quan: `API-STD` (449 → 456), module (28 → 29), `API-CODES` (59), `VBC1 VERSION = 2`, `Value = 32 B`, `VS0604`.
- Cổng kiểm chứng được ghi nhận: `gate --fast`, `vis-diff 100k` (`lech=0`), clippy workspace, `vis-targets --wasm`.
