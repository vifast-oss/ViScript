<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-003 — Thiết kế additive cho `v1.1.0`: `cmd` tự sinh `--help`/`-h`, `vis.lock` `deps` (`#119`) và đánh giá `set[T]`

| Trường | Giá trị |
|---|---|
| Trạng thái | **`ACCEPTED` có hiệu đính kỹ thuật (`VD-449`, Agent 0, 2026-12-01)** — xem §7 (Quyết định A & B phê duyệt vào Sóng 81 `ST-392b`/`ST-392c`; Quyết định C `set[T]` giữ nguyên hoãn `v2.0.0`/VS4) |
| Phạm vi | Sóng 80 · W4 · `ST-391d` (đề xuất gốc) → Sóng 81 `ST-392b`/`ST-392c` (triển khai sau `VD-449`) |
| Căn cứ | `VD-449` §2; `VD-447` §1/§3 W4/§4; `docs/COMPATIBILITY-v1.md` §1/§3/§4; `docs/SPEC.md` §12/§12.1 |
| Bằng chứng đối chiếu | `/home/ps/vislogs/st391d-audit.log` (mọi dẫn chứng `tệp:dòng` thật, có `SHA256`) + kiểm chứng mã trực tiếp của Agent 0 (`stage.rs`, `hop.rs`, `khoa.rs`, `goi.rs`, `lock_meta.rs`) |
| Tệp bị cấm chạm | `docs/COMPATIBILITY-v1.md` §1 (bất biến đóng băng), `MIGRATION-v06-to-v1.md` |

## 1. Bối cảnh và tiêu chí quyết định

VD-447 mở track `v1.1.0` theo nguyên tắc **SemVer `1.x` additive-only, ADR-gated**: mọi bề mặt đóng băng tại `docs/COMPATIBILITY-v1.md` §1 (167 hàm `API-STD`, 56 mã `API-CODES`, 53+2 thẻ VBC1 + `Span.file_id`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, exit `0/1/2/101/130`, `cap[*]`) giữ nguyên tuyệt đối; mục `v1.1+`/VS4 phải có ADR do A0 duyệt trước khi chạm mã hoặc SPEC (VD-447 §1, §4; hợp đồng §3.3). ADR này chỉ **đề xuất thiết kế**, không hiện thực hóa, không sửa SPEC.

Ba tiêu chí bắt buộc cho mỗi đề xuất dưới đây:

1. **Cộng thuần túy**: thêm nhánh/tường/trường mới, không xoá, không đổi tên, không đổi nghĩa, không tái dùng số mã/thẻ (hợp đồng §1 mở đầu).
2. **Tương thích ngược byte-for-byte với `v1.0.0`** với mọi chương trình, lock file và script CI cũ.
3. **Không đụng hợp đồng §1** — nếu phát hiện chạm `API-STD`/`API-CODES`/VBC1 thì phải tách ADR riêng (§4 phần `set[T]`).

## 2. Quyết định A — `cmd` tự sinh `--help` / `-h`

### 2.1 Đối chiếu mã nguồn thật

| Phát hiện | Dẫn chứng `tệp:dòng` |
|---|---|
| Tính năng này **chưa có**: "`cmd` vẫn là hàm + cờ; không có help tự động" | `docs/SPEC.md:1052` (bảng §12); mục `docs/SPEC.md:1032` |
| Đích thiết kế đã ghi từ trước, chưa hiện thực | `docs/ViScript-thiet-ke.md:663` (`pub cmd ls(path: ..., --all: bool = false, --long: bool = false)`), `docs/ViScript-thiet-ke.md:667` |
| Cú pháp khai báo `cmd`/`extern cmd` và tham số `--tên`, `...rest`, `= expr` **đã có sẵn** | `docs/SPEC.md:178-180`, `docs/SPEC.md:185-186` |
| Parser chế độ lệnh nhận dòng khai báo cột 1 (có `cmd`, `pub`, `extern`) | `crates/vis-syntax/src/parse/cmd/dong.rs:20-45`, `crates/vis-syntax/src/parse/cmd/phan_loai.rs:17-20` (`KHAI`) |
| HIR đã lưu đủ dữ liệu để in help: tên, `FnKind::Cmd`, tham số, cờ `--tên`, giá trị mặc định, variadic | `crates/vis-hir/src/hir/item.rs:106-119` (`HFn`), `:130-136` (`FnKind`), `:140-152` (`HParam`: `named` ở `:146`, `default` ở `:149`, `variadic` ở `:151`), `:156-161` (`HSig` cho `extern cmd`) |
| Seam chữ ký lệnh duy nhất đã có; `cmd_lower` hạ về **cùng HIR** | `crates/vis-hir/src/cmdsig.rs:13-21` (`CmdSig`), `:37-39` (`SigSource`), `:41-55` (`BuiltinSigs`), `:88-90` (cờ `named` có `default`), `:256-262` (`ten_mac_dinh`); `crates/vis-types/src/lower/cmd/mod.rs:1-8` |
| CLI hiện tại xử lý cờ **bằng tay**, cờ lạ ⇒ exit `2`; **không** có nhánh `-h`/`--help` cho `cmd` | `crates/vis-cli/src/cli/run.rs:13-25` (`usage_run` in tay, trả `2`); `crates/vis-cli/src/cli/run_cmd.rs:22-59` (khai biến cờ), `:60-170` (vòng `match`), `:157-160` (cờ lạ ⇒ `2`), `:209` (pipeline `.vish`) |

### 2.2 Thiết kế đề xuất (additive)

1. **Không đổi cú pháp, không đổi HIR, không đổi API.** Thêm một hàm thuần (pure) mới, ví dụ `vis_hir::cmdsig::help_text(&CmdSig) -> String`, đọc `name`, `generics`, `params` (`HParam.named`, `HParam.default`, `HParam.variadic`) và `ret` có sẵn để in: tên lệnh, danh sách tham số vị trí, danh sách cờ `--tên`, giá trị mặc định, kiểu trả. Nguồn dữ liệu là `CmdSig`/`HFn::Cmd` tại `cmdsig.rs:13-21` và `item.rs:106-152` — **không thêm trường HIR mới**.
2. **Thêm một nhánh cờ mới, đặt trước vòng `match` cũ** trong `run_cmd.rs:60-170`: `-h` / `--help` ⇒ in help ra stdout, `ExitCode = 0` (đúng hợp đồng §1.6, mã `0` là "thành công"). Nhánh cũ `a if a.starts_with('-')` tại `run_cmd.rs:157-160` giữ nguyên nghĩa cho mọi cờ khác; thứ tự ưu tiên mới được xếp **trước** nhánh đó nên không làm đổi hành vi cờ lạ.
3. **Tôn trọng `cmd` đã tự khai `-h`/`--help`**: nếu trong `params` tồn tại tham số `named` có tên `h` hoặc `help` (`item.rs:146`), hoặc chương trình đã tự xử lý cờ đó, thì **không** chèn help tự sinh — gọi đường cũ. Đây là điều kiện "opt-out" tĩnh, không cần cờ cấu hình mới.
4. **Mặc định hiển thị** lấy từ `HParam.default` (`item.rs:149`), in dạng đã chuẩn hoá của literal; tham số không có mặc định in `(bắt buộc)`. Cờ boolean có mặc định `false` in như cờ không giá trị (khớp mô tả `docs/ViScript-thiet-ke.md:667`).
5. **Phạm vi triển khai sau khi duyệt** (không làm trong `ST-391d`): module sinh text trong `vis-hir`, một nhanh trong `cli/run_cmd.rs`, test trong thư mục con `crates/vis-cli/tests/cli_it/` (giữ R8 = 39/40, không thêm `.rs` cấp 1), cập nhật một dòng trong bảng §12 của `docs/SPEC.md` **khi có VD riêng**.

### 2.3 Chứng minh additive

| Mục đóng băng §1 | Tác động |
|---|---|
| `API-STD` 167 hàm (`§1.1`) | Không đụng — chỉ đọc chữ ký `cmd` do người dùng khai, không thêm/changed hàm std |
| `API-CODES` 56 mã (`§1.2`) | Không thêm mã, không đổi nghĩa `VS*`; help là stdout, không phải chẩn đoán |
| VBC1 / ABI / exit (`§1.3`–`§1.6`) | Không đổi opcode, ABI; chỉ dùng mã `0` đã có, không cấp mã thoát mới |
| Cú pháp (`docs/SPEC.md:178-186`) | Không đổi EBNF — cờ `-h` là nhánh CLI, không phải token ngôn ngữ |
| Hành vi cũ | Mọi lệnh không mang `-h`/`--help` đi đúng vòng `match` cũ; output help mới là luồng bổ sung |

## 3. Quyết định B — trường `deps` trong `vis.lock` (name→req, `#119`), giữ `LOCK_PHIEN_BAN = 2`

### 3.1 Đối chiếu mã nguồn thật

| Phát hiện | Dẫn chứng `tệp:dòng` |
|---|---|
| Hằng khóa phiên bản = `2` (frozen) | `crates/vis-loader/src/lock_meta.rs:117`; hợp đồng `docs/COMPATIBILITY-v1.md:54` (§1.5: "không tăng ... trong bản patch/minor") |
| `#119` nằm trong danh sách **hoãn** `v1.1+` | `docs/COMPATIBILITY-v1.md:120` (§3.1), `:149` (§4.1: minor được cộng nếu không phá §1) |
| Cấu trúc đọc hiện tại: `Khoa { phien_ban, roots, goi }` | `crates/vis-loader/src/lock_meta.rs:119-126`; `GoiKhoa` tại `:104-114` |
| Reader **bỏ qua trường lạ** — chấp nhận `lock = 1` hoặc `2`; `roots` vắng ⇒ map rỗng; `entry` và `version_req` vắng ⇒ `Option::None` | `crates/vis-loader/src/lock_meta.rs:151-177`, `:178-196`, `:237-252` |
| `roots` đã là map `name → req`, chuẩn hoá bằng `VersionReq::parse(..).chuan_hoa()` | `crates/vis-loader/src/lock_meta.rs:184-195` (cụ thể `:191-194`) |
| Writer ghi cố định `[lock, roots, packages]` theo thứ tự deterministic | `crates/vis-pkg/src/pkg/khoa.rs:15-62` (đặc biệt `:48-60`), `:73-80` (`ghi_lock`) |
| Cơ chế nâng cấp an toàn cũ (không cần sửa) | `crates/vis-loader/src/lock_meta.rs:128-133` (`can_migrate`), `:135-149` (`nang_cap_lock`); hợp đồng `docs/COMPATIBILITY-v1.md:172` (§4.3) |

### 3.2 Thiết kế đề xuất (additive)

1. Thêm **một khoá JSON tuỳ chọn ở cấp cao nhất** của `vis.lock`:

   ```text
   { "lock": 2, "roots": { ... }, "deps": { "<tên-gói>": "<req>" }, "packages": [ ... ] }
   ```

   `deps` là map `name → req`, dùng **cùng bộ lọc** `VersionReq::parse(..).chuan_hoa()` như `roots` (`lock_meta.rs:191-194`) để tránh thêm ngữ nghĩa phiên bản mới. `deps` mô tả **cạnh phụ thuộc giữa các gói** (`#119`), khác với `roots` là ràng buộc gốc do người dùng đòi (`lock_meta.rs:123-124`).
2. **Giữ nguyên `LOCK_PHIEN_BAN = 2`** (`lock_meta.rs:117`). Không nâng lên `3`: nâng mức lock là thay đổi lớn theo hợp đồng §4.2, chỉ xét ở VS4. Trường mới nằm trong cùng định dạng `2`.
3. **Đọc tương thích ngược 100%**: `doc_lock` (`lock_meta.rs:151-268`) vốn chỉ trích `lock`, `roots`, `packages` và bỏ qua mọi khoá khác ⇒ lock có `deps` đọc bởi `vis 1.0.0` vẫn cho `Khoa` giống hệt lock không có `deps`. Không thêm nhánh `else` lỗi, không thêm mã `VSxxyy`, không đổi thông điệp.
4. **Ghi tất định**: trong `gia_tri_khoa` (`khoa.rs:15-62`) chèn `deps` vào sau `roots`, trước `packages`, với `BTreeMap` đã sắp xếp như `roots` (`khoa.rs:48-51`) để giữ tính chất "ghi hai lần cùng byte" (`khoa.rs:75-77`). Khoá vắng ⇒ ghi map rỗng (không đổi output của lock cũ).
5. **Không đụng migrate**: `can_migrate`/`nang_cap_lock` (`lock_meta.rs:128-149`) chỉ xét `phien_ban` và `version_req`; `deps` bị vắng không được tính là "cần nâng cấp". Lock mức `1` vẫn nâng lên `2` y hệt `v1.0.0`.
6. **Phạm vi triển khai sau khi duyệt**: thêm `deps` vào `Khoa` (`lock_meta.rs:120`), nhánh đọc trong `doc_lock` (sau `:196`), khoá ghi trong `khoa.rs:48-60`, test trong `crates/vis-cli/tests/net_pkg_it/` (đường cons, không `.rs` cấp 1 mới). Không sửa `docs/README.md`, `docs/COMPATIBILITY-v1.md`.

### 3.3 Chứng minh additive

| Mục đóng băng §1 | Tác động |
|---|---|
| `LOCK_PHIEN_BAN = 2` (§1.5) | Giữ nguyên `2`; chỉ thêm trường trong định dạng `2` |
| `API-CODES` 56 mã (§1.2) | Không thêm mã/chuỗi lỗi mới |
| Exit `0/1/2/101/130` (§1.6) | Không đổi |
| Đường cũ `roots_tu_lock`/`lock_con_thoa` (`khoa.rs:125-162`) | Giữ nguyên; `deps` là thông tin bổ sung, không tham gia thoả-ràng-buộc |
| Lock cũ | Đọc/nâng/ghi y hệt `v1.0.0` (§4.3) |

## 4. Đánh giá `set[T]` cho `v1.1+` — **không cam kết**

### 4.1 Đối chiếu mã nguồn thật

| Phát hiện | Dẫn chứng `tệp:dòng` |
|---|---|
| `set[T]` **không có** trong mã hiện tại | `docs/SPEC.md:437`, `docs/SPEC.md:1039` |
| `set{…}` hiện là **list đã khử trùng**, kiểu `list[T]` | `docs/SPEC.md:593`, `docs/SPEC.md:1039`; `docs/ViScript-thiet-ke.md:171`; `crates/vis-types/src/lower/expr.rs:138-141`; `crates/vis-types/src/lower/expr/goi.rs:18` |
| Chú thích kiểu `set[int]` ⇒ `VS0303` | `docs/SPEC.md:1039`; `crates/vis-types/tests/types_it/tyck_v2.rs:271-278`; `crates/vis-diag/src/books.rs:227` |
| Thiết kế có liệt kê `set[T]` nhưng chưa hiện thực | `docs/ViScript-thiet-ke.md:217`; `docs/SPEC.md:1065-1074` (§12.1: các mục bị hoãn cần ADR riêng) |

### 4.2 Phân tích rủi ro (chỉ đánh giá, không quyết định)

- **Chạm `API-STD` (§1.1, 167 hàm)**: biến `set{…}` thành kiểu set thật làm đổi kiểu trả/đối số của các hàm thao tác danh sách hiện có (`std.list.*`) hoặc bắt buộc thêm hàm mới — cả hai đều cần VD nêu đích danh, không được cộng âm thầm.
- **Chạm `API-CODES` (§1.2, 56 mã)**: hiện `set[int]` báo `VS0303`. Đổi nghĩa `VS0303` để "chấp nhận set" là **phá hợp đồng** (cấm đổi nghĩa). Phép cộng duy nhất là giữ `VS0303` cho tên không tồn tại khác và mở đường mới bằng mã/số do A0 chốt.
- **Chạm VBC1 (§1.3)**: nếu biểu diễn set bằng opcode/layout mới thì vượt nền `53+2` thẻ — thuộc VS4, không phải `1.x`.
- **Chạm ngữ nghĩa cũ**: `docs/SPEC.md:593` cam kết `set{…}` khử trùng theo `==` mà vẫn trả `list[T]`; đổi thành set thật phá nghĩa này và có thể làm sai mọi chương trình `v1.0.0` dùng `set{…}` như list.

### 4.3 Khuyến nghị (để A0 cân nhắc)

1. **Giữ nguyên** `set{…} = list[T]` đã khử trùng trong suốt `1.x` — đây là phần đang có, nằm ngoài danh sách hoãn và không đụng §1.
2. **Không đưa `set[T]` vào ADR-003 này**; nếu A0 muốn làm `set[T]` thật thì mở **ADR riêng**, đích danh từng mục §1.1/§1.2/§1.3 sẽ cộng hoặc sẽ chuyển VS4, kèm test `vis-diff lech=0`.
3. Ghi nhận đây là **đánh giá, không phải cam kết**: không sửa `docs/SPEC.md` §12, không sửa `agent/SO-NO.md` số mở/VS3 (VD-447 §5).

## 5. Kiểm tra bất biến & điểm dừng

- **R6** (`bin/vis-dev` `rule_forbidden_list`): ADR nằm trong `docs/**/*.md` nên bị quét; văn bản tránh các từ khoá bị bỏ ở pha 1 (`test/gate/cu-cam.txt`) — dùng `Option::None`, `Ok(`, `Err(`, `Some(` viết hoa, không dùng dạng thường.
- **`BLOCK_COUNT = 31`**: `test/doc-examples/doc_examples.py` chỉ quét `docs/*.md` (`glob("*.md")`), không quét `docs/adr/`; ADR này không thêm khối ```vis nào ⇒ ngưỡng giữ nguyên 31.
- **R8 = 39/40**: docs-only, không thêm tệp `.rs` cấp 1.
- **Không vis-diff**: bản docs-only theo hợp đồng §4.4 mục 4.
- **Điểm dừng** (VD-447 §4): sau khi ADR-002/003 nộp xong, **dừng Sóng 80 để A0 duyệt**; Builder **không tự mở Sóng 81**, **không tự tag**.

## 6. Nhật ký bằng chứng

| Nội dung | Tệp |
|---|---|
| Đối chiếu `tệp:dòng` thật + verdict + `SHA256` | `/home/ps/vislogs/st391d-audit.log` |
| Kết quả `doc-examples` / `rules` / `gate --fast` | `/home/ps/vislogs/st391d-doc-examples.log`, `st391d-rules.log`, `st391d-gate.log` |
| Toolchain | `rustc 1.100.0`, `RUSTUP_TOOLCHAIN=1.100.0`, `CARGO_BUILD_JOBS=2`, `TMPDIR` riêng |

---

## 7. Phụ lục Phê duyệt & Hiệu đính Kỹ thuật của Agent 0 (`VD-449`, 2026-12-01)

Sau khi kiểm chứng trực tiếp trên mã nguồn (`stage.rs`, `hop.rs`, `run_cmd.rs`, `lock_meta.rs`, `khoa.rs`, `goi.rs`), **Agent 0 phê duyệt `ADR-003`** với **2 hiệu đính kỹ thuật bắt buộc** trước khi triển khai ở Sóng 81 (`ST-392b`, `ST-392c`):

1. **Hiệu đính Quyết định A (`cmd --help`/`-h`) — Đúng seam hạ lệnh (`ST-392b`)**:
   - **Phát hiện**: `crates/vis-cli/src/cli/run_cmd.rs:60-170` phân tích cờ của chính lệnh CLI `vis run`, **không** phải lời gọi một `cmd` bên trong chương trình `.vish`/`cmd { … }`. Seam đúng là **`crates/vis-types/src/lower/cmd/stage.rs::ha_stage`** (ngay sau khi tìm được `sig` ở dòng 156–169, trước các nhánh sugar `get`/`select`/`sort_by`/`where` và vòng đối số/cờ `466-487`).
   - **Quy chuẩn bắt buộc**:
     - Giữ hàm thuần `pub fn help_text(sig: &CmdSig) -> String` trong `crates/vis-hir/src/cmdsig.rs`.
     - Trong `ha_stage`: nếu stage gọi lệnh `sig` có chứa cờ exact `--help` hoặc `-h` (đứng trước dấu chấm dứt cờ `--`, không có `=`) **và** `sig.params` **không** tự khai tham số `named` tên `help` hay `h` (tôn trọng opt-out tĩnh), hạ toàn bộ stage thành `HExpr::Lit { ty: Type::Str, lit: Lit { kind: LitKind::Str, text: help_text(&sig) }, span: node.span }` và đặt `self.last_stage_ty = Type::Str`.
     - **Lợi ích kiến trúc**: mọi pipeline trong `.vish` vốn đã đi qua `boc_render` (`hop.rs:57-97`), nên `foo --help` đứng độc lập tự in ra stdout + exit `0`, `foo --help | lines` nối ống tự nhiên như chuỗi, `cmd` có tham số vị trí bắt buộc vẫn in được `--help` không vấp `VS0602`, chương trình ngoài (`ngoai_call`) giữ nguyên `--help` riêng, và **interp / VM / WASI tự động đồng nhất 100%** với `0` thay đổi ở `vis-interp`/`vis-vm`/VBC1/`vis run` CLI!
2. **Hiệu đính Quyết định B (`#119` `vis.lock` `deps`) — Đúng đồ thị phụ thuộc theo gói (`ST-392c`)**:
   - **Phát hiện**: map phẳng `"deps": { "<pkg>": "<req>" }` ở cấp cao nhất như §3.2 không biểu diễn được **gói nào phụ thuộc vào gói nào** (`#119`), và luôn ghi `"deps": {}` sẽ làm đổi byte của lock `v1.0.0` không có deps. Trong khi đó `GoiCai` (`crates/vis-pkg/src/pkg/goi.rs:33`) vốn đã giữ sẵn `deps: Vec<(String, String)>` theo từng gói, và `GoiKhoa` (`lock_meta.rs:104-114`) đã có tiền lệ trường tuỳ chọn `entry: Option<String>` ẩn khi vắng (`khoa.rs:40-42`).
   - **Quy chuẩn bắt buộc**:
     - Thêm `pub deps: BTreeMap<String, String>` vào **`GoiKhoa`** (`crates/vis-loader/src/lock_meta.rs`) — **giữ nguyên `LOCK_PHIEN_BAN = 2`**, giữ nguyên `can_migrate`/`nang_cap_lock`.
     - `doc_lock` đọc khoá tuỳ chọn `"deps"` bên trong từng phần tử của `packages[]` (object `{ "<dep>": "<req>" }`, chuẩn hoá từng `<req>` qua `VersionReq::parse(..).chuan_hoa()`, vắng ⇒ `BTreeMap::new()`).
     - `tao_khoa` (`crates/vis-pkg/src/pkg/khoa.rs`) điền `GoiKhoa.deps` từ `GoiCai.deps`; `gia_tri_khoa` chỉ xuất khoá `"deps"` (đã sắp theo `BTreeMap`, ngay sau `"entry"` / `"version_req"`) **khi `!p.deps.is_empty()`**.
     - Kết quả: biểu diễn đầy đủ đồ thị có hướng `A → { B: "^1.0" }`, gói 0 deps giữ **nguyên byte-for-byte với `v1.0.0`**, đọc tương thích 2 chiều `v1.0.0 ↔ v1.1.0` không lỗi.
3. **Quyết định C (`set[T]`)**: **CHẤP THUẬN KHUYẾN NGHỊ** — giữ `set{…} = list[T]` xuyên suốt dòng `1.x`, hoãn chính thức `set[T]` tách biệt sang **`v2.0.0` / VS4** (xem [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md)).
