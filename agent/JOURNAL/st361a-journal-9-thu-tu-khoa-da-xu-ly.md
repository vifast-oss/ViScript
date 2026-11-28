<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-361a — repro-first `#9` **góc MỚI: thứ tự khoá map** — **ĐÃ XỬ LÝ / đúng SPEC §4.9, 0 gap ở góc này; `#9` vẫn GIỮ MỞ do góc `get_or`/`remove` (ST-359b)**

- **Nhánh** `plan/st361a`, worktree `/home/ps/viswt/st361a`, HEAD
  `8de6ea917b12b1ceac29ba41062f3358ca3be8e3` (`[ST-00] VD-382: chot Song 49 (khong dong no,
  so 8/187) + VD-383 mo Song 50`). Nền giao `main`
  `a5556a1a676951516117b5268ddd887599ebdff6` (`[ST-00] QUEUE: them 4 hang ST-361a..d`, VD-383)
  là **con trực tiếp** của HEAD (`git log HEAD..main` = đúng 1 commit docs-only, `git log main..HEAD`
  rỗng, `git merge-base main HEAD` = HEAD, `git diff main...HEAD` rỗng) ⇒ **0 dòng mã sản phẩm**.
  **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Góc được đo**: `agent/SO-NO.md:96`, nợ `#9` — **phần "thứ tự khoá map"**, **KHÁC** góc
  `map.get_or`/`map.remove` hardcode `Ty::Str` đã đo ở `ST-359b` (VD-380). Sổ đã ghi sẵn
  "Thứ tự khoá đã đúng SPEC §4.9" — lát này **tái lập độc lập bằng thực thi**, không suy đoán từ sổ.
- **Lane**: journal này nằm trong repo; mọi driver/log **ngoài repo** (R7):
  `/home/ps/vislogs/st361a-repro-driver.sh`,
  `/home/ps/vislogs/st361a-repro-2026-11-28T22:27:59Z.log`,
  `/home/ps/vislogs/st361a-build.log`, `/home/ps/vislogs/st361a-gate-2026-11-28T22:28:13Z.log`.
  **0 dòng mã sản phẩm**, **0 test mới**, **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** = 39 tệp
  cấp 1 trong `crates/*/tests/` + `vis-host-linux/tests/`; `crates/vis-cli/tests` **8/15**).
  **Không** sửa `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); nợ `#9` giữ nguyên `mở`.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` với `RUSTUP_TOOLCHAIN=1.100.0` (`/usr/bin/cargo` 1.93.1 ⇒ không dùng);
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vistmp/st361a/{build-tmp,gate-tmp}` (**đĩa**, không tmpfs — `/tmp` chỉ 4,7 G).
  Đĩa đầu **14 G** → cuối **9,1 G** (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk). `ST-309` vẫn
  `BLOCKED`.

## 1. Repro — 5 ca, `check` / interp / `--vm`, so byte

Binary dựng **trong worktree** (`cargo build --offline --jobs 2 -p vis-cli --bin vis`,
`BUILD_EXIT=0`, 26,26 s), sha256 lúc chạy repro
`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` — **trùng hệt** binary build
ST-359b ⇒ nguồn không đổi; `vis --version` ⇒ `vis 0.6.0`. Driver
`/home/ps/vislogs/st361a-repro-driver.sh`, nguồn `/home/ps/vistmp/st361a/repro/*.vis`, log tổng hợp
stdout/stderr/exit + sha binary/nguồn/output:
`/home/ps/vislogs/st361a-repro-2026-11-28T22:27:59Z.log`. Mọi ca chạy **không ssh**.

| Ca | Lệnh | exit | stdout / stderr | Đọc theo `SPEC.md §4.9` |
|---|---|---|---|---|
| `order_main` — **ca bắt buộc** `{"b":1,"a":2,"c":3}` | `check` / `run` / `run --vm --no-cache` | **0 / 0 / 0** | `{"b": 1, "a": 2, "c": 3}` / `[b, a, c]` / `[1, 2, 3]` | `show`, `keys()`, `values()` **đều theo thứ tự chèn**; interp≡VM **byte-bằng** |
| `order_dup_dynamic` — khoá trùng **tính toán** (`id("a")` lặp) | `check` / `run` / `run --vm` | **0 / 0 / 0** | `{"a": 9, "b": 2, "c": 3}` / `[a, b, c]` / `m["a"] = 9` | runtime **last-wins**, giữ khoá gốc **và vị trí chèn đầu** đúng chữ; byte-bằng |
| `order_remove_set` — `remove` rồi `merge` khoá mới | `check` / `run` / `run --vm` | **0 / 0 / 0** | `{"a":1,"b":2,"c":3}` → `{"a":1,"c":3}` → `{"a":1,"c":3,"b":9}` / keys `[a, c, b]`; `m` gốc **không đổi** | `remove` giữ thứ tự còn lại, khoá mới **chèn cuối**; map là giá trị (CoW); byte-bằng |
| `order_dup_static` (đối chứng âm) — `{"a":1,"a":2}` | `check` / `run` / `run --vm` | **1 / 2 / 2** | `# VS0412 5:22 khoá map literal trùng xác định được tĩnh (VD-242 §3.4)` (check) / cùng `VS0412`, span `5:22` trên stderr (run) | chặn tĩnh đúng hợp đồng; interp≡VM **byte-bằng** |
| `order_many` — 8 khoá ghi ngược `h…a` (kích hoạt chỉ mục băm lười `ST-315b`) | `check` / `run` / `run --vm` | **0 / 0 / 0** | `{"h": 8, "g": 7, …, "a": 1}` / `[h, g, f, e, d, c, b, a]` | thứ tự chèn giữ nguyên **khi đã có băm**; byte-bằng |

**Trả lời câu hỏi repro**: thứ tự khoá map **ổn định, đúng `SPEC.md §4.9` và parity interp≡VM byte-bằng
trong cả 5 ca / 3 chế độ**. Không có lệch thứ tự, không có lệch `show`↔`keys()`↔`values()`, không có
khác biệt interp–VM kể cả khi chỉ mục băm đã được xây (`order_many`). Không repro được gap ở góc này.

Bằng chứng mã khớp repro (không sửa): `crates/vis-core/src/value/map.rs:13` (Q3: `Show`/`keys()`
theo thứ tự chèn, `remove` bỏ mục, `insert` chèn cuối), `:210-221` (`iter`/`keys`/`values` đều đi
qua `self.entries` — `Vec` giữ thứ tự). Conformance có sẵn `test/conformance/stdlib/edge_map/thu-tu.vis`,
`remove-merge-thu-tu.vis`, `khoa-khong-bac-cau.vis` cùng hợp đồng — lát này **không** mở lại chúng.

> Ghi chú binary: sau gate, `target/debug/vis` có sha `eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4`
> (trùng binary repro ST-359b) thay vì `9793fe48…` lúc repro — cùng nguồn `8de6ea91`; `git status`
> và `git diff main...HEAD` rỗng trước và sau gate; khác sha là hệ quả rebuild/cargo, **không** phải đổi mã.

## 2. Kết luận: **góc "thứ tự khoá" ĐÃ XỬ LÝ — KHÔNG sửa mã, KHÔNG mở nợ mới**

- Góc này **hết hạn/đúng thiết kế** (VD-289 chế độ Phát triển Kiến trúc): không có gì để vá.
  Theo lệnh, **KHÔNG** đổi runtime/compiler/VM, **KHÔNG** thêm test/fixture, **KHÔNG** chạy
  `vis-diff` (`lech` = **N/A** khi 0 đổi mã), **KHÔNG** đụng sổ nợ/DECISIONS/QUEUE.
- **`#9` vẫn `mở`**: phần `get_or`/`remove` hardcode `Ty::Str` là gap thật, đã tái lập ở `ST-359b`
  (VD-380) và **chưa** được A0 chốt (chọn `Var(1)` hay giữ `str`-only có chủ đích). Phần `sort_by`
  đã sửa parity ở `ST-335a` (VD-332). Góc thứ tự khoá ở lát này chỉ **củng cố bằng chứng**, không
  thay trạng thái sổ.

## 3. Đề xuất Agent 0 (không tự áp)

A0 có thể **đóng riêng góc "thứ tự khoá map" của `#9`** với caveat: "đúng `SPEC §4.9`, repro 5 ca
interp≡VM byte-bằng; **KHÔNG** tuyên bố đóng toàn bộ `#9`". Hồ sơ: journal này + log repro
`/home/ps/vislogs/st361a-repro-2026-11-28T22:27:59Z.log`. Phần `get_or`/`remove` giữ nguyên chờ
quyết định từ `ST-359b` (a) mở rộng `Var(1)` — sửa registry + tyck + `dispatch/map.rs` +
`stdlib/helper.rs` + `API-STD.txt` + SPEC + conformance, kèm `vis-diff` 100k/gate 3 OS; hoặc
(b) giữ `str`-only bằng VD mới. **`#9` chỉ đóng khi A0 gộp chốt cả 3 vế**.

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` với `TMPDIR=/home/ps/vistmp/st361a/gate-tmp`, `CARGO_BUILD_JOBS=2`,
`CARGO_PROFILE_DEV_DEBUG=0`, log `/home/ps/vislogs/st361a-gate-2026-11-28T22:28:13Z.log`
(2026-11-28T22:28:13Z UTC) ⇒ **PASS, `GATE_EXIT=0`**:

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG 5 tầng: OK`, `DAG self-test: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK` (R8 case 16/18 “bị bắt”), `build: OK`, `doc-examples: OK` (31 khối), `readme-examples: OK` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, 540 hàng QUEUE phủ đủ) |
| L0 nextest + doc-test | `3965 tests run: 3965 passed, 4 skipped` (`Summary [73.504s]`); doc-tests `vis_interp` 2/2, `vis_types` 2/2, 0 fail |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

**Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng
compiler/runtime/VM (VD-289) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi mã**: `git status --porcelain`
và `git diff --stat main...HEAD` rỗng trước và sau gate (chỉ tệp journal này trước khi commit); R8
**39/40**, 0 tệp `.rs` cấp 1 mới. Cùng số **3965/3965, 4 skip** với mốc VD-382/ST-359b ⇒ không hồi quy.

## 5. Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st361a-build.log` | `39b12110ffe16c607c705aaf30da9ab99803772c681a43936208017fbe148388` |
| `target/debug/vis` (lúc repro) | `9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` |
| `target/debug/vis` (sau gate rebuild) | `eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4` |
| `/home/ps/vislogs/st361a-repro-driver.sh` | `37c86a55c7b494884e6d212e0efe6d441e3a69b3897e4e737adedff258cbc067` |
| `/home/ps/vislogs/st361a-repro-2026-11-28T22:27:59Z.log` | `894bf14f96add008d15be9a5266b3cf6e720acc864461f72c38a62d81d0cf7c7` |
| `/home/ps/vislogs/st361a-gate-2026-11-28T22:28:13Z.log` | `a780e350afa1e99fcb421c5fb03badbcc65a4cfbe9115ae06ee4d6a855a84780` |
| `repro/order_main.vis` | `606e65eb857dceb94b47491a2947730da7a1bf56aa0cbbb5f35d35042d201f26` |
| `repro/order_dup_dynamic.vis` | `3ce0b05ebc41ec95e452f8ba53776a9339b645ff1c0694e12104e6f753aa3a49` |
| `repro/order_remove_set.vis` | `0f459034a871230817df95a97ce2f0880b87b1aa05b6b055b1adc6ba98431d37` |
| `repro/order_dup_static.vis` | `ce2bef693a5aecfd7a9fd20ab14f979b17c75a7e3cdcfe6d17f03e36778b8821` |
| `repro/order_many.vis` | `04bd1390889c230457e269a85f61b880ce4399f5db2a304ffd040a39865bb156` |

## 6. Bàn giao

- Commit: `[ST-361a] journal: #9 thu-tu-khoa da xu ly` (chỉ tệp journal này).
- Repro: `/home/ps/vislogs/st361a-repro-2026-11-28T22:27:59Z.log` — thứ tự khoá đúng SPEC §4.9 ở
  cả 5 ca; `BYTE_EQUAL` 5/5; gap **không** tái lập; 0 đổi mã.
- Gate: `/home/ps/vislogs/st361a-gate-2026-11-28T22:28:13Z.log` — PASS 3965/3965, 4 skip, exit 0.
- Disk cuối **9,1 G** (> 5 G) ⇒ không HOLD. Không merge/push/tag, repo chính nguyên vẹn.
