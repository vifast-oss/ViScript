<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-359b — repro-first phần map của nợ `#9`: `map.get_or`/`map.remove` vẫn hardcode `Ty::Str` — **GAP THẬT (lệch kiểu), giữ nợ `mở`, `gap can A0`**

- **Nhánh** `plan/st359b`, worktree `/home/ps/viswt/st359b`, HEAD
  `57a1e31231bfb3f9fd657c205ed1d9ca99124822` (`[ST-00] VD-378: chot Song 47 (dong #101/#77,
  so 9/186) + VD-379 mo Song 48`). Nền giao `main` `aeaedfa3bd06ba6357f211b736eff34ba5ad6205`
  (`[ST-00] QUEUE: them 4 hang ST-359a..d`, VD-379) là **con trực tiếp** của HEAD
  (`git log HEAD..aeaedfa3` = đúng 1 commit docs-only, `git log aeaedfa3..HEAD` rỗng). Trong lúc
  chạy, `main` tiến thêm 2 commit docs-only (`08e251a0` ST-359d docs + `c378afad` REVIEW merge) ⇒
  `git log HEAD..main` = 3 commit **docs-only**, `git log main..HEAD` rỗng, `git merge-base main
  HEAD` = HEAD, `git diff HEAD..main` chỉ 5 tệp `agent/*.md`, `git diff main...HEAD` rỗng ⇒ **0 dòng
  mã sản phẩm** trên nhánh. **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal này nằm trong repo; mọi driver/log **ngoài repo** (R7):
  `/home/ps/vislogs/st359b-repro-driver.sh`,
  `/home/ps/vislogs/st359b-repro-2026-11-28T21:55:45Z.log`,
  `/home/ps/vislogs/st359b-build.log`, `/home/ps/vislogs/st359b-gate-2026-11-28T21:55:57Z.log`.
  **0 dòng mã sản phẩm**, **0 test mới**, **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** = 38 tệp
  `crates/*/tests/` cấp 1 + 1 `vis-host-linux/tests/`; `crates/vis-cli/tests` **8/15**). **Không**
  sửa `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); nợ `#9` giữ nguyên `mở`.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` với `RUSTUP_TOOLCHAIN=1.100.0` (`/usr/bin/cargo` 1.93.1 ⇒ không dùng);
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vistmp/st359b/{build-tmp,gate-tmp}` (**đĩa**, không tmpfs — `/tmp` chỉ 4,7 G).
  Đĩa đầu **14 G** → cuối **7,7 G** (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk). `ST-309` vẫn
  `BLOCKED`.

## 1. Repro — ca tối thiểu (`agent/SO-NO.md:96`, nợ `#9`, phần map)

Binary dựng **trong worktree** (`cargo build --offline --jobs 2 -p vis-cli --bin vis`,
`BUILD_EXIT=0`, 23,89 s), sha256
`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` — **trùng hệt** binary baseline
ST-357b/ST-355b ⇒ nguồn không đổi; `vis --version` ⇒ `vis 0.6.0`. Driver
`/home/ps/vislogs/st359b-repro-driver.sh`, nguồn ca `/home/ps/vistmp/st359b/repro/*.vis`, log tổng
hợp stdout/stderr/exit + sha binary/nguồn/output:
`/home/ps/vislogs/st359b-repro-2026-11-28T21:55:45Z.log`. Mọi ca chạy **không ssh**.

| Ca | Lệnh | exit | stdout / stderr | Đọc |
|---|---|---|---|---|
| `baseline_int` — map khoá `int`, `contains_key(m,2)` + `m[2]` | `check` / `run` / `run --vm --no-cache` | **0 / 0 / 0** | `{1: a, 2: b}` / `true` / `b` | đường **generic** (`Var(1)`) chạy được với khoá `int`; interp≡VM **byte-bằng** |
| `getor_int` — `map.get_or(m, 2, "z")` | `check` | **1** | `not ok 1`; `# VS0412 6:11 \`std.map.get_or (đối số 2)\`: cần \`str\`, được \`int\`` | **lệch kiểu** đúng chữ ký hardcode |
| | `run` (interp) | **2** | stderr `getor_int.vis:6:11: error VS0412: … cần \`str\`, được \`int\`` | chặn tĩnh trước khi chạy |
| | `run --vm --no-cache` | **2** | stderr **y hệt** interp | interp≡VM **byte-bằng** (cùng `VS0412`, cùng span `6:11`) |
| `remove_int` — `map.remove(m, 2)` | `check` / `run` / `run --vm` | **1 / 2 / 2** | `VS0412 6:11 \`std.map.remove (đối số 2)\`: cần \`str\`, được \`int\`` (cả 3) | **lệch kiểu**; interp≡VM **byte-bằng** |
| `getor_str` (đối chứng) — khoá `str` | `check` / `run` / `run --vm` | **0 / 0 / 0** | `1` / `9` | đường `str` hợp lệ, byte-bằng |
| `remove_str` (đối chứng) — khoá `str` | `check` / `run` / `run --vm` | **0 / 0 / 0** | `{"b": 2}` → `{"a": 1, "b": 2}` | byte-bằng; **thứ tự chèn sau xoá đúng SPEC §4.9** |

**Trả lời câu hỏi repro**: hardcode `Ty::Str` **có gây lệch kiểu** (`VS0412` ở cả `check` lẫn
`run`, khoá `int` bị từ chối trong khi `contains_key`/index nhận generic), nhưng **KHÔNG gây lệch
parity interp≠VM** — cả hai engine cùng chặn ở tyck, exit/stdout/stderr byte-bằng và cùng span
`6:11`. Vế "thứ tự khoá map" của `#9` tiếp tục đúng SPEC §4.9 (đối chứng `remove_str`).

## 2. Kết luận: **gap thật — GIỮ NỢ `mở`, KHÔNG tự đổi API/SPEC**

Bằng chứng mã khớp repro:

- `crates/vis-hir/src/stdlib/registry.rs:152-158`: `is_empty`/`contains_key`/`keys`/`values`/`merge`
  dùng `Ty::Var(1)` generic, nhưng `MapGetOr` (`:157`) và `MapRemove` (`:158`) **hardcode `Ty::Str`**
  ở đối số 2 — nguồn trực tiếp của `VS0412` lúc check. (`crates/vis-types/tests/types_it/stdlib_ty.rs:945-946`
  cũng ghi chữ ký `Ty::Str` cho 2 hàm này.)
- `crates/vis-runtime/src/stdlib/dispatch/map.rs:29-40`: `MapGetOr` gọi `chuoi(name, &args[1], 1,
  span)?` rồi dựng `Value::Str(k.to_string())`; `MapRemove`.route sang `chung::map_remove`.
- `crates/vis-runtime/src/stdlib/helper.rs:363-367`: `map_remove` cũng dựng
  `Value::Str(chuoi(...)?.to_string())` rồi `Rc::make_mut(&mut a).remove(&k)`.
- `crates/vis-runtime/src/stdlib.rs:129-131`: cả hai route chung vào `dispatch::map::goi` (đường
  stdlib dùng chung shell) — sửa đụng nhiều chỗ.

Đây là **gap thiết kế có chủ đích**, không phải lỗi cơ học: muốn `get_or`/`remove` nhận khoá generic
phải đổi **đồng thời** chữ ký registry + tyck + dispatch/helper + SPEC (`SPEC.md`/`SPEC-lex.md`) +
ca conformance. Kết quả **trùng** phần B của `ST-334b` và journal `ST-335b` — nay **tái lập độc lập**
trên nền mới (HEAD `57a1e312`, sau VD-378/VD-379; binary cùng nguồn với ST-357b) ⇒ nợ vẫn còn
nguyên, **không hết hạn**. Phần `sort_by` của `#9` đã sửa parity ở `ST-335a` (VD-332) — không mở lại.

## 3. Blast radius — **DỪNG HOLD cho Builder**, chờ A0

Đụng cùng lúc: `vis-hir/src/stdlib/registry.rs` + `vis-types` tyck + `vis-runtime` dispatch/helper
(lõi dùng chung shell) + `agent/API-STD.txt` + `docs/SPEC.md`/`SPEC-lex.md` + conformance/parity
interp↔VM + `vis-diff` 100k + gate 3 OS. Cần A0 chốt câu hỏi thiết kế: **"`get_or`/`remove` nhận
khoá generic `Var(1)`, hay `str`-only là có chủ đích?"** Theo lệnh (VD-289 chế độ Phát triển Kiến
trúc): **không** tự mở rộng API/SPEC; **không** đổi chữ ký công khai. Builder dừng ở đây: **0 dòng
mã đổi**, không test/fixture mới, không chạy `vis-diff` (`lech` = **N/A** khi 0 đổi mã), không đụng
sổ nợ/DECISIONS/QUEUE, không merge/push/tag.

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` với `TMPDIR=/home/ps/vistmp/st359b/gate-tmp`, `CARGO_BUILD_JOBS=2`,
`CARGO_PROFILE_DEV_DEBUG=0`, log `/home/ps/vislogs/st359b-gate-2026-11-28T21:55:57Z.log`
(2026-11-28T21:55:57Z UTC) ⇒ **PASS, `GATE_EXIT=0`**:

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG 5 tầng: OK` (23 crate/5 tầng, 0 cạnh cấm), `DAG self-test: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK` (R8 case 16/18 “bị bắt”), `build: OK`, `doc-examples: OK` (31 khối), `readme-examples: OK` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, 532 hàng QUEUE phủ đủ) |
| L0 nextest + doc-test | `3965 tests run: 3965 passed, 4 skipped` (66 binaries, `Summary [69.785s]`); doc-tests `vis_interp` 2/2, `vis_syntax` 1/1, `vis_types` 2/2, 0 fail |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

**Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng
compiler/runtime/VM (VD-289) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi mã**: `git status --porcelain`
và `git diff --stat main...HEAD` rỗng trước và sau gate (chỉ tệp journal này trước khi commit); R8
**39/40**, 0 tệp `.rs` cấp 1 mới. Cùng số **3965/3965, 4 skip** với mốc VD-378 ⇒ không hồi quy.

## 5. Đề xuất Agent 0 (không tự áp)

Giữ nợ `#9` **mở**; khi mở task riêng, chốt riêng phần map:

1. **(a)** mở rộng `map.get_or`/`map.remove` sang `Var(1)` — sửa registry + tyck +
   `dispatch/map.rs` + `stdlib/helper.rs` + `API-STD.txt` + SPEC + ca conformance, kèm `vis-diff`
   100k (`lech=0`) và gate 3 OS; hoặc **(b)** giữ `str`-only dạng **có chủ đích** bằng VD mới, ghi rõ
   `VS0412` ở đối số 2 là hợp đồng thiết kế, không phải lỗi.
2. Các tiểu mục khác của `#9` (`sort_by` parity — `ST-335a`/VD-332; thứ tự khoá — đúng SPEC §4.9)
   không mở lại ở lát này; A0 gộp quyết định chung khi chốt `#9`.

---

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st359b-build.log` | `59d35eda65317b23603d507d081e109592a908c933c7026b783934bbc71ab26c` |
| `target/debug/vis` | `9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` |
| `/home/ps/vislogs/st359b-repro-driver.sh` | `68f42382da80379852e33e3c61b63f599f4bd6c07eff5cd053d1e983da0737c9` |
| `/home/ps/vislogs/st359b-repro-2026-11-28T21:55:45Z.log` | `b75e19ad2d91eabf56f72b7da3c343e318372423fed3e44d490fdea2d21eecc9` |
| `/home/ps/vislogs/st359b-gate-2026-11-28T21:55:57Z.log` | `4883614af7c4765a41437afca8c53e6d0490695cb736d1d4fc42d199f33fe21f` |
| `repro/baseline_int.vis` | `dc8e976f968015d767cc3f1bdcf4d0f433c8e74202de4d5f018eb247655c4793` |
| `repro/getor_int.vis` | `97d412b68d2989c939d74a26a4ae1bdfb5b782189274bf99fe1c422267e80aa7` |
| `repro/remove_int.vis` | `3d65e831e98ad2605729887199259ea047bc0f5dccdf9780d0d5569af54928e7` |
| `repro/getor_str.vis` | `084c9cf1f6bd24303a573b8b41bf0d299615f1cdda351bbe27470aced85ffcac` |
| `repro/remove_str.vis` | `75dc1b68685c00734f4b61a31c022be4556f4e80ab8ac9ce5a8534c0d4da2cc3` |

## 6. Bàn giao

- Commit: `[ST-359b] journal: #9 gap can A0` (chỉ tệp journal này).
- Repro: `/home/ps/vislogs/st359b-repro-2026-11-28T21:55:45Z.log` — gap `VS0412` tái lập, lệch kiểu
  có / parity interp≠VM không.
- Gate: `/home/ps/vislogs/st359b-gate-2026-11-28T21:55:57Z.log` — PASS 3965/3965, 4 skip, exit 0.
- Disk cuối **7,7 G** (> 5 G) ⇒ không HOLD. Không merge/push, repo chính nguyên vẹn.
