<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-033 — Tầm nhìn `pub(pkg)` và cơ chế khóa cổng `entry` cho gói

## Tóm tắt

Tài liệu này ghi nhận quyết định thiết kế nhằm đơn giản hóa hệ thống tầm nhìn của ViScript và tăng cường tính đóng gói ở cấp gói. Cụ thể, ViScript từ phiên bản `v0.7.0` (định hướng không duy trì tương thích ngược) chỉ còn ba mức tầm nhìn là `private`, `pub(pkg)` và `pub`; mức `pub(test)` bị loại bỏ hoàn toàn. Đồng thời, cơ chế nhập mô-đun qua đường dẫn `use pkg/<alias>/<submod...>` được chuyển sang mô hình “khóa cổng `entry`” (Phương án A), theo đó chỉ các điểm tái xuất công khai được khai báo tường minh từ `entry` mới có thể được truy cập từ ngoài gói. Quyết định này được chấp thuận trong `VD-909` và được triển khai trong phạm vi `ST-880d`, ngay trước mốc Pre-Freeze `v0.7.0` (`ST-881..882`).

## Bối cảnh

Trước quyết định này, hệ tầm nhìn của ViScript có tầng trung gian `pub(test)` (được mô tả tại [`ADR-024`](ADR-024-grouped-use-and-pub-test.md) §4). Tuy nhiên, sau khi cơ chế khai báo gói (`vis.toml`) và khái niệm chủ sở hữu gói (`ChuSoHuu`) được thiết lập trong `ST-880` (nền tảng của [`ADR-026`](ADR-026-pkg-manifest-lock-visup-v2.md)), đồng thời các hàm kiểm thử `test fn` được viết trực tiếp trong tệp nguồn và có thể gọi các ký hiệu `private` trong cùng tệp (trong khi `vis test` tự quét cây dự án với ngữ cảnh gốc), tầng `pub(test)` không còn vai trò thiết yếu và làm tăng độ phức tạp của mô hình.

Bên cạnh đó, cơ chế phân giải `use pkg/<alias>/<submod...>` trước đây cho phép duyệt trực tiếp đường dẫn tệp trên đĩa trong gói, tạo ra kẽ hở đóng gói: một tệp nội bộ có thể chứa mục `pub` (nhằm phục vụ tái xuất tại `lib.vis` thông qua `pub from`) nhưng vẫn bị truy cập trực tiếp từ bên ngoài gói bằng đường dẫn sâu.

Việc rà soát thực trạng tại thời điểm `3c3191c` bao quát các thành phần liên quan: [`Visibility`](../../crates/vis-hir/src/symbols.rs), [`khai_bao.rs`](../../crates/vis-syntax/src/parse/khai_bao.rs), [`use_spec.rs`](../../crates/vis-syntax/src/use_spec.rs), [`nap.rs`](../../crates/vis-loader/src/modules/nap.rs), [`nap/goi.rs`](../../crates/vis-loader/src/modules/nap/goi.rs), [`duong_dan.rs`](../../crates/vis-loader/src/modules/duong_dan.rs), [`namespace.rs`](../../crates/vis-types/src/lower/namespace.rs), [`doc.rs`](../../crates/vis-cli/src/cli/doc.rs), `vis-fmt`, `vis-lsp` và `editors/vscode/syntaxes/viscript.tmLanguage.json`.

Phạm vi thay đổi tuân thủ các bất biến sau: không sử dụng `unsafe`; không bổ sung phụ thuộc Cargo mới; không thay đổi `VBC1 VERSION = 2` và `size_of::<Value>() == 32`; giữ nguyên `API-STD = 457/29`, `API-CODES = 59`, `R8 ≤ 40`, và R1-mềm ở mức **0 tệp > 1.000 dòng**.

## Quyết định

### 1. Chuẩn hóa hệ ba mức tầm nhìn và loại bỏ `pub(test)`

Từ `v0.7.0`, ViScript chỉ công nhận ba mức tầm nhìn sau:

| Cú pháp | Biến thể `Visibility` | Phạm vi khả kiến | Truy cập từ ngoài gói (`use pkg/...`) | Hiển thị trên `vis doc --public-only` |
|---|---|---|---|---|
| *(không chú thích)* | `Visibility::Private` | Chỉ trong tệp khai báo (bao gồm `test fn` / `bench fn` viết trong cùng tệp) | Bị cấm (`VS0301`) | Ẩn |
| `pub(pkg)` | `Visibility::Package` | Mọi tệp (`fn`, `cmd`, `test fn`, `bench fn`, `impl`) thuộc cùng gói (`ChuSoHuu`) | **Bị ẩn tuyệt đối** (`VS0301`) | **Ẩn** |
| `pub` | `Visibility::Public` | Mọi ngữ cảnh (bao gồm ngoài gói và mặt cắt công khai/facade) | Hợp lệ | Hiển thị |

Các quy tắc kỹ thuật kèm theo:

1. **Cú pháp tại bộ phân tích cú pháp (`crates/vis-syntax/src/parse/khai_bao.rs`)**:
   - Đổi `pub_test_opt` thành `pub_pkg_opt`: sau từ khóa `pub`, nếu gặp `(` thì chỉ chấp nhận định danh theo ngữ cảnh `pkg` và dấu `)` tương ứng (giữ nguyên **40 `KEYWORDS`**, không thêm từ khóa cứng mới).
   - Mọi nội dung khác trong `pub(...)`, bao gồm `pub(test)`, bị từ chối ngay tại pha phân tích cú pháp bằng mã **`VS0201`** với thông điệp: `"chỉ hỗ trợ \`pub\` hoặc \`pub(pkg)\` — \`pub(test)\` đã bỏ ở v0.7.0, dùng \`test fn\` cùng tệp hoặc \`pub(pkg)\`"`.

2. **Loại bỏ hoàn toàn nhánh ngữ nghĩa dành cho `pub(test)`**:
   - Đổi enum [`Visibility`](../../crates/vis-hir/src/symbols.rs) thành `Private | Package | Public` (loại bỏ `TestOnly`).
   - Loại bỏ `cho_pub_test` khỏi `LowerOptions`, loại bỏ `test_only_duoc_thay`, `trait_bi_an`, `test_only` trên `TraitSig` và `DinhNghiaNgoai`, đồng thời loại bỏ các bộ lọc `trong_test_fn` / `items_test` / `ns_goi_y_test` khỏi `vis-lsp`.

3. **Bảo toàn hành vi `[dev-dependencies]` (điểm cần kiểm soát bắt buộc)**:
   - Tại [`nap.rs`](../../crates/vis-loader/src/modules/nap.rs), cờ `cho_pub_test` trước đây vừa điều khiển `pub(test)`, vừa cấp phép nhìn thấy `[dev-dependencies]` trong `vis test` (`--test-entry`) hoặc trong tệp chứa `test fn` (`let cho_dev = self.cho_pub_test || file_co_test;`).
   - Do đó, bắt buộc đổi tên cờ này trong `vis-loader` và CLI từ `cho_pub_test` thành **`cho_dev_deps`** nhằm giữ nguyên 100% hành vi của `[dev-dependencies]` (mở trong `vis test` và tệp có `test fn`, chặn `VS0301` ở mã sản phẩm).

### 2. Quy tắc áp dụng `pub(pkg)`, biên không gian làm việc và mặt cắt tái xuất

1. **Phạm vi áp dụng**: `pub(pkg)` được áp dụng đồng nhất cho mọi khai báo cấp tệp, gồm `fn`, `async fn`, `cmd`, `const`, `type` (record/alias/newtype), `enum`, `trait`, và các khai báo nhập `use` / `from ... use`.

2. **Điều kiện khả kiến của `Visibility::Package`**:
   - Với `from_pkg`, một mục `Visibility::Package` ở mô-đun đích chỉ khả kiến khi và chỉ khi:
     `same_pkg = !from_pkg && (importer_owner == target_owner)`
     trong đó `owner` được xác định bởi [`ChuSoHuu`](../../crates/vis-loader/src/modules/nap/goi.rs) (`Goc`, `ThanhVien(String)`, `Goi(String, String)`).
   - **Dự án không có `vis.toml` (tập lệnh rời)**: các tệp cùng gốc dự án có cùng `ChuSoHuu::Goc`, do đó có thể sử dụng `pub(pkg)` với nhau bình thường và vẫn bị ẩn khỏi `vis doc --public-only`.
   - **Truy cập xuyên biên gói** (`use pkg/...`, hoặc giữa các thành viên workspace khác nhau): kể cả khi bên ngoài chạy `vis test` hoặc `vis bench`, việc truy cập vào mục `pub(pkg)` của gói khác phải bị từ chối bằng **`VS0301`** với thông điệp: `"mục \`<tên>\` là \`pub(pkg)\` — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói"`.

3. **Siết biên `use ../` đối với thành viên workspace (`crates/vis-loader/src/modules/nap/goi.rs`)**:
   - Với `ChuSoHuu::ThanhVien(ten)`, thư mục gốc biên hợp lệ cho `use ../` là chính thư mục gốc của thành viên đó (`self.goc_khoa.join(&tv.path)`), không phải `goc_du_an` chung của monorepo.
   - Mọi nỗ lực dùng `use ../other_member/...` để đi tắt qua hệ thống tệp sang thành viên workspace khác (nhằm né kiểm soát `vis.toml`) phải bị chặn bằng **`VS0701`**. Thành viên cần sử dụng thành viên khác bắt buộc phải khai báo phụ thuộc trong `vis.toml` và nhập thông qua `use pkg/...`.

4. **Quy tắc mặt cắt công khai và nội bộ gói (`pub` / `pub(pkg)`)**:
   - Thay `UseBinding.is_pub: bool` trong [`use_spec.rs`](../../crates/vis-syntax/src/use_spec.rs) bằng **`vis: Visibility`** (`Private | Package | Public`), lưu tường minh tầm nhìn cho từng binding thuộc `use` / `from ... use`.
   - **`pub from <mod> use <item>`**: chỉ được phép tái xuất mục có `Visibility::Public`. Việc tái xuất mục `Private` hoặc `Package` phải bị từ chối bằng **`VS0301`** (ngăn chặn việc vô tình nâng mục nội bộ thành API công khai).
   - **`pub(pkg) from <mod> use <item>`**: cho phép tái xuất mục `Public` hoặc `Package` từ mô-đun cùng gói (`importer_owner == target_owner`); chặn `Private` và chặn mục của gói khác không `Public` bằng `VS0301`. Bản tái xuất mang tầm nhìn `Visibility::Package` (chỉ khả kiến trong cùng gói).
   - **`pub use <mod> [as alias]`**: tạo không gian tên con công khai (`Public`). Khi truy cập qua không gian tên con này từ ngoài gói (`from_pkg`), chỉ các mục `Visibility::Public` được lộ ra.
   - **`pub(pkg) use <mod> [as alias]`**: tạo không gian tên con nội bộ gói (`Package`) nhằm gom các mô-đun tiện ích nội bộ; mọi truy cập từ ngoài gói vào không gian tên này phải bị từ chối bằng **`VS0301`**.

### 3. Phương án A: khóa cổng `entry` cho `use pkg/<alias>/<submod...>`

Nhằm loại bỏ kẽ hở “tệp nội bộ có mục `pub` vẫn bị nhập sâu trực tiếp từ ngoài gói”, cơ chế phân giải tại [`nap/goi.rs`](../../crates/vis-loader/src/modules/nap/goi.rs) được quy định như sau:

1. **`use pkg/<alias>` (không có đoạn con)**: phân giải trực tiếp tới `goi.entry` (mặc định `src/lib.vis`).
2. **`use pkg/<alias>/<s1>[/<s2>...]` (có một hoặc nhiều đoạn con)**:
   - Không còn dùng `chon_tep_pkg` để quét trực tiếp đường dẫn tệp tùy ý trên đĩa trong gói.
   - Bắt đầu từ tệp `cur = root.join(&goi.entry)` (chủ sở hữu `cur_owner = Goi(name, ver)`), với mỗi đoạn `s_k` theo thứ tự:
     - Phân tích cú pháp (hoặc đọc bộ nhớ đệm CST) `use_spec` của `cur`, tìm binding `UseMode::Namespace` có `vis == Visibility::Public` và `local_name() == s_k` (bỏ qua `use` thường và `pub(pkg) use`, nhưng hỗ trợ bí danh như `pub use ./impl/router as router`).
     - Nếu không tìm thấy binding công khai khớp `s_k`, trả về **`VS0301`** (`NAME_CODES[0]`) với thông điệp: `"module \`<s1/...>\` là nội bộ của gói \`<alias>\` — chỉ nhập qua cổng công khai \`entry\` hoặc khai \`pub use\` ở entry"`.
     - Giải đích của binding theo `cur_owner` và `tu_dir = cur.parent()`:
       - Nếu đích là `DichUse::Mod(next_path, next_rel)`: kiểm tra an toàn để bảo đảm `next_path` không thoát khỏi biên `root`; nếu còn đoạn `s_{k+1}` thì đặt `cur = next_path` và lặp tiếp (chặn chu trình với ngưỡng tối đa 16 bước, trả `VS0702`); nếu là đoạn cuối thì trả `(next_path, next_rel)`.
       - Nếu đích là `DichUse::Std(m)`: nếu là đoạn cuối thì trả `DichUse::Std(m)`; nếu còn đoạn tiếp theo thì trả `VS0301`.
3. **Bảo đảm tính đóng gói**: mọi truy cập vào `entry` hoặc vào mô-đun con đã đi qua cổng `pub use` công khai đều mang `from_pkg == true`, do đó mọi mục `Private` và `Package` bên trong đều bị chặn tuyệt đối (`VS0301`). Các tệp nội bộ không được `pub use` từ `entry` không thể bị nhập trực tiếp từ ngoài gói dưới bất kỳ đường dẫn nào.

### 4. Đồng bộ công cụ và tài liệu

1. **`vis-fmt` (`crates/vis-fmt/`)**:
   - Chuẩn hóa mặc định `pub ( pkg )` thành `pub(pkg)`; loại bỏ quy tắc chuẩn hóa đặc thù cho `pub(test)`.
   - `--normalize-use` hỗ trợ gom/sắp xếp/khử trùng cho cả `pub(pkg) use` và `pub(pkg) from` tương tự `pub use`/`pub from` (giữ ranh giới từng nhóm visibility, không gộp lẫn `use` thường với `pub use` hay `pub(pkg) use`).
   - `--normalize-space` thu gọn `pub(pkg)`.

2. **`vis-lsp` (`crates/vis-lsp/`)**:
   - Loại bỏ phân nhánh theo thân `test fn`/`bench fn` (`trong_test_fn`, `items_test`, `ns_goi_y_test`); sử dụng thống nhất ranh giới **cùng gói so với ngoài gói** (`ChuSoHuu`): nhận diện `pub(pkg)` khi cùng gói qua `./`/`../` và ẩn hoàn toàn khi truy cập xuyên `pkg/` hoặc qua chuỗi `pub use` từ ngoài gói.
   - Semantic tokens: tô màu `pkg` trong `pub(pkg)` là keyword, đồng thời giữ loại token của tên hàm/kiểu sau `pub(pkg)` đúng với bản chất (`function`/`struct`...).

3. **`vis doc --public-only` (`crates/vis-cli/src/cli/doc.rs`)**:
   - Sửa điều kiện nhận diện mục công khai để chỉ chấp nhận `pub ` / `cmd ` / `extern ` công khai (hoặc token modifier mức `Public`), ẩn hoàn toàn `pub(pkg)` kể cả khi người dùng viết dạng có khoảng trắng `pub (pkg)` trước khi format, và ẩn toàn bộ `pub(pkg) use` / `pub(pkg) from`.

4. **Tích hợp VS Code và kiểm tra tự động**:
   - [`editors/vscode/syntaxes/viscript.tmLanguage.json`](../../editors/vscode/syntaxes/viscript.tmLanguage.json): cập nhật pattern từ `pub(test)` sang `pub(pkg)`.
   - [`bin/vis-vscode-check`](../../bin/vis-vscode-check): kiểm tra sự hiện diện của pattern `pub(pkg)` và bảo đảm không còn sót `pub(test)` trong grammar.

5. **Tài liệu hiện hành**:
   - Cập nhật đồng bộ [`docs/SPEC.md`](../SPEC.md), [`docs/cli.md`](../vi/cli.md) (và các bản dịch `en`/`ja`/`zh`/`ko` nếu có nhắc `pub(test)`), [`ADR-032`](ADR-032-assert-bench-time-ns.md) (ghi chú `bench fn` nhìn thấy `pub(pkg)` cục bộ thay cho `pub(test)`), [`README.md`](../../README.en.md) và hướng dẫn web 5 ngữ nếu có đề cập; ghi chú rõ thay đổi phá vỡ tương thích *"bỏ `pub(test)`, thay bằng `pub(pkg)` + khóa cổng `entry`"* vào `CHANGELOG.md` `v0.7.0` khi mở `ST-881`.

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Tính tối giản và nhất quán của mô hình tầm nhìn**: sau khi đã có `vis.toml` + `ChuSoHuu` và cơ chế `test fn` cùng tệp có thể gọi `private`, `pub(test)` trở thành tầng trung gian dư thừa. Việc quy về ba mức `private`/`pub(pkg)`/`pub` giúp mô hình dễ suy luận hơn, đồng thời tương thích về mặt khái niệm với cách tiếp cận của các ngôn ngữ như Rust/Swift/Kotlin (theo định hướng nêu trong tài liệu gốc).
2. **Đóng gói thực chất ở cấp gói**: `pub(pkg)` cung cấp cơ chế chia sẻ nội bộ gói có chủ đích, trong khi vẫn ngăn rò rỉ API ra ngoài gói và khỏi tài liệu công khai.
3. **Ngăn chặn nhập sâu trái phép**: cơ chế khóa cổng `entry` bảo đảm chỉ các mô-đun được tái xuất công khai một cách tường minh từ `entry` mới cấu thành bề mặt API của gói; các tệp nội bộ không thể bị truy cập bằng đường dẫn vật lý tùy ý.
4. **Giảm rủi ro hồi quy vận hành**: việc đổi tên `cho_pub_test` thành `cho_dev_deps` tách bạch hai mối quan tâm từng bị gộp chung (tầm nhìn kiểm thử và quyền nhìn thấy `[dev-dependencies]`), qua đó bảo toàn hành vi phụ thuộc phát triển hiện hữu.

### Phương án thay thế đã xem xét/loại bỏ

1. **Giữ nguyên `pub(test)` như một mức tầm nhìn riêng**: bị loại bỏ vì tạo trùng lặp ngữ nghĩa với khả năng kiểm thử cùng tệp và với biên gói đã được mô hình hóa bởi `ChuSoHuu`; đồng thời làm tăng nhánh xử lý trong parser, HIR, loader, LSP và tài liệu.
2. **Tiếp tục cho phép phân giải `use pkg/<alias>/<submod...>` bằng cách quét trực tiếp đường dẫn tệp trên đĩa (`chon_tep_pkg`)**: bị loại bỏ vì không bảo đảm biên API công khai của gói, cho phép truy cập sâu vào tệp nội bộ chỉ vì tệp đó có mục `pub` phục vụ tái xuất nội bộ.
3. **Nới lỏng `pub from` để tái xuất cả mục `pub(pkg)` ra ngoài như API công khai**: bị loại bỏ vì phá vỡ tính đóng gói; quyết định hiện hành yêu cầu `pub from` chỉ tái xuất mục `Public`.

## Hệ quả

### Tác động tích cực

- Mô hình tầm nhìn trở nên rõ ràng, dễ kiểm chứng và dễ truyền đạt trong tài liệu người dùng.
- Bề mặt API của gói được kiểm soát tập trung tại `entry`, giảm nguy cơ lộ chi tiết hiện thực nội bộ.
- Quy tắc tái xuất (`pub from` / `pub(pkg) from` / `pub use` / `pub(pkg) use`) nhất quán với biên gói và có thể kiểm tra tĩnh bằng mã lỗi hiện hữu (`VS0301`, `VS0701`, `VS0702`).

### Tác động và rủi ro

- **Thay đổi phá vỡ tương thích**: mọi mã nguồn sử dụng `pub(test)` sẽ bị từ chối tại pha phân tích cú pháp (`VS0201`) và phải chuyển sang `test fn` cùng tệp hoặc `pub(pkg)` tùy mục đích.
- **Thay đổi hành vi nhập gói**: các đường dẫn nhập sâu trước đây có thể chạy được nhưng không được công khai qua `entry` sẽ bị chặn (`VS0301`).
- **Chi phí cập nhật công cụ**: cần đồng bộ parser, HIR/symbols, loader, type lowering, CLI docs, formatter, LSP, grammar VS Code và tài liệu đa ngữ.

### Điều kiện nghiệm thu kỹ thuật (cho `ST-880d`)

1. **Độ bao phủ của `pub(pkg)`**: áp dụng đúng cho `fn`, `async fn`, `cmd`, `const`, `type` (record/alias/newtype), `enum`, `trait`; dùng được giữa các tệp sản phẩm, `test fn`, `bench fn` trong cùng gói (cả dự án có `vis.toml` và thư mục script rời không có `vis.toml`), bảo đảm parity interp≡VM.
2. **Chặn rò rỉ xuyên biên gói**: truy cập `pub(pkg)` qua `use pkg/<alias>`, `from pkg/<alias> use`, hoặc giữa hai thành viên workspace khác nhau (kể cả trong `vis test` và `vis bench`) phải trả `VS0301`; thành viên workspace dùng `use ../other_member/...` để thoát biên thành viên phải trả `VS0701`.
3. **Từ chối `pub(test)`**: bộ phân tích cú pháp phát sinh `VS0201` với thông điệp hướng dẫn thay thế rõ ràng.
4. **Tính đúng của facade**: `pub from ./m use x` bị từ chối (`VS0301`) khi `x` là `pub(pkg)` hoặc `Private`; `pub(pkg) from ./m use x` và `pub(pkg) use ./m` hoạt động trong cùng gói và bị `VS0301` khi truy cập từ ngoài gói.
5. **Khóa cổng `entry` (Phương án A)**: với gói `web` có `entry = "src/lib.vis"` chứa `pub use ./impl/router as router` (trong `router.vis` có `pub use ./sub/trie as trie` và `pub(pkg) fn noi_bo()`) cùng tệp nội bộ `src/util.vis` có `pub fn bi_an()` và dòng `pub(pkg) use ./util` ở `entry`:
   - `use pkg/web`, `use pkg/web/router`, `use pkg/web/router/trie` phải phân giải thành công, parity interp≡VM.
   - `use pkg/web/impl/router`, `use pkg/web/util`, `from pkg/web/util use bi_an`, `web.util.bi_an()` phải bị chặn bằng `VS0301` (chặn cả deep-import lẫn `pub(pkg) use`).
   - `router.noi_bo()` từ ngoài gói phải bị chặn bằng `VS0301`.
6. **Không phá `[dev-dependencies]`**: `vis test` và `test fn` vẫn sử dụng được `[dev-dependencies]` bình thường; mã sản phẩm vẫn bị `VS0301`.
7. **Đồng bộ công cụ và hồi quy**: `vis doc --public-only` ẩn `pub(pkg)` và `pub(pkg) use/from` (kể cả dạng `pub (pkg)`); `vis fmt` + `--normalize-use` idempotent; `vis lsp` (completion/goto/references/semantic tokens) hoạt động đúng; `bin/vis-vscode-check` PASS; các bộ kiểm thử hiện hữu liên quan (`st869_pub_test`, `st872_nhat_quan`, `st872b_module_v21`, `fmt_it`, `lsp_it`) được chuyển đổi sang mô hình `pub(pkg)`.

## Trạng thái

**ACCEPTED** — đã được chốt bởi **`VD-909`** (Agent 0 & Chủ dự án, 2026-12-15).

Quyết định này thay thế phần `pub(test)` của [`ADR-024`](ADR-024-grouped-use-and-pub-test.md) §4 và nâng cấp cơ chế khóa cổng `entry` trên nền [`ADR-026`](ADR-026-pkg-manifest-lock-visup-v2.md) (`ST-880`). Phạm vi triển khai thuộc **`ST-880d`**, thực hiện ngay trước Pre-Freeze **`v0.7.0`** (`ST-881..882`).

## Tham chiếu

- [ADR-024 — Nhập nhóm và `pub(test)`](ADR-024-grouped-use-and-pub-test.md)
- [ADR-026 — Manifest/lock gói và `vis up` v2](ADR-026-pkg-manifest-lock-visup-v2.md)
- [ADR-032 — `assert`/`bench`/`time_ns`](ADR-032-assert-bench-time-ns.md)
- [SPEC](../SPEC.md)
- [CLI](../vi/cli.md)
- [README](../../README.en.md)
- Mã nguồn và công cụ liên quan: [`crates/vis-hir/src/symbols.rs`](../../crates/vis-hir/src/symbols.rs), [`crates/vis-syntax/src/parse/khai_bao.rs`](../../crates/vis-syntax/src/parse/khai_bao.rs), [`crates/vis-syntax/src/use_spec.rs`](../../crates/vis-syntax/src/use_spec.rs), [`crates/vis-loader/src/modules/nap.rs`](../../crates/vis-loader/src/modules/nap.rs), [`crates/vis-loader/src/modules/nap/goi.rs`](../../crates/vis-loader/src/modules/nap/goi.rs), [`crates/vis-loader/src/modules/duong_dan.rs`](../../crates/vis-loader/src/modules/duong_dan.rs), [`crates/vis-types/src/lower/namespace.rs`](../../crates/vis-types/src/lower/namespace.rs), [`crates/vis-cli/src/cli/doc.rs`](../../crates/vis-cli/src/cli/doc.rs), [`editors/vscode/syntaxes/viscript.tmLanguage.json`](../../editors/vscode/syntaxes/viscript.tmLanguage.json), [`bin/vis-vscode-check`](../../bin/vis-vscode-check)
