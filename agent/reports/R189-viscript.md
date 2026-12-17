<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R189: Sóng 0.10-0 — Sự thật tài liệu, cổng chống trôi phiên bản & hợp đồng mô hình lỗi

- **Round:** R189 (nối R188)
- **Mốc mã:** `3d231585` (`[ST-1247]` state-check C11/C12 + fixture + test) và `63a044a6` (`[ST-1248]` khoá mô hình lỗi); **sổ/docs:** `a5d191cd` (`[ST-00]` đồng bộ tài liệu, VD-930, QUEUE ST-1247/1248)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1247`, `ST-1248` **DONE**; `0.10-0` DONE; không bump/tag `0.10.0`; `blocked: []` (còn một việc A0-owned ghi ở §6).

## 1. Bối cảnh & phạm vi

Sau `v0.9.0` (tag annotated local `f9eaeac1`, `R188`), bề mặt công khai đã đóng băng:
`API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`,
`VIS_PLUGIN_ABI_V2 = 2`, `size_of::<Value>() == 32`. Sóng `0.10-0` chỉ chạm **tài liệu,
cổng kiểm tra và test hợp đồng** — không đổi hành vi runtime/compiler, không đổi API/format,
không bump phiên bản và không tạo tag phát hành.

Ba audit đọc-only đã chạy song song trước khi thi công:
- Docs audit (`ses_d7a9fe566ffejEOWldg6fay7Ne`): liệt kê tài liệu hiện hành còn ghi `0.8.0`
  (68 tệp tài liệu + 14 trang web static), mô tả chẩn đoán đa ngữ lỗi thời sau `ST-1242`,
  `docs/BENCHMARKS.md` chưa có mốc gắn `v0.9.0`, `docs/SPEC.md:1387` còn câu hiện hành `v0.8.0`.
- State-check design (`ses_d7a9fe566ffdX72NQn3OeJnfeL`): đề xuất C11/C12, danh sách anchor
  README/docs/getting-started/cli/tour/stdlib/web, fixture R11 62..65 và test tích hợp trong
  `cli_it/` (không tăng R8).
- Error-model audit (`ses_d7a9fe566ffc31Nvogza22SkkZ`): xác nhận `461 = 181 Result[_, Error] +
  64 Option/T? + 216 không kênh lỗi`; cảnh báo 56+6 ngoại lệ trap chưa có danh sách tên chuẩn
  trong repo nên không bịa danh sách/khoá tên.

## 2. Kết quả theo lát

- **`ST-1247` (`3d231585`, `a5d191cd`) — Docs-truth & drift guard**:
  - `bin/vis-state-check`: thêm **C11** kiểm mốc phiên bản Cargo trên README 5 ngữ,
    `docs/README`, `getting-started`/`cli`/`tour`/`stdlib-overview` 5 ngữ, 5 trang
    `web/server/static/**/index.html` + `guide/reference.html`; thêm **C12** quét tài liệu
    đang hiệu lực chặn tuyên bố phiên bản cũ đang hiện hành (`vX hiện hành`, `current release`,
    `Phiên bản: …`, `版本：…`…) với allowlist lịch sử/A0-owned (`SPEC`, `COMPATIBILITY`,
    `nang-cap`, ADR, archive).
  - Fixture R11 62..65 (khớp pass, lệch tài liệu fail, tuyên bố cũ fail, lịch sử có nhãn pass);
    test tích hợp `crates/vis-cli/tests/cli_it/st1247_tai_lieu_dong_bo.rs` kiểm cây tạm và
    cây repo thật; R8 giữ nguyên vì file nằm trong `cli_it/` + `#[path]`.
  - Đồng bộ **68 tệp tài liệu + web static 5 ngữ** từ `0.8.0` lên `0.9.0`: README 5 ngữ
    (liên kết bản trước `v0.8.0`, ghi chú `v0.9.0` giữ `461/29`), `CHEAT-SHEET`, `VISUP`,
    `ViScript-thiet-ke`, `editors/vscode/README`, `go-loi-viscript`, các bộ `huong-dan-*`,
    `hoc-tap/*`, `xu-ly-*`, trang `common-errors/tour/getting-started/mini-game` 5 ngữ;
    giữ nguyên các câu lịch sử có nhãn.
  - Cập nhật trạng thái chẩn đoán đa ngữ theo `ST-1242`: `chan-doan-da-ngu`, `han-che-ngon-ngu`,
    `cli` 5 ngữ, `thu-vien-chuan` (45 mẫu cấu trúc + 625 catalog Tier-1; bỏ số 237 chưa có nguồn
    kiểm; fallback non-Vi dùng câu ngắn sổ mã), thêm ảnh chụp nhanh benchmark `v0.9.0` vào
    `docs/BENCHMARKS.md` kèm cảnh báo load nền 3,16/2,99 và giữ mốc lịch sử 9/12 của R174.
- **`ST-1248` (`63a044a6`, `a5d191cd`) — Khoá mô hình lỗi stdlib**:
  - Thêm unit test `std_id_error_model_dong_bang` trong
    `crates/vis-runtime/src/stdlib/stdid_tests.rs`: đếm nguồn sống `FUNCS` = **461** = **181**
    `Result[_, Error]` + **64** `Option`/`T?` + **216** không kênh lỗi; mọi `Result` phải kết
    thúc `, Error]`.
  - Ghi rõ ngoại lệ đóng băng **56** hàm không `Result` + **6** hàm `Option` vẫn trap
    `VS0501`/`VS0507` trong `docs/COMPATIBILITY.md` (bảng bất biến + §4.2),
    `docs/thu-vien-chuan.md` và `docs/nang-cap-0.8-len-0.9.md`; không đoán danh sách tên khi
    chưa có nguồn chuẩn (theo audit C).
- **Sổ:** `agent/DECISIONS.md` thêm `VD-930` (919 mục), `DECISIONS-INDEX.md` regenerate,
  `QUEUE.md` thêm `ST-1247`/`ST-1248` (1646 hàng), `ACTIVE`/`STATE`/`ROADMAP` cập nhật trạng thái
  `0.10-0`; `bin/README.md` mô tả `vis-state-check` mới; nhật ký
  `agent/JOURNAL/2026-12-18-0.10-0-tai-lieu-hop-dong.md`.

## 3. Bằng chứng cổng & rà soát

- `./vis-dev gate --fast`: **PASS** trước khi chốt báo cáo
  (`/home/ps/vislogs/gate-st1247-prefinal.log`); chạy lại tại HEAD chốt báo cáo
  (`/home/ps/vislogs/gate-st1247-final.log`) sau commit R189.
- `bin/vis-state-check`: **OK** (C11/C12 trên cây thật; `docs/SPEC.md` là A0-owned nên C12
  bỏ qua có chủ đích); `bin/vis-docs-check --root .`: **OK**; `python3 test/web-sync-check.py`:
  **OK** (heading/meta/danh sách 5 ngữ + reference khớp `API-STD` 461/461);
  `python3 test/report/check_report.py --all`: **PASS**.
- `bash test/fixtures/run_fixtures.sh`: **65/65 PASS** (thêm ca 62..65 cho C11/C12).
- `cargo test -p vis-cli --test cli_it st1247_tai_lieu_dong_bo`: **2/2 PASS**;
  `cargo test -p vis-runtime --lib stdid_tests::std_id_error_model_dong_bang`: **1/1 PASS**;
  `cargo fmt --all -- --check`: **PASS** (gate gồm clippy workspace `-D warnings`).
- Benchmark `v0.9.0` (tham khảo): `runs=5`, `warmup=2`, `taskset -c 2`, `vis 0.9.0` sha256
  `f8ed6de2…`, HEAD `f9eaeac1`, loadavg trước/sau `3,16 / 2,99`; VM thắng Python `runtime_ms`
  **8/12** bài. Log thô `/home/ps/vislogs/bench-v090.json` sha256 `96c58541…`; MD
  `/home/ps/vislogs/bench-v090.md` sha256 `ebcb2f8c…`.

## 4. Thay đổi hành vi thấy được

Không đổi hành vi ngôn ngữ/runtime/CLI/format. Tài liệu hiện hành chuyển sang `v0.9.0`;
`vis-state-check` nghiêm hơn (bắt tài liệu phát hành lệch `Cargo.toml` và câu phiên bản cũ đang
hiện hành); thêm test khoá phân loại mô hình lỗi stdlib. `docs/SPEC.md:1387` (câu hiện hành
`v0.8.0` trong đặc tả A0-owned) **chưa sửa** theo luật SPEC; ghi hàng chờ A0 ở §6.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo ngoài mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`,
`API-STD 461/29`, `API-CODES 59`, R8 `37/40` (`vis-cli/tests` 8/15), max `src/` 848 dòng
(`crates/vis-host-native/src/async_net/mod.rs`), `1646` hàng QUEUE (cuối `ST-1248` DONE),
`VD-01..VD-930` (919 mục), tag `v0.9.0` giữ nguyên local (không retag `v0.1.0..v0.8.0`, không
bump/tag `0.10.0`, không push). Sổ đã cập nhật: `agent/DECISIONS.md`, `DECISIONS-INDEX.md`,
`QUEUE.md`, `ACTIVE.md`, `STATE.md`, `ROADMAP.md`, `JOURNAL/2026-12-18-0.10-0-tai-lieu-hop-dong.md`,
`reports/R189-viscript.{md,json}` + license.

## 6. Bước kế & chờ A0

- **A0-owned:** sửa `docs/SPEC.md:1387` từ `hiện hành v0.8.0` sang `hiện hành v0.9.0` (và nếu cần
  cập nhật đoạn `v0.8.0` ở `:1427` cho khớp mốc `v0.9.0`); sau đó có thể đưa `docs/SPEC.md` vào
  phạm vi C12 (hiện đang allowlist).
- **Tiếp theo (tiền-1.0):** tiếp tục các lát không phá vỡ hợp đồng (rà soát tài liệu/benchmark
  trên máy yên tĩnh, kiểm tra 3-OS native/soak khi được phép push/đồng bộ `mps`/`psvn`); mọi thay
  đổi API/format sau `v0.9.0` phải có `VD` + A0/owner duyệt. Không tạo tag `v0.10.0`/`v1.0.0` khi
  chưa được duyệt.
