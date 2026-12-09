<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-005 — Kiểm toán Quyền Opt-in (`#43`, `#120`, `#33` pha 1) cho `v1.2.0`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-452`, Agent 0, 2026-12-01)** — hiệu lực triển khai cho **Track `v1.2.0` (Sóng 85+)**, **CHỈ mở mã sau khi tag `v1.1.0` được cắt**. |
| **Căn cứ** | `VD-452`, `VD-451`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1.7/§3, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §2–§3 |
| **Phạm vi SemVer** | **100% `1.x` Additive-Only** — **GIỮ NGUYÊN hành vi mặc định `1.0`** (không bật `--strict-caps` toàn cục ngoài `use pkg.*`); 0 `unsafe`, 0 đổi 167 `API-STD`, 0 đổi 56 `API-CODES`, 0 đổi mã thoát CLI. |

---

## 1. Đối chiếu Hiện trạng Mã nguồn Thật & Số đo Corpus

| Hạng mục | Hiện trạng thực tế trong mã | Dẫn chứng `tệp:dòng` |
|---|---|---|
| **`vis run --strict-caps` / `--no-strict-caps`** | **ĐÃ CÓ**: opt-in cho script thường; **mặc định bật** khi đồ thị import có `use pkg.*` (`VD-124`). | `crates/vis-cli/src/cli/run_cmd.rs:42-46,90-91,195-198,326-341`, `crates/vis-host-native/src/quyen/mod.rs:64-66,293-294,390-391,511-536` |
| **`vis test --strict-caps`** | **ĐÃ CÓ**: nhận cờ `--strict-caps` và truyền xuống tiến trình con cho cả `test fn` lẫn fixture `.out/.err`. | `crates/vis-cli/src/vistest/run.rs:11,56`, `crates/vis-cli/src/vistest/tien_trinh.rs:67`, `crates/vis-cli/src/vistest/ca.rs:68` |
| **Thiếu thật #1 (`#43`) — `--sandbox-check` / `--dry`** | Cả hai nhánh trả về sớm trước khi phân tích đồ thị import `co_pkg` và **bỏ qua hoàn toàn cờ `strict_caps`/`no_strict_caps`**, không hiển thị chế độ siết hiệu lực. | `crates/vis-cli/src/cli/run_cmd.rs:247-262`, `crates/vis-cli/src/cli/run.rs:138-167` |
| **Thiếu thật #2 (`#120`) — Usage & Kiểm toán corpus** | Dòng usage cấp cao `vis` không liệt kê `[--strict-caps]` của `vis test`; chưa có kiểm toán định kỳ corpus/host suite dưới `--strict-caps`. | `crates/vis-cli/src/main.rs:24`, `agent/SO-NO.md:208` |
| **Thiếu thật #3 (`#33` pha 1)** | Chưa có chế độ **chỉ ghi nhận không chặn** (audit-only) để người dùng `1.x` phát hiện các chỗ thiếu `cap[...]` trước khi `v2.0.0` siết mặc định toàn cục. | `crates/vis-host-native/src/quyen/mod.rs:390,514,535`, `crates/vis-host-native/src/quyen/mo.rs:113`, `agent/SO-NO.md:120` |

**Số liệu đo corpus thật (`ST-393g`, `ps`, 2026-12-01)**:
- `vis test --strict-caps test/conformance`: **573 / 573 PASS (100%)**.
- `vis test --strict-caps test/sem`: **518 / 525 PASS (98,7%)** — chỉ còn **7 ca** truy cập hệ thống không khai `cap` (bằng chứng thực tế cho thấy đường chuyển sang mặc định ở `v2.0.0` hoàn toàn khả thi nhưng **không được bật mặc định trong `1.x`** để bảo toàn tương thích ngược).

---

## 2. Thiết kế Phê duyệt cho `v1.2.0` (100% Additive `1.x`)

### 2.1 Quyết định A — Hoàn thiện `#43` (`--sandbox-check` & `--dry` nhận `--strict-caps`)

- Tại `crates/vis-cli/src/cli/run_cmd.rs:247-262`:
  - Kiểm tra mâu thuẫn `strict_caps && no_strict_caps` (`:195-198`) đã chạy trước đó ⇒ giữ nguyên.
  - Truyền trạng thái `strict_caps` (và nếu là tệp, có cảnh báo rõ khi có `use pkg.*` hay `--no-strict-caps`) vào `in_sandbox_check` (`cli/run.rs:138`) và `run_dry` (`cli/run.rs:167`) để in thêm 1 dòng rõ ràng về chế độ cưỡng chế quyền (`strict-caps: bat|tat`).
  - Không đổi mã thoát `0`/`3`/`4` của `--sandbox-check` và `0`/`2` của `--dry`; khi **không** truyền `--strict-caps`, giữ nguyên dòng đầu ra cốt lõi cũ để không phá test hiện có.

### 2.2 Quyết định B — Hoàn thiện `#120` (`vis test --strict-caps`)

- Cập nhật dòng usage `crates/vis-cli/src/main.rs:24` bổ sung `[--strict-caps]` khớp đúng `vistest/run.rs:11`.
- Bổ sung kiểm chứng hồi quy cho `vis test --strict-caps` trên `test/conformance` (đã đạt **573/573**) trong test tích hợp hiện có (`crates/vis-cli/tests/cli_it/**`, **0 `.rs` cấp 1 mới**, R8 giữ 39/40), và ghi nhận danh sách 7 ca `test/sem` cần khai `cap` cho lộ trình di trú `v2.0.0`.

### 2.3 Quyết định C — `#33` Pha 1 Additive (`--audit-caps` không chặn)

- Thêm cờ opt-in **`--audit-caps`** trên `vis run` (`cli/run_cmd.rs` + `quyen::Quyen { audit: bool }` tại `crates/vis-host-native/src/quyen/mod.rs:64`):
  - **Hành vi**: khi `audit == true` và `siet == false`, tại 3 điểm kiểm tra (`quyen/mod.rs:390` FS, `:514` Proc, `:535` Net + `quyen/mo.rs:113`), nếu chương trình truy cập tài nguyên mà chưa khai `cap[...]` tương ứng thì **ghi 1 dòng cảnh báo có cấu trúc ra `stderr`** (`[audit-caps] thiếu cap[...]: ...`) nhưng **KHÔNG chặn thực thi** (không trả `VS0604`, không đổi mã thoát `0`).
  - Mâu thuẫn `--audit-caps` đi với `--strict-caps` ⇒ trả lỗi dùng exit `2` rõ ràng (không đoán ý).
  - **Không đổi hành vi mặc định `1.x`**: khi không truyền cờ mới, `audit = false`, chương trình `v1.0.0`/`v1.1.0` chạy y hệt từng byte.
  - Phần breaking của `#33` (bật `--strict-caps` làm mặc định toàn cục) **giữ nguyên hoãn sang `v2.0.0` / VS4** theo [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3.

---

## 3. Chứng minh Tương thích & Tiêu chí Nghiệm thu (Sóng 85+)

- **Bất biến SemVer `1.x`**: 0 `unsafe` (R2); 0 đổi `API-STD` (167), `API-CODES` (56), VBC1, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, mã thoát CLI `0/1/2/101/130`.
- **Kiểm thử bắt buộc (R8 giữ 39/40)**:
  - Unit + CLI integration test cho `--sandbox-check --strict-caps`, `--dry --strict-caps`, `--audit-caps` (FS/Net/Proc log ra stderr nhưng vẫn exit `0`), mâu thuẫn `--audit-caps --strict-caps` ⇒ exit `2`, và `vis test --strict-caps` trên tập conformance.
  - `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0`) + `cargo clippy --workspace --all-targets -- -D warnings`.