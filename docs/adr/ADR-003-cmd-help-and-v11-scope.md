<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-003 — Thiết kế bổ sung cho `v1.1.0`: cơ chế tự sinh `--help`/`-h` cho `cmd`, trường `deps` trong `vis.lock` (`#119`) và đánh giá `set[T]`

| Trường | Giá trị |
|---|---|
| Mã quyết định | ADR-003 |
| Trạng thái | **`ACCEPTED` (đã được hiệu đính kỹ thuật theo `VD-449`, Agent 0, 2026-12-01)**; xem mục “Trạng thái” và “Quyết định” |
| Phạm vi | Sóng 80 · W4 · `ST-391d` (đề xuất gốc) → Sóng 81 `ST-392b`/`ST-392c` (triển khai sau `VD-449`) |
| Căn cứ quyết định | `VD-449` §2; `VD-447` §1/§3 W4/§4; `docs/COMPATIBILITY-v1.md` §1/§3/§4; `docs/SPEC.md` §12/§12.1 |
| Bằng chứng đối chiếu | `/home/ps/vislogs/st391d-audit.log` (mọi dẫn chứng `tệp:dòng` có `SHA256`) và kiểm chứng mã nguồn trực tiếp của Agent 0 (`stage.rs`, `hop.rs`, `khoa.rs`, `goi.rs`, `lock_meta.rs`) |
| Tệp bị cấm chạm khi triển khai | `docs/COMPATIBILITY-v1.md` §1 (bất biến đóng băng), `MIGRATION-v06-to-v1.md` |

## Tóm tắt

Văn bản này ghi nhận quyết định kiến trúc cho ba đề xuất thuộc nhánh phát triển `v1.1.0` của ViScript: (A) cơ chế tự sinh trợ giúp `--help`/`-h` cho lệnh `cmd`, (B) bổ sung thông tin phụ thuộc `deps` trong `vis.lock` gắn với vấn đề `#119` nhưng vẫn giữ `LOCK_PHIEN_BAN = 2`, và (C) đánh giá khả năng đưa `set[T]` thành kiểu riêng trong dòng `1.x`. Quyết định được phê duyệt theo nguyên tắc bổ sung thuần túy (additive-only), không phá vỡ tương thích ngược với `v1.0.0` và không xâm phạm các bề mặt đã đóng băng trong hợp đồng tương thích. Sau đối chiếu mã nguồn, Agent 0 phê duyệt Quyết định A và B kèm hai hiệu đính kỹ thuật bắt buộc (`VD-449`), đồng thời chấp thuận hoãn Quyết định C (`set[T]`) sang `v2.0.0`/VS4.

## Bối cảnh

`VD-447` mở nhánh `v1.1.0` theo nguyên tắc SemVer `1.x` chỉ cho phép bổ sung và phải được kiểm soát bằng ADR: mọi bề mặt đã đóng băng tại `docs/COMPATIBILITY-v1.md` §1 phải được giữ nguyên tuyệt đối. Các bề mặt đó bao gồm 167 hàm `API-STD`, 56 mã `API-CODES`, 53+2 thẻ VBC1 cùng `Span.file_id`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, các mã thoát `0/1/2/101/130`, và `cap[*]`. Những mục thuộc `v1.1+`/VS4 chỉ được phép chạm mã hoặc đặc tả sau khi có ADR do Agent 0 duyệt (theo `VD-447` §1, §4 và hợp đồng tương thích §3.3).

ADR này có chức năng đề xuất và chốt thiết kế; văn bản không hiện thực hóa mã, không sửa `SPEC`.

Ba tiêu chí đánh giá bắt buộc được áp dụng cho mọi đề xuất trong ADR:

1. **Bổ sung thuần túy**: chỉ thêm nhánh, trường hoặc bề mặt mới; không xóa, không đổi tên, không đổi ngữ nghĩa, không tái sử dụng số mã hay thẻ (theo hợp đồng §1).
2. **Tương thích ngược ở mức byte-for-byte với `v1.0.0`** đối với mọi chương trình, tệp khóa và kịch bản CI hiện hữu.
3. **Không xâm phạm hợp đồng §1**: nếu một đề xuất chạm `API-STD`/`API-CODES`/VBC1, đề xuất đó phải được tách thành ADR riêng (điểm này áp dụng trực tiếp cho đánh giá `set[T]`).

## Quyết định

### Quyết định A — Tự sinh trợ giúp `--help`/`-h` cho `cmd`

#### Cơ sở đối chiếu mã nguồn

| Phát hiện | Dẫn chứng `tệp:dòng` |
|---|---|
| Tính năng chưa tồn tại; "`cmd` vẫn là hàm + cờ; không có help tự động" | `docs/SPEC.md:1052` (bảng §12); mục `docs/SPEC.md:1032` |
| Đích thiết kế đã được ghi nhận trước đây nhưng chưa hiện thực | `docs/ViScript-thiet-ke.md:663` (`pub cmd ls(path: ..., --all: bool = false, --long: bool = false)`), `docs/ViScript-thiet-ke.md:667` |
| Cú pháp khai báo `cmd`/`extern cmd` và tham số `--tên`, `...rest`, `= expr` đã có sẵn | `docs/SPEC.md:178-180`, `docs/SPEC.md:185-186` |
| Bộ phân tích cú pháp chế độ lệnh nhận dòng khai báo cột 1 (có `cmd`, `pub`, `extern`) | `crates/vis-syntax/src/parse/cmd/dong.rs:20-45`, `crates/vis-syntax/src/parse/cmd/phan_loai.rs:17-20` (`KHAI`) |
| HIR đã lưu đủ dữ liệu để sinh trợ giúp: tên, `FnKind::Cmd`, tham số, cờ `--tên`, giá trị mặc định, variadic | `crates/vis-hir/src/hir/item.rs:106-119` (`HFn`), `:130-136` (`FnKind`), `:140-152` (`HParam`: `named` ở `:146`, `default` ở `:149`, `variadic` ở `:151`), `:156-161` (`HSig` cho `extern cmd`) |
| Seam chữ ký lệnh duy nhất đã có; `cmd_lower` hạ về cùng HIR | `crates/vis-hir/src/cmdsig.rs:13-21` (`CmdSig`), `:37-39` (`SigSource`), `:41-55` (`BuiltinSigs`), `:88-90` (cờ `named` có `default`), `:256-262` (`ten_mac_dinh`); `crates/vis-types/src/lower/cmd/mod.rs:1-8` |
| CLI hiện tại xử lý cờ thủ công, cờ lạ trả exit `2`; không có nhánh `-h`/`--help` cho `cmd` | `crates/vis-cli/src/cli/run.rs:13-25` (`usage_run` in tay, trả `2`); `crates/vis-cli/src/cli/run_cmd.rs:22-59` (khai biến cờ), `:60-170` (vòng `match`), `:157-160` (cờ lạ ⇒ `2`), `:209` (pipeline `.vish`) |

#### Nội dung quyết định

1. **Không thay đổi cú pháp, không thay đổi HIR, không thay đổi API.** Giải pháp được chấp thuận là bổ sung một hàm thuần (pure) mới, ví dụ `vis_hir::cmdsig::help_text(&CmdSig) -> String`, đọc `name`, `generics`, `params` (`HParam.named`, `HParam.default`, `HParam.variadic`) và `ret` đã có để sinh văn bản trợ giúp: tên lệnh, danh sách tham số vị trí, danh sách cờ `--tên`, giá trị mặc định, kiểu trả về. Nguồn dữ liệu là `CmdSig`/`HFn::Cmd` tại `cmdsig.rs:13-21` và `item.rs:106-152`; không thêm trường HIR mới.
2. **Seam hiện thực bắt buộc (hiệu đính theo `VD-449`)**: điểm can thiệp không nằm ở bộ phân tích cờ của lệnh CLI `vis run` trong `crates/vis-cli/src/cli/run_cmd.rs:60-170` (đoạn này xử lý cờ của chính `vis run`). Seam đúng là `crates/vis-types/src/lower/cmd/stage.rs::ha_stage`, ngay sau khi tìm được `sig` (dòng 156–169), trước các nhánh sugar `get`/`select`/`sort_by`/`where` và vòng xử lý đối số/cờ `466-487`.
3. **Quy tắc hạ (lowering) bắt buộc**: trong `ha_stage`, nếu stage gọi lệnh `sig` có chứa cờ đúng `--help` hoặc `-h` (đứng trước dấu chấm dứt cờ `--`, không có `=`) **và** `sig.params` **không** tự khai tham số `named` tên `help` hay `h` (cơ chế opt-out tĩnh), thì hạ toàn bộ stage thành `HExpr::Lit { ty: Type::Str, lit: Lit { kind: LitKind::Str, text: help_text(&sig) }, span: node.span }` và đặt `self.last_stage_ty = Type::Str`.
4. **Tôn trọng lệnh tự định nghĩa `-h`/`--help`**: nếu chữ ký lệnh đã khai báo tham số có tên `h` hoặc `help` (`item.rs:146`), hoặc chương trình đã tự xử lý cờ này, hệ thống không chèn trợ giúp tự sinh mà đi theo đường xử lý cũ. Đây là điều kiện opt-out tĩnh, không yêu cầu cờ cấu hình mới.
5. **Hiển thị giá trị mặc định**: giá trị lấy từ `HParam.default` (`item.rs:149`) và được in ở dạng literal đã chuẩn hóa; tham số không có mặc định được đánh dấu `(bắt buộc)`. Cờ boolean có mặc định `false` được hiển thị như cờ không giá trị (phù hợp mô tả tại `docs/ViScript-thiet-ke.md:667`).
6. **Hệ quả kiến trúc của seam đã chọn**: mọi pipeline trong `.vish` vốn đi qua `boc_render` (`hop.rs:57-97`), do đó `foo --help` đứng độc lập sẽ tự in ra stdout và kết thúc với exit `0`; `foo --help | lines` nối ống tự nhiên như chuỗi; `cmd` có tham số vị trí bắt buộc vẫn có thể in `--help` mà không phát sinh `VS0602`; chương trình ngoài (`ngoai_call`) giữ nguyên hành vi `--help` riêng của chính nó; và interp/VM/WASI đồng nhất mà không cần thay đổi ở `vis-interp`/`vis-vm`/VBC1/CLI `vis run`.
7. **Phạm vi triển khai sau phê duyệt** (không thuộc `ST-391d`): bổ sung hàm sinh văn bản trong `vis-hir`, thêm nhánh hạ trong `cli`/lowering theo seam nêu trên, bổ sung kiểm thử trong thư mục con `crates/vis-cli/tests/cli_it/` (bảo đảm R8 = 39/40, không thêm tệp `.rs` cấp 1), và cập nhật một dòng trong bảng §12 của `docs/SPEC.md` khi có quyết định (VD) riêng.

### Quyết định B — Trường `deps` trong `vis.lock` (`#119`), giữ `LOCK_PHIEN_BAN = 2`

#### Cơ sở đối chiếu mã nguồn

| Phát hiện | Dẫn chứng `tệp:dòng` |
|---|---|
| Hằng khóa phiên bản = `2` (đóng băng) | `crates/vis-loader/src/lock_meta.rs:117`; hợp đồng `docs/COMPATIBILITY-v1.md:54` (§1.5: "không tăng ... trong bản patch/minor") |
| `#119` nằm trong danh sách hoãn `v1.1+` | `docs/COMPATIBILITY-v1.md:120` (§3.1), `:149` (§4.1: minor được cộng nếu không phá §1) |
| Cấu trúc đọc hiện tại: `Khoa { phien_ban, roots, goi }` | `crates/vis-loader/src/lock_meta.rs:119-126`; `GoiKhoa` tại `:104-114` |
| Bộ đọc bỏ qua trường lạ; chấp nhận `lock = 1` hoặc `2`; `roots` vắng ⇒ map rỗng; `entry` và `version_req` vắng ⇒ `Option::None` | `crates/vis-loader/src/lock_meta.rs:151-177`, `:178-196`, `:237-252` |
| `roots` đã là map `name → req`, chuẩn hoá bằng `VersionReq::parse(..).chuan_hoa()` | `crates/vis-loader/src/lock_meta.rs:184-195` (cụ thể `:191-194`) |
| Bộ ghi ghi cố định `[lock, roots, packages]` theo thứ tự tất định | `crates/vis-pkg/src/pkg/khoa.rs:15-62` (đặc biệt `:48-60`), `:73-80` (`ghi_lock`) |
| Cơ chế nâng cấp an toàn hiện hữu (không cần sửa) | `crates/vis-loader/src/lock_meta.rs:128-133` (`can_migrate`), `:135-149` (`nang_cap_lock`); hợp đồng `docs/COMPATIBILITY-v1.md:172` (§4.3) |

#### Nội dung quyết định

1. **Mô hình dữ liệu bắt buộc (hiệu đính theo `VD-449`)**: thông tin phụ thuộc không được mô hình hóa như một map phẳng duy nhất ở cấp cao nhất của `vis.lock`, vì cách đó không biểu diễn được quan hệ “gói nào phụ thuộc gói nào” (`#119`) và sẽ làm thay đổi byte của lock `v1.0.0` khi luôn ghi `"deps": {}`. Thay vào đó, bổ sung `pub deps: BTreeMap<String, String>` vào **`GoiKhoa`** (`crates/vis-loader/src/lock_meta.rs`), tương ứng với từng phần tử trong `packages[]`.
2. **Giữ nguyên phiên bản khóa**: giữ `LOCK_PHIEN_BAN = 2` (`lock_meta.rs:117`). Việc tăng phiên bản khóa là thay đổi lớn theo hợp đồng §4.2 và chỉ được xem xét ở VS4. Trường mới nằm trong cùng định dạng `2`.
3. **Quy tắc đọc**: `doc_lock` đọc khóa tùy chọn `"deps"` bên trong từng phần tử của `packages[]` (đối tượng `{ "<dep>": "<req>" }`), chuẩn hóa từng `<req>` bằng `VersionReq::parse(..).chuan_hoa()`; nếu vắng thì dùng `BTreeMap::new()`. Cách tiếp cận này kế thừa tiền lệ trường tùy chọn `entry: Option<String>` (`khoa.rs:40-42`).
4. **Quy tắc ghi**: `tao_khoa` (`crates/vis-pkg/src/pkg/goi.rs:33` đã có `deps: Vec<(String, String)>` theo từng gói) điền `GoiKhoa.deps` từ `GoiCai.deps`; `gia_tri_khoa` chỉ xuất khóa `"deps"` (đã sắp theo `BTreeMap`, đặt ngay sau `"entry"`/`"version_req"`) **khi `!p.deps.is_empty()`**.
5. **Tính chất tương thích**: cách biểu diễn này mô tả đầy đủ đồ thị có hướng dạng `A → { B: "^1.0" }`; gói không có phụ thuộc giữ nguyên byte-for-byte so với `v1.0.0`; việc đọc tương thích hai chiều `v1.0.0 ↔ v1.1.0` không phát sinh lỗi.
6. **Không thay đổi cơ chế migrate**: `can_migrate`/`nang_cap_lock` (`lock_meta.rs:128-149`) chỉ xét `phien_ban` và `version_req`; sự vắng mặt của `deps` không được xem là tín hiệu cần nâng cấp. Lock mức `1` vẫn được nâng lên `2` như ở `v1.0.0`.
7. **Phạm vi triển khai sau phê duyệt**: bổ sung `deps` vào `Khoa`/`GoiKhoa` theo mô hình trên, thêm nhánh đọc trong `doc_lock`, thêm khóa ghi trong `khoa.rs`, và bổ sung kiểm thử trong `crates/vis-cli/tests/net_pkg_it/` (đường cons, không tạo tệp `.rs` cấp 1 mới). Không sửa `docs/README.md`, `docs/COMPATIBILITY-v1.md`.

### Quyết định C — Đánh giá `set[T]` cho `v1.1+` (không cam kết hiện thực trong `1.x`)

#### Cơ sở đối chiếu mã nguồn

| Phát hiện | Dẫn chứng `tệp:dòng` |
|---|---|
| `set[T]` chưa tồn tại trong mã hiện tại | `docs/SPEC.md:437`, `docs/SPEC.md:1039` |
| `set{…}` hiện là danh sách đã khử trùng, kiểu `list[T]` | `docs/SPEC.md:593`, `docs/SPEC.md:1039`; `docs/ViScript-thiet-ke.md:171`; `crates/vis-types/src/lower/expr.rs:138-141`; `crates/vis-types/src/lower/expr/goi.rs:18` |
| Chú thích kiểu `set[int]` hiện cho `VS0303` | `docs/SPEC.md:1039`; `crates/vis-types/tests/types_it/tyck_v2.rs:271-278`; `crates/vis-diag/src/books.rs:227` |
| Thiết kế có nhắc tới `set[T]` nhưng chưa hiện thực | `docs/ViScript-thiet-ke.md:217`; `docs/SPEC.md:1065-1074` (§12.1: các mục bị hoãn cần ADR riêng) |

#### Nội dung quyết định

Quyết định C **không** đưa `set[T]` vào phạm vi hiện thực của `v1.1.0`. Agent 0 chấp thuận khuyến nghị hoãn: trong suốt dòng `1.x`, `set{…}` tiếp tục được hiểu là `list[T]` đã khử trùng; khả năng biến `set[T]` thành kiểu riêng biệt chỉ được xem xét ở `v2.0.0`/VS4 thông qua ADR riêng.

## Lý do và phương án thay thế

### Lý do chấp thuận Quyết định A (kèm hiệu đính)

- Dữ liệu cần thiết để sinh trợ giúp đã tồn tại đầy đủ trong `CmdSig`/HIR (`name`, tham số, cờ đặt tên, giá trị mặc định, variadic, kiểu trả về), do đó có thể bổ sung tính năng bằng một hàm thuần mà không mở rộng HIR hay cú pháp.
- Việc chọn seam ở `ha_stage` (thay vì chèn nhánh ở CLI `vis run`) bảo toàn ngữ nghĩa pipeline của ViScript: trợ giúp trở thành một biểu thức chuỗi trong cùng đường hạ hiện hữu, nhờ đó tái sử dụng cơ chế `boc_render` đã có và không cần sửa các tầng thực thi hạ tầng (`vis-interp`, `vis-vm`, VBC1, WASI, CLI `vis run`).
- Cơ chế opt-out tĩnh (khi người dùng đã định nghĩa `-h`/`help`) tránh xung đột với lệnh có chủ đích riêng, không đòi thêm cấu hình.

**Phương án thay thế bị loại bỏ**: chèn xử lý `-h/--help` trong `crates/vis-cli/src/cli/run_cmd.rs` (đề xuất sơ bộ). Phương án này bị loại vì sai seam: nó chỉ tác động lên cờ của lệnh CLI `vis run`, không bao phủ lời gọi `cmd` bên trong chương trình `.vish`/`cmd { ... }`.

### Lý do chấp thuận Quyết định B (kèm hiệu đính)

- Vấn đề `#119` đòi hỏi biểu diễn quan hệ phụ thuộc theo từng gói; vì vậy mô hình dữ liệu phải gắn với từng phần tử `packages[]` (`GoiKhoa`) thay vì đặt một map phẳng ở cấp cao nhất.
- Việc chỉ ghi khóa `deps` khi khác rỗng bảo toàn tính bất biến byte-for-byte của các lock cũ không có phụ thuộc, đồng thời vẫn cho phép biểu diễn đồ thị có hướng như `A → { B: "^1.0" }`.
- Giữ `LOCK_PHIEN_BAN = 2` tránh tạo thay đổi lớn về định dạng; bộ đọc hiện tại vốn bỏ qua trường lạ, nên tương thích ngược được bảo đảm tự nhiên.

**Phương án thay thế bị loại bỏ**: thêm `"deps"` ở cấp cao nhất của `vis.lock` và luôn ghi `"deps": {}` (đề xuất sơ bộ). Phương án này bị loại vì (i) không biểu diễn được đồ thị phụ thuộc theo gói và (ii) làm thay đổi byte của lock `v1.0.0` không có phụ thuộc.

**Phương án thay thế không chọn**: tăng `LOCK_PHIEN_BAN` lên `3`. Phương án này không phù hợp với nguyên tắc additive-only của `1.x` và bị hợp đồng §4.2 giới hạn cho nhánh lớn (VS4).

### Lý do hoãn Quyết định C (`set[T]`)

- `set{…}` hiện đã có ngữ nghĩa xác định là `list[T]` đã khử trùng; việc đổi thành kiểu set thật sẽ làm thay đổi ngữ nghĩa chương trình `v1.0.0` đang dựa trên hành vi này.
- Việc chấp nhận `set[T]` hoặc thay đổi cách diễn giải sẽ chạm các bề mặt đóng băng: có nguy cơ ảnh hưởng `API-STD` (§1.1), thay đổi ngữ nghĩa mã chẩn đoán `VS0303` (hiện dùng cho chú thích kiểu `set[int]`) thuộc `API-CODES` (§1.2), và có thể đòi hỏi biểu diễn/opcode mới vượt VBC1 (§1.3). Các hệ quả này không tương thích với nguyên tắc additive-only của `1.x`.
- Do đó, phương án an toàn và nhất quán là giữ nguyên hiện trạng trong `1.x`, chỉ xem xét `set[T]` như một thay đổi có chủ đích ở `v2.0.0`/VS4 thông qua ADR riêng, có đánh giá tác động đích danh lên §1.1/§1.2/§1.3 và kiểm chứng `vis-diff lech=0`.

## Hệ quả

### Hệ quả đối với tương thích và hợp đồng

**Quyết định A**

| Mục đóng băng §1 | Tác động |
|---|---|
| `API-STD` 167 hàm (`§1.1`) | Không tác động; chỉ đọc chữ ký `cmd` do người dùng khai báo, không thêm/thay đổi hàm std |
| `API-CODES` 56 mã (`§1.2`) | Không thêm mã, không đổi nghĩa `VS*`; trợ giúp là stdout, không phải chẩn đoán |
| VBC1 / ABI / exit (`§1.3`–`§1.6`) | Không đổi opcode/ABI; chỉ dùng mã `0` đã có, không cấp mã thoát mới |
| Cú pháp (`docs/SPEC.md:178-186`) | Không đổi EBNF; `-h/--help` là nhánh xử lý ở tầng hạ/CLI, không phải token ngôn ngữ mới |
| Hành vi cũ | Mọi lệnh không mang `-h`/`--help` đi theo đường cũ; đầu ra trợ giúp là bề mặt bổ sung |

**Quyết định B**

| Mục đóng băng §1 | Tác động |
|---|---|
| `LOCK_PHIEN_BAN = 2` (§1.5) | Giữ nguyên `2`; chỉ thêm trường tùy chọn trong định dạng `2` |
| `API-CODES` 56 mã (`§1.2`) | Không thêm mã hay chuỗi lỗi mới |
| Exit `0/1/2/101/130` (§1.6) | Không đổi |
| Đường cũ `roots_tu_lock`/`lock_con_thoa` (`khoa.rs:125-162`) | Giữ nguyên; `deps` là thông tin bổ sung, không tham gia đánh giá thỏa ràng buộc |
| Lock cũ | Đọc/nâng/ghi tương thích với `v1.0.0` (§4.3) |

### Hệ quả vận hành và kiểm soát chất lượng

- **R6** (`bin/vis-dev` `rule_forbidden_list`): ADR nằm trong `docs/**/*.md` nên bị quét; văn bản phải tránh các từ khóa bị cấm ở pha 1 (`test/gate/cu-cam.txt`) — dùng `Option::None`, `Ok(`, `Err(`, `Some(` viết hoa, không dùng dạng thường.
- **`BLOCK_COUNT = 31`**: `test/doc-examples/doc_examples.py` chỉ quét `docs/*.md` (`glob("*.md")`), không quét `docs/adr/`; ADR này không thêm khối ```vis nào nên ngưỡng giữ nguyên 31.
- **R8 = 39/40**: thay đổi ở mức tài liệu, không thêm tệp `.rs` cấp 1.
- **Không chạy vis-diff**: tài liệu-only theo hợp đồng §4.4 mục 4.
- **Điểm dừng quy trình** (`VD-447` §4): sau khi ADR-002/003 được nộp, dừng Sóng 80 để Agent 0 duyệt; Builder không tự mở Sóng 81 và không tự gắn thẻ phát hành.

### Hệ quả khi triển khai (sau phê duyệt)

- Quyết định A và B chỉ được hiện thực hóa trong Sóng 81 (`ST-392b`/`ST-392c`) theo đúng seam và mô hình dữ liệu đã được hiệu đính.
- Mọi cập nhật đặc tả liên quan (ví dụ một dòng bảng §12 của `docs/SPEC.md`) phải gắn với quyết định (VD) riêng, không thực hiện ngầm trong ADR này.

## Trạng thái

- **Trạng thái hiện hành**: `ACCEPTED` có hiệu đính kỹ thuật (`VD-449`, Agent 0, 2026-12-01).
- **Quyết định A (`cmd --help`/`-h`)**: được phê duyệt để triển khai ở Sóng 81 (`ST-392b`) với hiệu đính bắt buộc về seam hạ lệnh (`ha_stage`) và quy tắc opt-out tĩnh.
- **Quyết định B (`vis.lock` `deps`, `#119`)**: được phê duyệt để triển khai ở Sóng 81 (`ST-392c`) với hiệu đính bắt buộc về mô hình dữ liệu theo từng gói (`GoiKhoa.deps`), giữ `LOCK_PHIEN_BAN = 2`, và chỉ ghi `deps` khi khác rỗng.
- **Quyết định C (`set[T]`)**: được chấp thuận theo hướng hoãn; giữ `set{…} = list[T]` xuyên suốt dòng `1.x`, hoãn `set[T]` tách biệt sang `v2.0.0`/VS4 (tham chiếu `docs/ROADMAP-LONG-TERM.md` trong kho tài liệu điều phối).
- **Ghi chú quy trình**: ADR này là văn bản đề xuất/chốt thiết kế; không hiện thực hóa mã và không sửa `SPEC` trong chính văn bản này.

## Tham chiếu

### Tài liệu và quyết định

- `VD-449` §2 (phê duyệt/hiệu đính kỹ thuật ADR-003).
- `VD-447` §1, §3 W4, §4, §5 (mở track `v1.1.0`, điều kiện ADR-gated, điểm dừng Sóng 80).
- `docs/COMPATIBILITY-v1.md` §1, §3, §4 (bề mặt đóng băng, mục hoãn `v1.1+`, quy tắc nâng cấp lock).
- `docs/SPEC.md` §12/§12.1; các dẫn chứng liên quan: `:178-186`, `:437`, `:593`, `:663-667` (thiết kế), `:1032`, `:1039`, `:1052`, `:1065-1074`.
- `docs/ViScript-thiet-ke.md`: `:171`, `:217`, `:663`, `:667`.
- `agent/DOC-QUY-CHIEU.md` (định danh trong nguồn gốc: `docs/ROADMAP-LONG-TERM.md`) cho định hướng `v2.0.0`/VS4.

### Mã nguồn đối chiếu

- `crates/vis-hir/src/hir/item.rs`: `:106-119`, `:130-136`, `:140-152`, `:156-161`.
- `crates/vis-hir/src/cmdsig.rs`: `:13-21`, `:37-39`, `:41-55`, `:88-90`, `:256-262`.
- `crates/vis-types/src/lower/cmd/mod.rs`: `:1-8`.
- `crates/vis-types/src/lower/cmd/stage.rs::ha_stage` (seam được hiệu đính; tham chiếu vùng logic quanh dòng 156–169 và 466–487 theo `VD-449`).
- `crates/vis-types/src/lower/expr.rs`: `:138-141`.
- `crates/vis-types/src/lower/expr/goi.rs`: `:18`.
- `crates/vis-cli/src/cli/run.rs`: `:13-25`.
- `crates/vis-cli/src/cli/run_cmd.rs`: `:22-59`, `:60-170`, `:157-160`, `:209`.
- `crates/vis-syntax/src/parse/cmd/dong.rs`: `:20-45`.
- `crates/vis-syntax/src/parse/cmd/phan_loai.rs`: `:17-20`.
- `crates/vis-loader/src/lock_meta.rs`: `:104-114`, `:117`, `:119-126`, `:128-133`, `:135-149`, `:151-177`, `:178-196`, `:184-195` (đặc biệt `:191-194`), `:237-252`.
- `crates/vis-pkg/src/pkg/khoa.rs`: `:15-62` (đặc biệt `:48-60`), `:73-80`, `:125-162`.
- `crates/vis-pkg/src/pkg/goi.rs`: `:33`.
- `crates/vis-types/tests/types_it/tyck_v2.rs`: `:271-278`.
- `crates/vis-diag/src/books.rs`: `:227`.

### Nhật ký bằng chứng

| Nội dung | Tệp |
|---|---|
| Đối chiếu `tệp:dòng` thực tế + verdict + `SHA256` | `/home/ps/vislogs/st391d-audit.log` |
| Kết quả `doc-examples` / `rules` / `gate --fast` | `/home/ps/vislogs/st391d-doc-examples.log`, `/home/ps/vislogs/st391d-rules.log`, `/home/ps/vislogs/st391d-gate.log` |
| Toolchain | `rustc 1.100.0`, `RUSTUP_TOOLCHAIN=1.100.0`, `CARGO_BUILD_JOBS=2`, `TMPDIR` riêng |
