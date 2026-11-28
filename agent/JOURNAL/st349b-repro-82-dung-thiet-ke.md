<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-349b — Repro-first `#82`: `pkg update` resolver/blob/registry — **hết hạn / đúng thiết kế**, đề xuất A0 đóng

- **Nhánh** `plan/st349b`, worktree `/home/ps/viswt/st349b`, HEAD
  `cabc9e4f9daa263a1a3f526e811079629766436f` (`[ST-00] VD-358: chot Song 37 … + VD-359 mo Song 38`).
  Nền giao `main` `33fe030682d60ef8f8798ecb92ecac465072a837` (`[ST-00] QUEUE: them 4 hang
  ST-349a..d (VD-359)`); `merge-base(HEAD, main) = HEAD` — HEAD là **cha trực tiếp** của nền,
  khác biệt giữa hai mốc **chỉ docs** (`ACTIVE/QUEUE/ROADMAP/STATE` + journal ST-349d),
  **0 dòng mã**. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane** (R7 — driver/fixture/log nằm **ngoài repo**): build/gate `TMPDIR`
  `/home/ps/vislogs/st349b-tmp` (đĩa, không tmpfs — `/tmp` chỉ 5,1 G); fixture + `vis.lock` repro tại
  `/home/ps/vislogs/st349b-repro-work/` (chép từ `test/pkg/registry` của repo, **không sửa repo**);
  driver `/home/ps/vislogs/st349b-repro.sh`; log `/home/ps/vislogs/st349b-{build,repro-*,gate}.log`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng
  `agent/SO-NO.md` / `DECISIONS.md` / `QUEUE.md` / SPEC (VD-279), **không** diff `vis-diff`
  (VD-289; 0 đổi mã), **không** soak/fuzz dài, **không** lặp 3× gate.
- **Môi trường**: `PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0` ⇒
  `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` (`/usr/bin/cargo` 1.93.1 ⇒ **không**
  dùng); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa đầu **16 G → cuối 9,1 G**
  (> ngưỡng dừng 5 G).

## 1. Repro (binary debug dựng trong worktree)

`cargo build --jobs 2 -p vis-cli --bin vis` → `BUILD_EXIT=0` (28,36 s), log
`/home/ps/vislogs/st349b-build.log` sha256
`0999e05baa825c905808c41b3cfe917b143c0ae2b3a09b3f62564318babf2b4d`. Binary
`/home/ps/viswt/st349b/target/debug/vis` sha256 trước gate
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`**, sau gate
**`eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4`** (khác sha chỉ vì
`vis-dev` build `--workspace`, cùng nguồn).

Log đầy đủ stdout/stderr/exit + sha binary + nội dung `vis.lock` + danh sách blob:
- `/home/ps/vislogs/st349b-repro-2026-11-28T19:21:47Z.log` — sha256
  `866f6d10ec10fef2749d83d53a93f15a4f37a9c760f529cd806375b466991b5a` (binary trước gate).
- `/home/ps/vislogs/st349b-repro-2026-11-28T19:26:22Z.log` — sha256
  `de65806f5fca80def027aaead9eb8b3127f840e3cf8b2b2d4de97358b11f1f6f` (binary sau gate);
  so sánh các dòng `EXIT=` / stdout / `LOCK_BYTE_IDENTICAL` / `STORE_BLOBS` / `sẽ xoá`/`đã xoá`
  giữa hai lần **byte-bằng logic** (diff rỗng).

Ca tối thiểu theo lệnh: fixture `test/pkg/registry` chép ra ngoài repo → `vis pkg add http`
(có deps `util`) → `vis pkg update`. `app.vis` = `use pkg.http` + `use pkg.util`, in
`http_version()` rồi `util_version()` (sha `c98b813e…098675`). Để đo vế "cập nhật phụ thuộc", registry
ngoài repo được **bổ sung** `util 0.2.0` + `http 1.11.0` với `deps.util = "^0.2.0"` (manifest mới với
sha nguồn tính bằng `sha256sum`, ghi log ở dòng 55–60 của repro log).

| Ca | Lệnh | Exit | Quan sát |
|---|---|---|---|
| **A1** | `vis pkg add http --registry <fixture>` | **0** | lock `roots.http="^1.10.0"`; gói `http 1.10.0` **+ deps `util 0.1.0`** đều được cài (2 blob trong `.vis/store`). Resolver chọn bản cao nhất theo semver (`1.10.0`, không phải `1.9.0` lexicographic). |
| **A2** | `vis run app.vis` baseline | **0** | stdout `1100` / `1` — đường nạp `pkg` chạy thật. |
| **B1** | `vis pkg update --registry <fixture>` (nguồn chưa đổi) | **0** | `không đổi http 1.10.0` + `không đổi util 0.1.0`; `LOCK_BYTE_IDENTICAL_AFTER_B1=YES`. |
| **D1** | `vis pkg update http --registry <fixture>` sau khi registry có `util 0.2.0` + `http 1.11.0` | **0** | **`đã cập nhật http 1.11.0` + `đã cập nhật util 0.2.0`** — **dependency ĐƯỢC cập nhật**; lock ghi `version_req.http="^1.10.0"`, `version_req.util="^0.2.0"`. |
| **D2** | `vis run app.vis` sau update | **0** | stdout `1101` / `2` — mã mới được nạp thật từ cây vừa ghi. |
| **E1/E2** | `vis pkg gc --dry-run` → `vis pkg gc` | **0 / 0** | Sau update, `.vis/store` vẫn giữ **4 blob** gồm 2 blob cũ (`b9df…28bdb` của http 1.10.0, `b5d2…1ee89` của util 0.1.0) ⇒ **update không tự GC**. `gc --dry-run`: `sẽ xoá 2 blob, 2 mục gói`; `gc`: `đã xoá 2 blob, 2 mục gói`; store còn đúng 2 blob mới. |
| **E3** | `vis run app.vis` sau GC | **0** | stdout vẫn `1101` / `2` — GC không đụng blob đang dùng. |

**Kết luận repro**: cả ba mệnh đề của `#82` đều **không còn là gap** ở mã hiện hành; chi tiết §2.

## 2. Kết luận: **hết hạn / đúng thiết kế** ⇒ KHÔNG sửa mã

`#82` (`agent/SO-NO.md:169`, nguồn `R17 §5` = `agent/reports/R17-viscript.md:106-108`, vẫn `mở`)
gồm ba vế. Đối chiếu cả repro lẫn mã/lịch sử:

1. **"chỉ ghi gói đích, không cập nhật phụ thuộc" — HẾT HẠN.** Đây là mô tả đúng của `ST-102`
   (R17, `c20c90cf`): bản đầu `pkg update` chỉ đọc registry cùng version. Sau đó `ST-129/VD-125`
   đưa resolver + lock định dạng 2 (roots/`version_req`), và **`ST-288/#142`** đưa **soft-pin**:
   `lenh_update` (`crates/vis-pkg/src/pkg/lenh.rs:185`, `:221`) giải **lại toàn bộ** từ `roots`,
   ưu tiên các gói *khác* ở bản đang có nhưng **không ghim cứng** — nên nếu manifest của gói được
   update đòi nâng dep chung thì dep được nâng trong ràng buộc. Ca D1/D2 là bằng chứng chạy thật:
   `update http` nâng cả `util 0.1.0 → 0.2.0` và chạy ra `1101/2`. Test đã xanh trong gate:
   `crates/vis-cli/tests/net_pkg_it/pkg.rs:684` (byte-identical), `:703` (đổi nội dung cùng version),
   `:732` (chỉ đụng gói tên), `:764` (`update_mot_ten_nang_duoc_dep_chung` — nâng dep chung,
   gói không liên quan giữ nguyên).
2. **"blob cũ không GC" — ĐÚNG THIẾT KẾ (có chủ đích).** `ghi_cay`
   (`crates/vis-pkg/src/pkg/goi.rs:147`) ghi blob/cây theo lock mới; nó **cố ý không xoá blob cũ**:
   GC là **lệnh riêng** `vis pkg gc` (`VS3-5b/5c, VD-271`, `crates/vis-pkg/src/pkg/gc.rs:1-10,138`),
   hợp tham chiếu từ **mọi** `vis.lock` (`--lock`/`--root`) trước khi xoá, từ chối khi gặp symlink —
   tự GC trong `update` với một lock duy nhất có thể xoá blob mà workspace khác đang dùng. Ca
   E1/E2/E3 chứng minh hành vi đúng thiết kế này chạy được và an toàn.
3. **"registry cục bộ" — HẾT HẠN.** `--registry` giờ nhận cả `dir`, `http://host:port`,
   `https://host[:port][/path]` (`crates/vis-pkg/src/pkg/lenh.rs:30`; in ra bởi `vis pkg`), kèm
   `--registry-key` (`VS3-5a/5b, VD-271`; module `crates/vis-pkg/src/pkg/registry_http.rs`). Registry
   cục bộ vẫn là một lựa chọn, **không còn là lựa chọn duy nhất**. Test `add_qua_http_roi_install_khong_can_registry`
   (`crates/vis-cli/tests/net_pkg_it/vs3_registry.rs:350`) + `vs3_registry_https.rs` xanh trong gate.

Blast radius của lát này = **0** (không đổi mã, không đụng sổ nợ/fixture/API/SPEC; gate xanh) ⇒
**không** vào diện DỪNG HOLD; cũng không có gap cần Builder vá gấp. Theo lệnh giao, Builder **giữ
`#82` nguyên trạng `mở`** và chỉ đề xuất A0 đóng.

**Caveat khi A0 đóng** (ghi để không tái tranh cãi):
- Chỉ đóng dạng **"hết hạn / đúng thiết kế"**, **không** viết "đã sửa resolver/blob/registry" —
  **0 dòng mã đổi** trong lát này.
- "`update <tên>` chỉ đụng gói đó" không còn đúng nghĩa hẹp: ST-288 soft-pin cho phép **nâng dep
  chung** (ca D1 nâng `util`); gói **không liên quan** vẫn giữ bản cũ. Không tuyên bố "update chỉ
  ghi gói đích" như văn bản nợ cũ.
- "blob cũ không GC" là **chủ đích**: cần gọi `vis pkg gc` (tuỳ chọn `--dry-run`/`--lock`/`--root`)
  để dọn; `pkg update` **không** tự GC. Không tuyên bố "update đã tự dọn store".
- HTTP/HTTPS registry là đường VS3/VD-271 có chữ ký tuỳ chọn; local registry vẫn hợp lệ và là đường
  dùng trong repro này. Không tuyên bố "mọi registry đã lên mạng" hay "đã bỏ registry cục bộ".
- `#82` được sinh ở R17/VD-113 từ trước ST-129/ST-288/VD-271 — đóng lần này là **đính chính sổ stale**,
  không cấp số nợ mới, không đổi §8 (tổng 215 dòng).

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, `bin/**`, **không** đụng `agent/SO-NO.md` /
  `DECISIONS.md` / `QUEUE.md` / SPEC, **không** merge/push/tag.
- **Không diff `vis-diff`** (0 đổi mã — VD-289 chế độ phát triển kiến trúc), không soak/fuzz/clippy
  riêng (clippy nằm trong `gate --fast`), không lặp 3× full gate.
- Driver/fixture/log repro + log nằm **ngoài repo** theo R7 ⇒ không thêm tệp vào cây; R8 giữ
  **39/40** trước và sau gate (gate bắt đúng 2 case âm "bị bắt" ở `ok 16`/`ok 18`).

## 4. Cổng xác nhận (`/home/ps/vislogs/st349b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, 28,36 s | `0999e05baa825c905808c41b3cfe917b143c0ae2b3a09b3f62564318babf2b4d` |
| Repro 9 ca × stdout/stderr/exit + sha binary (trước gate) | A1/A2 add+deps chạy thật; B1 byte-identical; D1 nâng cả `http`/`util`; D2 ra `1101/2`; E1/E2 GC 2 blob + 2 mục; E3 vẫn chạy | `866f6d10ec10fef2749d83d53a93f15a4f37a9c760f529cd806375b466991b5a` |
| Repro lặp trên binary sau gate | **y hệt** (diff các dòng kết quả rỗng) | `de65806f5fca80def027aaead9eb8b3127f840e3cf8b2b2d4de97358b11f1f6f` |
| `./vis-dev gate --fast` | **PASS exit 0** — `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG 5 tầng: OK`, `DAG self-test: OK`, `toolchain: OK`, `self-test case âm: OK` (2 case R8 bị bắt), `build: OK`, `doc-examples: OK`, `readme-examples: OK`, report-check **37 báo cáo / 492 hàng QUEUE**, nextest **3965 passed / 4 skipped**, doc-tests OK | `7413e930e3e1859cfb26ab8dc361136a608365497fc35ad7f998a137741a7684` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **KHÔNG chạy** — 0 đổi mã; `lech` = N/A | — |

`git status --porcelain` / `git diff --stat` rỗng trước khi commit journal.

## 5. Đề xuất Agent 0 (không tự áp)

Đóng nợ **`#82` dạng "hết hạn / đúng thiết kế"** trong `agent/SO-NO.md:169`. Căn cứ:
- §1 — `pkg add http` cài cả deps `util 0.1.0`; `pkg update` nguồn không đổi ⇒ `không đổi` + lock
  byte-identical; sau khi registry bổ sung `util 0.2.0` + `http 1.11.0`, `pkg update http` in
  `đã cập nhật http 1.11.0` **và** `đã cập nhật util 0.2.0`, `vis run` ra `1101/2`; blob cũ sống
  sót qua update nhưng bị `vis pkg gc` dọn đúng 2 blob + 2 mục.
- §2 — `lenh.rs:185/221` resolver + soft-pin ST-288; `goi.rs:147` ghi blob không GC; `gc.rs:1-10/138`
  GC tường minh VD-271; `lenh.rs:30` registry `dir|http|https`; test `net_pkg_it/pkg.rs:684/703/732/764`
  và `vs3_registry.rs:350` xanh trong gate **3965/3965**.

Gợi ý dòng sổ: *"đóng ở ST-349b (`VD-…`): hết hạn / đúng thiết kế — `pkg update` giải lại từ
`roots` + soft-pin ST-288 ⇒ nâng được dep chung (`update http` nâng cả `util 0.1.0→0.2.0`, lock +
tree đổi, `vis run` ra `1101/2`); `pkg update` không tự GC là chủ đích, `vis pkg gc` (VD-271) dọn
đúng 2 blob + 2 mục; registry nhận `dir|http|https` từ VD-271; journal + gate 3965/3965, 0 đổi mã;
caveat: soft-pin không hard-pin, GC là lệnh riêng, local registry vẫn hợp lệ"*.

Builder **không** sửa `SO-NO.md`/`DECISIONS.md`/`QUEUE.md` (VD-279), không mở nợ mới, không
merge/push, không tag phát hành; VD-289 tiếp diễn, `ST-309` vẫn `BLOCKED`.
