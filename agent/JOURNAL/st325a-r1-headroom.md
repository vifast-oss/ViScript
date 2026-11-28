<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-325a — R1 headroom: tách `stdlib.rs` dispatch theo miền

- **Ngày**: 2026-11-28 · **Vai**: Builder (Agent 2) · **Nhánh**: `plan/st325a`
- **Nền**: `main` @ `37ae9c35` (`[ST-00] VD-311: mo Song 14 (ST-325a/b/c/d)`)
- **Worktree**: `/home/ps/viswt/st325a` — **không** chạm repo chính, **không** merge/push.
- **Nguồn**: `agent/QUEUE.md` hàng ST-325a + `r1-headroom-20261126T224448Z.md` §3.4/§4.4.
- **Trạng thái**: mã + 6 cổng + diff 100k + clippy + test **PASS**; chờ Gatekeeper (Agent 1) audit.

## 0. TL;DR

Chuyển **nguyên văn** thân `call_by_id` (~880 dòng) sang 6 tệp `stdlib/dispatch/`.
`stdlib.rs` còn router vét cạn (182 dòng, trong đó router 84). **Compile-time exhaustiveness
được giữ nguyên**: router là `match id` **không `_ =>`**, nên thêm biến thể `StdId` mới ⇒ rustc
bắt sửa ngay tại `call_by_id`. Mỗi miền có nhánh dự phòng `unreachable!()` (lỗi nội bộ rõ,
không im lặng). API std vẫn **167** hàm; không đổi opcode/VBC1/cache; 0 helper/hằng cũ bị sửa.

| Tệp | Trước | Sau |
|---|---:|---:|
| `crates/vis-runtime/src/stdlib.rs` | 976 | **182** |
| `stdlib/dispatch/str.rs` | — | **255** |
| `stdlib/dispatch/list.rs` | — | **243** |
| `stdlib/dispatch/map.rs` | — | **44** |
| `stdlib/dispatch/time_json.rs` | — | **51** |
| `stdlib/dispatch/fsnet.rs` | — | **45** |
| `stdlib/dispatch/sqlite.rs` | — | **260** |
| `stdlib/dispatch/mod.rs` | — | 14 |
| `stdlib/str/split.rs` | — | +23 (`strsplit::goi`) |

`str` lệch 1 nhánh: thân `StdId::StrSplit` (11 dòng) chuyển vào `stdlib/str/split.rs::strsplit::goi`
để giữ `dispatch/str.rs` ≤ 260 — vẫn **nguyên văn**, cùng hợp đồng `sep` rỗng ⇒ tách theo scalar.
Hiệu chỉnh cơ học duy nhất trong 6 miền: `&args` → `args` (tham số đã là `&[Value]`, tránh
`needless_borrow`), `&mut args` → `args` trong `map`, và bỏ `let name` thừa ở `fsnet`.

## 1. Commit theo miền (mỗi miền 1 commit + gate riêng)

| # | Commit | Miền | Dòng | Gate |
|---:|---|---|---:|---|
| 1 | `eceec0ba` | `str` | 255 | `st325a-gate-1-str.log` PASS |
| 2 | `65f5142b` | `list` | 243 | `st325a-gate-2-list.log` PASS |
| 3 | `ac5f0777` | `map` | 44 | `st325a-gate-3-map.log` PASS |
| 4 | `f8c3da3c` | `time_json` | 51 | `st325a-gate-4-time_json.log` PASS |
| 5 | `807ab661` | `fsnet` | 45 | `st325a-gate-5-fsnet.log` PASS |
| 6 | (commit cuối) | `sqlite` + journal | 260 | `st325a-gate-6-sqlite.log` PASS |

Mỗi trạng thái trung gian đều biên dịch được và qua `./vis-dev gate --fast` — cô lập lỗi theo miền.

## 2. Kiểm chứng

Mọi lệnh trong worktree, `PATH=/home/ps/.cargo/bin:$PATH` (cargo/rustc **1.100.0** theo
`rust-toolchain.toml`), `TMPDIR=/home/ps/vislogs/tmp-st325a` (**đĩa** nvme, không tmpfs),
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, **không clean**.
Disk `/` lúc commit: **26 G available** (> ngưỡng dừng 5 G) — không kích hoạt dừng.

| Lệnh | Kết quả | Log / sha256 (8 đầu) |
|---|---|---|
| `./vis-dev gate --fast` ×6 (mỗi miền) | **PASS rc 0** — fmt/clippy/R1..R10/DAG/self-test/build/doc-examples + L0 | `st325a-gate-{1-str,2-list,3-map,4-time_json,5-fsnet,6-sqlite}.log` · `2016fa8a`, `6bb8c2a0`, `db8413d0`, `63aa37a0`, `060fe1df`, `10bfdc92` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **lech=0** (100000 ca; 94425 chạy, 5575 lỗi tĩnh; seed 3523158054; 64,2 s) | `st325a-vis-diff-100k.log` · `2c4cfb53` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS rc 0**, 0 warning | `st325a-clippy.log` · `63bd8a3a` |
| `cargo test -p vis-runtime -p vis-cli` | **PASS** — 524 + 254 + 500 + 125 + 287 + 290 + 3 + 1 (0 failed) | `st325a-cargo-test-runtime-cli.log` · `a2d47c37` |
| `cargo test -p vis-conformance --test lib_api_it api_std_khop_code` | **PASS 1/1** (API_STD = 167) | `st325a-api-std.log` · `b511243f` |

**Vét cạn compile-time**: `sed -n '/pub fn call_by_id/,/^}/p' … | grep '_ =>'` → **0**;
4 test trong `stdlib/stdid_tests.rs` (kể cả `std_id_dem_that_va_dispatcher_khong_co_nhanh_bat_tat_ca`)
đều **PASS**. So sánh `difflib` thân 6 miền với `git show 37ae9c35:…`: 5/6 **delta 0**, riêng
`str` chỉ 1 delta là nhánh `StrSplit` chuyển sang `strsplit::goi`.

## 3. Luật & phạm vi

- **R1**: 0 tệp > 1500; tệp lớn nhất nay `sqlite.rs` **260** (≤ mục tiêu 260 của đề bài).
- **R8**: tổng `.rs` cấp 1 `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**; riêng
  `crates/vis-cli/tests/` = **8/15**. **0** tệp test cấp 1 mới.
- **0 `unsafe`**, **0 `TODO`** trong tệp đã đổi; 0 crate mới; 0 opcode/VBC1/cache đổi
  (`git diff --name-only` chỉ 9 tệp dưới `stdlib.rs`/`stdlib/`).
- Không đụng `agent/QUEUE.md`/`STATE.md`/`DECISIONS.md`; không merge/push; không đụng repo chính.

## 4. Kết luận

Di chuyển thuần tuý, 0 đổi ngữ nghĩa/API; exhaustiveness compile-time **không mất** (khác với
kịch bản rủi ro trong §4.4 báo cáo headroom). Cổng máy tái lập được **PASS** ở cả 6 mốc trung gian
và mốc cuối. Chờ Gatekeeper (Agent 1) audit rồi Agent 0 duyệt.
