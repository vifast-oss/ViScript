<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hợp đồng Ổn định & Tương thích SemVer `1.x`

> **Trạng thái**: sản phẩm của `ST-386d` (Sóng 75) theo `VD-435` §1 W4; nộp cùng `R41`. A0 đã cắt & đẩy tag annotated `v1.0.0-rc1` trên origin (`VD-439`), `ST-309` = `DONE`; hợp đồng có hiệu lực trong feature-freeze `1.x`.
> **Phạm vi**: dòng phát hành `1.x` của ViScript (ngôn ngữ `.vis`, lệnh `vis`). ViShell (`.vish`, lệnh `vish`) giữ tên riêng theo `VD-434` Q4 nhưng **dùng chung hợp đồng này**.
> **Nguyên tắc nguồn sự thật**: code + test là nguồn số 1; `SPEC`/`SPEC-lex` là nguồn số 2; `agent/DECISIONS.md` là nguồn số 3. Bảng dưới đây **không định nghĩa lại** hành vi — nó chỉ cam kết cái gì được phép thay đổi và cái gì không. Mọi mở rộng hợp đồng phải có VD/ADR nêu đích danh.

Tóm tắt một nhìn:

| Nhóm | Cam kết trong `1.x` | Trách nhiệm của người tiêu dùng |
|---|---|---|
| **Đóng băng** (§1) | Có — giữ nguyên nghĩa, tên, số hiệu trong suốt `1.x` | Có thể phụ thuộc trực tiếp |
| **Không cam kết** (§2) | Không — tự do đổi trong patch/minor | Phải coi là chi tiết triển khai |
| **Hoãn** (§3) | Không có trong `1.0.0`; chỉ xét ở `v1.1+`/VS4 | Không được giả định là đã có |

---

## 1. Đóng băng trong `1.x` (cam kết tương thích)

Nguyên tắc chung (VD-129, kế thừa bởi VD-435): với mọi danh sách đóng băng — **KHÔNG xoá, KHÔNG đổi tên, KHÔNG đổi nghĩa, KHÔNG tái dùng số mã/số thẻ**. Thêm mới **chỉ khi** có VD nêu đích danh tên/số được thêm; phép thêm luôn là phép cộng, không làm đổi nghĩa mục cũ.

### 1.1 Thư viện chuẩn — 167 hàm

- Nguồn: `agent/API-STD.txt` (167 dòng dữ liệu, sau 12 dòng đầu là SPDX + chú thích), sinh từ `crates/vis-types/src/stdlib.rs::FUNCS` qua `StdId`.
- Chữ ký của **167/167** hàm là một phần của hợp đồng: tên nhóm (`fs`, `path`, `str`, `list`, `map`, `json`, `sqlite`, `net`, `time`, …), số/kiểu đối số và kiểu trả. VD-422 ghi rõ `FUNCS`/`StdId` vẫn `167`.
- **Miễn trừ đã chốt**: trường `span` của bản ghi lỗi std là **[không ổn định]** theo VD-231 (sẽ đổi sang `Span` có cấu trúc); `AnyError` là alias của bản ghi `Error` (`RecId(0)`), không phải dạng `{error}`.
- Kiểm chứng: `/home/ps/vislogs/st386d-spec-audit.log` (`179` dòng `wc -l` = `12` chú thích + `167` dữ liệu).

### 1.2 Mã chẩn đoán có mã — 56 mã

- Nguồn: `agent/API-CODES.txt` (56 mã đang phát), sinh từ `crates/vis-diag/src/lib.rs::all_codes()`; đối chiếu bắt buộc với bảng §7.2 của `docs/SPEC.md` qua luật **R10**.
- **Số hiệu `VSxxyy` và phân loại `error`/`warning` là ổn định**; chuỗi giải thích đi kèm **không** thuộc hợp đồng (xem §2).
- Lịch sử giải thích con số: tệp có `57` dòng dữ liệu; `VS0111` đã **ngừng phát từ VD-212**, `VS0209` được tạo rồi **huỷ ở VD-224** (không còn trong tệp) ⇒ `57 − 1 = 56` mã đang phát. `wc -l` thô trả `65` (= `8` dòng chú thích + `57` dữ liệu).
- Không được cấp lại số mã đã huỷ; không được đổi nghĩa mã đã có (VD-129).

### 1.3 Bytecode VBC1 — 53 opcode nền + mở rộng `Span.file_id`

- Nguồn: `agent/API-VBC1.txt`, sinh từ `crates/vis-bytecode/src/format.rs` (`TEN_THE`, `Instr::tag`).
- **Lõi đóng băng là 53 thẻ `00..52`** (ST-126 / VD-129). Hai phép cộng được VD nêu đích danh, nên hợp lệ và cũng nằm trong cam kết "không tái dùng số thẻ":
  | Thẻ | Tên | Nguồn |
  |---|---|---|
  | `53` | `Format` | ST-183 (VD-183) |
  | `54` | `IndexOpt` | ST-191 (VD-191) |
- **Hiện tại**: `TEN_THE: [&str; 55]`, `SO_THE = 55`. Văn bản hợp đồng giữ con số `53` như đã chốt tại VD-435 §1 W4 và đồng thời ghi rõ `55` là số thẻ đang có — hai con số không mâu thuẫn: `53` là nền đóng băng, `55` là nền + 2 phép cộng đã duyệt.
- **Phần mở rộng `Span.file_id`**: mỗi span trong bảng span là `(start: u32, end: u32, file_id: u16)` (ST-367a / VD-396, nợ `#99`). `file_id` do loader cấp theo thứ tự nạp (tệp chính `0`, module theo `use`); VM dựng lại `Span::new_file(file_id, …)`. Thêm `file_id` làm **tăng 2 byte/span** nhưng **không đổi `VERSION` VBC1 lõi** và không thêm opcode — cache cũ tự vô hiệu qua nhãn `PHIEN_BAN` (xem §4.3).
- `wc -l` thô trả `61` (= `6` chú thích + `55` dữ liệu). Chi tiết tại `/home/ps/vislogs/st386d-spec-audit.log`.

### 1.4 ABI plugin — `VIS_PLUGIN_ABI_V1`

- `crates/vis-plugin-abi/src/lib.rs` định nghĩa `pub const VIS_PLUGIN_ABI_V1: u32 = 1` (ST-306/ST-310c, VD-278/283/285).
- Giao thức bắt tay: chế độ `abi` của plugin in `VIS_PLUGIN_ABI_V1=1`; host đối chiếu, lệch hoặc không phải plugin ⇒ `VS0501` (`docs/SPEC.md` §10.1). Hai chế độ bắt buộc khác: `manifest` và chạy thực thi.
- **Không được sửa giá trị `1`, không được đổi chữ ký bản ghi/kiểu giá trị plugin trong `1.x`.** ABI mới (nếu có) phải là hằng số mới, song song, không thay thế hằng số này.

### 1.5 Khóa phiên bản `vis.lock` — `LOCK_PHIEN_BAN = 2`

- `crates/vis-loader/src/lock_meta.rs` định nghĩa `pub const LOCK_PHIEN_BAN: u16 = 2` — phiên bản tệp khoá `vis.lock` tối thiểu được chấp nhận và là mục tiêu nâng cấp an toàn (mỗi gói thiếu `version_req` được bổ sung rồi ghi lại ở mức `2`).
- Trong `1.x`, khoá `phien_ban = 1` vẫn đọc được nhưng được nâng lên `2`; **không** tăng hằng này trong một bản patch/minor. Thay đổi cấu trúc `vis.lock` vượt quá mức `2` chỉ được xét ở `v1.1+`/VS4 kèm VD riêng (liên quan `VS3-5b`, nợ `#119`).

### 1.6 Mã thoát CLI — `0 / 1 / 2 / 101 / 130`

| Mã | Nghĩa cam kết | Ví dụ nguồn |
|---|---|---|
| `0` | Thành công; `vis check` sạch; `vis run` trả giá trị thường | `ExitCode::SUCCESS` |
| `1` | Chương trình/chẩn đoán không sạch: `vis check` có chẩn đoán; `vis run` trả `Result::Err` hoặc lỗi runtime **không** mang mã `VS05xx` | `cli/check.rs`, `cli/run.rs` |
| `2` | Lỗi dùng/CLI: cờ lạ, sai mệnh lệnh, mã chẩn đoán không có trong sổ, lỗi vượt quyền (`[quyền]`), vi phạm `vis fmt`, lỗi ghi stdout | `main.rs`, `cli/run.rs::ma_thoat_khi_loi`, `cli/fmt.rs` |
| `101` | Trap/lỗi runtime **có mã `VS05xx`** (gồm `VS0510` vượt ngân sách). Quy tắc R9/VD-178/C1: không trả `1` cho nhóm này | `cli/run.rs::ma_thoat_khi_loi` |
| `130` | Bị ngắt bằng Ctrl-C/SIGINT (REPL, `bin/vis-lock`) | `cli/repl.rs` |

Hợp đồng là **tập giá trị + ý nghĩa**; script và CI được phép phân nhánh theo bảng này. Không thêm mã thoát mới trong `1.x` mà không có VD.

### 1.7 Mô hình quyền `cap[Dir/Net/Env/Proc]`

- Nguyên tắc nền tảng (`docs/SPEC.md` §5/§6): **không quyền ngầm**; mọi truy cập hệ thống đi qua `cap[...]` do host trao.
- Bốn nhóm được nêu đích danh trong hợp đồng `1.x`: `cap[Dir]` (thư mục), `cap[Net]` (mạng), `cap[Env]` (môi trường), `cap[Proc]` (tiến trình ngoài). `docs/SPEC.md` §6 còn định nghĩa `cap[File]` và `cap[Term]` theo **cùng cơ chế** — chúng là phần của cùng mô hình, không phải ngoại lệ.
- Cú pháp và hành vi đóng băng: ký hiệu `@` đi kèm path literal (`p"…"` hoặc `"…"`) với `Dir`/`File`, host string với `Net`; `(write)` chỉ hợp lệ với `Dir`/`File` (`cap[Net] (write)` ⇒ `VS0412`); `cap[Proc]` nhận nhiều `--grant` làm allowlist; `--strict-caps` siết với mọi truy cập `std.fs`/`net`/`Proc`, mặc định bật khi chương trình dùng gói `use pkg.*`; `--sandbox` áp Landlock cho hệ tệp, còn `Net`/`Proc` vẫn cưỡng chế runtime. Vi phạm ⇒ `VS0604` (exit `2` nếu mang nhãn `[quyền]`).

### 1.8 Sửa hợp đồng thế nào

1. Thêm mục mới: cần VD nêu **tên/số hiệu đích danh**; cập nhật tệp `API-*.txt` tương ứng + test chặn trong cùng task.
2. Đổi nghĩa/xoá/đổi tên/tái dùng số: **không được trong `1.x`** — phải chuyển sang thay đổi lớn (VS4) do A0 quyết.
3. Mọi đổi chạm compiler/runtime/VM phải giữ `VIS_DIFF_N=100000 ./bin/vis-diff` ở `lech=0` và `./vis-dev gate --fast` xanh; bản docs-only như tệp này thì **không** chạy `vis-diff`.

---

## 2. Không cam kết ổn định (bất định — triển khai nội bộ)

Các hạng mục dưới đây **có thể đổi trong bất kỳ patch/minor `1.x` nào**, kể cả khi bản sửa là fix lỗi:

| Hạng mục | Nội dung không cam kết | Hệ quả cho người tiêu dùng |
|---|---|---|
| Định dạng cache `.visc` | Layout nhị phân, nhãn `PHIEN_BAN`, khoá cache ghim, bảng phụ (fee, span, field/index) | Không đọc/ghi trực tiếp tệp cache; không coi tại dùng lại cache giữa các bản là có bảo đảm. Cache cũ tự vô hiệu, không cần dọn tay |
| Chi tiết thông điệp chẩn đoán phi-mã | Câu chữ giải thích đi kèm `VSxxyy`, gợi ý sửa, vị trí hiển thị, ngôn ngữ hiển thị | Chỉ phụ thuộc vào **mã** (`VSxxyy`) và mức `error`/`warning`; đừng so khớp toàn văn thông điệp |
| Thứ tự duyệt `Map` nội bộ | Thứ tự lặp của map ngoài chuẩn ngôn ngữ (kể cả khi tình cờ ổn định trong một bản) | Không viết chương trình có kết quả phụ thuộc thứ tự đó; dùng sắp xếp tường minh |
| Chi tiết `vis fmt` | Khoảng trắng/đặt dòng cụ thể, cách gộp dòng, định dạng output khi chưa sạch | Chỉ cam kết `fmt` có tính idempotent và phân biệt `0`/`2`; không coi output text là API |

Nguyên tắc đọc: "không cam kết ổn định" **không** có nghĩa là "tuỳ tiện thay đổi không cần kiểm" — mọi đổi vẫn phải qua `gate --fast`, giữ mã thoát và mã chẩn đoán đúng hợp đồng §1.

---

## 3. Hoãn sang `v1.1+` / VS4

### 3.1 16 mục VS3 (VD-419 §5, chốt lại tại VD-434 Q4)

Danh sách bị **hoãn chính thức**, không được mở lại dưới dạng `FIX có điều kiện VS3` lặp trong `1.0`:

| # | Mục |
|---|---|
| `#12` | Async song song thật + GC (chu trình `Rc`), scheduler run-to-completion |
| `#33` | Siết mặc định toàn cục `--strict-caps` (hiện opt-in; chỉ mặc định khi dùng gói) |
| `#43` | Như `#33`; `--sandbox-check`/`--dry` chưa áp cờ |
| `#71` | Rendezvous `chan(0)` + wait-set (hiện `VS0505`, exit `1`) |
| `#72` | Wait-set cho drain tác vụ |
| `#83` | TLS/HTTP2/keep-alive + nén `Content-Encoding` cho `http.get` |
| `#109a` | `next_block()` trả `801` trong khi khối `07xx` còn chỗ — cấp số mã phải chọn tay |
| `#113` | `TEN_THE` chưa ràng buộc lúc biên dịch |
| `#114` | Hash nguồn VBC1 ≠ khoá cache, chưa đối chiếu |
| `#115` | Quy ước "điền 0" khi so sánh thiếu thành phần phiên bản |
| `#116` | `next_block()` trả `801` — hệ quả của `#109a` ở khối `07xx` |
| `#118` | Yanked, registry mạng, chữ ký |
| `#119` | `vis.lock` chưa ghi quan hệ phụ thuộc giữa gói |
| `#120` | `vis test`/host suite chưa áp strict-caps |
| `#127` | ABI Landlock: chỉ mới `REFER`/`TRUNCATE` (`ABI::V3`); còn `IOCTL_DEV` (≥ `V5`) |
| `#143` | `NamePolicy::Strict` chỉ bật cho tệp trong cây module |

> `#117` đã đóng ở `VD-370` (ST-354a) nên không nằm trong 16 mục dù dãy `#113`–`#120` được nhắc nguyên đoạn trong VD-419/VD-434.

### 3.2 Các tính năng khác bị hoãn (VD-434 Q4, VD-419 §5)

Cùng nhóm **hoãn sang `v1.1+`/VS4**:

- `ref[T]` / `weak[T]`;
- `dyn Trait`;
- `stream` / `Future` lười;
- `datetime` / `instant`;
- `vis.toml` / MVS / `sum.vifast.org`;
- `#31` — parent-walk của `vis.lock` (hiện main_dir-only, defer giai đoạn 3);
- redesign worker P2b-4b (`ST-379c` — measurement cho thấy chưa đạt mục tiêu `≤ 1,8×`, cần ADR riêng).

### 3.3 Luật đi kèm (hiệu lực vĩnh viễn)

Luật cấm của `VD-419` §2 — **cấm** mở task `FIX có điều kiện VS3` lặp trên 16 mục, **cấm** audit rustdoc thủ công theo nhóm 3 crate (đã automation trong `bin/vis-dev`), **cấm** mở `ST-XXXd` chỉ để đuổi hash `HEAD` stale — tiếp tục có hiệu lực. Mục nào trong §3 muốn vào `1.x` phải có ADR duyệt đổi API/SPEC riêng do A0 chốt.

---

## 4. Chính sách tương thích & nâng cấp

> Hướng dẫn nâng cấp thực dụng từ `v0.6`: [`MIGRATION-v06-to-v1.md`](MIGRATION-v06-to-v1.md).

### 4.1 Ma trận `1.0.0-rc1 → 1.0.0 → 1.x`

| Giai đoạn | Trạng thái hợp đồng | Điều được phép | Điều bị cấm |
|---|---|---|---|
| `1.0.0-rc1` | Đã tag trên origin (`VD-439`); hợp đồng §1 có hiệu lực, đang kiểm chứng phát hành | Sửa lỗi chặn release; làm sạch gate/clippy/rustdoc; cập nhật docs; vẫn có thể tinh chỉnh chi tiết §2 | Thêm API std / mã / opcode mới; đổi nghĩa mục §1; tự cắt tag (A0 quyết) |
| `1.0.0` (GA) | §1 là chuẩn tắc; §2 là chi tiết nội bộ; §3 là hoãn | Bản patch sửa lỗi trong khuôn khổ §1 | Phá vỡ bất kỳ mục §1; dùng tính năng §3 như thể có từ `1.0` |
| `1.x` (`x ≥ 1`) | Giữ nguyên §1; chỉ **cộng** thêm | Thêm hàm/mã/opcode được VD nêu đích danh; đưa mục §3 vào minor **nếu không phá §1** | Xoá/đổi tên/đổi nghĩa/tái dùng số; nâng `LOCK_PHIEN_BAN`, `VIS_PLUGIN_ABI_V1`, `VERSION` VBC1 lõi |

### 4.2 Quy tắc SemVer áp dụng

- **Patch (`1.0.z → 1.0.z+1`)**: chỉ fix; không đổi diện mạo API, không đổi mã thoát, không đổi `VIS_PLUGIN_ABI_V1` / `LOCK_PHIEN_BAN` / `VERSION` VBC1. Cache tự vô hiệu qua nhãn `PHIEN_BAN` — người dùng không cần (và không nên) thao tác trực tiếp.
- **Minor (`1.k.0 → 1.(k+1).0`)**: được phép **cộng** tính năng đã duyệt (kể cả một phần danh sách §3) nhưng phải giữ nguyên toàn bộ §1; mọi ca cũ vẫn chạy không đổi mã/m nghĩa. Chi tiết §2 vẫn được quyền đổi.
- **Major / VS4**: chỉ nơi bắt buộc phá §1 (ví dụ thay `VIS_PLUGIN_ABI_V1` bằng ABI mới, nâng cấu trúc `vis.lock` vượt mức `2`, đổi kiểu lỗi std vượt VD-231). Không nằm trong phạm vi `1.x`; phải có A0 + VD riêng.
- **Prerelease**: `1.0.0-rc1` là tiền phát hành của `1.0.0`, không phải dòng riêng. Sau khi GA, người dùng `rc1` nâng lên `1.0.0` **không đổi mã nguồn**.

### 4.3 Nâng cấp không động đến người dùng

- **Cache `.visc`**: mỗi lần đổi ngữ nghĩa bytecode/compiler thì đổi nhãn logic `PHIEN_BAN` (hiện mang `CARGO_PKG_VERSION` + nhãn VD) và re-pin `khoa_cache_ghim` ⇒ artifact cũ **tự hết hiệu lực**, không cần xoá tay. Đây là lý do §2 không cam kết định dạng cache.
- **`vis.lock`**: khoá `phien_ban < LOCK_PHIEN_BAN (2)` được nâng an toàn (bổ sung `version_req` cho từng gói) rồi ghi lại ở mức `2`; khoá mức `2` giữ nguyên qua mọi patch/minor.
- **Plugin**: host vẫn chấp nhận `VIS_PLUGIN_ABI_V1 = 1`; plugin biên dịch cho `1.0.0-rc1` chạy được trên `1.0.0` và mọi `1.x`.
- **Script/CI**: dựa vào bảng mã thoát §1.6 và mã `VSxxyy` §1.2; **không** dựa vào câu chữ thông điệp (§2) hay thứ tự lặp map (§2).

### 4.4 Danh sách kiểm tra khi nâng bản

1. `vis --version` đúng phiên bản đích; `vis version --json` khớp (`VD-435` W1).
2. `./vis-dev gate --fast` xanh (baseline `3997/3997` tại mốc `v1.0.0-rc1`), `./vis-dev doc-examples` giữ `BLOCK_COUNT = 31`, `./vis-dev rules` PASS R1..R10.
3. 167 hàm / 56 mã / 53 opcode nền + `Span.file_id` / `VIS_PLUGIN_ABI_V1` / `LOCK_PHIEN_BAN = 2` / `0,1,2,101,130` / `cap[Dir/Net/Env/Proc]` — **không đổi**.
4. Nếu chạm compiler/runtime/VM: `VIS_DIFF_N=100000 ./bin/vis-diff` ⇒ `lech=0`. Bản docs-only như tệp này thì bỏ qua bước 4.
5. `v1.0.0-rc1` đã được A0 cắt & đẩy trên origin, `ST-309` = `DONE` (`VD-439`); Builder **không** tự tag — mốc `v1.0.0` GA chỉ do A0 ký chốt.

---

## 5. Kiểm chứng số liệu & truy vết

| Con số | `wc -l` thô | Chú thích đầu tệp | Dòng dữ liệu | Giá trị hợp đồng |
|---|---:|---:|---:|---|
| `API-STD.txt` | 179 | 12 | 167 | **167 hàm** |
| `API-CODES.txt` | 65 | 8 | 57 | **56 mã** (trừ `VS0111` đã ngừng phát từ VD-212) |
| `API-VBC1.txt` | 61 | 6 | 55 | **53 opcode nền** + 2 phép cộng đã duyệt (`Format` thẻ 53, `IndexOpt` thẻ 54) ⇒ 55 thẻ hiện tại |

- Log đầy đủ lệnh và kết quả: `/home/ps/vislogs/st386d-spec-audit.log` (dòng cuối ghi `SHA256` của phần nội dung phía trên; sidecar `st386d-spec-audit.log.sha256`).
- Nguồn code tương ứng: `crates/vis-types/src/stdlib.rs::FUNCS`, `crates/vis-diag/src/lib.rs::all_codes()`, `crates/vis-bytecode/src/format.rs` (`TEN_THE`/`SO_THE`), `crates/vis-plugin-abi/src/lib.rs`, `crates/vis-loader/src/lock_meta.rs`.
- Quyết định nền: `VD-129` (đóng băng API), `VD-231` (span không ổn định), `VD-419` §5 (hoãn VS3), `VD-422` (`FUNCS` = 167), `VD-434` Q4 (chốt hoãn), `VD-435` §1 W4 (hợp đồng này).
