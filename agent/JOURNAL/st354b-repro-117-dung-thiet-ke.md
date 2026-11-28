<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-354b — Repro-first `#117`: `@1.2.3` = ghim, khác "không toán tử ⇒ `^`" — **đúng thiết kế / hết hạn**, đề xuất A0 đóng (kèm caveat)

- **Nhánh** `plan/st354b`, worktree `/home/ps/viswt/st354b`, HEAD
  `c06b51d8008752c22fb1388556bcd20e7eac110b` (`[ST-00] VD-368: chot Song 42 … + VD-369 mo Song 43`).
  Nền giao `main` `eb6fe82a443ee3983ffec858fd7ec5ba31cde824` (= HEAD + 1 commit `[ST-00] QUEUE: them 4 hang ST-354a..d`),
  `git merge-base main HEAD` = HEAD ⇒ worktree bám đúng mốc, **`git diff main...HEAD` = 0 tệp**.
  **Không** đụng repo chính, **không** merge/push/tag.
- **Lane**: journal này + driver/log **ngoài repo** (R7): `/home/ps/vislogs/st354b-build.log`,
  `/home/ps/vislogs/st354b-repro-117-driver.py`,
  `/home/ps/vislogs/st354b-repro-117{,-pregate,-postgate}.log`,
  `/home/ps/vislogs/st354b-repro-117-console.log`,
  `/home/ps/vislogs/st354b-gate-20261128T203930Z.log`; nguồn repro
  `/home/ps/vistmp/st354b/repro117/{A-pin-cli,B-bare-root-caret,C-partial-cli-caret,D-no-at-cli-caret}/`,
  `TMPDIR` build/gate `/home/ps/vistmp/st354b/{build-tmp,gate-tmp,repro}`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng
  `agent/SO-NO.md` (`#117` giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật
  `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`, **không** diff `vis-diff`.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` (lấy từ
  `/home/ps/.cargo/bin`; `/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR` **đĩa** (không tmpfs). Đĩa **16 G → 9,3 G** sau build+gate
  (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro (binary debug dựng trong worktree)

`cargo build --jobs 2 -p vis-cli --bin vis --offline` → `BUILD_EXIT=0` (29,54 s; log
`/home/ps/vislogs/st354b-build.log`, sha256
`9a709b9a512357d53bb8f004ff7dc9a709d4ec3d84600f5c5a1c7b4fcaa42bb9`). Binary
`/home/ps/viswt/st354b/target/debug/vis`, sha256 **trước gate**
`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` (trùng hệt baseline ST-347b ⇒
cùng nguồn, build tái lập được), **sau gate**
`eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4` (`vis-dev` build `--workspace`;
khác sha chỉ vì cách build). `vis --version` ⇒ `vis 0.6.0`, exit 0 ở cả hai binary.

**Registry fixture** đọc từ `test/pkg/registry` trong repo (chỉ đọc): `http` có `1.0.0`, `1.9.0`,
`1.10.0` (mỗi bản `deps.util = 0.1.0`), `util` `0.1.0`. Mọi lệnh `pkg` chạy ở thư mục tạm **ngoài
repo**; stdout/stderr/exit + sha binary + nội dung `vis.lock` được driver ghi vào log.

| Ca | Lệnh / thiết lập | exit | Kết quả cài | `vis.lock` → `roots` | `version_req` hiệu lực |
|---|---|---|---|---|---|
| **A** — `@1.0.0` (CLI, đủ 3 thành phần) | `vis pkg add http@1.0.0 --registry <fixture>` | 0 | `1.0.0` có; `1.10.0` **không** | `{"http":"=1.0.0"}` | `"=1.0.0"` |
| **A2** — `pkg update` sau pin | `vis pkg update --registry <fixture>` | 0 | vẫn `1.0.0`; stdout `không đổi http 1.0.0` / `không đổi util 0.1.0` | `{"http":"=1.0.0"}` (giữ nguyên) | — |
| **B** — `1.0.0` **bare** trong `roots` (không toán tử) | sửa `roots.http`: `"=1.0.0"` → `"1.0.0"`, rồi `vis pkg update --registry <fixture>` | 0 | **`1.10.0`**; stdout `đã cập nhật http 1.10.0` | `{"http":"^1.0.0"}` (chuẩn hoá) | `"^1.0.0"` |
| **C** — `@1.0` (CLI, 2 thành phần) | `vis pkg add http@1.0 --registry <fixture>` | 0 | `1.10.0` | `{"http":"^1.0"}` | — |
| **D** — không `@` | `vis pkg add http --registry <fixture>` | 0 | `1.10.0` | `{"http":"^1.10.0"}` | — |

Log: `/home/ps/vislogs/st354b-repro-117.log` (sha256
`217f64d66f2a27d1b62e672456f3ab9ec0f807878709eb3b1a54cd806d68d306`, bản sao
`-pregate.log` cùng sha); lặp lại sau gate với binary `eec80e2e…` ⇒ **4/4 ca PASS, byte-logic bằng**
(`/home/ps/vislogs/st354b-repro-117-postgate.log`, sha256
`dfdcc51238f20c1110e277c471da44c7a0dac4fdc69423bb69613f2bd800cce1`). Mọi ca `exit=0`, `stderr` rỗng.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#117` (`agent/SO-NO.md:205`, nguồn `R23 §6 · ST-128`, còn `mở`; ánh xạ từ `SO-NO.md:373` `#110 → #117`)
bắt nguồn từ nợ `ST-128 §7.3/§8 #110` (bản gốc `agent/JOURNAL/st128-resolver.md` trong lịch sử git
`29139674`, tệp đã dọn ở `ST-310f`): *“`@1.2.3` trong CLI vẫn là ghim đúng (`=1.2.3`), không theo
'không toán tử ⇒ `^`' của VD-125: lý do là hành vi đã có từ ST-70 và có ca kiểm (`add_roi_list`); đổi
nó là đổi ngữ nghĩa CLI không có VD”*. Phép đo §1 cho thấy **hành vi hiện hành khớp nguyên văn thiết kế
đó, ở cả hai ngữ cảnh**:

1. **Ngữ cảnh CLI `@` — full 3 thành phần ⇒ ghim.** `crates/vis-pkg/src/pkg/nguon.rs:13-26`
   (`doc_req_cli`) ghi rõ: *“nếu phần sau `@` là một phiên bản **đủ ba thành phần, không toán tử** thì
   hiểu là **ghim đúng** (`=ver`); mọi dạng khác là ràng buộc (`^1.2`, `~1`, `>=1, <2`, `1.2`…)”* —
   giữ tương thích `pkg add tên@ver` từ ST-70. Ca A/A2 chứng minh: `add http@1.0.0` cài đúng `1.0.0`,
   gốc lock `=1.0.0`, và `update` **không** nâng lên `1.10.0`. Ca C chứng minh ranh giới: bỏ một
   thành phần (`@1.0`) ⇒ `^1.0` ⇒ nâng `1.10.0`. Ca D: không `@` ⇒ `^<bản đã chọn>`.
2. **Ngữ cảnh ràng buộc (lock root / dep) — không toán tử ⇒ caret.** `crates/vis-loader/src/semver.rs:244,
   304-323` (`doc_khoang`: *“VD-125: **không** toán tử ⇒ hiểu là `^` (giống Cargo)”*) và `:541-550,571-584`
   (`req("1.2.3") == req("^1.2.3")`, `chuan_hoa("1.2.3") == "^1.2.3"`). `doc_lock`
   (`crates/vis-loader/src/lock_meta.rs:191-196`) chuẩn hoá mọi `roots.*` qua
   `VersionReq::parse(..).chuan_hoa()`. Ca B chứng minh: ghi bare `1.0.0` vào `roots.http` rồi
   `update` ⇒ chuẩn hoá thành `^1.0.0` và resolver chọn **cao nhất thoả** `1.10.0`.
3. **Hai ngữ cảnh không xung đột — chúng là hai lớp.** `doc_req_cli` chỉ là bộ **đọc đối số CLI**
   (`tach_ten` ở `nguon.rs:29-39`); sau khi ra khỏi CLI mọi thứ là `VersionReq` theo VD-125.
   `crates/vis-pkg/src/pkg/lenh.rs:53-55,88-96` ghi rõ gốc lock lấy `@req` nếu có, còn không `@` thì
   `^<đã chọn>`; `khoa.rs:123-141` (`roots_tu_lock`) dùng `roots` hiện có, lock **cũ** (không có
   `roots`) ⇒ ghim `=<version>` từng gói để bảo toàn phiên bản (VD-125). Đây là lý do `#115`
   ("quy ước điền 0 khi thiếu thành phần") và `#109a/#116` (`next_block()`) đã được chuyển VS3
   cùng lúc, còn `#117` được giữ lại chờ A0 xác nhận — **không** phải lỗi resolver.
4. **Đã có ca kiểm khoá hành vi này.** `crates/vis-cli/tests/net_pkg_it/pkg_resolver.rs:86-104`
   (`ba_thanh_phan_van_la_ghim_dung`: `@1.0.0` ⇒ `1.0.0`, **không** được nâng `1.10.0`);
   `crates/vis-loader/src/semver.rs:541-550` (`khong_toan_tu_hieu_la_caret`);
   `crates/vis-cli/tests/net_pkg_it/pkg_lock.rs:159` (lock cũ ⇒ ghim đúng); ca ST-70 `add_roi_list`.
   Gate §4 chạy xanh toàn bộ (3965/3965) — không có ca nào phản đối thiết kế.

Blast radius của lát này = **0** (0 dòng mã, 0 fixture/sổ nợ/API/SPEC đổi, gate xanh) ⇒ **không** vào
diện DỪNG HOLD, cũng không có gap bảo mật/ngữ nghĩa cần A0 vá gấp. Theo lệnh giao, Builder **giữ
`#117` nguyên trạng `mở`** và chỉ đề xuất A0 đóng.

**Caveat bắt buộc khi A0 đóng** (ghi nguyên vào sổ để không tái tranh cãi):

- `@1.2.3` = ghim (`=1.2.3`) **chỉ trong đối số CLI `pkg add tên@1.2.3`** (đủ 3 thành phần), giữ từ
  ST-70; `pkg update` sau đó **không** tự nâng. Đây là ngoại lệ **cố ý** của bộ đọc CLI, không phải
  ràng buộc semver và không phải lỗi resolver.
- Một ràng buộc **bare** `1.2.3` ở bất kỳ ngữ cảnh `VersionReq` nào (lock `roots`, manifest `deps`,
  ký hiệu `^` bỏ qua) luôn là **caret** `^1.2.3` → chọn bản cao nhất cùng major. `@1.2` (2 thành
  phần) và `pkg add tên` (không `@`) cũng là caret.
- Lock **cũ** (định dạng 1, không có `roots`) khi migrate ⇒ mỗi gói bị ghim `=<version>` để bảo toàn
  bản đang có; đây là hành vi an toàn của VD-125, không phải "đồng nhất hoá mọi thứ thành caret".
- Đóng `#117` nghĩa là A0 **chấp nhận** sự khác biệt giữa hai lớp trên. Nếu A0 muốn **đồng nhất tuyệt
  đối** (biến `@1.2.3` thành `^1.2.3`), đó là **đổi ngữ nghĩa CLI** cần VD mới + sửa `doc_req_cli`
  (`nguon.rs:19-26`) + ca `add_roi_list`/`ba_thanh_phan_van_la_ghim_dung` + SPEC, nằm ngoài thẩm
  quyền Builder và có blast radius lớn ⇒ **KHÔNG tự làm**.

**Đề xuất A0** (không tự áp): đóng `#117` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế
trong `SO-NO.md` §4:

> …đúng thiết kế / hết hạn — ST-128 (`VD-125`, journal gốc §7.3/#110) giữ cố ý `@1.2.3` = ghim
> `=1.2.3` để tương thích `pkg add tên@ver` từ ST-70 (`crates/vis-pkg/src/pkg/nguon.rs:13-26`,
> ca `add_roi_list` + `pkg_resolver.rs::ba_thanh_phan_van_la_ghim_dung`); còn ràng buộc **bare**
> `1.2.3` trong `VersionReq` (lock `roots`/manifest `deps`) mới là `^1.2.3` theo "không toán tử ⇒ `^`"
> (`vis-loader/src/semver.rs:244,304-323,541-550,571-584`). Repro ST-354b (binary `9793fe48…` /
> `eec80e2e…`, 4 ca + lặp sau gate, log `st354b-repro-117{,-postgate}.log`): `add http@1.0.0` ⇒
> cài `1.0.0`, root `=1.0.0`, `update` vẫn `1.0.0`; bare `1.0.0` trong root ⇒ chuẩn hoá `^1.0.0`,
> `update` nâng `1.10.0`; `@1.0` ⇒ `^1.0` → `1.10.0`; không `@` ⇒ `^1.10.0` → `1.10.0`; 4/4 PASS
> trước và sau gate. Gate `3965/3965`, 4 skip, R8 39/40, 0 dòng mã đổi, không nợ mới. Đổi ngữ nghĩa
> CLI để đồng nhất tuyệt đối cần VD mới — không tự làm.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, `vis-host-linux/**`, **không** đụng
  `agent/SO-NO.md` / `DECISIONS.md` / `QUEUE.md` / SPEC, **không** merge/push/tag.
- **Không diff `vis-diff`** (0 đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài,
  không lặp 3× full gate.
- Nguồn/driver repro + log nằm **ngoài repo** (`/home/ps/vistmp/st354b/`, `/home/ps/vislogs/st354b-*.log`)
  theo R7 ⇒ không thêm tệp vào cây; R8 giữ **39/40** trước và sau gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2, TMPDIR đĩa, 29,54 s | `/home/ps/vislogs/st354b-build.log`, sha256 `9a709b9a512357d53bb8f004ff7dc9a709d4ec3d84600f5c5a1c7b4fcaa42bb9`; binary `9793fe48…` |
| Repro 4 ca + sha binary | A/A2 `=1.0.0` pin · B bare→`^1.0.0`→`1.10.0` · C `@1.0`→`^1.0`→`1.10.0` · D no-`@`→`^1.10.0`→`1.10.0`; 4/4 PASS | `/home/ps/vislogs/st354b-repro-117.log`, sha256 `217f64d66f2a27d1b62e672456f3ab9ec0f807878709eb3b1a54cd806d68d306`; driver `.py` |
| Repro lặp sau gate | byte-logic **4/4**, binary `eec80e2e…` | `/home/ps/vislogs/st354b-repro-117-postgate.log`, sha256 `dfdcc51238f20c1110e277c471da44c7a0dac4fdc69423bb69613f2bd800cce1` |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T20:39:30Z→20:43:25Z, 235 s) | `/home/ps/vislogs/st354b-gate-20261128T203930Z.log`, sha256 `60c49af993dded2af7a6a6faae7f8d4290e4508de659d02ca9dbd4c625b8404e` |
| Các bước `--- …: OK` | fmt · clippy · luật R1..R10 · DAG 5 tầng · DAG self-test · toolchain · release · self-test case âm · vis explain · báo cáo · báo cáo fixtures · build · doc-examples · readme-examples · L0 test — **đều OK** | cùng log gate |
| L0 nextest | **3965/3965 passed, 4 skipped**, 0 failed (`Summary [113.567s]`) | cùng log gate |
| Báo cáo | `report-check: PASS (37 báo cáo, 512 hàng QUEUE phủ đủ)` | cùng log gate |
| R8 (VD-290) | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = **39**; `vis-cli/tests` cấp 1 = **8 ≤ 15**; self-test ca âm `ok 16`/`ok 18` bị bắt) | `VD-290` |
| `vis-diff` | **không chạy** — 0 đổi mã | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước gate; sau gate chỉ thêm journal này; 0 tệp `crates/`, 0 fixture, 0 dòng mã sản phẩm | — |

Môi trường cổng: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` (cargo/rustc 1.100.0),
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st354b/gate-tmp` (đĩa).
Đĩa đầu/cuối **16 G → 9,3 G** (> ngưỡng dừng 5 G). `ST-309` vẫn `BLOCKED`, **không** tag phát hành.
