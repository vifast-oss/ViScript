// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Cache bytecode** theo hash closure (ST-23, VD-52 #3): `.../vifast/vis/<hash>.vbc`.
//!
//! Khóa là **SHA-256** (`vis_bytecode::format::source_hash`, cache v3, hậu VD-471) phủ: **văn bản
//! nguồn closure** + **phiên bản compiler** + **phiên bản định dạng VBC1/bảng phí/bảng thẻ** +
//! **chế độ** (`.vis`/`.vish`). **ST-1180** đóng dấu trường `source_hash` trong artifact bằng
//! chính khoá closure (không chỉ băm tệp chính) để tráo artifact khác phụ thuộc bị từ chối.
//!
//! **Luôn** nạp qua [`vis_bytecode::load_verified_with_fee`]: bytes hỏng/lệch ⇒ biên dịch lại và
//! ghi lại; **không bao giờ** chạy bytecode chưa xác minh (VD-52 #3). Cache là dữ liệu **không
//! đáng tin** (VD-927 #3): không MAC, luôn kiểm biên + hash + quyền thư mục 0700.
use std::path::{Path, PathBuf};

/// Phiên bản compiler dùng trong hash (đổi ⇒ cache cũ tự vô hiệu).
// **SỬA KÈM LÝ DO (ST-41)**: `Render` đổi **cách hiển thị** giá trị cuối pipeline ⇒ module đã cache bằng bản cũ phải **hết hiệu lực**; gắn nhãn logic vào khoá (không đổi `CARGO_PKG_VERSION`). **SỬA KÈM LÝ DO (ST-249/VD-129, 2026-11-20)**: ST-248 đổi logic codegen (nâng `Some` ở đích field/index) ⇒ bytecode cache sinh trước bản sửa vẫn có `VERSION=2` nhưng trả `5`/`7` thay vì `Some(5)`/`Some(7)`. `VERSION` không đổi (ST-246 đã đổi cho ngữ nghĩa bytecode) ⇒ phải đổi nhãn logic compiler để cache cũ tự vô hiệu — nợ #187 / `BLOCKED.md` §16. **SỬA KÈM LÝ DO (VD-245 §5, ST-250, 2026-11-20)**: runtime nay trap ô global chưa khởi tạo; cache sinh trước bản sửa vẫn có `VERSION=2` nhưng mang ngữ nghĩa VM cũ ⇒ đổi nhãn lần nữa để phiên bản phát hành gồm đầy đủ hàng rào global. Không đổi `VERSION`/opcode. **SỬA KÈM LÝ DO (VD-256 / ST-276, 2026-11-20)**: artifact nay có thêm **trailer bảng phí S** (`vis_bytecode::fee`, định dạng `VERSION=4`); cache sinh trước bản sửa không mang bảng phụ ⇒ nhãn đổi để artifact cũ tự vô hiệu. `VERSION` VBC1 lõi vẫn 2 (hàng rào ST-246 giữ nguyên). **SỬA KÈM LÝ DO (VD-257 / stream B, 2026-11-20)**: bốn trục phiên bản nay được đưa **hết** vào khoá: module format (2) + instrumented module (3) + event-table (4) + weight-table (1). Cache sinh bởi tooling cũ (chưa có trailer / bảng trọng số khác) phải tự vô hiệu — kể cả khi nội dung source trùng. Đổi nhãn logic là có chủ ý (VD-129); không đụng opcode/ngữ nghĩa mặc định. **SỬA KÈM LÝ DO (VD-258 / stream A, 2026-11-20)**: checker/codegen đổi ngữ nghĩa `Result?`, `?.` lồng, record ctor/default, `None`; `VERSION` VBC1 không đổi ⇒ cache cũ cùng nguồn có thể chạy bytecode trước bản sửa. Đổi nhãn logic để cache cũ tự vô hiệu. **ST-289 (VD-272 điểm 3)**: `CARGO_PKG_VERSION` nay là **0.4.1** (workspace một nguồn) ⇒ `PHIEN_BAN` đổi theo, cache bản 0.1.0 tự vô hiệu; **không** đổi `VERSION` VBC1/ABI/định dạng. **ST-290 (VD-273)**: ngân sách ngữ nghĩa bật **mặc định** 40M và artifact VM có trailer `VFEE` (bảng phí) ⇒ cache cũ không mang ngữ nghĩa ngân sách mới phải tự vô hiệu; `VERSION` VBC1 và
// ABI không đổi. **ST-305 (v0.5.0)**: bump `CARGO_PKG_VERSION` 0.4.5 → 0.5.0 + nhãn `v050-release` ⇒ cache 0.4.5 tự vô hiệu; `VERSION` VBC1/ABI/định dạng không đổi. **ST-310f (v0.5.5)**: bump `CARGO_PKG_VERSION` 0.5.0 → 0.5.5 + nhãn `v055-release` (Pha B refactor kiến trúc 4 tầng) ⇒ cache 0.5.0 tự vô hiệu; `VERSION` VBC1/ABI/định dạng không đổi. **ST-319a (#206, 2026-11-27)**: codegen closure chụp **biến cấp tệp theo giá trị** tại điểm tạo
// (trước đây thân closure đọc ô global live) ⇒ cùng nguồn, bytecode đổi ngữ nghĩa nhưng `VERSION` VBC1 không đổi; nhãn buộc cache cũ tự vô hiệu (ca thật: cache pre-fix cho `0,1` thay vì `0,0`). **ST-319d (#208, 2026-11-27)**: codegen `push` trên `var` ghi lại ô ở **mọi** vị trí (trước đây chỉ câu lệnh, và ghi bừa cả `let`) ⇒ cùng nguồn, bytecode đổi ngữ nghĩa nhưng `VERSION` VBC1
// không đổi; nhãn buộc cache cũ tự vô hiệu (ca thật: cache pre-fix cho `[1]` thay vì `[1, 2]`). **ST-367a (VD-396, #99, 2026-11-29)**: mỗi `Span` bytecode mang thêm `file_id: u16` ⇒ **bố cục**
// artifact đổi (+2 byte/span). `VERSION`/bảng thẻ không đổi (không thêm opcode), nhưng cache cũ sinh ra với bố cục 2-field phải tự vô hiệu — nếu không, `decode` đọc `file_id` từ byte của span kế.
// **ST-386a (VD-435 §1 W1, 2026-11-30)**: bump `CARGO_PKG_VERSION` 0.6.0 → 1.0.0-rc1 + nhãn `v100-rc1-2026-11-30` ⇒ cache bản 0.6.0 tự vô hiệu; `VERSION` VBC1 / `API-STD` / `API-CODES` /
// `VIS_PLUGIN_ABI_V1` **không đổi**.
// **ST-389a (VD-442 §1 / Sóng 78, 2026-11-30)**: bump `CARGO_PKG_VERSION` 1.0.0-rc1 → 1.0.0 (GA)
// + nhãn `v100-ga-2026-11-30` ⇒ cache bản rc1 tự vô hiệu; `VERSION` VBC1 / `API-STD` /
// `API-CODES` / `VIS_PLUGIN_ABI_V1` / `LOCK_PHIEN_BAN` **không đổi** (feature-freeze `1.x`).
// **ST-391a (VD-447 §3 W1 / Sóng 80, 2026-12-01)**: mở nhánh phát triển `1.1.0-dev` hậu GA
// (`CARGO_PKG_VERSION` 1.0.0 → 1.1.0-dev) + nhãn `v110-dev-2026-12-01` ⇒ cache 1.0.0 tự vô
// hiệu; `VERSION` VBC1 / `API-STD` / `API-CODES` / `VIS_PLUGIN_ABI_V1` / `LOCK_PHIEN_BAN` **không đổi**
// (additive-only SemVer 1.x).
// **SỬA KÈM LÝ DO (v1.4.1, 2026-12-06, ST-407a / VD-472)**: bản vá đồng bộ phiên bản/cache/packaging
// hậu VD-471 (v1.2.0 thêm #114 source_hash, v1.3.0 tăng API-STD 167→176) ⇒ cache mang nhãn 1.1.0 phải vô hiệu.
// **SỬA KÈM LÝ DO (v2.0.0-alpha.1, 2026-12-06, ST-409a / VD-475)**: mở nhánh `track/v2.0` (VS4) ⇒
// cache mang nhãn 1.4.1 phải vô hiệu (đường phá vỡ hợp đồng 2.0).
// **SỬA KÈM LÝ DO (v2.0.0-alpha.1, 2026-12-07, ST-410c / VD-477)**: `set[T]` tách biệt (Value::Set)
// + 8 phương thức + to_list; `VERSION` VBC1 vẫn 2 / INSTRUMENTED_VERSION 3 ⇒ vô hiệu cache cũ
// bằng nhãn PHIEN_BAN.
// **SỬA KÈM LÝ DO (v2.0.0-alpha.1, 2026-12-07, ST-412c / VD-484)**: `dyn Trait` (đa hình động 0 unsafe,
// Func.name impl đổi sang `Type::method`, thêm Value::Dyn) ⇒ vô hiệu cache cũ bằng nhãn PHIEN_BAN;
// giữ VERSION VBC1 = 2.
// **SỬA KÈM LÝ DO (v2.0.0-beta.1, 2026-12-08, ST-413a / VD-486)**: đóng băng bản beta v2.0.0 (Sóng 104)
// ⇒ vô hiệu cache alpha.1 bằng nhãn PHIEN_BAN; giữ VERSION VBC1 = 2.
// **SỬA KÈM LÝ DO (v2.0.0, 2026-12-08, ST-415a / VD-490)**: đóng băng bản phát hành chính thức v2.0.0 GA (Sóng 106)
// ⇒ vô hiệu cache beta.1 bằng nhãn PHIEN_BAN; giữ VERSION VBC1 = 2.
// **SỬA KÈM LÝ DO (v0.1.0, 2026-12-08, ST-416c / VD-493)**: tái đặt mốc phát hành công khai đầu tiên
// về v0.1.0; gọn nhãn cache (vô hiệu mọi cache 2.0.0-beta/GA cũ). Giữ VERSION VBC1 = 2.
// **SỬA KÈM LÝ DO (v0.1.1, 2026-12-09, ST-427 / VD-507)**: `vis run`/`vis test` mặc định VM và
// codegen variadic đổi bytecode (`...rest` gom thành list tại call-site) ⇒ cache 0.1.0 tự vô hiệu;
// `VERSION` VBC1/ABI/định dạng không đổi.
// **SỬA KÈM LÝ DO (2026-12-10, ST-498 / VD-582)**: sugar `| to json` đổi callee
// `std.json.encode[_pretty]` → builtin nội bộ `$json:encode[_pretty]` và dispatch
// `json.encode`/`base64.encode` trả `Result` ⇒ bytecode cache cũ (biên dịch từ callee cũ)
// tuyệt đối không được tái dùng với runtime mới; `VERSION` VBC1 giữ 2.
// **SỬA KÈM LÝ DO (2026-12-11, sửa dyn-record-lit)**: record literal `{...}` có annot
// kiểu tên nay mang đúng id bản ghi có tên khi hạ (trước đây chỉ instantiation generic
// mới mang id, còn lại thành bản ghi ẩn danh tên rỗng) ⇒ bytecode cũ dựng bản ghi tên
// rỗng và dispatch `dyn` trap VS0501; nhãn mới buộc cache cũ tự vô hiệu. `VERSION` giữ 2.
// **SỬA KÈM LÝ DO (2026-12-11, dynlit lát A)**: hậu kiểm giữ-tên theo expect của trường
// (`[]`/`{}`/`None`), nối expect qua with/try/ref/lambda và điền kiểu tĩnh cho biến
// bind pattern ⇒ bytecode cũ (tên rỗng ở các vị trí này) không được tái dùng; nhãn
// thêm hậu tố `lata`. `VERSION` VBC1 giữ 2.
// **SỬA KÈM LÝ DO (2026-12-11, chuẩn hoá tên dispatch)**: tên hàm impl cho enum suy từ bảng theo EnumId và cho generic suy từ tên gốc thay vì `enum#<id>`/`Hop[T]` ⇒ tên hàm trong bytecode cũ (khóa tra dyn trượt) không được tái dùng; nhãn thêm hậu tố `dispatch`. `VERSION` VBC1 giữ 2.
// **SỬA KÈM LÝ DO (2026-12-11, trait mặc định qua dyn)**: tầng hạ tổng hợp wrapper impl từ thân mặc định của trait ⇒ bytecode có thêm hàm mới; nhãn thêm hậu tố `traitdefault`. `VERSION` VBC1 giữ 2.
// **SỬA KÈM LÝ DO (2026-12-11, dynlit VD-241 + wrapper nguyên thủy)**: kiểu trường của bản ghi ẩn danh chốt theo kiểu tĩnh đã suy thay vì `{error}`, và wrapper mặc định đăng ký cho cả kiểu nguyên thủy ⇒ tên bản ghi/hàm trong bytecode cũ không được tái dùng; nhãn thêm hậu tố `vd241`. `VERSION` VBC1 giữ 2.
// **SỬA KÈM LÝ DO (2026-12-11, Show nhất quán)**: thân `derives Show` đổi dạng in sang có tên kiểu ⇒ bytecode cũ chứa thân derive cũ không được tái dùng; nhãn thêm hậu tố `show`. `VERSION` VBC1 giữ 2.
// **SỬA KÈM LÝ DO (2026-12-11, B′ ghi ngược id)**: tyck ghi bảng literal→id đích và codegen/interp dựng bản ghi theo bảng ⇒ bytecode cũ với tên rỗng ở các điểm ép thành công không được tái dùng; nhãn thêm hậu tố `bprime`. `VERSION` VBC1 giữ 2.
// **SỬA KÈM LÝ DO (2026-12-11, int→float runtime #227)**: tầng hạ phát literal `Float` thật tại các biên coerce_e đang nhận (thay `Int` trá hình) + post-pass list/map + cầu expect qua dyn ⇒ bytecode cũ chứa `Const(Int)` ở các biên đó không được tái dùng; nhãn thêm hậu tố `intfloat`. `VERSION` VBC1 giữ 2.
// **v0.5.1 (2026-12-14)**: bump `CARGO_PKG_VERSION` 0.5.0 → 0.5.1 + nhãn
// `v051-2026-12-14-web-admin-cleanurls` ⇒ cache 0.5.0 tự vô hiệu; `VERSION` VBC1/ABI/định
// dạng và API-STD/API-CODES **không đổi**.
// **v0.6.0/v0.7.0 (2026-12-14..15)**: bump `0.5.1`→`0.7.0` theo nhãn asyncv2-perf-pha7-st861 / pubpkg-modulev2-ecosystemv2 ⇒ cache cũ tự vô hiệu; `VERSION` VBC1/ABI/định dạng giữ nguyên (`API-STD = 461/29`, `API-CODES = 59`, `LOCK_PHIEN_BAN = 4`).
// **SỬA KÈM LÝ DO (ST-888, 2026-12-15)**: thành viên `std.*` dùng như giá trị hạ thành `Var` và codegen phát `$value:<module.ham>` ⇒ bytecode đổi nhưng `VERSION` VBC1 giữ 2; nhãn thêm hậu tố `-st888stdvalue` buộc cache cũ tự vô hiệu.
// **SỬA KÈM LÝ DO (ST-845/ADR-023, 2026-12-14)**: codegen thêm hậu tố `$async` vào `Func.name` cho hàm/trait method async để VM dựng `dyn_async`; cùng nguồn, bytecode đổi tên nội bộ nhưng `VERSION` VBC1 giữ 2 ⇒ nhãn buộc cache cũ tự vô hiệu (`asyncv2-st845`).
// **SỬA KÈM LÝ DO (ST-811, 2026-12-13)**: codegen remap `sum`→`$sum_float` khi receiver tĩnh là `list[float]` và **thu hẹp** ghi ngược `push` về câu lệnh độc lập (K3) ⇒ cùng nguồn, bytecode đổi ngữ nghĩa nhưng `VERSION` VBC1 giữ 2; nhãn buộc cache cũ tự vô hiệu (`sumfloat-k3push`).
// **SỬA KÈM LÝ DO (ST-1214, 2026-12-16)**: xoá `path.is_abs` (chỉ còn `path.is_absolute`) ⇒ bytecode cũ có thể gọi tên đã xoá; nhãn buộc cache cũ tự vô hiệu (`-st1214pathabs`). **Đổi tên builtin nội bộ `std.*` → `std/*` (2026-12-16)**: tên đầy đủ trong HIR/bytecode đổi sang `std/<mod>.<fn>` ⇒ nhãn `-stdslash` buộc cache cũ tự vô hiệu.
// **ST-1480/VD-1056 (2026-12-25)**: bump `0.16.0` + nhãn http-bytes/multipart/perf ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **Bản 0.17.0..0.34.0 (ST-1484..ST-1537/VD-1058..VD-1092, 2026-12-25)**: bump `0.17.0` → `0.34.0` lần lượt theo nhãn http-request-bytes/perf → http-get-resp-bytes/base64-lookup → base64-url-bytes/hex-perf → compress-deflate → compress-encode-level → base64-url-str → bytes-split-replace → bytes-join-split-once → bytes-rsplit-replace-ends → bytes-trim-start-end → bytes-find-count → bytes-trim-matches → bytes-trim-ascii → bytes-splitn-replace-n → bytes-ascii-case → bytes-ignore-case-ends → bytes-find-ignore-case → bytes-count-ignore-case ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi.
// **ST-1540/VD-1094 (2026-12-25)**: bump `0.35.0` + nhãn bytes-rsplitn ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi.
// **ST-1588/VD-1126, ST-1591/VD-1128, ST-1594/VD-1130, ST-1597/VD-1132 (2026-12-26)**: bump `0.51.0`→`0.54.0` lần lượt theo nhãn assign-depth-fast-path → int-binop-fast-path → assign-var-fast-path-inline → assign-add-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi.
// **ST-1639/VD-1160, ST-1642/VD-1162 (2026-12-26)**: bump `0.68.0`→`0.69.0` theo nhãn set-has-fast-path → set-ops-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi; **ST-1645/VD-1164 (2026-12-26)**: bump `0.69.0`→`0.70.0` theo nhãn set-ops-fast-path → call-hfn-pool ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1648/VD-1166 (2026-12-26)**: bump `0.70.0`→`0.71.0` theo nhãn call-hfn-pool → list-push-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1651/VD-1168 (2026-12-26)**: bump `0.71.0`→`0.72.0` theo nhãn list-push-fast-path → set-add-remove-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1654/VD-1170 (2026-12-26)**: bump `0.72.0`→`0.73.0` theo nhãn set-add-remove-fast-path → std-sig-lookup-fast ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1657/VD-1172 (2026-12-26)**: bump `0.73.0`→`0.74.0` theo nhãn std-sig-lookup-fast → str-contains-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1660/VD-1174 (2026-12-26)**: bump `0.74.0`→`0.75.0` theo nhãn str-contains-fast-path → str-prefix-suffix-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1663/VD-1176 (2026-12-26)**: bump `0.75.0`→`0.76.0` theo nhãn str-prefix-suffix-fast-path → str-is-ascii-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1666/VD-1178 (2026-12-26)**: bump `0.76.0`→`0.77.0` theo nhãn str-is-ascii-fast-path → str-predicates-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1669/VD-1180 (2026-12-26)**: bump `0.77.0`→`0.78.0` theo nhãn str-predicates-fast-path → str-trim-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1672/VD-1182 (2026-12-26)**: bump `0.78.0`→`0.79.0` theo nhãn str-trim-fast-path → str-case-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1675/VD-1184 (2026-12-26)**: bump `0.79.0`→`0.80.0` theo nhãn str-case-fast-path → str-meta-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1678/VD-1186 (2026-12-26)**: bump `0.80.0`→`0.81.0` theo nhãn str-meta-fast-path → str-parse-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1681/VD-1188 (2026-12-26)**: bump `0.81.0`→`0.82.0` theo nhãn str-parse-fast-path → bytes-pred-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1684/VD-1190 (2026-12-26)**: bump `0.82.0`→`0.83.0` theo nhãn bytes-pred-fast-path → bytes-idx-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1687/VD-1192 (2026-12-26)**: bump `0.83.0`→`0.84.0` theo nhãn bytes-idx-fast-path → list-map-lookup-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1690/VD-1194 (2026-12-26)**: bump `0.84.0`→`0.85.0` theo nhãn list-map-lookup-fast-path → str-find-strip-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1693/VD-1196 (2026-12-26)**: bump `0.85.0`→`0.86.0` theo nhãn str-find-strip-fast-path → str-split-remove-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1696/VD-1198 (2026-12-26)**: bump `0.86.0`→`0.87.0` theo nhãn str-split-remove-fast-path → str-misc-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1699/VD-1200 (2026-12-26)**: bump `0.87.0`→`0.88.0` theo nhãn str-misc-fast-path → coll-no-arg-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1702/VD-1202 (2026-12-26)**: bump `0.88.0`→`0.89.0` theo nhãn coll-no-arg-fast-path → str-replace-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi. **ST-1705/VD-1204 (2026-12-26)**: bump `0.89.0`→`0.90.0` theo nhãn str-replace-fast-path → bytes-affix-case-fast-path ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi.
// **ST-1710/VD-1210 (2026-12-30)**: bump `0.91.0` + nhãn `v091-2026-12-30-0.91-decimal-multipart-redirect-labels` (thêm std/decimal 16 hàm, multipart nhị phân, GET bytes redirect, nhãn vòng lặp) ⇒ cache cũ tự vô hiệu; giữ VBC1/ABI/lock không đổi.
pub const PHIEN_BAN: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "+v091-2026-12-30-0.91-decimal-multipart-redirect-labels"
);
/// Thư mục cache: `$XDG_CACHE_HOME/vifast/vis` hoặc `~/.cache/vifast/vis`.
pub fn thu_muc() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("VIS_CACHE_DIR").filter(|s| !s.is_empty()) {
        return Some(PathBuf::from(d));
    }
    let goc = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".cache")))?;
    Some(goc.join("vifast").join("vis"))
}

/// Khoá cache cho **đơn vị biên dịch nhiều tệp** (ST-25): hash closure trên (phiên bản, mode, thứ tự
/// tất định các tệp `(rel, nội dung)`). Vì `files` ở **hậu duyệt DFS** theo thứ tự `use` trong nguồn,
/// kết quả **tất định**; sửa bất kỳ tệp phụ thuộc nào ⇒ khoá đổi.
///
/// **ST-126 (VD-129)**: khoá phủ thêm **bảng thẻ `VBC1`** ([`vis_bytecode::format::bang_the_hash`]) —
/// bytecode đã ghi bằng bảng thẻ khác **không** được dùng lại (verifier **không** biết ngữ nghĩa thẻ,
/// nên không thể là hàng rào cho việc đổi bảng). Đổi bảng thẻ ⇒ bytecache cũ thành **vô hiệu**.
pub fn khoa_multi(files: &[crate::modules::FileUnit], mode: vis_syntax::Mode) -> [u8; 32] {
    khoa_multi_voi(files, mode, &vis_bytecode::format::TEN_THE)
}

/// Như [`khoa_multi`] nhưng nhận **bảng thẻ** tường minh — **chỉ** để test đo "đổi bảng thẻ ⇒ đổi
/// khoá" (ST-126) mà không phải sửa code thật; đường chạy thật luôn truyền
/// [`vis_bytecode::format::TEN_THE`].
pub fn khoa_multi_voi(
    files: &[crate::modules::FileUnit],
    mode: vis_syntax::Mode,
    the: &[&str],
) -> [u8; 32] {
    khoa_multi_voi_version(files, mode, the, vis_bytecode::VERSION)
}

/// Như [`khoa_multi`] nhưng nhận **phiên bản bytecode** tường minh — **chỉ** để test đo "đổi
/// `VERSION` ⇒ đổi khoá" (ST-246/VD-244), tức chứng minh cache v1 không được tái dùng dưới ngữ
/// nghĩa v2. Đường chạy thật luôn truyền [`vis_bytecode::VERSION`] (xem [`khoa_multi`]).
pub fn khoa_multi_voi_version(
    files: &[crate::modules::FileUnit],
    mode: vis_syntax::Mode,
    the: &[&str],
    version: u16,
) -> [u8; 32] {
    let che_do = if mode == vis_syntax::Mode::Command {
        "vish"
    } else {
        "vis"
    };
    let mut s = String::with_capacity(
        64 + files
            .iter()
            .map(|f| f.rel.len() + f.text.len() + 2)
            .sum::<usize>(),
    );
    s.push_str("vifast-vis-cache-v3\n");
    s.push_str(PHIEN_BAN);
    s.push('\n');
    // **ST-246 (VD-244 §2)**: `VERSION` là một phần của khoá — cache v1 tự vô hiệu, source được
    // biên dịch lại thay vì tái dùng artifact mang ngữ nghĩa cũ.
    s.push_str(&version.to_string());
    s.push('\n');
    // **VD-257 (stream B)** — bốn trục phiên bản, **độc lập**, đều nằm trong khoá:
    //   (1) module format `VERSION` = 2, (2) instrumented module = 3 (dòng dưới),
    //   (3) event-table `fee::VERSION` = 4, (4) weight-table `WEIGHT_TABLE_VERSION` = 1.
    // Cache do tooling cũ xác minh (không có trailer / bảng trọng số khác) KHÔNG được tái dùng.
    s.push_str(&vis_bytecode::fee::VERSION.to_string());
    s.push('\n');
    s.push_str(&vis_bytecode::fee::WEIGHT_TABLE_VERSION.to_string());
    s.push('\n');
    s.push_str(&vis_bytecode::INSTRUMENTED_VERSION.to_string());
    s.push('\n');
    // **VD-129**: bảng thẻ là một phần của **định dạng** ⇒ phải nằm trong khoá.
    for b in vis_bytecode::format::bang_the_hash_voi(the) {
        s.push_str(&format!("{b:02x}"));
    }
    s.push('\n');
    s.push_str(che_do);
    s.push('\n');
    // **ST-1018**: tiền tố độ dài từng trường để ranh giới tệp không thể dịch chuyển
    // (hai đơn vị khác nhau không trùng khoá chỉ vì nội dung chứa `\n`/tên tệp giả).
    for f in files {
        for phan in [f.rel.as_str(), f.text.as_str(), f.owner.as_str()] {
            s.push_str(&phan.len().to_string());
            s.push('\n');
            s.push_str(phan);
            s.push('\n');
        }
    }
    vis_bytecode::format::source_hash(&s)
}

/// Đường dẫn tệp cache cho một khoá.
pub fn duong_dan(k: &[u8; 32]) -> Option<PathBuf> {
    let mut ten = String::with_capacity(64 + 4);
    for b in k {
        ten.push_str(&format!("{b:02x}"));
    }
    ten.push_str(".vbc");
    Some(thu_muc()?.join(ten))
}

/// **ST-907/ST-1233** — trần cache class-1 lấy từ bảng trần tập trung `vis_core::limits`.
const TRAN_CACHE_BYTES: u64 = vis_core::limits::CACHE_MAX_BYTES;

fn la_symlink(p: &Path) -> bool {
    std::fs::symlink_metadata(p)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

/// Tạo/kiểm thư mục cache thật (không symlink), siết 0700 trên Unix.
fn dam_bao_thu_muc(dir: &Path) -> bool {
    if la_symlink(dir) {
        return false;
    }
    if std::fs::create_dir_all(dir).is_err() || la_symlink(dir) {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).is_err() {
            return false;
        }
    }
    #[cfg(not(unix))]
    let _ = dir;
    true
}

/// Đọc cache qua đường canonical của thư mục, chặn symlink/không-file/quá trần ngay trước đọc.
fn doc_cache_co_tran(p: &Path) -> Option<Vec<u8>> {
    let dir = p.parent()?;
    if la_symlink(dir) {
        return None;
    }
    let dir_c = std::fs::canonicalize(dir).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let md = std::fs::symlink_metadata(&dir_c).ok()?;
        if !md.is_dir() || (md.permissions().mode() & 0o077) != 0 {
            return None;
        }
    }
    let pc = dir_c.join(p.file_name()?);
    // **ST-1175**: helper fsio chung (O_NONBLOCK + kiểm handle + trần), từ chối symlink.
    vis_core::host::fsio::doc_tep_thuong_co_tran(&pc, TRAN_CACHE_BYTES, true).ok()
}

/// **ST-396a (ADR-006 #114)** — helper nội bộ: nạp artifact từ bytes và đối chiếu `m.source_hash`
/// với băm nguồn mong đợi. Lệch ⇒ trả `None` để biên dịch lại từ nguồn thật.
pub(crate) fn nap_tu_bytes_kiem(
    bytes: &[u8],
    nguon_hash: Option<&[u8; 32]>,
) -> Option<(vis_bytecode::Module, vis_bytecode::fee::FeeTable)> {
    if bytes.len() as u64 > TRAN_CACHE_BYTES {
        return None;
    }
    let (mut m, fee) = vis_bytecode::load_verified_with_fee(bytes).ok()?;
    if let Some(expected) = nguon_hash {
        if m.source_hash != *expected {
            return None;
        }
    }
    m.version = vis_bytecode::VERSION;
    Some((m, fee))
}

/// **ST-396a (ADR-006 #114)** — nạp artifact từ cache và đối chiếu `m.source_hash` với băm
/// nguồn mong đợi. Lệch ⇒ trả `None` để biên dịch lại từ nguồn thật.
pub fn nap_co_phi_kiem(
    k: &[u8; 32],
    nguon_hash: &[u8; 32],
) -> Option<(vis_bytecode::Module, vis_bytecode::fee::FeeTable)> {
    let p = duong_dan(k)?;
    let bytes = doc_cache_co_tran(&p)?;
    nap_tu_bytes_kiem(&bytes, Some(nguon_hash))
}

/// **ST-290 (VD-273)** — ghi module + bảng phí thành artifact có trailer (cache cho đường VM
/// bật ngân sách mặc định). Vẫn chỉ ghi thứ qua được verifier.
pub fn luu_co_phi(
    k: &[u8; 32],
    m: &vis_bytecode::Module,
    fee: &vis_bytecode::fee::FeeTable,
) -> bool {
    if vis_bytecode::verify(m).is_err() {
        return false;
    }
    let mut bytes = vis_bytecode::encode_with_fee(m, fee);
    // **ST-1180 (VD-927 #3)**: đóng dấu trường `source_hash` bằng chính khoá closure — artifact
    // tráo từ slot cùng tệp chính nhưng phụ thuộc khác cũng bị đối chiếu trượt ở đường nạp.
    if bytes.len() < 38 {
        return false;
    }
    bytes[6..38].copy_from_slice(k);
    if bytes.len() as u64 > TRAN_CACHE_BYTES {
        return false;
    }
    let Some(p) = duong_dan(k) else {
        return false;
    };
    let Some(dir) = p.parent() else {
        return false;
    };
    if !dam_bao_thu_muc(dir) {
        return false;
    }
    let Ok(dir_c) = std::fs::canonicalize(dir) else {
        return false;
    };
    let Some(ten) = p.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let pc = dir_c.join(ten);
    // **ST-930/ST-1234**: đích tồn tại phải là file thường không-symlink; tệp mới luôn 0600;
    // kiểm lại dest ngay trước rename; tmp `create_new` retry 8 tên + sync + fsync cha.
    vis_core::host::fsio::ghi_tep_atomic_voi_quyen(&pc, &bytes, Some(0o600), true, true).is_ok()
}

/// Xoá toàn bộ cache; trả số tệp đã xoá.
pub fn xoa() -> usize {
    let Some(dir) = thu_muc() else {
        return 0;
    };
    if la_symlink(&dir) {
        return 0;
    }
    let Ok(dir_c) = std::fs::canonicalize(&dir) else {
        return 0;
    };
    let Ok(ds) = std::fs::read_dir(&dir_c) else {
        return 0;
    };
    let mut n = 0;
    for e in ds.flatten() {
        let p = e.path();
        let ten = e.file_name().to_string_lossy().into_owned();
        let la_tmp_moi = ten.starts_with('.') && ten.contains(".vbc.tmp-");
        if !(ten.ends_with(".vbc") || ten.ends_with(".vbc.tmp") || la_tmp_moi) {
            continue;
        }
        match std::fs::symlink_metadata(&p) {
            Ok(m) if !m.file_type().is_dir() => {}
            _ => continue,
        }
        if std::fs::remove_file(&p).is_ok() {
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::FileUnit;
    use std::path::PathBuf;

    fn hex(k: &[u8; 32]) -> String {
        let mut s = String::with_capacity(64);
        for b in k {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

    /// Đơn vị biên dịch **cố định** (2 tệp) — đầu vào của ca ghim khoá.
    fn don_vi() -> Vec<FileUnit> {
        vec![
            FileUnit {
                path: PathBuf::from("/tmp/vis/vis-module-a.vis"),
                rel: "a.vis".to_string(),
                text: "fn a() -> int:\n    1\n".to_string(),
                owner: "goc".to_string(),
            },
            FileUnit {
                path: PathBuf::from("/tmp/vis/vis-module-f.vis"),
                rel: "f.vis".to_string(),
                text: "use ./a\n\nprint(a())\n".to_string(),
                owner: "goc".to_string(),
            },
        ]
    }

    /// **ST-126 (VD-129)** — khoá cache của một đơn vị **cố định** bị **ghim** bằng hex.
    /// Ghim lại: **VD-241 §3/T6** + VD-241 Phase B (2026-11-19) — sửa compiler ⇒ PHIEN_BAN đổi (memory VD-129).
    /// Ghim lại lần nữa (2026-11-19, đợt coercion Option): compiler đổi `lift_opt`/`var`/gán lại/VM `Unwrap`
    /// ⇒ `PHIEN_BAN` đổi ⇒ khoá đổi (memory VD-129).
    /// Ghim lại lần nữa (2026-11-20, **ST-246/VD-244**): `vis_bytecode::VERSION` tăng `1 → 2` để đánh
    /// dấu ngữ nghĩa mới của ô `>= GLOBAL_SLOT_BASE` ⇒ khoá đổi là **có chủ ý**: cache v1 bị bỏ,
    /// source được biên dịch lại.
    /// Ghim lại lần nữa (2026-11-20, **ST-249/VD-129**, nợ #187): ST-248 đổi logic codegen (nâng
    /// `Some` ở đích field/index) nhưng `VERSION` vẫn 2 ⇒ `PHIEN_BAN` đổi để cache cũ tự vô hiệu.
    /// **ST-416c (VD-493, 2026-12-08)**: tái đặt mốc phát hành công khai đầu tiên về `v0.1.0`.
    /// **ST-443 (VD-526, 2026-12-09)**: `v0.2.0` — mốc thư viện thực dụng (rand/url/csv/regex/
    /// proc/time/crypto) ⇒ `PHIEN_BAN = 0.2.0+v020-2026-12-09`; cache 0.1.x phải tự vô hiệu.
    /// Ghim lại khoá mới `e8937de8...` (thay `1a6cfe79...` của v0.1.0).
    /// **ST-498 (VD-582, 2026-12-10)**: `PHIEN_BAN = 0.2.0+v020-2026-12-10` (sugar `$json:encode`
    /// + dispatch `Result`) ⇒ khoá đổi; cache `v020-2026-12-09` (`42f748a5...`) tự vô hiệu.
    ///
    /// **ST-510b (VD-594, 2026-12-10)**: bump phát hành `0.3.0` ⇒
    /// `PHIEN_BAN = 0.3.0+v030-2026-12-10`; cache `v020-2026-12-10` (`b2e6a309...`) tự vô hiệu.
    ///
    /// **ST-512a (VD-596, 2026-12-10)**: bump phát hành `0.4.0` ⇒
    /// `PHIEN_BAN = 0.4.0+v040-2026-12-10`; cache `v030-2026-12-10` (`3108c834...`) tự vô hiệu.
    ///
    /// **Sửa dyn-record-lit (2026-12-11)**: literal `{...}` có annot kiểu tên mang đúng
    /// id bản ghi có tên ⇒ `PHIEN_BAN` thêm hậu tố `dynlit-2026-12-11`; cache
    /// `v040-2026-12-10` (`afd2855c...`) tự vô hiệu.
    ///
    /// **Dynlit lát A (2026-12-11)**: hậu kiểm theo expect + nối expect qua with/try/ref/
    /// lambda + điền kiểu bind pattern ⇒ `PHIEN_BAN` thêm hậu tố `lata`; cache
    /// `dynlit-2026-12-11` (`72e9de95...`) tự vô hiệu.
    ///
    /// **Chuẩn hoá tên dispatch (2026-12-11)**: tên hàm impl cho enum/generic suy từ
    /// tên gốc ⇒ `PHIEN_BAN` thêm hậu tố `dispatch`; cache `lata` (`1d2d376d...`) tự vô hiệu.
    ///
    /// **Trait mặc định qua dyn (2026-12-11)**: wrapper impl tổng hợp từ thân mặc định
    /// ⇒ `PHIEN_BAN` thêm hậu tố `traitdefault`; cache `dispatch` (`952293e1...`) tự vô hiệu.
    ///
    /// **Dynlit VD-241 (2026-12-11)**: kiểu trường bản ghi ẩn danh theo kiểu tĩnh đã suy
    /// và wrapper cho kiểu nguyên thủy ⇒ `PHIEN_BAN` thêm hậu tố `vd241`; cache
    /// nhãn `traitdefault` (`3d80a7a7...`) tự vô hiệu.
    ///
    /// **Show nhất quán (2026-12-11)**: thân derives Show đổi dạng in có tên kiểu ⇒
    /// `PHIEN_BAN` thêm hậu tố `show`; cache `vd241` (`2286d2fd...`) tự vô hiệu.
    ///
    /// **B′ ghi ngược id (2026-12-11)**: bảng span→id đích từ tyck vào codegen/interp ⇒
    /// `PHIEN_BAN` thêm hậu tố `bprime`; cache `show` (`994719c1...`) tự vô hiệu.
    ///
    /// **int→float runtime #227 (2026-12-11)**: literal Float thật ở tầng hạ tại biên
    /// coerce_e ⇒ `PHIEN_BAN` thêm hậu tố `intfloat`; cache `bprime` (`2b33fa90...`) tự vô hiệu.
    #[test]
    fn st1018_khoa_cache_khong_trung_khi_dich_ranh_gioi() {
        let a = vec![
            FileUnit {
                path: PathBuf::from("/tmp/vis/a.vis"),
                rel: "a.vis".into(),
                text: "b\n".into(),
                owner: "goc".into(),
            },
            FileUnit {
                path: PathBuf::from("/tmp/vis/c.vis"),
                rel: "c.vis".into(),
                text: "d\n".into(),
                owner: "goc".into(),
            },
            FileUnit {
                path: PathBuf::from("/tmp/vis/m.vis"),
                rel: "m.vis".into(),
                text: "M\n".into(),
                owner: "goc".into(),
            },
        ];
        let b = vec![
            FileUnit {
                path: PathBuf::from("/tmp/vis/a.vis"),
                rel: "a.vis".into(),
                text: "b\n\nc.vis\nd\n".into(),
                owner: "goc".into(),
            },
            FileUnit {
                path: PathBuf::from("/tmp/vis/m.vis"),
                rel: "m.vis".into(),
                text: "M\n".into(),
                owner: "goc".into(),
            },
        ];
        let ka = khoa_multi(&a, vis_syntax::Mode::Script);
        let kb = khoa_multi(&b, vis_syntax::Mode::Script);
        assert_ne!(ka, kb, "ranh giới tệp khác nhau phải khác khoá");
        assert_eq!(
            ka,
            khoa_multi(&a, vis_syntax::Mode::Script),
            "cùng đơn vị ổn định"
        );
    }
    #[test]
    fn khoa_cache_ghim() {
        let k = hex(&khoa_multi(&don_vi(), vis_syntax::Mode::Script));
        // Cache bản 2.0.0-beta.1 và 2.0.0 GA cũ phải KHÔNG còn trùng.
        assert_ne!(
            k, "9f4ef49ed00dbb58cd963c9de9b03218784e3a5c301bfa177fa23f8a31cdf104",
            "v2.0.0-beta.1: cache sinh trước bump v0.1.0 không được tái dùng (ST-416c/VD-493)"
        );
        assert_ne!(
            k, "15c6a5dbc3814b677d2af5e0e17e381d7de0fb5d08d5cc5706e903fe121f0c35",
            "v2.0.0 GA: cache sinh trước bump v0.1.0 không được tái dùng (ST-416c/VD-493)"
        );
        assert_ne!(
            k, "e8937de85c2767073ca9842f878936f8106965af26483cacd206ca804b8726d4",
            "v0.1.1: cache sinh trước bump v0.2.0 không được tái dùng (ST-443/VD-526)"
        );
        assert_ne!(
            k, "42f748a5908ae8a16036916ed114acd5776b9de63cda0eabf22e29f2e61bd77c",
            "v0.2.0 (2026-12-09): cache sinh trước sugar $json:encode không được tái dùng (ST-498/VD-582)"
        );
        assert_ne!(
            k, "b2e6a309b076f9e45cf7de2f29102752231bc1d563b290979098a8dea468f634",
            "v0.2.0 (2026-12-10): cache sinh trước bump v0.3.0 không được tái dùng (ST-510b/VD-594)"
        );
        assert_ne!(
            k, "3108c834a09fd00c71da07b6949e6ce09980b3adfe518ed1b4b0030b86d770bd",
            "v0.3.0 (2026-12-10): cache sinh trước bump v0.4.0 không được tái dùng (ST-512a/VD-596)"
        );
        assert_ne!(
            k, "afd2855cc9e830eb82b069c420f4b63497a9c9f42e481cf199ca34e8d6a55332",
            "v0.4.0 (2026-12-10): cache sinh trước sửa dyn-record-lit không được tái dùng"
        );
        assert_ne!(
            k, "2b33fa90150db92ed2e3ac0483a7834c38b83ca186a9ac809f6317e449d71d26",
            "dynlit bprime (2026-12-11): cache sinh trước int→float runtime không được tái dùng"
        );
        assert!(
            PHIEN_BAN.starts_with("0.91.0+"),
            "PHIEN_BAN phải bắt đầu 0.91.0+"
        );
        assert_ne!(
            k, "72e9de95a87b5e8116301f3f6dcb7bb4dd18cc86bf4abc448ac306a69204c7e5",
            "dynlit (2026-12-11): cache sinh trước lát A không được tái dùng"
        );
        assert_ne!(
            k, "1d2d376d764d63b5e945bd03608e329f7ea2d26dc4c36e60a38103caaeefa1da",
            "dynlit lát A (2026-12-11): cache sinh trước chuẩn hoá tên dispatch không được tái dùng"
        );
        assert_ne!(
            k, "952293e1f479f92d0a93c2087ac278a63a68b82becdc2704853e2ea4b9f95337",
            "dynlit dispatch (2026-12-11): cache sinh trước lát trait mặc định không được tái dùng"
        );
        assert_ne!(
            k, "3d80a7a784badfdc87ce82319974c3308d553a9fb385923e99f50d5d2419d46e",
            "dynlit traitdefault (2026-12-11): cache sinh trước lát VD-241 không được tái dùng"
        );
        assert_ne!(
            k, "2286d2fdd4042444c0acc82cb5d658e52df47ddc6025a849296e7bebb90c7d8a",
            "dynlit vd241 (2026-12-11): cache sinh trước lát Show nhất quán không được tái dùng"
        );
        assert_ne!(
            k, "994719c14be4eac83f12ec1e5a0eee99a9577f1602bd3891b11422b3ae70a633",
            "dynlit show (2026-12-11): cache sinh trước B′ không được tái dùng"
        );
        assert!(
            PHIEN_BAN.contains("v091-2026-12-30-0.91-decimal-multipart-redirect-labels"),
            "cache phải mang nhãn v0.91.0 + decimal-multipart-redirect-labels"
        );
        assert_ne!(
            k, "861413e231bdb83086aacbaa061b70430f96028316b228329fe2f2a727ec1231",
            "v0.6.0 + Async v2 + Pha 7 ST-861: cache sinh trước bump v0.7.0 không được tái dùng"
        );
        assert_ne!(
            k, "4d908ee460fd154cccc162a079d9207c653251537fb2fd250d6503f0597a47c1",
            "v0.7.0: cache sinh trước bump v0.8.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-845/ADR-023, 2026-12-14)**: hậu tố `$async` trong `Func.name` đổi bytecode đã serialize ⇒ đổi khoá **có chủ ý** (VD-129) để cache cũ tự vô hiệu.
        assert_ne!(
            k, "8598aad600221002b900f8c1edd747c4f72f11a12eb36b078cabd994326e903f",
            "v0.5.1 + Async v2 ST-845: cache sinh trước bump v0.6.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-881/VD-911, 2026-12-15)**: bump `0.7.0` + nhãn `v070-2026-12-15-pubpkg-modulev2-ecosystemv2` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "e3498298caa69206dc8ef5a9f20dd278e76363c5649cdf3fe0e44154b3c50bb1",
            "ST-888: cache sinh trước hậu tố stdvalue không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-888, 2026-12-15)**: hậu tố `-st888stdvalue` (giá trị `std.*`) ⇒ đổi khoá **có chủ ý** (VD-129), ghim lại. **SỬA KÈM LÝ DO (ST-1018, 2026-12-16)**: thêm tiền tố độ dài `rel`/`text`/`owner` (chống trùng khoá khi dịch ranh giới tệp) ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "75e96d0df240915332478d46a612fe12fb0ed16d3b12cb50703ab6177bb0d935",
            "ST-1018: cache sinh trước tiền tố độ dài khoá không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1214, 2026-12-16)**: xoá `path.is_abs` + API Result/Option mới ⇒ nhãn `-st1214pathabs` đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "90f5aa1329929e1251449458e3d10768b8afb57e2615dd16e16b4b355aa52d33",
            "ST-1214: cache sinh trước xoá path.is_abs không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1277, 2026-12-18)**: bump `0.11.0` + nhãn `v011-2026-12-18-0.11-docs-en-cleanup` ⇒ đổi khoá **có chủ ý** (VD-129), ghim lại; khoá 0.9.0/0.10.0 vẫn phải khác.
        assert_ne!(
            k, "c54a53a44a54b323ab3c61427f08922ef922d20cbbc63270761009123e655cad",
            "v0.9.0: cache sinh trước bump v0.10.0 không được tái dùng"
        );
        assert_ne!(
            k, "57fee938511a26b8da45182b3052254bc8b11dc7790416b62eecfde9bd7d6ea1",
            "v0.10.0: cache sinh trước bump v0.11.0 không được tái dùng"
        );
        assert_ne!(
            k, "37b605fd8bcb3a2436c56018cde5d1ca32e9892221a5d010e9d20cca3441c509",
            "v0.11.0: cache sinh trước bump v0.12.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1361/VD-1000, 2026-12-19)**: bump `0.12.0` + nhãn `v012-2026-12-19-0.12-pathlike-docs-lsp-repl` ⇒ đổi khoá **có chủ ý** (VD-129), ghim lại; khoá 0.11.0 vẫn phải khác.
        assert_ne!(
            k, "e0303eda0e6b5fd38df15c259c7d3943f63c0159924b56795bd62025b100b47a",
            "v0.12.0: cache sinh trước bump v0.13.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1391/VD-1008, 2026-12-19)**: khoá 0.13.0 cũ vẫn phải khác sau khi bump `0.14.0` + nhãn `v014-2026-12-19-0.14-time-types-tz-dst-toml` (VD-1010, VD-129).
        assert_ne!(
            k, "52e4fdc7761e8d010e6b62d83b2911635faa0a1a8267617020118a95f8ca5375",
            "v0.13.0: cache sinh trước bump v0.14.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1416/VD-1014, 2026-12-19)**: bytecode `defer` đổi sang `$defer_push`/`$defer_pop` (runtime stack, gỡ trap) ⇒ nhãn thêm `-st1416defertrap`.
        assert_ne!(
            k, "60e2ec5ee7d7a9345e028ad2becca01a266a4642587027e72d04daeb50403541",
            "v0.14.0: cache sinh trước ST-1416 (defer trap) không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1417/VD-1016, 2026-12-19)**: `Error` thêm trường `kind`/`code` (constructor/literal 5 trường) ⇒ bytecode đổi; nhãn thêm `-st1417errorkind`.
        assert_ne!(
            k, "d12895f9b667564e2748225aec7b97fc7a2922c5d723ae6a264c5553062ad7c4",
            "ST-1416: cache sinh trước ST-1417 (Error kind/code) không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1444/VD-1040, 2026-12-20)**: bump `0.15.0` + nhãn `v015-2026-12-20-0.15-hardening-select-http-sync` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1480/VD-1056, 2026-12-25)**: bump `0.16.0` + nhãn `v016-2026-12-25-0.16-http-bytes-multipart-perf` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1484/VD-1058, 2026-12-25)**: bump `0.17.0` + nhãn `v017-2026-12-25-0.17-http-request-bytes` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1488/VD-1060, 2026-12-25)**: bump `0.18.0` + nhãn `v018-2026-12-25-0.18-http-get-resp-bytes-base64-lookup` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1492/VD-1062, 2026-12-25)**: bump `0.19.0` + nhãn `v019-2026-12-25-0.19-base64-url-bytes-hex-perf` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1495/VD-1064, 2026-12-25)**: bump `0.20.0` + nhãn `v020-2026-12-25-0.20-compress-deflate` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1498/VD-1066, 2026-12-25)**: bump `0.21.0` + nhãn
        // `v021-2026-12-25-0.21-compress-encode-level` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1501/VD-1068, 2026-12-25)**: bump `0.22.0` + nhãn `v022-2026-12-25-0.22-base64-url-str` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1504/VD-1070, 2026-12-25)**: bump `0.23.0` + nhãn
        // `v023-2026-12-25-0.23-bytes-split-replace` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1507/VD-1072, 2026-12-25)**: bump `0.24.0` + nhãn
        // `v024-2026-12-25-0.24-bytes-join-split-once` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1510/VD-1074, 2026-12-25)**: bump `0.25.0` + nhãn
        // `v025-2026-12-25-0.25-bytes-rsplit-replace-ends` ⇒ đổi khoá **có chủ ý** (VD-129). **SỬA KÈM LÝ DO (ST-1513/VD-1076, 2026-12-25)**: bump `0.26.0` + nhãn
        // `v026-2026-12-25-0.26-bytes-trim-start-end` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1516/VD-1078, 2026-12-25)**: bump `0.27.0` + nhãn
        // `v027-2026-12-25-0.27-bytes-find-count` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1519/VD-1080, 2026-12-25)**: bump `0.28.0` + nhãn
        // `v028-2026-12-25-0.28-bytes-trim-matches` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1522/VD-1082, 2026-12-25)**: bump `0.29.0` + nhãn
        // `v029-2026-12-25-0.29-bytes-trim-ascii` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1525/VD-1084, 2026-12-25)**: bump `0.30.0` + nhãn
        // `v030-2026-12-25-0.30-bytes-splitn-replace-n` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1528/VD-1086, 2026-12-25)**: bump `0.31.0` + nhãn
        // `v031-2026-12-25-0.31-bytes-ascii-case` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1531/VD-1088, 2026-12-25)**: bump `0.32.0` + nhãn
        // `v032-2026-12-25-0.32-bytes-ignore-case-ends` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1534/VD-1090, 2026-12-25)**: bump `0.33.0` + nhãn
        // `v033-2026-12-25-0.33-bytes-find-ignore-case` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1537/VD-1092, 2026-12-25)**: bump `0.34.0` + nhãn
        // `v034-2026-12-25-0.34-bytes-count-ignore-case` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1540/VD-1094, 2026-12-25)**: bump `0.35.0` + nhãn
        // `v035-2026-12-25-0.35-bytes-rsplitn` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1543/VD-1096, 2026-12-25)**: bump `0.36.0` + nhãn
        // `v036-2026-12-25-0.36-bytes-split-inclusive` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1546/VD-1098, 2026-12-25)**: bump `0.37.0` + nhãn
        // `v037-2026-12-25-0.37-bytes-split-terminator` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1549/VD-1100, 2026-12-25)**: bump `0.38.0` + nhãn
        // `v038-2026-12-25-0.38-bytes-is-ascii` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1552/VD-1102, 2026-12-25)**: bump `0.39.0` + nhãn
        // `v039-2026-12-25-0.39-bytes-is-ascii-class` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1555/VD-1104, 2026-12-26)**: bump `0.40.0` + nhãn
        // `v040-2026-12-26-0.40-bytes-is-empty-repeat-reverse` ⇒ đổi khoá **có chủ ý** (VD-129).
        // **SỬA KÈM LÝ DO (ST-1558/VD-1106, 2026-12-26)**: bump `0.41.0` + nhãn
        // `v041-2026-12-26-0.41-bytes-remove-strip-prefix-suffix` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "ed63243a256e4b4b492a00c0db9fd4b40e439df9d13d0fb6d3b4d7b6f31440d8",
            "v0.14.0: cache sinh trước bump v0.15.0 không được tái dùng"
        );
        assert_ne!(
            k, "6d44daec008f5a7fd0d05410b36670608e04116fd4e4788e38cfdb283848306b",
            "v0.15.0: cache sinh trước bump v0.16.0 không được tái dùng"
        );
        assert_ne!(
            k, "2a09768d561d6d01c887626fead04a8e1f685cd204f9e95450c8682e0a2209ee",
            "v0.16.0: cache sinh trước bump v0.17.0 không được tái dùng"
        );
        assert_ne!(
            k, "19c2e0293d02abe2eaa43687d123105dd3db958dff4db49a6398383b7a707612",
            "v0.17.0: cache sinh trước bump v0.18.0 không được tái dùng"
        );
        assert_ne!(
            k, "916870d50ca90ff41e6d56a68dee2bf664790e0622d44d417e225becb4b7d4f7",
            "v0.18.0: cache sinh trước bump v0.19.0 không được tái dùng"
        );
        assert_ne!(
            k, "1cd4a40a7471cf047185a6cb5ce43ea08f502bc3005806304236c37b494003bb",
            "v0.19.0: cache sinh trước bump v0.20.0 không được tái dùng"
        );
        assert_ne!(
            k, "02ce0aef074b040e80d11cc6e444817d6862e149cbd664d5596530ca5285db02",
            "v0.20.0: cache sinh trước bump v0.21.0 không được tái dùng"
        );
        assert_ne!(
            k, "b80358500ddaf9ede9c7e4e1c014ced6704a0b0dc19ebc5e3dbf04f943ecc189",
            "v0.21.0: cache sinh trước bump v0.22.0 không được tái dùng"
        );
        assert_ne!(
            k, "1b2d13c08779b472b93f141b281094a7c001d649f658cfdaa0e4efd04b8c354b",
            "v0.22.0: cache sinh trước bump v0.23.0 không được tái dùng"
        );
        assert_ne!(
            k, "c720663a5642d4b9154ebbf9a06c0572e393970d8f56845ffed924ffcc72913c",
            "v0.23.0: cache sinh trước bump v0.24.0 không được tái dùng"
        );
        assert_ne!(
            k, "e66dec802eebcf36d0efd121753fbc8c9b4a3d1ab226abccc53c8bc50ae16a16",
            "v0.24.0: cache sinh trước bump v0.25.0 không được tái dùng"
        );
        assert_ne!(
            k, "49bce95274c05b24311c5e36cc299f22bcf9745a157614e8d0f766f33a3a27b2",
            "v0.25.0: cache sinh trước bump v0.26.0 không được tái dùng"
        );
        assert_ne!(
            k, "05a9808f7b12409852b5aee53787d9a8a253470984e044315abe0704744138b8",
            "v0.26.0: cache sinh trước bump v0.27.0 không được tái dùng"
        );
        assert_ne!(
            k, "04ad1d2052c493afceecfb147c4dedc92b91b7dbe2cd3dcdff4654501833151b",
            "v0.27.0: cache sinh trước bump v0.28.0 không được tái dùng"
        );
        assert_ne!(
            k, "aaa3379c996acf91b0834685ff66926c165ef64f986a9d7ff0bce50f85889e42",
            "v0.28.0: cache sinh trước bump v0.29.0 không được tái dùng"
        );
        assert_ne!(
            k, "7f09474712bc6d1de9c5ad25e3824c10bf633e070648f99601c146bed662bc28",
            "v0.29.0: cache sinh trước bump v0.30.0 không được tái dùng"
        );
        assert_ne!(
            k, "d9cf668bae0f2661354d28e38acfbcfbed9870224b86f49bbe24de4371f0cb7c",
            "v0.30.0: cache sinh trước bump v0.31.0 không được tái dùng"
        );
        assert_ne!(
            k, "fbfff0bd1ca0f8e51abfabe488961bfd330519812a5e01db5afa1491244d952a",
            "v0.31.0: cache sinh trước bump v0.32.0 không được tái dùng"
        );
        assert_ne!(
            k, "d01e1e3c87d29cf87949916cd1bf496e39c2dec4a27b3c18351fdfdebc931274",
            "v0.32.0: cache sinh trước bump v0.33.0 không được tái dùng"
        );
        assert_ne!(
            k, "0ff89bd02074b3fcdfbd0f04b3f8cc046803f9ef969d0f747e9f1320b2e99d49",
            "v0.33.0: cache sinh trước bump v0.34.0 không được tái dùng"
        );
        assert_ne!(
            k, "8904bc366922562a1b64a79263ffeaff1dae8b5c758c3f96b87630d742f2a649",
            "v0.34.0: cache sinh trước bump v0.35.0 không được tái dùng"
        );
        assert_ne!(
            k, "330cfb9ae8d745ef79e06da732999d80191d9d8dd07dabc629695c3f6cdd5b9a",
            "v0.35.0: cache sinh trước bump v0.36.0 không được tái dùng"
        );
        assert_ne!(
            k, "27f0c1365b639827b443024e4956a7a54d1f115bb96748e6dd71309e1ded583f",
            "v0.36.0: cache sinh trước bump v0.37.0 không được tái dùng"
        );
        assert_ne!(
            k, "ad5eb1ce50f59bfd50c1ada8f2baa8b2a3bb7ab9204796a0b3925922d58c99d6",
            "v0.37.0: cache sinh trước bump v0.38.0 không được tái dùng"
        );
        assert_ne!(
            k, "00359975b86e40572bc6665b7d6b048101badce27dd76cabcb900da34a0ab25a",
            "v0.38.0: cache sinh trước bump v0.39.0 không được tái dùng"
        );
        assert_ne!(
            k, "5b02aec7a810743d6aaa898dfa3ea552c57ad9a57470b244c1676588bb1b03eb",
            "v0.39.0: cache sinh trước bump v0.40.0 không được tái dùng"
        );
        assert_ne!(
            k, "87a9a162edcc3b274cb494f9e399eddccd0fd9a6642537cb87346a0292e7a97c",
            "v0.40.0: cache sinh trước bump v0.41.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1561/VD-1108, 2026-12-26)**: bump `0.42.0` + nhãn
        // `v042-2026-12-26-0.42-bytes-chunks-windows` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "ab47d36e3e9cbe596c25cbe2e39ea93f7aad009494de922010aca5f1c78c763c",
            "v0.41.0: cache sinh trước bump v0.42.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1564/VD-1110, 2026-12-26)**: bump `0.43.0` + nhãn
        // `v043-2026-12-26-0.43-bytes-chunks-exact-rchunks` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "8a1640d9d989f3e659eed61085e8da9326a67f2a0d8d1c46daab9f0758f2e329",
            "v0.42.0: cache sinh trước bump v0.43.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1567/VD-1112, 2026-12-26)**: bump `0.44.0` + nhãn
        // `v044-2026-12-26-0.44-stream-pull-no-clone` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "ca32227ad34f799f76f2502443c76a153c8bdd2a93434e0f5dad41dcac1d3bbd",
            "v0.43.0: cache sinh trước bump v0.44.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1570/VD-1114, 2026-12-26)**: bump `0.45.0` + nhãn
        // `v045-2026-12-26-0.45-interpolation-buffer-fast-path` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "6fb8150bac3a73131ef6203587b628a355581ea00a8ff4f0ac22955f9e1c0759",
            "v0.44.0: cache sinh trước bump v0.45.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1573/VD-1116, 2026-12-26)**: bump `0.46.0` + nhãn
        // `v046-2026-12-26-0.46-zero-alloc-show-json` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "efe07e42c2f843db1dc8ed94bdf7f4c8bf2b04908133fd648d51bc4df8881448",
            "v0.45.0: cache sinh trước bump v0.46.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1576/VD-1118, 2026-12-26)**: bump `0.47.0` + nhãn
        // `v047-2026-12-26-0.47-fnv-env-map` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "d91e05f038b0c19271f18f50c3c29f263bd3de6db7654988068670e4f7b6ab94",
            "v0.46.0: cache sinh trước bump v0.47.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1579/VD-1120, 2026-12-26)**: bump `0.48.0` + nhãn
        // `v048-2026-12-26-0.48-budget-disabled-fast-path` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "f49cd8f4c7a7c7978d3caf2afcaa47f133ce2071c2ad64d5d101a961394dd85d",
            "v0.47.0: cache sinh trước bump v0.48.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1582/VD-1122, 2026-12-26)**: bump `0.49.0` + nhãn
        // `v049-2026-12-26-0.49-interpreter-hot-path-index-tick` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "6a82f96087a9d329f28c3acea3880ef2c27a0229df414f0e7325e4bc87713425",
            "v0.48.0: cache sinh trước bump v0.49.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1585/VD-1124, 2026-12-26)**: bump `0.50.0` + nhãn
        // `v050-2026-12-26-0.50-fnv-internal-interp-maps` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "f434f4ea5c5213f1b642cbb6835e971f601e78f5c1cc37d716823f2f12367756",
            "v0.49.0: cache sinh trước bump v0.50.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1588/VD-1126, 2026-12-26)**: bump `0.51.0` + nhãn
        // `v051-2026-12-26-0.51-assign-depth-fast-path` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "dfe0f82d874ceb7f2cac131ec695bc7d671c1fc50c0ae8fc1c359a9cdd3ac18d",
            "v0.50.0: cache sinh trước bump v0.51.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1591/VD-1128, 2026-12-26)**: bump `0.52.0` + nhãn
        // `v052-2026-12-26-0.52-int-binop-fast-path` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "21e24e6385d49a57723da9ec381676063ec73945e4e26fbf9ee11f8e50c747bf",
            "v0.51.0: cache sinh trước bump v0.52.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1594/VD-1130, 2026-12-26)**: bump `0.53.0` + nhãn
        // `v053-2026-12-26-0.53-assign-var-fast-path-inline` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "c45e21515379058499a257e588a21aeb9ea517ffc992a20db10c1c316dc95d42",
            "v0.52.0: cache sinh trước bump v0.53.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1597/VD-1132, 2026-12-26)**: bump `0.54.0` + nhãn
        // `v054-2026-12-26-0.54-assign-add-fast-path` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "372d01d423d8933885c4033abcd17aa62939541a9b41c4fae5b1a7112355af3a",
            "v0.53.0: cache sinh trước bump v0.54.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1600/VD-1134, 2026-12-26)**: bump `0.55.0` + nhãn
        // `v055-2026-12-26-0.55-budget-off-fast-charge` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "26b25f47b6fcbe8d77b9339a6617ccc57b811e52d032def6a80177f07dae812f",
            "v0.54.0: cache sinh trước bump v0.55.0 không được tái dùng"
        );
        // **SỬA KÈM LÝ DO (ST-1705/VD-1204, 2026-12-26)**: bump `0.90.0` + nhãn
        // `v090-2026-12-26-0.90-bytes-affix-case-fast-path` ⇒ đổi khoá **có chủ ý** (VD-129).
        assert_ne!(
            k, "6a9378942837e881b31dac0e3b89d30905f519266fa3da59a39441d8ae40d1cd",
            "v0.89.0: cache sinh trước bump v0.90.0 không được tái dùng"
        );
        assert_ne!(
            k, "c7922664bb195df80d9471d429b19ec9b2b38c32da5af4c3ecada07b294fbfdd",
            "v0.90.0: cache sinh trước bump v0.91.0 không được tái dùng"
        );
        // ST-1710/VD-1210 (2026-12-30): bump 0.91.0 + nhãn v091-... ⇒ đổi khoá có chủ ý (VD-129).
        assert_eq!(
            k, "539cdb957983ec156be14ff4f1acb1e70079b24704caa4471f4e476b5b874e9d",
            "khoá cache đã đổi — VD-129: đổi khoá là thay đổi **có chủ ý**, phải ghim lại kèm VD"
        );
        assert_eq!(vis_bytecode::fee::VERSION, 4);
        assert_eq!(vis_bytecode::fee::WEIGHT_TABLE_VERSION, 1);
        assert_eq!(vis_bytecode::INSTRUMENTED_VERSION, 3);
    }

    /// **ST-126 (VD-129) — phần khó**: **đổi bảng thẻ ⇒ đổi khoá cache**, nên bytecode cũ **không**
    /// bị dùng nhầm. Giả lập "bảng thẻ đổi" bằng **tham số** của [`khoa_multi_voi`] (không sửa code
    /// thật): đổi **tên** một thẻ, rồi thêm/đổi **số** thẻ.
    #[test]
    fn khoa_cache_doi_khi_bang_the_doi() {
        let files = don_vi();
        let goc = khoa_multi(&files, vis_syntax::Mode::Script);
        let bang_that = &vis_bytecode::format::TEN_THE;

        // (a) Khoá **thật** đúng bằng khoá tính với `bang_the_hash()` của bảng thật ⇒ bảng thẻ
        //     thật sự là đầu vào của `khoa_multi` (không phải nhánh chết).
        let bang_that_hash = vis_bytecode::format::bang_the_hash();
        assert_eq!(
            goc,
            khoa_multi_voi(&files, vis_syntax::Mode::Script, bang_that),
            "khoa_multi phải dùng đúng bảng thẻ thật"
        );
        assert_eq!(
            hex(&bang_that_hash),
            hex(&vis_bytecode::format::bang_the_hash_voi(bang_that))
        );

        // (b) Đổi **tên** một thẻ.
        let mut doi_ten: Vec<&str> = bang_that.to_vec();
        doi_ten[5] = "PopDoiTen";
        assert_ne!(
            hex(&vis_bytecode::format::bang_the_hash_voi(&doi_ten)),
            hex(&bang_that_hash),
            "đổi tên thẻ phải đổi hash bảng thẻ"
        );
        assert_ne!(
            hex(&khoa_multi_voi(&files, vis_syntax::Mode::Script, &doi_ten)),
            hex(&goc),
            "đổi tên thẻ phải đổi khoá cache (nếu không, bytecode cũ bị dùng nhầm)"
        );

        // (c) Thêm **một thẻ mới** ở cuối (lệnh mới).
        let mut them: Vec<&str> = bang_that.to_vec();
        them.push("TheMoi");
        assert_ne!(
            hex(&khoa_multi_voi(&files, vis_syntax::Mode::Script, &them)),
            hex(&goc),
            "thêm thẻ phải đổi khoá cache"
        );

        // (d) Đổi **số** thẻ (hoán vị hai tên) — cùng số phần tử, khác ánh xạ.
        let mut hoan_vi: Vec<&str> = bang_that.to_vec();
        hoan_vi.swap(5, 6);
        assert_ne!(
            hex(&khoa_multi_voi(&files, vis_syntax::Mode::Script, &hoan_vi)),
            hex(&goc),
            "đổi số thẻ phải đổi khoá cache"
        );

        // (e) Đường dẫn tệp cache khác nhau ⇒ tệp bytecode cũ **không** được tìm thấy cho bảng mới.
        assert_ne!(
            duong_dan(&khoa_multi_voi(&files, vis_syntax::Mode::Script, &them)),
            duong_dan(&goc),
            "hai bảng thẻ khác nhau phải trỏ hai tệp cache khác nhau"
        );

        // (f) Bảng thẻ **không** làm mất tính chất cũ: đổi nguồn / đổi chế độ vẫn đổi khoá.
        let mut khac = files.clone();
        khac[1].text.push('\n');
        assert_ne!(khoa_multi(&khac, vis_syntax::Mode::Script), goc);
        assert_ne!(khoa_multi(&files, vis_syntax::Mode::Command), goc);
    }

    /// **ST-246 (VD-244 §2)** — `VERSION` là đầu vào của khoá: artifact v1 **không** được tái dùng
    /// dưới ngữ nghĩa v2. Mô phỏng "khoá cũ" bằng [`khoa_multi_voi_version`] với `version = 1`
    /// (giá trị trước ST-246), không sửa code thật.
    #[test]
    fn khoa_cache_v1_khong_duoc_tai_dung_v2() {
        let files = don_vi();
        let the = &vis_bytecode::format::TEN_THE;

        // (a) Khoá thật đúng bằng khoá tính với `VERSION` hiện tại (= 2) ⇒ không phải nhánh chết.
        let that = khoa_multi(&files, vis_syntax::Mode::Script);
        assert_eq!(
            that,
            khoa_multi_voi_version(&files, vis_syntax::Mode::Script, the, vis_bytecode::VERSION),
            "khoa_multi phải dùng đúng VERSION hiện tại"
        );
        assert_eq!(vis_bytecode::VERSION, 2, "VERSION phải là 2 sau ST-246");

        // (b) Khoá v1 khác khoá v2 ⇒ tệp cache v1 không bao giờ được `nap()` tìm thấy.
        let cu = khoa_multi_voi_version(&files, vis_syntax::Mode::Script, the, 1);
        assert_ne!(hex(&cu), hex(&that), "đổi VERSION phải đổi khoá cache");
        assert_ne!(
            duong_dan(&cu),
            duong_dan(&that),
            "cache v1 và v2 phải trỏ hai tệp khác nhau"
        );

        // (c) Mọi phiên bản khác (0, 3, …) cũng khác — khoá khoá theo VERSION, không phải hằng số.
        for v in [0u16, 3, 99] {
            assert_ne!(
                hex(&khoa_multi_voi_version(
                    &files,
                    vis_syntax::Mode::Script,
                    the,
                    v
                )),
                hex(&that),
                "VERSION {v} không được trùng khoá hiện tại"
            );
        }
    }
    #[test]
    fn nap_tu_bytes_kiem_khop_va_lech_source_hash() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("vis-cacheunit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let main = dir.join("a.vis");
        let text = "fn main():\n    print(\"A\")\n".to_string();
        fs::write(&main, &text).unwrap();
        use crate::modules;
        let loaded = modules::load_full(main.to_str().unwrap(), false, true).expect("load");
        let chan: Vec<vis_syntax::Diagnostic> =
            loaded.diags.iter().map(|(_, d)| d.clone()).collect();
        let (m, fee) = vis_bytecode::compile_kiem_voi_bang_co_phi(
            &loaded.hir,
            &loaded.symbols,
            Some(&loaded.types),
            &text,
            &chan,
        )
        .expect("compile");
        // build a khoa
        let k = khoa_multi(&loaded.files, vis_syntax::Mode::Script);
        // save
        assert!(luu_co_phi(&k, &m, &fee));
        // read bytes
        let p = duong_dan(&k).unwrap();
        let bytes = fs::read(&p).unwrap();
        // **ST-1180**: trường source_hash trong cache đóng dấu bằng khoá closure, không phải
        // băm riêng tệp chính.
        let r_ok = nap_tu_bytes_kiem(&bytes, Some(&k));
        assert!(r_ok.is_some(), "khop khoa phai Some");
        let nguon = vis_bytecode::format::source_hash(&text);
        let r_bad_nguon = nap_tu_bytes_kiem(&bytes, Some(&nguon));
        assert!(
            r_bad_nguon.is_none(),
            "bam tep chinh khong con la nhan cache"
        );
        let mut wrong = k;
        wrong[0] ^= 1;
        let r_bad = nap_tu_bytes_kiem(&bytes, Some(&wrong));
        assert!(r_bad.is_none(), "lech khoa phai None");
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn nap_co_phi_kiem_thieu_tep_tra_none() {
        // khoa ngau nhien khong ton tai trong cache ⇒ None
        let k = [7u8; 32];
        let h = [9u8; 32];
        assert!(nap_co_phi_kiem(&k, &h).is_none());
    }
}
