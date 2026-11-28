<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-347a — Repro-first `#80`: `test --json` **cắt theo ký tự**, ≤200 ký tự (kể cả “…”) — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st347a`, worktree `/home/ps/viswt/st347a`, HEAD
  `6cccb611e231c699127e9479651babbd405889f1` (`[ST-00] VD-354: chot Song 35 … + VD-355 mo Song 36`).
  Lệnh giao ghi nền `main` `cf6c5902` (`[ST-00] QUEUE: them 4 hang ST-347a..d (VD-355)`): HEAD là
  **ancestor** của nền đó (trên HEAD có thêm 1 commit `[ST-00]` docs-only + 2 commit docs `ST-347d`),
  `git diff --name-only HEAD <nền>` chỉ chạm `agent/ACTIVE.md`, `agent/QUEUE.md`, `agent/ROADMAP.md`,
  `agent/STATE.md`, `agent/JOURNAL/st347d-…md` ⇒ **0 dòng mã** khác nhau giữa nền và HEAD. Trong lúc chạy
  `main` tiến tới `029c9ef4` (toàn docs) — worktree vẫn bám đúng mốc giao. **Không** đụng repo chính,
  **không** merge/push/tag.
- **Lane**: journal này + `/home/ps/vislogs/st347a-{build,repro-80,repro-80-pregate,repro-80-postgate,
  gate-20261128T184945Z}.log` + nguồn/driver ngoài repo `/home/ps/vistmp/st347a/repro80/` (R7).
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng `agent/SO-NO.md`
  (`#80` giữ nguyên trạng `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật `agent/DECISIONS.md`/
  `agent/QUEUE.md`, **không** diff.
- **Môi trường**: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`);
  build dùng `PATH=/home/ps/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/bin:$PATH`,
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st347a` — **đĩa**, không
  tmpfs; gate dùng `PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`, `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st347a-gate` (đĩa). Đĩa **16 G → 13 G** sau
  build+repro, **13 G → 11 G** sau gate (> ngưỡng dừng 5 G).

## 1. Repro (binary debug dựng trong worktree)

`cargo build --jobs 2 -p vis-cli --bin vis --offline` → `BUILD_EXIT=0` (29,99 s; log
`/home/ps/vislogs/st347a-build.log`). Binary `/home/ps/viswt/st347a/target/debug/vis`, sha256 trước gate
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** (đầu/cuối phép đo trùng nhau).

**Ca tối thiểu** — `vis test --json` với `test fn` gọi `assert false, "<chuỗi tiếng Việt>"` (R20a/VD-178,
thông điệp nằm trọn trong `message` JSON dạng `VS0501 assert thất bại: …`, tiền tố 24 ký tự). Nguồn/driver
nằm ngoài repo tại `/home/ps/vistmp/st347a/repro80/`, mỗi ca chạy cả hai đường interp (mặc định) và
`--vm`, lọc bằng `--filter`. stdout/stderr/exit + phân tích (số ký tự, số byte, dấu “…”) ghi tại
`/home/ps/vislogs/st347a-repro-80.log`, sha256
**`d2ef37e5ec346be21bf7d03848e84caca66723a6999b3f95638612c452963741`** (bản sao `-pregate.log` cùng sha).

| Ca | Tổng ký tự message | interp / VM | Kết quả `message` | Đọc |
|---|---|---|---|---|
| `dai_viet` | 274 (tiếng Việt đa-byte) | exit **1**, stderr rỗng, stdout byte-bằng | **200 ký tự / 254 byte**, có “…”; cắt đúng ranh giới scalar (`… xin chào thế …`) | **cắt theo KÝ TỰ, không phải byte** (nếu cắt theo byte thì đã ~100 ký tự) |
| `vua_201` | 201 | exit 1, stderr rỗng, byte-bằng | 200 ký tự / 254 byte, có “…”; giống hệt `dai_viet` | biên “vượt 1” ⇒ lấy 199 + “…”, đúng `≤200 kể cả dấu …` |
| `vua_200` | 200 | exit 1, stderr rỗng, byte-bằng | 200 ký tự / 252 byte, **không** có “…” | biên `≤200` ⇒ giữ nguyên, không thêm dấu cắt |
| `co_xuat_dong` | 268 (có cụm `\n\t`) | exit 1, stderr rỗng, byte-bằng | 200 ký tự / 252 byte, có “…”, không có ký tự điều khiển thô | một dòng + cắt; bổ sung với `\n`/`\t` **thật** trong nguồn: message vẫn một dòng, không có `\n`/`\r`/`\t` |
| `ascii_dai` | 274 (toàn `a`, đối chứng) | exit 1, stderr rỗng, byte-bằng | 200 ký tự / 206 byte, có “…” | cùng ngưỡng 200 ký tự bất kể đa-byte hay ASCII |
| `ngan` | 26 (đối chứng) | exit 1, stderr rỗng, byte-bằng | 26 ký tự / 30 byte, không “…” | ca ngắn không bị đổi |

**Ổn định sau gate**: chạy lại đủ 6 ca × 2 đường với binary sau gate
`/home/ps/viswt/st347a/target/debug/vis`, sha **`eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4`**
(khác sha trước gate do gate build lại với `PATH`/wrapper khác — cùng nguồn, cùng hành vi) ⇒ **12/12**
byte-kết-quả đúng kỳ vọng (exit 1, stderr rỗng, 200/252/206/26 ký tự, dấu “…” đúng chỗ), log
`/home/ps/vislogs/st347a-repro-80-postgate.log`, sha256
`5b3bbe9512748b05f3f11f0469ad8d43f924f88bf8ea9d072e678da905951a63`. Không ca nào treo/panic.

## 2. Đối chiếu nguồn & quyết định (giải thích phép đo)

1. **`crates/vis-cli/src/vistest.rs:74-83`** — `mot_dong()`: thay `\n`/`\r`/`\t` bằng dấu cách; `s.chars().count() <= 200`
   ⇒ trả nguyên; ngược lại `s.chars().take(199).collect()` rồi `push('…')` ⇒ **đúng 200 ký tự kể cả dấu cắt**,
   cắt theo **scalar Unicode** (`chars()`, không phải `bytes()`), không cắt giữa mã đa-byte. Đây chính là
   nội dung `#80` nêu như **yêu cầu**, không phải lỗi còn tồn.
2. **`crates/vis-cli/src/vistest/ca.rs:16,29-32`** — `Kq.hong()` gọi `mot_dong(&msg)` cho mọi nhánh (`test fn`,
   `.out`/`.err`/`.trap`/`.out_prefix`, quá hạn); `run.rs:426-430` đưa `kq.msg` vào `CaJson.message`.
   Vì vậy phép đo ở §1 đi qua đúng đường sản xuất JSON, không phải giả lập.
3. **`crates/vis-cli/tests/cli_it/json_ra.rs:4`** — hợp đồng ghi rõ “*test message một dòng ≤200 ký tự*”;
   các ca `(d)/(f)/(h)` trong cùng tệp khoá hình dạng `{total,ok,failed,cases[{name,ok,message}]}`, TAP không
   đổi khi không `--json`, và `name` tiếng Việt parse được.
4. **VD-113** (`agent/DECISIONS.md:865-866`): chốt `--json` cho `vis check`/`vis test`, khoá cố định, chỉ in
   JSON ra stdout, không cờ ⇒ TAP nguyên vẹn. `#80` là chi tiết tiêu chí của chính hợp đồng này (gắn `ST-101`),
   đã được hiện thực hoá trong `mot_dong()`.

Nói cách khác: `#80` mô tả đúng **hành vi mong muốn** và hành vi đó **đang chạy đúng** — không có gap cần vá,
không có CLI/SPEC nào hứa cắt 200 **byte** hay thiếu dấu “…”. Phép đo dùng tiếng Việt (mỗi ký tự 2–3 byte)
là phép thử phân biệt trực tiếp giữa cắt-theo-ký-tự và cắt-theo-byte.

## 3. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

Theo đúng quy tắc lệnh giao — *“Nếu đúng thiết kế/hết hạn ⇒ KHÔNG sửa mã, journal + commit … đề xuất A0 đóng
dạng đúng thiết kế/hết hạn”* — verdict là **đúng thiết kế / hết hạn**. Blast radius = **0** (không đổi mã,
không đụng sổ nợ/fixture/API/SPEC, không đụng repo chính) ⇒ **không** vào diện DỪNG HOLD; **không** có gap
cần A0 vá gấp. Builder giữ `#80` nguyên trạng `mở` để A0 chốt bằng commit `[ST-00]` riêng (VD-279).

**Đề xuất A0** (không tự áp): đóng `#80` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế trong
`agent/SO-NO.md` §4:

> `…đúng thiết kế / hết hạn — mot_dong() (vis-cli/src/vistest.rs:74-83) đã cắt theo CHAR (chars().take(199)
> + '…'), ≤200 ký tự kể cả dấu cắt, thay \n\r\t bằng dấu cách; VD-113 chốt hợp đồng --json. Repro ST-347a
> (binary 9793fe48…/eec80e2e…, 6 ca × interp+VM, log st347a-repro-80{,-postgate}.log): message 274 ký tự
> tiếng Việt → đúng 200 ký tự / 254 byte + '…'; 201 → 200 + '…'; đúng 200 → giữ nguyên không '…'; ASCII
> đối chứng cùng ngưỡng; interp ≡ VM byte-bằng, ổn định 12/12 sau gate. Không sửa mã, không nợ mới.`

## 4. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật
  `DECISIONS.md`/`QUEUE.md`, **không** merge/push/tag.
- **Không chạy `vis-diff`** (0 đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài,
  không lặp 3× full gate.
- Nguồn/driver repro và log nằm **ngoài repo** (`/home/ps/vistmp/st347a/...`, `/home/ps/vislogs/st347a-*.log`)
  theo R7 ⇒ không thêm tệp vào cây; R8 giữ **39/40** trước và sau gate.

## 5. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2, TMPDIR đĩa, 29,99 s | `/home/ps/vislogs/st347a-build.log`; binary sha `9793fe48…` |
| Repro 6 ca × 2 đường + sha binary | 200 ký tự/254 byte + “…” cho message >200 (tiếng Việt), 200 biên không “…”, ASCII đối chứng, interp ≡ VM byte-bằng | `/home/ps/vislogs/st347a-repro-80.log`, sha `d2ef37e5…` |
| Repro lặp sau gate | **12/12** đúng kỳ vọng, binary sha `eec80e2e…` | `/home/ps/vislogs/st347a-repro-80-postgate.log`, sha `5b3bbe95…` |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T18:49:45Z→18:53:10Z) | `/home/ps/vislogs/st347a-gate-20261128T184945Z.log`, sha256 `e5c00a1dba1558145fb0545076dba80171b1a7b246893fa1a038930784a2b29b` |
| L0 nextest | **3965/3965 passed (2 slow), 4 skipped**, 0 failed (`Summary [121.080s]`) | cùng log gate |
| `check` + luật R1..R10 | **PASS** (`--- fmt: OK`, `--- clippy: OK`, `--- luật R1..R10: OK`, `--- DAG 5 tầng: OK`, `--- DAG self-test: OK`, `--- self-test case âm: OK`, `--- toolchain: OK`, `--- build: OK`, `--- doc-examples: OK`, `--- readme-examples: OK`, `vis-dev check: PASS`) | cùng log gate |
| Báo cáo | `report-check: PASS (37 báo cáo, 484 hàng QUEUE phủ đủ)` | cùng log gate |
| R8 | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = 39 trước và sau; `vis-cli/tests` cấp 1 = 8 ≤ 15) | `VD-290` |
| `vis-diff` | **không chạy** — 0 đổi mã | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước/sau gate (`git status --short` rỗng); 0 tệp `crates/`, 0 fixture, 0 dòng mã sản phẩm | — |
