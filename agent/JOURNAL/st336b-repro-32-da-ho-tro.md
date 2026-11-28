<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-336b — repro-first nợ `#32`: `pkg remove`/`update` + `use pkg.*` chặn tệp ngoài lock — **KHÔNG tái lập** (hết hạn / đã hỗ trợ)

- **Nhánh** `plan/st336b`, worktree `/home/ps/viswt/st336b`, HEAD
  `b519f6d3f294f26c4584c813692a7314381d6903` (`[ST-00] VD-332: chot Song 24 (FIX #9 sort_by, giu #9/#57) + VD-333 mo Song 25`).
  Nền theo lệnh: `main` `ae6433c8250f503cdfb42544fab7c5d740e62d45`; `merge-base(HEAD, main) = HEAD`
  ⇒ worktree đứng ở **cha** của mốc nền đó (cùng mẫu với các lát repro-first trước). **Không** đụng
  repo chính, **không** merge/push/tag, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` /
  `agent/QUEUE.md` / SPEC (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận 2 case âm “bị bắt”), `git status --porcelain` và `git diff --stat`
  rỗng trước khi commit.
- **Môi trường**: `PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0` ⇒ `rustc 1.100.0 (0ef1bc386)`
  / `cargo 1.100.0 (3acc79c0c)` (`/usr/bin/cargo` là 1.93.1 nên **không** dùng).
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st336b-tmp`
  (đĩa, **không** tmpfs — `/tmp` chỉ 5,1 G). Đĩa đầu **20 G** → cuối **12 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build --jobs 2 -p vis-cli --bin vis`),
  `BUILD_EXIT=0` (`/home/ps/vislogs/st336b-build.log`, sha256
  `b2bf5d358bcc9c38d1f4ddab3b34d6e514cf42f54b1c9d504b748ea46e41e179`), sha256 binary lúc repro
  `decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`. Sau `gate --fast` (vis-dev
  build lại với cùng nguồn) binary có sha256 `02d1feec165b85c4ab49c98bae9469b00fdcecfdf0b6efd90576d81e169f14d7`;
  chạy lại **toàn bộ 10 ca** trên binary đó cho **kết quả y hệt** (§4).

## 1. Repro — ca tối thiểu của `#32`

Log đầy đủ stdout/stderr/exit + sha binary + timing:
- `/home/ps/vislogs/st336b-repro-2026-11-28T16:04:16Z.log` — sha256
  `7b34c83a126042f9b57b6dff23dfafc62396e02158bb9a598e23cc8a1db292ac` (binary `decd…341c9e`).
- `/home/ps/vislogs/st336b-repro-2026-11-28T16:09:29Z.log` — sha256
  `7b5a8bf82f1ac662d7277dfc2672ab6ea53ff31cb51715b8958d986b03c495e8` (binary sau gate `02d1…f14d7`).

Script nguồn: `/home/ps/vislogs/st336b-repro.sh`. Ca nằm **ngoài repo** tại
`/home/ps/vislogs/st336b-repro-work/` (registry chép từ `test/pkg/registry` của repo, **không** sửa
repo). `app.vis` = `use pkg.util … print(util_version())` (sha `2cf5acab…826a`); `app_extra.vis` =
`use pkg.util.extra … print(extra())` (sha `c47be0a5…0196`).

| Ca | Lệnh | Exit | stdout / stderr |
|---|---|---|---|
| A1 | `vis pkg add util@0.1.0 --registry <fixture>` | **0** | rỗng; `vis.lock` định dạng 2 ghi `roots.util="=0.1.0"`, `entry:"src/main.vis"`, 1 file + sha |
| A2 | `vis run app.vis` (baseline `use pkg.util`) | **0** | `1` — đường nạp gói chạy thật |
| B1 | `vis pkg remove util` | **0** | rỗng; lock sau = `{"lock":2,"roots":{},"packages":[]}` |
| B2 | `vis run app.vis` sau remove | **2** | `VS0706: chưa cài gói \`util\` — chạy \`vis pkg add util\`` (+ `VS0301` hệ quả) — **remove có tác dụng thật**, không chỉ có tên lệnh |
| C1 | `vis pkg add util@0.1.0 …` (cài lại) | **0** | rỗng |
| C2 | `vis pkg update util --registry <fixture>` | **0** | `không đổi util 0.1.0` |
| C3 | `vis pkg update --registry <fixture>` (không tên) | **0** | `không đổi util 0.1.0` — **update chạy được cả 2 hình thức** |
| D1 | `use pkg.util.extra` — `extra.vis` **có trên đĩa** nhưng **không có trong `files[]` của lock** | **2** | `VS0706: gói \`util@0.1.0\` không có tệp module \`extra\`` — **từ chối nạp tệp ngoài lock** |
| E1 | tamper `src/main.vis` **có trong lock** | **2** | `VS0707: gói \`util@0.1.0\` bị sửa: \`src/main.vis\` — băm lệch \`vis.lock\`` — `file_sha` được kiểm lúc nạp |
| F1 | `vis pkg install` (khôi phục từ blob) | **0** | rỗng; cây `.vis/pkg` sau đó chỉ còn `src/main.vis` — **tệp ngoài lock bị dọn** |
| F2 | `vis run app.vis` sau khôi phục | **0** | `1`, y hệt A2 |

**Kết luận repro**: **không tái lập**. Cả 3 mệnh đề của `#32` đều đã được đáp ứng bằng hành vi quan
sát được:
1. `pkg remove` / `pkg update` **đã có và chạy thật** (B1/B2, C2/C3) — đúng ghi chú “đã có ở
   ST-90/ST-102” trong chính dòng nợ.
2. `use pkg.*` **chặn tệp ngoài lock** (D1): tệp tồn tại trên đĩa trong `.vis/pkg/util/0.1.0/src/`
   nhưng vắng mặt trong `files[]` ⇒ bị từ chối trước khi parse, không có đường nạp.
3. Toàn vẹn theo `file_sha` **được kiểm lúc nạp** (E1, `VS0707`), và `pkg install` **tái thiết toàn
   cây đúng lock** (F1/F2) ⇒ tệp lạ trong cây không sống sót qua một lần cài lại.

Không có lệch để vá ⇒ **không sửa mã**, không mở lane CLI/pkg, không tạo test, blast radius = 0 ⇒
**không HOLD** (khác `ST-333c`/`ST-334b`, nơi A0 phải chọn hướng).

## 2. Giải thích (đọc mã/lịch sử, **không sửa**)

- `crates/vis-pkg/src/pkg/lenh.rs:29` — `dung()` liệt kê `add|install|update|list|remove|gc|migrate`;
  `:33-48` `chay()` có nhánh `"update" => lenh_update`, `"remove" => lenh_remove`; định nghĩa tại
  `:185` (`lenh_update`, giải lại từ `roots`, soft-pin gói khác theo ST-288/#142) và `:318`
  (`lenh_remove`, xoá lock + `.vis/pkg` + blob mồ côi). Cả hai có sẵn test trong
  `crates/vis-cli/tests/net_pkg_it/pkg.rs:514` (`remove_xoa_lock_store_va_bao_chua_cai`) và `:685`
  (`update_khong_doi_lock_byte_identical`) — gate chạy xanh.
- `crates/vis-loader/src/modules/nap.rs:111-135` — `giai_pkg` đọc `vis.lock`, tìm gói **theo tên**,
  rồi gọi `chon_tep_pkg`; mọi đường dẫn đều đi qua bước “có trong gói/lock” này.
- `crates/vis-loader/src/modules/duong_dan.rs:54-114` — `chon_tep_pkg` chỉ đưa vào danh sách ứng viên
  những path mà `co()` (tức `goi.files.iter().any(...)`) xác nhận **có trong `files[]` của lock**
  (`:56`). Vì vậy `extra.vis` dù nằm trên đĩa vẫn không bao giờ được chọn ⇒ ca D1.
- `crates/vis-loader/src/modules/duong_dan.rs:117-164` — `doc_tep_goi` kiểm lại **thuộc gói**
  (`:137-144`) rồi chuẩn hoá nội dung và so `bam_noi_dung(&text) != tep.sha256` ⇒ `MODULE_CODES[6]`
  = `VS0707` (`:157-161`) ⇒ ca E1.
- `crates/vis-pkg/src/pkg/lenh.rs:111-183` — `lenh_install` đọc blob theo `files[].sha256`, kiểm UTF-8
  + băm, rồi `remove_dir_all(.vis/pkg/<tên>/<ver>)` và ghi lại **đúng tập trong lock** ⇒ ca F1 dọn
  tệp lạ. Đây là cơ chế “đồng bộ cây với lock” đã có từ ST-90/ST-129.
- Nguồn gốc lịch sử: `ST-90` (`837d5ff`) thêm `entry` + `remove`, `ST-102` thêm `update`,
  `ST-128/ST-129` (VD-125) resolver + lock định dạng 2, `ST-288` (#142) soft-pin. Dòng
  `agent/SO-NO.md:96` vẫn ghi **mở** ⇒ **stale**: triệu chứng đã hết hạn, chưa được đóng bằng văn bản
  A0. Đây là nợ **hết hạn / đã hỗ trợ**, không phải feature gap và không phải “đúng thiết kế” cần VD mới.

## 3. Cổng xác nhận (`/home/ps/vislogs/st336b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, 29,86 s | `b2bf5d358bcc9c38d1f4ddab3b34d6e514cf42f54b1c9d504b748ea46e41e179` |
| Repro 10 ca × stdout/stderr/exit + sha binary | B1/B2 remove, C2/C3 update, D1 chặn file ngoài lock, E1 `VS0707`, F1/F2 hồi phục | `7b34c83a126042f9b57b6dff23dfafc62396e02158bb9a598e23cc8a1db292ac` |
| `./vis-dev gate --fast` | **PASS exit 0** — `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG 5 tầng: OK`, `DAG self-test: OK`, `toolchain: OK`, `self-test case âm: OK` (2 case R8 “bị bắt”), `build: OK`, `doc-examples: OK`, `readme-examples: OK`, nextest **3956 passed / 4 skipped**, doc-tests OK | `c05b2b3653605921191d4670d80438fa7f7af9c1523546cacf989ce1f1fcdee3` |
| Repro lặp trên binary sau gate | **y hệt 10/10** (diff các dòng `EXIT=`/`error VS0`/`không đổi` rỗng) | `7b5a8bf82f1ac662d7277dfc2672ab6ea53ff31cb51715b8958d986b03c495e8` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **KHÔNG chạy** — 0 đổi mã; `lech` = N/A | — |

Clippy **nằm trong** `gate --fast` (`--- clippy: OK`) — không chạy riêng. Không soak/fuzz/clippy riêng
(VD-289). `git status --porcelain` / `git diff --stat` rỗng trước khi commit journal.

## 4. Đề xuất Agent 0 (không tự áp)

Đóng nợ **`#32` dạng “hết hạn / đã hỗ trợ”** trong `agent/SO-NO.md:96`. Căn cứ:
- §1 — `pkg remove util` exit 0 + lock rỗng + `use pkg.util` sau đó `VS0706`; `pkg update util` và
  `pkg update` đều exit 0 `không đổi`; `use pkg.util.extra` (tệp có trên đĩa, vắng trong lock) bị
  `VS0706`; sửa tệp trong lock bị `VS0707`; `pkg install` dọn tệp lạ và khôi phục `1`.
- §2 — `lenh.rs:29/33/185/318` có đủ lệnh; `nap.rs:111` + `duong_dan.rs:54/117` chặn path ngoài
  lock và so băm; test `net_pkg_it/pkg.rs:514/685` đã xanh trong gate **3956/3956**.

Gợi ý dòng sổ: *“đóng ở ST-336b (`VD-…`): hết hạn — `pkg remove`/`update` chạy thật (remove ⇒
`VS0706` chưa cài; update exit 0); `use pkg.*` chỉ chọn path có trong `files[]` của lock + so
`file_sha` ⇒ file ngoài lock bị `VS0706`, file bị sửa bị `VS0707`, `pkg install` tái thiết cây đúng
lock; journal + gate 3956/3956, 0 đổi mã”*.

**Lưu ý trung thực cho A0**: không có một hàm “quét toàn cây đối chiếu lock” chạy ở mọi lần `run`;
điều được bảo đảm là **biên nạp** (không load được tệp ngoài lock) + **kiểm băm** tệp trong lock +
**tái thiết cây** lúc `install`. Nếu A0 muốn thêm một phép kiểm toàn cây tường minh, đó là **yêu cầu
mới / nợ riêng**, không phải tái lập `#32`. Builder **không** sửa `SO-NO.md`/`DECISIONS.md`/`QUEUE.md`
(VD-279), không mở nợ mới, không merge/push, không tag phát hành; VD-289 tiếp diễn, `ST-309` vẫn
`BLOCKED`.
