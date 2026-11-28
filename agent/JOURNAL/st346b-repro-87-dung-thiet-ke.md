<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-346b — Repro-first `#87`: `--timeout` **có** áp fixture `.out/.err` — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st346b`, worktree `/home/ps/viswt/st346b`, HEAD
  `91aa7023dd213c45087db54c4495a0db0e0b494d` (`[ST-00] VD-352: chot Song 34 … + VD-353 mo Song 35`).
  Lệnh giao ghi nền `main` `9b090999`; HEAD đứng trên nền đó + 1 commit `[ST-00]` docs-only (0 dòng mã đổi
  giữa nền và HEAD). Trong lúc chạy `main` đã tiến tới `8ed8cd2` (`ST-346a` journal), `git merge-base main HEAD`
  = HEAD ⇒ worktree vẫn bám đúng mốc giao. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane**: journal này + `/home/ps/vislogs/st346b-{build,repro-87,repro-87-postgate,gate-20261128T183528Z}.log`
  và nguồn/driver ngoài repo `/home/ps/vistmp/st346b/repro87/` (R7). **0 dòng mã sản phẩm**, **0 tệp
  `crates/`**, **0 fixture trong repo**, **không** đụng `agent/SO-NO.md` (`#87` giữ nguyên trạng `mở`
  để A0 đóng — VD-279/VD-289), **không** cập nhật `agent/DECISIONS.md`/`agent/QUEUE.md`, **không** diff.
- **Môi trường**: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`);
  build dùng `PATH=/home/ps/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/bin:$PATH`,
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st346b` — **đĩa**, không tmpfs;
  gate dùng `PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`, `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st346b-gate`. Đĩa **16 G → 14 G** sau build,
  **14 G → 11 G** sau gate (> ngưỡng dừng 5 G).

## 1. Repro (binary debug dựng trong worktree)

`cargo build --jobs 2 -p vis-cli --bin vis --offline` → `BUILD_EXIT=0` (28,23 s; log
`/home/ps/vislogs/st346b-build.log`, sha256 `91ea46c3e7aa62ac50a6777f25d99925a242b8ad452b68dd2c529cb1ecda7cc6`).
Binary `/home/ps/viswt/st346b/target/debug/vis`, sha256 trước gate
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`**.

**Ca tối thiểu** (đúng lệnh giao: `vis test --timeout <ms>` với fixture `.out`/`.err` gọi **chromium giả
chậm**) nằm ngoài repo tại `/home/ps/vistmp/st346b/repro87/`. `bin/chromium` là script `#!/bin/sh` +
`sleep 2` + `echo chromium-ready`, đặt đầu `PATH` khi gọi `vis test`; fixture `slow_out.vish` /
`slow_err.vish` là script `.vish` gọi `chromium --headless`, kèm `slow_out.out` (`[chromium-ready]`) và
`slow_err.err` (`VS0412`). Mọi ca có guard `timeout 15` phía driver để nếu hạn **không** áp thì log vẫn
trả về thay vì treo vĩnh viễn. stdout/stderr/exit + wall-clock + sha binary ghi tại
`/home/ps/vislogs/st346b-repro-87.log` (sha256
`f8d5280e07268a9bf581fb3b6bb3621018e3185b648b1cf5e2bd53e95915a6a2`).

| Ca | Lệnh | exit | wall | stdout (TAP) | Đọc |
|---|---|---|---|---|---|
| A — fixture `.out` + chromium giả chậm | `test --timeout 80 slow_out.vish` | **1** | **140 ms** | `not ok 1 -` / `# : quá hạn 80 ms` | **hạn ÁP cho fixture `.out`** — cắt trước khi con kịp in (`baseline 2290 ms`) |
| B — cùng fixture, **không** `--timeout` | `test slow_out.vish` | 0 | 2290 ms | `ok 1 -` | baseline: fixture chạy trọn ~2 s, không bị cắt |
| C — fixture `.err` + chromium giả chậm | `test --timeout 80 slow_err.vish` | **1** | **28 ms** | `not ok 1 -` / `# : quá hạn 80 ms` | **hạn thắng kỳ vọng `.err`** — không so `VS0412` (đúng VD-270) |
| D — đối chứng `test fn` vòng lặp vô hạn | `test --timeout 80 testfn_slow.vis` | 1 | 147 ms | `not ok 1 - treo` / `# treo: quá hạn 80 ms` | nhánh `test fn` vẫn áp hạn (cái nợ cũ nói "chỉ test fn") |
| E — fixture nhanh + hạn lớn | `test --timeout 5000 fast_out.vish` | 0 | 25 ms | `ok 1 -` | fixture thường không đổi kết quả |
| F — fixture nhanh, không hạn | `test fast_out.vish` | 0 | 18 ms | `ok 1 -` | byte TAP = E |

> Ghi chú tên TAP rỗng (`not ok 1 -`) ở A/C/E/F: lệnh truyền **thẳng một tệp**, `run.rs` lấy
> `rel = p.strip_prefix(goc)` với `goc = chính tệp` ⇒ tên rỗng (hành vi cũ có chủ đích); khi truyền một
> **thư mục** tên là đường dẫn tương đối (đã được integration test `vd270_vistest_timeout.rs` khoá).
> Không ảnh hưởng kết luận.

**Ổn định sau gate**: chạy lại đủ 6 ca với binary sau gate `/home/ps/viswt/st346b/target/debug/vis`, sha
**`eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4`** (khác sha trước gate do gate build
lại với `PATH`/wrapper khác — cùng nguồn, cùng hành vi), stdout/exit **byte-bằng logic 6/6**: A 1 / quá hạn,
B 0 / ok ~2 s, C 1 / quá hạn, D 1 / quá hạn, E 0 / ok, F 0 / ok
(`/home/ps/vislogs/st346b-repro-87-postgate.log`, sha256
`97646d560ef7bc932c23caf0f45fa4befff9fbc1fe80e9c85ab3da5248a78747`). Không có ca nào treo quá guard,
không panic, không rò tiến trình.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#87` (`SO-NO.md:174`, nguồn `R18 §5`, còn `mở`) gốc ghi: *“`--timeout` chỉ `test fn`: fixture `.out/.err`
không có timeout; không timeout theo ca/bộ”*. Phép đo §1 bác bỏ vế “fixture không có timeout”: A/C bị cắt
ở 28–140 ms trong khi baseline không hạn chạy 2290 ms; D (`test fn`) cho cùng thông điệp `quá hạn 80 ms`
— hai nhánh nay **đồng nhất**. Đọc mã + quyết định A0 xác nhận đây là trạng thái đã chốt, không phải gap:

1. **VD-114 (2)** (`DECISIONS.md:874`): `vis test --timeout <ms>` (mặc định không đổi), ca vượt hạn ⇒
   `not ok` + “quá hạn”, giết tiến trình con, **áp cho cả hai đường**.
2. **VD-270 (bổ sung)** (`DECISIONS.md:3279-3285`): *“**vistest-timeout**: `--timeout` áp **cả fixture**
   `.out/.err` (không chỉ `test fn`); quá hạn kill, `not ok` + `# <tên>: quá hạn <ms> ms`, JSON message,
   exit 1; `--fail-fast`/`--repeat`/`--shuffle`/`--list` giữ semantics; không timeout ⇒ không giới hạn
   như cũ.”* — đây là văn bản đóng trực tiếp vế đầu của `#87`.
3. **VD-310 / ST-324a** (`DECISIONS.md:4326-4331`): đóng **`#88`** — quá hạn kill **cả cây cháu**
   (Unix `process_group(0)` + `kill -TERM/-KILL -<pgid>`; Windows `taskkill /T /F`, phần Windows chỉ review
   nguồn do `BLOCKED-ENV`). Ca D/A ở §1 trả trong hạn nhờ cơ chế này (fixture gọi tiến trình ngoài `sleep`).
   Caveat Windows của `#88` **không** tuyên bố 3-OS ở đây.
4. **Mã hiện hành**: `crates/vis-cli/src/vistest/run.rs:31,249-262` parse `--timeout ≥50 ms` và đưa vào
   `CauHinhChay.timeout_han`; `ca.rs:45-100` (`chay_mot_lan`) truyền hạn cho **cả hai nhánh** (`test fn` qua
   `chay_theo_han`, fixture qua `chay`); `tien_trinh.rs:37-73` (`chay_theo_han`/`chay`) và `:190`
   (`chay_co_han`) thực thi kill + cờ `quá_hạn`; `ca.rs:77-82` và `:98-102` trả `Kq::hong("quá hạn …")`
   **trước** khi so `.err`/`.out` (khớp ca C). Hợp đồng “theo ca” được khoá thêm bởi
   `crates/vis-cli/tests/cli_it/vd270_vistest_timeout.rs` (9 ca: nhanh, treo có hạn, treo vô hạn, `--vm`,
   `--json`, `--fail-fast`, `--list`, `.err`, `--repeat`) — gate hôm nay chạy xanh cả 9.
   “Theo bộ” (timeout toàn suite) **không phải hợp đồng đã chốt**: thiết kế chọn **giới hạn mỗi ca**
   (`usage`: “giới hạn mỗi ca … ≤ ms”; `--repeat` áp mỗi lần lặp) — đang chạy đúng thiết kế, không có
   hứa hẹn suite-level timeout trong SPEC/VD nào.

Blast radius = **0** (không đổi mã, không đụng sổ nợ/fixture/API/SPEC) ⇒ **không** vào diện DỪNG HOLD;
**không** có gap cần A0 vá gấp. Lệnh giao yêu cầu đề xuất A0 đóng dạng đúng thiết kế/hết hạn nên Builder
giữ `#87` nguyên trạng `mở`.

**Đề xuất A0** (không tự áp): đóng `#87` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế trong
`SO-NO.md` §4:

> …đúng thiết kế / hết hạn — VD-114(2) đặt `--timeout` cho cả hai đường, **VD-270 (bổ sung)** chốt “áp cả
> fixture `.out/.err` (không chỉ `test fn`)”, VD-310/ST-324a đóng `#88` kill cây cháu. Repro ST-346b (binary
> `9793fe48…`/`eec80e2e…`, 6 ca, log `st346b-repro-87{,-postgate}.log`): fixture `.out` + chromium giả chậm
> `test --timeout 80` → `not ok 1` + `quá hạn 80 ms` exit 1 ở **140 ms** (baseline không hạn **2290 ms**),
> fixture `.err` → quá hạn thắng `VS0412` ở 28 ms, đối chứng `test fn` vòng lặp vô hạn cùng thông điệp,
> fixture nhanh + hạn 5000 byte-bằng không hạn; ổn định 6/6 trước/sau gate. Hạn áp **mỗi ca** (không có
> suite-level timeout theo thiết kế); test `vd270_vistest_timeout.rs` 9 ca xanh. Không sửa mã, không nợ mới.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, **không** đụng `agent/SO-NO.md` / `DECISIONS.md` /
  `QUEUE.md` / `SPEC*`, **không** merge/push/tag.
- **Không diff `vis-diff`** (0 đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài,
  không lặp 3× full gate.
- Nguồn/driver repro + log nằm **ngoài repo** (`/home/ps/vistmp/st346b/...`, `/home/ps/vislogs/st346b-*.log`)
  theo R7 ⇒ không thêm tệp vào cây; R8 giữ **39/40** trước và sau gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2, TMPDIR đĩa, 28,23 s | `/home/ps/vislogs/st346b-build.log`, sha256 `91ea46c3…`; binary sha `9793fe48…` |
| Repro 6 ca + guard + sha binary | A 1/quá hạn · B 0/ok 2290 ms · C 1/quá hạn · D 1/quá hạn · E 0/ok · F 0/ok | `/home/ps/vislogs/st346b-repro-87.log`, sha256 `f8d5280e…` |
| Repro lặp sau gate | byte-bằng logic **6/6** | `/home/ps/vislogs/st346b-repro-87-postgate.log`, sha256 `97646d56…`; binary sha `eec80e2e…` |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T18:35:28Z→18:39:51Z) | `/home/ps/vislogs/st346b-gate-20261128T183528Z.log`, sha256 `7645617a83d04f417384dff6199bdbf01e5dba51bab04f7471168231ae9a6a34` |
| L0 nextest | **3965/3965 passed, 4 skipped**, 0 failed (`Summary [78.805s]`) | cùng log gate; `fmt/clippy/luật R1..R10/DAG 5 tầng + self-test/build/doc-examples/readme-examples` đều **OK** |
| Báo cáo | `report-check: PASS (37 báo cáo, 480 hàng QUEUE phủ đủ)` | cùng log gate |
| R8 | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = 39 trước và sau; `vis-cli/tests` cấp 1 = 8 ≤ 15) | `VD-290` |
| `vis-diff` | **không chạy** — 0 đổi mã | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước/sau gate (`git status --short` rỗng); 0 tệp `crates/`, 0 fixture, 0 dòng mã sản phẩm | — |

Môi trường cổng: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` (cargo/rustc 1.100.0),
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st346b-gate` (đĩa).
Đĩa đầu/cuối **14 G → 11 G** (> ngưỡng dừng 5 G).
