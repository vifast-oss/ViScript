<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-006 — Toàn vẹn Cache VBC1 (`#114`) & Quản trị Gói Cục bộ `yanked`/`tree`/`verify` (`#118` pha 1) cho `v1.2.0`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-458`, Agent 0, 2026-12-01)** — hiệu lực triển khai cho **Track `v1.2.0` (Sóng 85)** trên nhánh cách ly **`track/v1.2`**. |
| **Căn cứ** | `VD-458`, `VD-457`, `VD-452`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1/§2, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3 |
| **Phạm vi SemVer** | **100% `1.x` Additive-Only** — **0 phụ thuộc Cargo mới**, **0 `unsafe`**, 0 đổi `API-STD` (167), 0 đổi `API-CODES` (56), 0 đổi `VBC1` (`VERSION`/`MAGIC`/`SO_THE`), 0 đổi `PHIEN_BAN`, 0 đổi `LOCK_PHIEN_BAN` (`= 2`). |

---

## 1. Đối chiếu Hiện trạng Mã nguồn Thật

| Hạng mục | Hiện trạng thực tế trong mã | Dẫn chứng `tệp:dòng` |
|---|---|---|
| **Cache VBC1 (`#114`)** | `vis_bytecode::codegen` gắn `m.source_hash = vis_bytecode::format::source_hash(&text)` vào mọi module `.vbc`. Tuy nhiên `vis-loader::cache::nap_co_phi(k)` chỉ kiểm cấu trúc (`load_verified_with_fee`) rồi hạ `m.version`, **chưa đối chiếu `m.source_hash`** với `source_hash(&text)` tại `run_cmd.rs:439` ⇒ nếu tệp `<khoa>.vbc` bị tráo bằng một `.vbc` hợp lệ khác, VM sẽ chạy bytecode sai nguồn. | `crates/vis-bytecode/src/codegen.rs:224,437`, `crates/vis-loader/src/cache.rs:164-170`, `crates/vis-cli/src/cli/run_cmd.rs:437-460`, `agent/SO-NO.md:202` |
| **Manifest `yanked` (`#118`)** | `vis-pkg` đã có chữ ký Ed25519 (`pkg_sig.rs`), registry HTTP (`registry_http.rs`), đồ thị phụ thuộc `GoiKhoa.deps` (`ST-393c`), nhưng `Manifest` chưa đọc trường tuỳ chọn `"yanked": bool` và `Resolver` chưa bỏ qua phiên bản bị yank khi giải mới. | `crates/vis-pkg/src/pkg/manifest.rs:30-37,54-132`, `crates/vis-pkg/src/pkg/resolver.rs:76-80,154-193`, `agent/SO-NO.md:206` |
| **Chẩn đoán & kiểm toàn vẹn gói (`#118`)** | `vis pkg` hiện có `add`/`install`/`update`/`list`/`remove`/`gc`/`migrate`; chưa có `vis pkg tree [--json]` để soi cây phụ thuộc `GoiKhoa.deps` ngoại tuyến, và chưa có `vis pkg verify` để kiểm toàn vẹn đối chiếu 3 phía (`vis.lock` ↔ `.vis/store/<sha>` ↔ `.vis/pkg/<tên>/<ver>/...` + `tree_sha` + cấm symlink). | `crates/vis-pkg/src/pkg/lenh.rs:29-47,126-173`, `crates/vis-pkg/src/pkg/goi.rs:54-85`, `crates/vis-cli/src/main.rs:24` |

---

## 2. Thiết kế Phê duyệt cho `v1.2.0` (100% Additive `1.x`, 0 phụ thuộc Cargo mới)

### 2.1 Quyết định A — Đóng `#114` (Đối chiếu `source_hash` VBC1 khi nạp cache)
1. Trong `crates/vis-loader/src/cache.rs`, bổ sung hàm công khai:
   - `pub fn nap_co_phi_kiem(k: &[u8; 32], nguon_hash: &[u8; 32]) -> Option<(vis_bytecode::Module, vis_bytecode::fee::FeeTable)>`
   - Gọi `nap_co_phi(k)?`, sau đó kiểm `if m.source_hash != *nguon_hash { return None; }`.
   - Giữ nguyên chữ ký `nap_co_phi(k)` để bảo đảm tương thích nguồn với mọi caller/test nội bộ.
2. Trong `crates/vis-cli/src/cli/run_cmd.rs:439`, đổi lời gọi nạp cache sang:
   - `cache::nap_co_phi_kiem(&khoa, &vis_bytecode::format::source_hash(&text))`
   - Khi lệch `source_hash`: coi là cache miss sạch (không báo lỗi phá hành vi người dùng), tự biên dịch lại từ nguồn thật và ghi đè cache hợp lệ qua `luu_co_phi`.
3. **Không đổi** `PHIEN_BAN`, không đổi `khoa_multi`, không đổi định dạng `VBC1`.

### 2.2 Quyết định B — Hoàn thiện `#118` Pha 1 Cục bộ (`yanked` + `vis pkg tree` + `vis pkg verify`)
1. **Siêu dữ liệu tuỳ chọn `"yanked": bool` trong `manifest.json`**:
   - Mở rộng `Manifest` (`crates/vis-pkg/src/pkg/manifest.rs`) thêm trường `pub(crate) yanked: bool` (mặc định `false` khi khoá `"yanked"` vắng mặt — tương thích ngược 100% với mọi manifest/index `v1.0`/`v1.1`). Nếu `"yanked"` có mặt nhưng không phải `Value::Bool` ⇒ lỗi cấu hình rõ (`"{nguon}: `yanked` phải là boolean"`).
   - Trong `Resolver` (`crates/vis-pkg/src/pkg/resolver.rs`):
     - `Muc` lưu thêm `yanked: bool`.
     - Khi giải mới (`vis pkg add` / `vis pkg update <tên>`): bỏ qua mọi ứng viên `yanked == true`, **TRỪ** trường hợp phiên bản đó nằm trong `self.uu_tien` (soft-pin từ `vis.lock` sẵn có khi update gói khác — tránh phá lock hiện hành khi gói không liên quan bị yank).
     - `vis pkg install` chạy ngoại tuyến trực tiếp từ `vis.lock` + `.vis/store` (không qua `Resolver`) nên các dự án đã khoá vào bản bị yank vẫn cài lại được nguyên vẹn.
     - Hoạt động đồng nhất trên cả registry cục bộ lẫn registry HTTP (`registry_http.rs::viet_manifest` ghi nguyên `manifest` JSON cho cùng `Resolver`), **không đổi** thông điệp ký `vispkg-sig1`.
2. **Lệnh ngoại tuyến `vis pkg tree [--json]`**:
   - Đọc `vis.lock` cục bộ (0 mạng), dựng bản đồ `tên → &GoiKhoa`.
   - Chế độ văn bản mặc định: duyệt danh sách gốc (`khoa.roots` theo thứ tự byte, hoặc toàn bộ `khoa.goi` nếu lock cũ không có `roots`), in cây phụ thuộc tất định theo `GoiKhoa.deps` với ký hiệu `├── ` / `└── ` / `│   ` / `    ` và chống lặp/vòng bằng tập `da_tham` (in `(*)` nếu nút đã gặp trên nhánh tổ tiên).
   - Chế độ `--json`: in JSON tất định `{"roots":[...],"packages":[{"name":"...","version":"...","deps":[["dep","req"],...]}]}` (dùng `crate::json_esc::esc`).
3. **Lệnh ngoại tuyến `vis pkg verify`**:
   - Đọc `vis.lock` cục bộ (0 mạng), chạy `lock_con_thoa(&khoa)?`.
   - Với mọi gói `g` trong `&khoa.goi`:
     - Kiểm mọi tệp `f` trong `&g.files`: (a) `.vis/store/<f.sha256>` tồn tại, UTF-8, `bam(text) == f.sha256`; (b) `.vis/pkg/<g.name>/<g.version>/<f.path>` tồn tại, **không là symlink** (`symlink_metadata`), là tệp thường, UTF-8, `bam(text) == f.sha256`.
     - Tính lại `bam_cay(&cap)` và đối chiếu `== g.sha256` (`tree_sha`).
   - Toàn vẹn ⇒ in `vis pkg verify: OK (<N> gói, <M> tệp)` và exit **`0`**; bất kỳ thiếu/hỏng/tráo byte/symlink nào ⇒ `vis pkg: ...` trên stderr + exit **`2`**.
   - Cập nhật `dung()` (`lenh.rs:30`) và `usage()` (`crates/vis-cli/src/main.rs:24`) liệt kê `tree [--json]` và `verify`.

---

## 3. Tiêu chí Nghiệm thu (Sóng 85 trên `track/v1.2`)
- **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **R8 = 39/40** (0 `.rs` cấp 1 mới trong `tests/`).
- Unit + CLI integration tests (`cache.rs`, `cli_it/cache_integrity_v12.rs`, `net_pkg_it/pkg_v12.rs`):
  - Tráo `.vbc` hợp lệ khác nguồn vào đúng `<khoa>.vbc` ⇒ `nap_co_phi_kiem` trả `None` và `vis run --vm` vẫn in đúng kết quả của nguồn thật.
  - `yanked: true` bị bỏ qua khi `pkg add`/`pkg update`, vẫn cài lại được qua `pkg install` từ lock cũ và không phá `pkg update <gói_khác>` khi nằm trong soft-pin; `"yanked": "yes"` bị từ chối.
  - `vis pkg tree` + `vis pkg tree --json` tất định trên đồ thị `A→B→C` (và lock 0-deps).
  - `vis pkg verify` PASS sau `pkg add`/`pkg install`; FAIL (exit 2) khi sửa 1 byte trong `.vis/pkg/...`, sửa 1 byte trong `.vis/store/...`, hoặc xoá 1 tệp đã cài.
- Cổng xanh cả 2 nền: `ps` Linux (`./vis-dev gate --fast`, `vis-diff 100k lech=0`, `clippy --all-targets -D warnings`, `vis-dag-check`, `rules`) + **`psvn` Windows** (`./vis-dev gate --fast` exit 0, restore `DIRTY=0`).
