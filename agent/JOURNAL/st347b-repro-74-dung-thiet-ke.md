<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-347b — Repro-first `#74`: tiến trình con của `cap[Proc]` — **đúng thiết kế / hết hạn**, đề xuất A0 đóng (kèm caveat)

- **Nhánh** `plan/st347b`, worktree `/home/ps/viswt/st347b`, HEAD
  `6cccb611e231c699127e9479651babbd405889f1` (`[ST-00] VD-354: chot Song 35 … + VD-355 mo Song 36`).
  Nền giao `main` `cf6c5902a1acee02a725d5020137887b2f289eea` (HEAD là tổ tiên của nền; **0 dòng mã đổi**
  giữa nền và HEAD). `git merge-base main HEAD` = HEAD ⇒ worktree vẫn bám đúng mốc giao. **Không** đụng
  repo chính, **không** merge/push/tag.
- **Lane**: journal này + log/driver **ngoài repo** (R7): `/home/ps/vislogs/st347b-build.log`,
  `/home/ps/vislogs/st347b-repro74-driver.py`, `/home/ps/vislogs/st347b-repro-74{,-pass1,-pass2,-pass3,-postgate,-caseE-verbose}.log`,
  `/home/ps/vislogs/st347b-gate-20261128T185202Z.log`, nguồn repro `/home/ps/vistmp/st347b/repro74/`
  (`.vish`/helper `dump.sh`), `TMPDIR` build/gate `/home/ps/vistmp/st347b/{build-tmp,gate-tmp}`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng
  `agent/SO-NO.md` (`#74` giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật
  `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`, **không** diff.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` (lấy từ
  `/home/ps/.cargo/bin`, `/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR` **đĩa** không tmpfs. Build: `PATH=/home/ps/.cargo/bin:$PATH`,
  `RUSTUP_TOOLCHAIN=1.100.0`; gate: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0`.
  Đĩa **15 G → 9,7 G** sau build+gate (> ngưỡng dừng 5 G; không dừng HOLD vì disk).

## 1. Repro (binary debug dựng trong worktree)

`cargo build --jobs 2 -p vis-cli --bin vis --offline` → `BUILD_EXIT=0` (47,59 s; log
`/home/ps/vislogs/st347b-build.log`, sha256
`5a80359a27d5a7d771282234d936896cca6af517bfe0982a372a9e0bcf159094`). Binary
`/home/ps/viswt/st347b/target/debug/vis`, sha256 trước gate
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** (trùng hệt baseline
ST-346b ⇒ cùng nguồn, build tái lập được).

**Ca tối thiểu** (ngoài repo): `dump.vish` khai `fn main(p: cap[Proc], f: cap[File] @ p"…/dump.sh")`,
thân `pass`, lệnh cấp tệp `sh …/dump.sh`; `dump_write.vish` đổi `f` thành
`d: cap[Dir] @ p"…/repro74" (write)` làm đối chứng dương. Helper `dump.sh` in PID/argv0, đọc
`/proc/self/status` của chính nó, thử ghi `deny/probe.txt` (thư mục **do người dùng sở hữu nhưng KHÔNG
được grant**) rồi `sleep 3`. Mọi lệnh chạy với `--strict-caps --grant p=/bin/sh` (`/bin/sh` →
`/usr/bin/dash` sau canonicalize). Driver Python đọc `/proc/<pid>/status` của **tiến trình con từ bên
ngoài** (vì bên trong `--sandbox` `/proc` bị Landlock chặn), ghi stdout/stderr/exit + sha binary:
`/home/ps/vislogs/st347b-repro-74.log` (sha256
`5e7ac8a8c1ee06bcb9feceff872b90a1be4aabe82dae6e75bc17ccffddc78d61`, `DRIVER_EXIT=0`).

| Ca | Lệnh | exit | `NoNewPrivs` / `Seccomp` / `CapEff` (con, đọc ngoài) | Con tự đọc `/proc/self/status` | Ghi vào `deny/` | Đọc |
|---|---|---|---|---|---|---|
| A — `cap[Proc]` **không** `--sandbox` (interp) | `run --no-cache --strict-caps --grant p=/bin/sh dump.vish` | 0 | **0 / 0 / 0000…0000** | được (`0/0`, `CapBnd=000001ffffffffff`) | **RC=0**, tệp `'x\n'` | **không sandbox** — đúng thiết kế |
| B — `cap[Proc]` **có** `--sandbox` (interp) | `+ --sandbox` | 0 | **1 / 0 / 0000…0000** | **bị chặn** (chuỗi rỗng) | **RC=2**, không tạo tệp | Landlock thừa hưởng, kernel chặn |
| C — `cap[Proc]` **có** `--sandbox` (VM) | `+ --vm --sandbox` | 0 | **1 / 0 / 0000…0000** | bị chặn | RC=2, không tạo tệp | parity interp≡VM byte logic |
| D — `cap[Proc]` **không** `--sandbox` (VM) | `+ --vm` | 0 | **0 / 0 / 0000…0000** | được | RC=0 | parity với A |
| E — `cap[Proc]` + `--sandbox` + `cap[Dir](write)` | `+ --sandbox`, `dump_write.vish` | 0 | **1 / 0 / 0000…0000** | bị chặn | **RC=0**, tệp `'x\n'` | đối chứng dương: Landlock theo đường dẫn được grant |

Mọi ca B/C/E in stderr `sandbox: landlock ABI=3 mức=đầy đủ luật=6 nnp=true`; A/D không in dòng đó.
`CapBnd=000001ffffffffff` và `CapEff=0000000000000000` đã là 0 sẵn ở user `ps` (không phải do
`sandbox` drop) ⇒ **không** kết luận gì thêm về "giảm capability"; tín hiệu phân biệt là
`NoNewPrivs 0→1` + chặn ghi đường dẫn không được grant.

**Pass đầu (ghi chú, không dùng để kết luận)**: bản `dump.sh` đầu dùng `2>/dev/null`; chính `/dev/null`
không nằm trong ruleset ⇒ redirect bị chặn, làm ca E cho `WRITE_DENY_RC=2` + tệp rỗng và ca B/C cho
`SELF_PROC_STATUS=BLOCKED` vì lý do sai. Bỏ redirect (`SELF_PROC_STATUS_LINES=…`) thì kết quả như bảng
trên; bản sửa chạy lại 4 lần (log pass1..pass3 + primary) **ổn định 5/5**. Focused E verbose
(`/home/ps/vislogs/st347b-repro-74-caseE-verbose.log`, sha `0cf4a141…`) xác nhận ghi được
`HELLO-E\n` khi thư mục được grant.

**Ổn định sau gate**: chạy lại đủ 5 ca với binary sau gate sha
**`eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4`** (khác sha trước gate chỉ vì
`vis-dev` build `--workspace`, cùng nguồn), stdout/exit **byte-bằng logic 5/5**
(`/home/ps/vislogs/st347b-repro-74-postgate.log`, sha256
`7064cf0ca36a2df8216047e177d033baea62ef897ab2ef632ec9a8a1be537202`).

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#74` (`agent/SO-NO.md:161`, nguồn `R15 §5`, còn `mở`) gốc: *“Tiến trình con không sandbox (ST-93):
`cap[Proc]` cho phép spawn, nhưng tiến trình con không bị Landlock/seccomp/namespace; mới chỉ kiểm ở
biên host”*. Phép đo §1 cho thấy:

1. **Vế “chỉ kiểm ở biên host” là đúng thiết kế, không phải gap.** `ST-93/VD-111` định nghĩa
   `cap[Proc]` là **quyền chạy tiến trình ngoài**, cưỡng chế runtime bằng `VS0604` exit 2 — mã hiện
   hành `crates/vis-host-native/src/ngoai.rs:63-68` ghi rõ: *“`cap[Proc]` là quyền chạy tiến trình,
   **không** allowlist danh sách lệnh”*; allowlist chỉ có khi `--grant` (ST-97/VD-112, canonical path
   ST-123/VD-130c, ST-314a). Ca A/D (`--sandbox` tắt) cho con `NoNewPrivs=0`/`Seccomp=0` + ghi tự do
   ⇒ đúng hợp đồng; `cap[Proc]` **không bao giờ** được hứa là sandbox của con.
2. **Vế “không bị Landlock” đã hết hạn.** `VD-120` (`DECISIONS.md:907-908`) đưa Landlock kernel opt-in
   `--sandbox`; `VD-276` (`DECISIONS.md:3806`) + ST-295/VD-276 §3 mở `Execute` cho lib + đúng binary
   grant. `vis-host-linux/src/sandbox.rs:6-9` nói trực tiếp ruleset chặn *“kể cả tiến trình con thừa
   hưởng ruleset, nên đây là bằng chứng ‘sandbox con’ ở mức hệ tệp (không phải `FsGuard` của runtime)”*;
   `:134` ghi “cho luồng hiện tại (và mọi tiến trình con kế tiếp)”. Repro B/C (`NoNewPrivs=1`, ghi vào
   `deny/` bị `RC=2`, con tự đọc `/proc` bị chặn) và E (grant `cap[Dir](write)` ⇒ ghi được `RC=0`)
   khớp từng chữ: **Landlock có thừa hưởng sang con, theo đường dẫn đã grant**.
3. **Vế “seccomp/namespace” không nằm trong thiết kế.** `docs/SPEC.md:675` chốt: *“`--sandbox` áp
   Landlock trên Linux cho **hệ tệp**; `cap[Net]`/`cap[Proc]` vẫn cưỡng chế runtime”*; `:687` chỉ liệt
   kê `Landlock ABI::V3` (`ReadFile|WriteFile|Truncate`), không có seccomp/namespace.
   `docs/ViScript-thiet-ke.md:1645` và `agent/HOST-BAO-DAM.md:16-17,178-180` luôn phân biệt
   “cưỡng chế ở tầng runtime (ST-72b)” với “sandbox kernel”, và cấm nói chung chung “đã cách ly
   kernel”. Repro `Seccomp=0` ở **mọi** ca (kể cả có `--sandbox`) là đúng hợp đồng, không phải rò rỉ
   cần vá. Tự thêm seccomp/namespace/capability-drop là **đổi thiết kế host/sandbox**, nằm ngoài
   thẩm quyền Builder và có blast radius lớn ⇒ **KHÔNG tự làm**.

Blast radius của lát này = **0** (không đổi mã, không đụng sổ nợ/fixture/API/SPEC; gate xanh) ⇒
**không** vào diện DỪNG HOLD; cũng không có gap bảo mật cần A0 vá gấp. Theo lệnh giao, Builder
**giữ `#74` nguyên trạng `mở`** và chỉ đề xuất A0 đóng.

**Caveat bắt buộc khi A0 đóng** (ghi nguyên vào sổ để không tái tranh cãi):

- `cap[Proc]` **tự nó** không sandbox con; chỉ là cổng quyền ở biên host. Landlock chỉ bật với
  `--sandbox` (opt-in) và **chỉ Linux**; macOS/Windows không có kernel Landlock (`HOST-BAO-DAM.md`).
- Khi có `--sandbox`, con được **Landlock hệ tệp** (`ABI=3`, `nnp=1`), **không** có seccomp, **không**
  có namespace, **không** drop capability thêm; `cap[Net]`/`cap[Proc]` vẫn cưỡng chế runtime.
- Vì ruleset chỉ phủ đường dẫn đã grant + thư viện chuẩn, con không đọc được `/proc/self/status`
  khi bật `--sandbox` (đo từ bên ngoài mới thấy `NoNewPrivs`/`Seccomp`); đây là hệ quả của thiết kế
  “chỉ hệ tệp theo đường dẫn”, không phải lỗi.
- Đo ở user khôngroot (`CapEff=0` sẵn) ⇒ không tuyên bố “sandbox không drop capability” theo nghĩa
  đo được; chỉ ghi các giá trị quan sát được ở bảng §1.

**Đề xuất A0** (không tự áp): đóng `#74` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế trong
`SO-NO.md` §4:

> …đúng thiết kế / hết hạn — `ST-93/VD-111` định nghĩa `cap[Proc]` là quyền spawn cưỡng chế ở biên host
> (`VS0604`, `ngoai.rs:63`), không phải sandbox con; vế “không bị Landlock” hết hạn từ
> `VD-120`/`VD-276` (ST-132/ST-295): `--sandbox` áp Landlock `ABI=3` `mức=đầy đủ` và ruleset **thừa
> hưởng sang tiến trình con** (`vis-host-linux/src/sandbox.rs:6-9,134`). Repro ST-347b (binary
> `9793fe48…`/`eec80e2e…`, 5 ca, log `st347b-repro-74{,-postgate}.log`): không `--sandbox` ⇒ con
> `NoNewPrivs=0/Seccomp=0/CapEff=0` + ghi tự do; có `--sandbox` ⇒ `NoNewPrivs=1/Seccomp=0/CapEff=0`,
> ghi vào thư mục **không grant** bị chặn (`RC=2`), grant `cap[Dir](write)` ⇒ ghi được (`RC=0`),
> interp≡VM byte logic, ổn định 5/5 trước/sau gate. **Seccomp/namespace/capability-drop không nằm
> trong hợp đồng** (`SPEC.md:675`, `ViScript-thiet-ke.md:1645`, `HOST-BAO-DAM.md`) — không tự thêm;
> Landlock chỉ Linux. Gate `3965/3965`, 4 skip, R8 39/40, 0 dòng mã đổi, không nợ mới.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, `vis-host-linux/**`, **không** đụng
  `agent/SO-NO.md` / `DECISIONS.md` / `QUEUE.md` / SPEC, **không** merge/push/tag.
- **Không diff `vis-diff`** (0 đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài,
  không lặp 3× full gate.
- Nguồn/driver repro + log nằm **ngoài repo** (`/home/ps/vistmp/st347b/`, `/home/ps/vislogs/st347b-*.log`)
  theo R7 ⇒ không thêm tệp vào cây; R8 giữ **39/40** trước và sau gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2, TMPDIR đĩa, 47,59 s | `/home/ps/vislogs/st347b-build.log`, sha256 `5a80359a27d5a7d771282234d936896cca6af517bfe0982a372a9e0bcf159094`; binary `9793fe48…` |
| Repro 5 ca + sha binary | A/D `0/0/0` + ghi được · B/C `1/0/0` + ghi bị chặn · E `1/0/0` + ghi được | `/home/ps/vislogs/st347b-repro-74.log`, sha256 `5e7ac8a8…`; 4 lần lặp pass1..pass3 ổn định |
| Repro lặp sau gate | byte-bằng logic **5/5** | `/home/ps/vislogs/st347b-repro-74-postgate.log`, sha256 `7064cf0c…`; binary `eec80e2e…` |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T18:52:02Z→18:55:47Z, 224,51 s) | `/home/ps/vislogs/st347b-gate-20261128T185202Z.log`, sha256 `a905675a296201364a1d86f9f2cb28cacc71cff84d3ff4eaea0e02d97d6027fa` |
| L0 nextest | **3965/3965 passed, 4 skipped**, 0 failed (`Summary [104.114s]`) | cùng log gate; `fmt/clippy/luật R1..R10/DAG 5 tầng + self-test/build/doc-examples/readme-examples` đều **OK** |
| Báo cáo | `report-check: PASS (37 báo cáo, 484 hàng QUEUE phủ đủ)` | cùng log gate |
| R8 (VD-290) | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = **39** trước và sau; `vis-cli/tests` cấp 1 = **8 ≤ 15**; self-test ca âm `ok 18 - R8 … bị bắt`) | `VD-290` |
| `vis-diff` | **không chạy** — 0 đổi mã | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước gate; sau gate chỉ thêm journal này; 0 tệp `crates/`, 0 fixture, 0 dòng mã sản phẩm | — |

Môi trường cổng: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` (cargo/rustc 1.100.0),
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st347b/gate-tmp` (đĩa).
Đĩa đầu/cuối **15 G → 9,7 G** (> ngưỡng dừng 5 G). `ST-309` vẫn `BLOCKED`, **không** tag phát hành.
