<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-357a — Repro-first `#100`/`#102`: `parse/mod.rs` 1452 / `main.rs` 591 + `run_run` 352 — **đã tách xong từ ST-318f/ST-322a**, R1 OK, đề xuất A0 đóng (kèm caveat)

- **Nhánh** `plan/st357a`, worktree `/home/ps/viswt/st357a`, HEAD
  `a8cbfd9c3f710243e67e3372d1ccdb7355006d86` (`[ST-00] VD-374: chot Song 45 … + VD-375 mo Song 46`).
  Nền giao `main` `c612a06f` (`[ST-00] QUEUE: them 4 hang ST-357a..d (VD-375)`): commit đó là con
  trực tiếp của HEAD (`git log HEAD..main` = đúng 1 commit QUEUE docs-only, `git log main..HEAD` rỗng,
  `git merge-base main HEAD` = HEAD, `git diff --stat main...HEAD` rỗng) ⇒ **0 dòng mã sản phẩm** trên
  nhánh. **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal này nằm trong repo; mọi driver/log **ngoài repo** (R7):
  `/home/ps/vislogs/st357a-repro-100-102.log` (sha256
  `a990f30df916f443c049c18ba2f3720373c08edef5f6e9f10d86c32b1ae5c2c1`),
  `/home/ps/vislogs/st357a-gate-20261128T212157Z.log` (sha256
  `8ddff2b4f5512cd305aba83e4dd5526722419605e007bb9df6516ff1e7aed6a8`).
  `TMPDIR` đĩa riêng (không tmpfs) `/home/ps/vistmp/st357a/gate-tmp`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **0 test mới**, **không** chạy
  `vis-diff` (không đổi mã — theo lệnh), **không** đụng `agent/SO-NO.md` (`#100`/`#102` giữ nguyên
  `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ `/home/ps/.cargo/bin`
  với `RUSTUP_TOOLCHAIN=1.100.0` (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng);
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st357a/gate-tmp`.
  Đĩa **15 G → 8,3 G** sau gate (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro đo số dòng (không build nặng, `wc -l`/`grep` trên tệp nguồn)

Nguồn nợ `agent/SO-NO.md:187` (`#100`, R21 §5) và `:189` (`#102`, R22 §5). Đo hiện trạng tại worktree:

| Đối tượng | Số đo được | Ngưỡng R1 (≤1500) | Mục tiêu nội bộ (≤1000) | Kết luận |
|---|---|---|---|---|
| `vis-syntax/src/parse/mod.rs` | **69** dòng | đạt | đạt | không còn 1452; chỉ entry + `pub use` |
| `vis-cli/src/main.rs` | **214** dòng | đạt | đạt | không còn 591 |
| `run_run` (`cli/run_cmd.rs:22..851`, brace-match) | **830** dòng | đạt | đạt | không còn "352 trong main" |
| `vis-cli/src/cli/run_cmd.rs` (file chứa `run_run`) | **872** dòng | đạt | đạt | ST-322a tách helper → `run_cmd/{ho_tro,host_fs}.rs` |
| tệp sản phẩm `.rs` > 1500 dòng ( toàn workspace) | **0** | — | — | `119035` tổng dòng, không tệp nào vượt |

Bằng chứng lịch sử trong chính mã nguồn:

- `parse/mod.rs:18-20` ghi rõ: *"**ST-318f** — tách **nguyên văn** theo nhóm cú pháp (R1 mềm):
  `co_so` (trợ giúp token/node), `khai_bao` (A.1), `kieu` (A.5), `pattern` (A.4), `lenh` (A.2),
  `expr` (A.3), `api`; tệp này chỉ còn entry + `pub use`. Token/AST/CST/API không đổi."* Thư mục
  `parse/` hiện có `api.rs`/`co_so.rs`/`expr.rs`/`khai_bao.rs`/`kieu.rs`/`lenh.rs`/`pattern.rs`
  (+ `cmd/`). Nợ "cần tách trước khi mở rộng parse đa tệp" **đã được dọn trước** ⇒ không còn chặn.
- `run_run` không còn định nghĩa trong `main.rs` (`grep 'fn run_run' crates/vis-cli/src/main.rs`
  rỗng); chỉ còn **1** định nghĩa ở `cli/run_cmd.rs:22`. `cli/run.rs:3` ghi *"**ST-116b**: helper
  `vis run` … tách khỏi `main.rs`"*; `cli/mod.rs:10-11` khai `run`/`run_cmd`.
- **`cache::khoa_multi` vẫn nguyên vẹn** cho ca `cache_fastpath`: `run_cmd.rs:437`
  (`let khoa = cache::khoa_multi(&loaded.files, che_do);`) + comment ST-87b ở `run_cmd.rs:273-274`
  ("Đường duy nhất: nạp module → frontend → `khoa_multi` (cache hit bỏ codegen)"). Test
  `crates/vis-cli/tests/cli_it/cache_fastpath.rs` vẫn kiểm chữ ký này.

Repro stdout đầy đủ: `/home/ps/vislogs/st357a-repro-100-102.log`.

## 2. Kết luận: **đã xử lý / hết hạn** ⇒ KHÔNG sửa mã

`#100` và `#102` là nợ **đo lường** của thời trước ST-318f/ST-322a ("1452 dòng gần trần R1 1500;
cần tách trước khi mở rộng"; "591 dòng nhưng `run_run` 352 trong main"). Hiện trạng đã vượt cả hai:

1. **`parse/mod.rs` 1452 → 69**: ST-318f tách nguyên văn thành 7 module theo nhóm cú pháp; API
   `parse`/`ParseOutput` giữ nguyên. R1 `≤1500` **OK**, mục tiêu nội bộ `≤1000` **đạt**. Điều kiện
   tiên quyết "tách trước khi mở rộng parse đa tệp" đã có sẵn ⇒ không còn blocker.
2. **`main.rs` 591 → 214**; `run_run` rời khỏi `main` sang `cli/run_cmd.rs` (hàm 830 dòng, file 872
   dòng). Cả hai đều dưới `1000` và `1500`; không còn cảnh "hàm 352 trong file 591".
3. **`cache::khoa_multi` / ca `cache_fastpath` không đổi** — lý do gốc của việc giữ `run_run` ở
   `main` từng được nêu trong nợ nay đã vô hiệu: helper ở `run.rs`, cache ở `run_cmd.rs`, test vẫn xanh.
4. **Blast radius = KHÔNG áp dụng**: không có thay đổi mã nào được đề xuất; theo lệnh, nhánh này
   **KHÔNG** tự tách tiếp (VD-289 chế độ Phát triển Kiến trúc). Dừng ở mức repro + gate + journal.

## 3. Cổng (bắt buộc, không đổi mã ⇒ không diff)

`./vis-dev gate --fast` với `TMPDIR` đĩa riêng, `CARGO_BUILD_JOBS=2`, log ngoài repo:

| Bước | Kết quả |
|---|---|
| `fmt` / `clippy` / `luật R1..R10` / `toolchain` / `release` / `self-test case âm` / `build` / `readme-examples` | **OK** (từng dòng `--- …: OK` trong log) |
| `report-check` | **PASS** (37 báo cáo, 524 hàng QUEUE phủ đủ) |
| `vis-dev check` | **PASS** |
| `L0 test` (cargo-nextest song song + doc-test) | **3965 tests run: 3965 passed (1 slow), 4 skipped**, `Summary [135.996s]` |
| `vis-dev gate --fast` | **PASS** — `GATE_EXIT=0` (`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`) |
| `git status --short` sau gate | **sạch** (0 tệp; gate không sinh diff) |
| R8 | **39/40** tệp `.rs` cấp 1 trong `crates/*/tests/` + `vis-host-linux/tests/` (≤40); `crates/vis-cli/tests` = 8 (≤15) |

Log: `/home/ps/vislogs/st357a-gate-20261128T212157Z.log`. **Không** chạy `VIS_DIFF_N=100000
./bin/vis-diff` (0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM); **không** fuzz/soak.
`git diff --stat main...HEAD` rỗng trước và sau gate.

## 4. Đề xuất A0 (VD-279/VD-289 — Builder chỉ đề xuất, không tự đóng)

- **Đóng `#100` và `#102`** trong `agent/SO-NO.md` với nhãn **"đã xử lý / hết hạn bởi ST-318f
  (parse) và ST-322a/ST-116b (run) — kèm caveat"**: con số 1452/591/352 là **lịch sử**; hiện trạng
  `parse/mod.rs` 69, `main.rs` 214, `run_run` 830 trong file 872 dòng — tất cả dưới `1000` và R1
  `≤1500`, 0 tệp sản phẩm > 1500.
- **Caveat bắt buộc khi ghi nhãn**: (a) `parse/mod.rs` 69 dòng chỉ là entry + `pub use`; nội dung
  nằm ở `parse/{co_so,khai_bao,kieu,pattern,lenh,expr,api}.rs` + `parse/cmd/` — tách **nguyên văn**,
  không đổi API/CST; (b) `run_run` vẫn là **một hàm 830 dòng** — đạt ngưỡng nhưng không "nhỏ gọn",
  và nằm trong `run_cmd.rs` 872 dòng (đã tách helper `ho_tro.rs`/`host_fs.rs` ở ST-322a); (c)
  `cache::khoa_multi` vẫn là đường duy nhất, ca `cache_fastpath` giữ nguyên — nợ gốc "giữ trong main"
  hết hạn nhưng hành vi cache **không** đổi; (d) `#101` (`lower/cmd.rs` 1060 / `parse/cmd.rs` 1007)
  cũng đã hết hạn theo cùng bằng chứng (cả hai nay là thư mục `lower/cmd/`, `parse/cmd/` — xem thêm
  journal ST-356a), A0 có thể đóng riêng nếu muốn mốc "≤1000 toàn cục"; (e) 0 dòng mã đổi trong
  ST-357a ⇒ không có ca test mới hay diff hành vi để đối chứng — chỉ repro số dòng + gate xanh.
- Không bump `SPEC`, không mở VD/số mới; A0 quyết trong Sóng 46 theo luồng chốt thường lệ.

## 5. Bàn giao

- Commit: `[ST-357a] journal: #100-102 da xu ly` (chỉ tệp journal này).
- Repro: `/home/ps/vislogs/st357a-repro-100-102.log` — debt resolved, R1 OK, `≤1000` đạt.
- Gate: `/home/ps/vislogs/st357a-gate-20261128T212157Z.log` — PASS 3965/3965, 4 skip, exit 0.
- Disk cuối **8,3 G** (> 5 G) ⇒ không HOLD. Không merge/push, repo chính nguyên vẹn.
