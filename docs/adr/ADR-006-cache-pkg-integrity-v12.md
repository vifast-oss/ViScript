<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-006 — Cơ chế bảo đảm toàn vẹn bộ nhớ đệm VBC1 và quản trị gói cục bộ (`yanked`, `tree`, `verify`) cho nhánh phát hành `v1.2.0`

| Trường | Nội dung |
|---|---|
| **Mã quyết định** | ADR-006 |
| **Trạng thái** | **`ACCEPTED`** (được chấp thuận theo `VD-458`, Agent 0, ngày 2026-12-01) |
| **Phạm vi hiệu lực** | Track `v1.2.0` (Sóng 85), triển khai trên nhánh cách ly `track/v1.2` |
| **Căn cứ quyết định** | `VD-458`, `VD-457`, `VD-452`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1/§2, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3 |
| **Ràng buộc tương thích** | Tương thích cộng thêm (*additive-only*) trong toàn bộ dòng `1.x`; không bổ sung phụ thuộc Cargo mới; không sử dụng `unsafe`; không thay đổi `API-STD` (167), `API-CODES` (56), định dạng `VBC1` (`VERSION`/`MAGIC`/`SO_THE`), `PHIEN_BAN`, và `LOCK_PHIEN_BAN` (`= 2`) |

---

## Tóm tắt

Tài liệu này ghi nhận quyết định kỹ thuật cho Track `v1.2.0` nhằm xử lý hai thiếu hụt có liên quan đến tính toàn vẹn trong chuỗi nạp và quản trị gói cục bộ: (1) bộ nhớ đệm bytecode `VBC1` chưa được đối chiếu mã băm nguồn khi nạp lại (`#114`), làm phát sinh nguy cơ thực thi bytecode không tương ứng với mã nguồn hiện hành; và (2) cơ chế quản trị gói cục bộ chưa có siêu dữ liệu `yanked` cùng các lệnh chẩn đoán ngoại tuyến `vis pkg tree` và `vis pkg verify` (`#118`, pha 1). Quyết định được phê duyệt theo hướng bổ sung tối thiểu, bảo toàn tương thích ngược `1.x`, và không làm thay đổi định dạng hay bề mặt API đã công bố.

## Bối cảnh

### 1. Hiện trạng kỹ thuật quan sát được trong mã nguồn

Đối chiếu tại thời điểm lập quyết định cho thấy các khoảng trống sau:

| Hạng mục | Hiện trạng thực tế trong mã | Dẫn chứng (`tệp:dòng`) |
|---|---|---|
| **Bộ nhớ đệm VBC1 (`#114`)** | `vis_bytecode::codegen` gắn `m.source_hash = vis_bytecode::format::source_hash(&text)` vào mọi module `.vbc`. Tuy nhiên, `vis-loader::cache::nap_co_phi(k)` chỉ kiểm tra tính hợp lệ về cấu trúc (thông qua `load_verified_with_fee`) rồi hạ `m.version`, nhưng **chưa đối chiếu `m.source_hash`** với `source_hash(&text)` tại `run_cmd.rs:439`. Do đó, nếu tệp `<khoa>.vbc` bị thay thế bằng một `.vbc` hợp lệ khác, máy ảo có thể thực thi bytecode không đúng với nguồn. | `crates/vis-bytecode/src/codegen.rs:224,437`, `crates/vis-loader/src/cache.rs:164-170`, `crates/vis-cli/src/cli/run_cmd.rs:437-460`, `agent/SO-NO.md:202` |
| **Manifest `yanked` (`#118`)** | `vis-pkg` đã có chữ ký Ed25519 (`pkg_sig.rs`), registry HTTP (`registry_http.rs`) và đồ thị phụ thuộc `GoiKhoa.deps` (`ST-393c`), nhưng `Manifest` chưa đọc trường tùy chọn `"yanked": bool` và `Resolver` chưa loại trừ phiên bản bị yank khi giải phụ thuộc mới. | `crates/vis-pkg/src/pkg/manifest.rs:30-37,54-132`, `crates/vis-pkg/src/pkg/resolver.rs:76-80,154-193`, `agent/SO-NO.md:206` |
| **Chẩn đoán và kiểm toàn vẹn gói (`#118`)** | `vis pkg` hiện có `add`/`install`/`update`/`list`/`remove`/`gc`/`migrate`; chưa có `vis pkg tree [--json]` để khảo sát cây phụ thuộc `GoiKhoa.deps` ngoại tuyến, và chưa có `vis pkg verify` để kiểm toàn vẹn đối chiếu ba phía (`vis.lock` ↔ `.vis/store/<sha>` ↔ `.vis/pkg/<tên>/<ver>/...` + `tree_sha` + cấm symlink). | `crates/vis-pkg/src/pkg/lenh.rs:29-47,126-173`, `crates/vis-pkg/src/pkg/goi.rs:54-85`, `crates/vis-cli/src/main.rs:24` |

### 2. Vấn đề cần giải quyết

Hai vấn đề trên có bản chất khác nhau nhưng cùng liên quan đến tính đúng đắn của trạng thái cục bộ:

- Với bộ nhớ đệm VBC1, điều kiện "cấu trúc hợp lệ" là cần nhưng chưa đủ để xác nhận "đúng nguồn". Cần có ràng buộc đồng nhất giữa mã băm nguồn đầu vào và mã băm nguồn được nhúng trong module đã biên dịch.
- Với quản trị gói, sự thiếu vắng trạng thái `yanked` làm bộ giải phụ thuộc không có tín hiệu để ngăn chọn phiên bản không còn được khuyến nghị; đồng thời, sự thiếu vắng công cụ `tree`/`verify` làm giảm khả năng quan sát và kiểm chứng trạng thái cục bộ một cách tất định, ngoại tuyến.

### 3. Ràng buộc thiết kế

Giải pháp phải tuân thủ các ràng buộc đã được xác lập cho dòng `1.x`: additive-only, không thêm phụ thuộc Cargo, không dùng `unsafe`, không đổi `API-STD` (167), không đổi `API-CODES` (56), không đổi định dạng `VBC1` (`VERSION`/`MAGIC`/`SO_THE`), không đổi `PHIEN_BAN`, và không đổi `LOCK_PHIEN_BAN` (`= 2`).

## Quyết định

### Quyết định A — Đóng `#114`: đối chiếu `source_hash` khi nạp bộ nhớ đệm VBC1

1. Trong `crates/vis-loader/src/cache.rs`, bổ sung hàm công khai:
   - `pub fn nap_co_phi_kiem(k: &[u8; 32], nguon_hash: &[u8; 32]) -> Option<(vis_bytecode::Module, vis_bytecode::fee::FeeTable)>`
   - Hàm gọi `nap_co_phi(k)?`; sau đó kiểm tra `if m.source_hash != *nguon_hash { return None; }`.
   - Giữ nguyên chữ ký `nap_co_phi(k)` nhằm bảo đảm tương thích nguồn với mọi điểm gọi và bộ kiểm thử nội bộ hiện có.
2. Trong `crates/vis-cli/src/cli/run_cmd.rs:439`, thay lời gọi nạp bộ nhớ đệm bằng:
   - `cache::nap_co_phi_kiem(&khoa, &vis_bytecode::format::source_hash(&text))`
   - Khi phát hiện lệch `source_hash`, hệ thống xử lý như một *cache miss* sạch (không phát sinh lỗi phá vỡ hành vi người dùng), tự biên dịch lại từ nguồn thật và ghi đè bộ nhớ đệm hợp lệ thông qua `luu_co_phi`.
3. Quyết định này **không thay đổi** `PHIEN_BAN`, không thay đổi `khoa_multi`, và không thay đổi định dạng `VBC1`.

### Quyết định B — Hoàn thiện `#118` pha 1 cục bộ: `yanked` + `vis pkg tree` + `vis pkg verify`

#### B1. Siêu dữ liệu tùy chọn `"yanked": bool` trong `manifest.json`

- Mở rộng `Manifest` (`crates/vis-pkg/src/pkg/manifest.rs`) bằng trường `pub(crate) yanked: bool` (mặc định `false` khi khóa `"yanked"` vắng mặt), bảo đảm tương thích ngược 100% với mọi manifest/index `v1.0`/`v1.1`.
- Nếu khóa `"yanked"` có mặt nhưng không phải `Value::Bool`, quá trình đọc phải trả lỗi cấu hình rõ ràng: `"{nguon}: `yanked` phải là boolean"`.
- Trong `Resolver` (`crates/vis-pkg/src/pkg/resolver.rs`):
  - `Muc` lưu thêm trường `yanked: bool`.
  - Khi giải phụ thuộc mới (`vis pkg add` / `vis pkg update <tên>`), bộ giải bỏ qua mọi ứng viên có `yanked == true`, **ngoại trừ** trường hợp phiên bản đó nằm trong `self.uu_tien` (soft-pin từ `vis.lock` hiện có khi cập nhật gói khác), nhằm tránh phá vỡ khóa hiện hành khi một gói không liên quan bị yank.
  - `vis pkg install` thực hiện ngoại tuyến trực tiếp từ `vis.lock` + `.vis/store` (không đi qua `Resolver`), do đó các dự án đã khóa vào bản bị yank vẫn có thể cài đặt lại nguyên vẹn.
  - Hành vi áp dụng đồng nhất cho cả registry cục bộ lẫn registry HTTP (`registry_http.rs::viet_manifest` ghi nguyên `manifest` JSON cho cùng `Resolver`), và **không thay đổi** thông điệp ký `vispkg-sig1`.

#### B2. Lệnh ngoại tuyến `vis pkg tree [--json]`

- Đọc `vis.lock` cục bộ (không truy cập mạng), dựng bản đồ `tên → &GoiKhoa`.
- Chế độ văn bản mặc định: duyệt danh sách gốc (`khoa.roots` theo thứ tự byte, hoặc toàn bộ `khoa.goi` nếu lock cũ không có `roots`), in cây phụ thuộc tất định theo `GoiKhoa.deps` với ký hiệu `├── ` / `└── ` / `│   ` / `    `, đồng thời chống lặp/vòng bằng tập `da_tham` (in `(*)` nếu nút đã gặp trên nhánh tổ tiên).
- Chế độ `--json`: in JSON tất định có dạng `{"roots":[...],"packages":[{"name":"...","version":"...","deps":[["dep","req"],...]}]}` (sử dụng `crate::json_esc::esc`).

#### B3. Lệnh ngoại tuyến `vis pkg verify`

- Đọc `vis.lock` cục bộ (không truy cập mạng) và chạy `lock_con_thoa(&khoa)?`.
- Với mọi gói `g` trong `&khoa.goi`:
  - Kiểm tra mọi tệp `f` trong `&g.files`: (a) `.vis/store/<f.sha256>` tồn tại, là UTF-8 hợp lệ, và `bam(text) == f.sha256`; (b) `.vis/pkg/<g.name>/<g.version>/<f.path>` tồn tại, **không là symlink** (xác minh bằng `symlink_metadata`), là tệp thường, là UTF-8 hợp lệ, và `bam(text) == f.sha256`.
  - Tính lại `bam_cay(&cap)` và đối chiếu với `g.sha256` (`tree_sha`).
- Khi toàn vẹn: in `vis pkg verify: OK (<N> gói, <M> tệp)` và thoát với mã **`0`**.
- Khi phát hiện thiếu/hỏng/tráo byte/symlink: in thông báo lỗi dạng `vis pkg: ...` trên stderr và thoát với mã **`2`**.
- Cập nhật `dung()` (`lenh.rs:30`) và `usage()` (`crates/vis-cli/src/main.rs:24`) để liệt kê `tree [--json]` và `verify`.

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Đóng đúng lỗ hổng toàn vẹn ở điểm nạp**: `source_hash` đã được sinh và lưu trong module `.vbc`; việc đối chiếu tại thời điểm nạp cache tận dụng dữ liệu sẵn có, khôi phục ràng buộc "đúng nguồn" mà không cần thay đổi định dạng bytecode.
2. **Bảo toàn tương thích nguồn và hành vi**: giữ nguyên `nap_co_phi(k)` giúp không làm gãy caller/test hiện hữu; xử lý lệch hash theo hướng *cache miss* sạch tránh tạo lỗi thô cho người dùng khi bộ nhớ đệm bị hỏng hoặc không còn phù hợp.
3. **Tôn trọng trạng thái khóa hiện hành**: quy tắc ngoại lệ `self.uu_tien` cho bản đã bị yank khi cập nhật gói khác ngăn hiệu ứng phụ lan rộng, trong khi vẫn chặn việc chọn bản yank cho giải phụ thuộc mới.
4. **Tăng khả năng quan sát ngoại tuyến**: `tree` và `verify` cung cấp hai phép kiểm cơ bản (cấu trúc phụ thuộc và toàn vẹn vật lý/logic) mà không phụ thuộc mạng, phù hợp với mô hình cục bộ của `vis.lock` và `.vis/store`.
5. **Tuân thủ nghiêm ràng buộc `1.x`**: toàn bộ thay đổi là additive-only, không thêm phụ thuộc, không dùng `unsafe`, và không chạm các bề mặt/định dạng đã đóng băng.

### Phương án thay thế đã cân nhắc và lý do không chọn

| Phương án | Đánh giá | Lý do không chọn |
|---|---|---|
| Chỉ giữ kiểm tra cấu trúc bytecode như hiện trạng | Đơn giản nhưng không đủ | Không phát hiện được trường hợp `.vbc` hợp lệ nhưng thuộc nguồn khác; không giải quyết nguy cơ thực thi sai nguồn. |
| Thay đổi chữ ký/hành vi của `nap_co_phi(k)` | Đáp ứng mục tiêu kiểm tra hash | Làm giảm tương thích nguồn với caller/test nội bộ; không cần thiết khi có thể bổ sung hàm mới `nap_co_phi_kiem(...)`. |
| Báo lỗi cứng khi lệch `source_hash` | Rõ ràng về mặt chẩn đoán | Có nguy cơ phá vỡ trải nghiệm/hành vi người dùng trong tình huống cache lệch có thể tự phục hồi; quyết định chọn *cache miss* sạch và biên dịch lại. |
| Từ chối mọi bản bị yank kể cả khi đang nằm trong soft-pin/lock hiện hành | Mô hình đơn giản hơn | Có thể làm hỏng luồng cập nhật gói không liên quan hoặc làm gián đoạn cài đặt lại từ lock cũ; không phù hợp mục tiêu bảo toàn tính tái lập của trạng thái đã khóa. |
| Đưa `pkg install` qua `Resolver` để áp dụng cùng logic yank | Đồng nhất đường mã | Không phù hợp với đặc tính ngoại tuyến của `install` từ `vis.lock` + `.vis/store`; có thể phá khả năng cài lại dự án đã khóa. |
| Thêm phụ thuộc mới hoặc thay đổi định dạng VBC1/lock/API công bố | Có thể mở rộng tùy chọn triển khai | Vi phạm ràng buộc phát hành `1.x` additive-only của track `v1.2.0`; vượt phạm vi cần thiết để đóng `#114` và `#118` pha 1. |

## Hệ quả

### Hệ quả tích cực

- Tăng cường tính toàn vẹn của đường nạp bytecode: bộ nhớ đệm chỉ được chấp nhận khi vừa hợp lệ về cấu trúc vừa khớp mã băm nguồn.
- Giảm rủi ro thực thi sai lệch do tráo tệp `.vbc` hợp lệ nhưng không tương ứng nguồn.
- Cung cấp tín hiệu `yanked` trong manifest và cơ chế giải phụ thuộc có nhận thức về trạng thái này, đồng thời vẫn bảo toàn khả năng cài lại từ lock hiện hành.
- Bổ sung công cụ quan sát ngoại tuyến (`vis pkg tree [--json]`, `vis pkg verify`) giúp kiểm tra cấu trúc phụ thuộc và toàn vẹn vật lý/logic của gói cục bộ một cách tất định.
- Không làm phát sinh gánh nặng tương thích: không đổi API công bố, không đổi định dạng VBC1, không đổi `PHIEN_BAN`/`LOCK_PHIEN_BAN`, không thêm phụ thuộc Cargo, không dùng `unsafe`.

### Hệ quả và đánh đổi

- Khi cache lệch hash, hệ thống phải biên dịch lại từ nguồn, làm tăng chi phí tính toán tại lần chạy đó (đánh đổi chấp nhận được để bảo đảm đúng nguồn).
- `Resolver` có thêm nhánh logic cho `yanked` và `uu_tien`; cần kiểm thử cẩn thận để tránh hồi quy trong các luồng `add`/`update`/`install`.
- `vis pkg verify` đặt yêu cầu nghiêm ngặt hơn về trạng thái tệp cục bộ (tồn tại, UTF-8, hash khớp, không symlink, `tree_sha` khớp); các môi trường có tệp hỏng/tráo sẽ bị chẩn đoán lỗi (exit `2`) thay vì được chấp nhận ngầm.

### Điều kiện nghiệm thu và kiểm chứng

Việc triển khai trên `track/v1.2` (Sóng 85) được xem là đạt khi thỏa các điều kiện sau:

- Đáp ứng ràng buộc: **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **R8 = 39/40** (không thêm tệp `.rs` cấp 1 mới trong `tests/`).
- Có kiểm thử đơn vị và tích hợp CLI (`cache.rs`, `cli_it/cache_integrity_v12.rs`, `net_pkg_it/pkg_v12.rs`) bao phủ tối thiểu các tình huống:
  - Tráo một `.vbc` hợp lệ khác nguồn vào đúng `<khoa>.vbc` ⇒ `nap_co_phi_kiem` trả `None` và `vis run --vm` vẫn in đúng kết quả của nguồn thật.
  - `yanked: true` bị bỏ qua khi `pkg add`/`pkg update`, nhưng vẫn cài lại được qua `pkg install` từ lock cũ; không phá `pkg update <gói_khác>` khi phiên bản nằm trong soft-pin; giá trị `"yanked": "yes"` bị từ chối.
  - `vis pkg tree` và `vis pkg tree --json` cho kết quả tất định trên đồ thị `A→B→C` (và trên lock không có phụ thuộc).
  - `vis pkg verify` PASS sau `pkg add`/`pkg install`; FAIL (exit `2`) khi sửa 1 byte trong `.vis/pkg/...`, sửa 1 byte trong `.vis/store/...`, hoặc xóa 1 tệp đã cài.
- Cổng kiểm định xanh trên cả hai nền tảng: `ps` Linux (`./vis-dev gate --fast`, `vis-diff 100k lech=0`, `clippy --all-targets -D warnings`, `vis-dag-check`, `rules`) và **`psvn` Windows** (`./vis-dev gate --fast` exit `0`, restore `DIRTY=0`).

## Trạng thái

- **Trạng thái quyết định:** `ACCEPTED` (đã chấp thuận).
- **Thẩm quyền phê duyệt:** Agent 0.
- **Ngày phê duyệt:** 2026-12-01.
- **Mã quyết định liên quan:** `VD-458` (quyết định chấp thuận), trong bối cảnh các quyết định `VD-457`, `VD-452`, `VD-449`.
- **Phạm vi áp dụng:** Track `v1.2.0` (Sóng 85), nhánh cách ly `track/v1.2`.
- **Hệ quả vận hành:** quyết định có hiệu lực triển khai cho phạm vi nêu trên; mọi thay đổi phải giữ nguyên các ràng buộc tương thích `1.x` đã nêu.

## Tham chiếu

1. Quyết định và căn cứ nội bộ: `VD-458`, `VD-457`, `VD-452`, `VD-449`.
2. Tài liệu tương thích: [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1/§2.
3. Định hướng lộ trình: [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3.
4. Dẫn chứng mã nguồn:
   - `crates/vis-bytecode/src/codegen.rs:224,437`
   - `crates/vis-loader/src/cache.rs:164-170`
   - `crates/vis-cli/src/cli/run_cmd.rs:437-460`
   - `crates/vis-pkg/src/pkg/manifest.rs:30-37,54-132`
   - `crates/vis-pkg/src/pkg/resolver.rs:76-80,154-193`
   - `crates/vis-pkg/src/pkg/lenh.rs:29-47,126-173`
   - `crates/vis-pkg/src/pkg/goi.rs:54-85`
   - `crates/vis-cli/src/main.rs:24`
   - `agent/SO-NO.md:202`, `agent/SO-NO.md:206`
5. Định danh vấn đề trong tài liệu gốc: `#114`, `#118` (pha 1), `ST-393c`.
