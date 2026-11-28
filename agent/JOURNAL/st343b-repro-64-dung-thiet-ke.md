<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-343b — Repro-first `#64`: `remove` không dọn dependency mồ côi — **đúng thiết kế (“chỉ xoá tên được gọi”) / hết hạn**, đề xuất A0 đóng, KHÔNG sửa mã

- **Nhánh** `plan/st343b`, worktree `/home/ps/viswt/st343b`, HEAD
  `3cc2556079a1a85ccf7808df7e00af9550d89f5e` (`[ST-00] VD-346: chot Song 31 (dong #42/#54, so 38/157) + VD-347 mo Song 32`).
  Nền theo lệnh: `main` `acab2437d159b7647d1b0cc1876d021d65f2c8e1`;
  `merge-base(HEAD, main) = HEAD` ⇒ worktree đứng ở **cha** của mốc nền đó (cùng mẫu ST-336b).
  Cây sạch trước/sau (`git status --porcelain` rỗng). **Không** đụng repo chính, **không** merge/push,
  **không** sửa `agent/SO-NO.md` / `DECISIONS.md` / `QUEUE.md` / SPEC (VD-279).
- **Lane**: journal này + `/home/ps/vislogs/st343b-build.log`, `/home/ps/vislogs/st343b-repro-64.log`,
  `/home/ps/vislogs/st343b-gate-2026-11-28T17:48:13Z.log` (lần 1, flake môi trường),
  `/home/ps/vislogs/st343b-gate-2026-11-28T17:52:40Z-rerun.log` (lần 2, PASS) — hết ngoài repo (R7).
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** diff `vis-diff`,
  **không** cập nhật QUEUE, **không** mở nợ mới. R8 giữ **39/40**.
- **Môi trường**: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` ⇒
  `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` (`/usr/bin/cargo` là 1.93.1 ⇒ **không** dùng).
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`; `TMPDIR=/home/ps/vistmp/st343b` (build/repro) và
  `/home/ps/vistmp/st343b-gate2` (gate lần 2) — **đĩa**, không phải tmpfs `/tmp`. Đĩa đo được
  **16 G → 14 G** sau build, **14 G → 11 G** sau gate (> ngưỡng dừng 5 G).

## 1. Repro (binary debug trong worktree)

Build `cargo build --jobs 2 -p vis-cli --bin vis` → `BUILD_EXIT=0`
(2026-11-28T17:46:59Z→17:47:28Z, 29,20 s; log `/home/ps/vislogs/st343b-build.log`, sha256
`72de1e92c906526a98e58bdab62494ea0743f510b05eb59504288227b7f63be7`). Binary
`/home/ps/viswt/st343b/target/debug/vis`, sha256 **`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`**
— trùng hệt ST-341a/ST-342b/ST-336b (cùng nguồn, build tái lập được).

**Ca tối thiểu** (đúng wording #64): registry chép từ `test/pkg/registry` của repo sang
`/home/ps/vistmp/st343b/repro64/registry` (repo **không** đổi), `cwd` = `/home/ps/vistmp/st343b/repro64`.
`http@1.10.0` khai `deps: {"util":"0.1.0"}` (manifest sha `d8a84b0d…b18d74d`), `util@0.1.0` không dep
(sha `e6a4c100…a95`). Log đầy đủ stdout/stderr/exit + sha binary + sha manifest + nội dung lock/store:
`/home/ps/vislogs/st343b-repro-64.log`, sha256
`ca82f4cc39ddf52e2c346d5e7fdc0996fd7e953670c4d433ab2385319d51b00b`, `REPRO_EXIT=0`.

| Ca | Lệnh | exit | Quan sát |
|---|---|---|---|
| A | `vis pkg add http --registry <fixture>` | **0** | lock `roots.http="^1.10.0"`, `packages` có **cả `http@1.10.0` lẫn `util@0.1.0`**; store có 2 blob (`b9df4663…` của http, `b5d214aa…` của util); `.vis/pkg` có `http/1.10.0/src/main.vis` + `util/0.1.0/src/main.vis` |
| B | `vis pkg remove http` | **0** | lock còn **mỗi `util@0.1.0`** (`roots={}`, `http` biến mất); store chỉ còn blob util (`b5d214aa…`), blob http bị xoá; `.vis/pkg` chỉ còn `util/0.1.0/src/main.vis` |
| C | kiểm tra sau remove | — | `LOCK_CONTAINS_UTIL=YES`, `LOCK_CONTAINS_HTTP=NO`, `PKG_DIR_UTIL=YES`, `PKG_DIR_HTTP=NO`, `STORE_HAS_UTIL_BLOB=YES`, `STORE_HAS_HTTP_BLOB=NO` |

**Kết quả repro: tái lập đúng nguyên văn dòng nợ** — xoá `http` để lại `util` trong `vis.lock`,
`.vis/store` **và** `.vis/pkg` (dependency mồ côi không bị dọn). Đây chính là hành vi mà `#64` mô tả
và **tự ghi chú là “đúng ‘chỉ xoá tên được gọi’”**.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#64` (`SO-NO.md:151`, nguồn `R14 §5`, còn `mở`) ghi nguyên văn: *“`remove` không dọn dependency mồ côi
(ST-90): xoá `http` để lại `util` trong lock/store (đúng ‘chỉ xoá tên được gọi’); chưa có
`pkg remove --prune`/GC tham chiếu”*. Phép đo §1 khớp **cả hai vế** của dòng nợ, bốn nguồn độc lập:

1. **Thiết kế hiện thực**: `crates/vis-pkg/src/pkg/lenh.rs:318-351` `lenh_remove` — lấy **đúng một tên**
   khỏi `khoa.goi`, bỏ root của tên đó, rồi xoá blob **không còn gói nào trong lock tham chiếu** (so
   `sha256`) và xoá `.vis/pkg/<tên>/<ver>`. Hàm **không** đi ngược `deps`, **không** xoá entry khác ⇒
   `util` (entry riêng trong `packages`) sống sót sau `remove http`. Đây là nghĩa của “chỉ xoá tên được gọi” —
   **hành vi có chủ đích, không phải sót sót mã**.
2. **Dependency trở thành entry lock riêng từ lúc `add`**: `lenh_add` (`lenh.rs:47-…`) gọi resolver;
   `resolver.rs:288-292` đẩy ràng buộc từ `deps` của `http` vào lời giải, nên `util` được ghi thành
   một phần tử `packages` độc lập (xem lock §1 ca A). Vì `util` là entry thật, `remove http` không thể
   “xoá theo tham chiếu” mà không có bước prune tường minh — đúng như nợ mô tả.
3. **GC là lệnh riêng, có phạm vi khác**: `crates/vis-pkg/src/pkg/gc.rs:1-9` dọn `.vis/store`/`.vis/pkg`
   theo **hợp các tham chiếu từ nhiều `vis.lock`**, chạy qua `vis pkg gc` (`lenh.rs:45`, `:138`) — không
   phải một bước tự động của `remove`, và cũng không xoá entry `util` khỏi lock. Việc `remove` không gọi
   `gc` là nhất quán với thiết kế này.
4. **Repro hôm nay** (§1): tái lập 6/6 tín hiệu (`add` kéo cả 2 gói; `remove` exit 0; `http` mất khỏi
   lock/store/pkg; `util` còn nguyên cả 3 nơi). Binary sha `decdc567…` trùng các lát trước ⇒ cùng nguồn.

Theo đúng lệnh giao — *“Nếu đúng thiết kế (‘chỉ xoá tên được gọi’)/hết hạn ⇒ KHÔNG sửa mã, journal +
commit … đề xuất A0 đóng dạng đúng thiết kế/hết hạn”* — verdict là **đúng thiết kế / hết hạn**.
Blast radius = **0** (không đổi mã, không đụng sổ nợ, không đụng fixture, không diff) ⇒ **không** vào
diện DỪNG HOLD; **không** có gap cần A0 vá gấp.

**Lưu ý trung thực cho A0** (giống ST-336b): nếu muốn `remove` tự dọn entry dependency mồ côi, đó là
**yêu cầu mới / nợ riêng** (`pkg remove --prune` hoặc GC tham chiếu lock), không phải tái lập `#64` —
dòng nợ đã tự xác nhận hành vi hiện tại là đúng thiết kế. Builder **không** tự đổi pkg logic, không
mở nợ mới.

**Đề xuất A0**: đóng `#64` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế:

> …đúng thiết kế / hết hạn — ST-343b repro: `http@1.10.0` (`deps.util=0.1.0`) `pkg add` ⇒ lock/store/pkg
> có cả `http` + `util`; `pkg remove http` exit 0 ⇒ lock chỉ còn `util`, blob http bị xoá, blob + entry
> `util` còn nguyên (`lenh.rs:318-351` chỉ xoá tên được gọi + blob không ai dùng; `gc` là lệnh riêng).
> Đúng wording #64 “chỉ xoá tên được gọi”, 0 dòng mã đổi, gate 3956/3956, 4 skip; R8 39/40. Nếu muốn
> prune entry mồ côi ⇒ nợ mới, không phải tái lập.

Lệnh giao yêu cầu **đề xuất A0** nên giữ nợ nguyên trạng `mở` trong `SO-NO.md`.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật
  QUEUE/DECISIONS/SPEC, **không** merge/push/tag.
- **Không diff `vis-diff`** (0 đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài,
  không lặp 3× full gate, không clippy riêng (clippy nằm trong `gate --fast`).
- Ca tối thiểu + log nằm **ngoài repo** (`/home/ps/vistmp/st343b/...`, `/home/ps/vislogs/st343b-*.log`)
  theo R7 ⇒ không thêm tệp vào cây.

## 4. Cổng — PASS (sau 1 lần flake môi trường)

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, 29,20 s | `/home/ps/vislogs/st343b-build.log`, sha `72de1e92…` |
| Repro ca A/B/C + sha binary/manifest | tái lập đúng 6/6 tín hiệu | `/home/ps/vislogs/st343b-repro-64.log`, sha `ca82f4cc…` |
| `./vis-dev gate --fast` **lần 1** | **FAIL do flake môi trường**, `GATE_EXIT=1` | `/home/ps/vislogs/st343b-gate-2026-11-28T17:48:13Z.log`, sha `7f36ce3f…`; 2772 passed / **4 failed** / 4 skipped. Cả 4 ca `sqlite_it` (`vd270_db_explain`, `vd270_db_batch` ×2, `vd268_dbcache`) báo `vm.vis: No such file or directory` trong TMPDIR — **không phải lỗi mã**: 3 gate chạy đồng thời (`st343a`, `st343b`, `st343c`), tài nguyên TMPDIR bị tranh chấp. Chạy riêng 4 ca ⇒ **4/4 PASS** (~10 s) với cùng binary/toolchain/TMPDIR sạch. |
| `./vis-dev gate --fast` **lần 2** (TMPDIR mới `st343b-gate2`) | **PASS**, `GATE_EXIT=0` (17:52:40Z→17:54:20Z) | `/home/ps/vislogs/st343b-gate-2026-11-28T17:52:40Z-rerun.log`, sha256 `9be155bff66771b9e377bc65f9de918bfab9a905f9b45b7b9abb1eea560d9624` |
| L0 nextest (lần 2) | **3956/3956 passed, 4 skipped** (69,421 s, 0 failed) | dòng `Summary` của log gate lần 2 |
| Các bước gate khác | `fmt OK`, `clippy OK`, `luật R1..R10 OK`, `DAG 5 tầng OK`, `DAG self-test OK`, `toolchain OK`, `release OK`, `self-test case âm OK`, `build OK`, `doc-examples OK`, `readme-examples OK` | log gate lần 2 |
| R8 | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = **39** trước và sau; 0 tệp cấp 1 mới) | `VD-290` |
| `vis-diff` | **không chạy** (0 đổi mã) | `VD-289` |
| Cây làm việc | sạch trước/sau; `git diff --name-only acab2437...HEAD -- '*.rs' '*.vis' '*.vish'` rỗng | 0 dòng mã sản phẩm |

Môi trường gate lần 2: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0`,
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st343b-gate2` (đĩa).
Đĩa đầu/cuối **16 G → 11 G** (> ngưỡng dừng 5 G). `ST-309` vẫn `BLOCKED`, `VD-289` tiếp diễn.
