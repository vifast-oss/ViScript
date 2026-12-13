<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kế hoạch Tối ưu & Thực thi Phát hành ViScript (`ST-827 → v0.5.0 → v0.5.1 → v0.6.0 → v1.0.0`)

> **Vai trò tệp**: Bản kế hoạch thực thi cập nhật cho **Agent 2** sau khi hoàn tất trọn vẹn **Pha 1 Core Soundness (`ST-806..813`, `SO-NO = 0/246`)** và **Pha 2 Cú pháp & Công thái học Sóng E (`ST-814..826`)**, cùng gói duyệt đầy đủ của Agent 0 tại **`VD-850..VD-862`** (`R160 §6` đã giải quyết **10/10** mục — **0 chặn A0 còn lại**).
> **Ngày cập nhật**: 2026-12-13 · **Báo cáo mốc**: [`reports/R160-viscript.md`](reports/R160-viscript.md) · **Chế độ phát hành**: **Mở khoá CÓ ĐIỀU KIỆN (`VD-862`)** cho chặng đóng băng `v0.5.0` (~1 ngày).
> **Luật bất biến**: 0 `unsafe` (R2) · 1 dep ngoài duy nhất `regex-lite` (`VD-521`) · `size_of::<Value>() == 32` · `VBC1 VERSION = 2` · `API-STD = 419/27` · `API-CODES = 57` · `R8 ≤ 40` (hiện `37/40`, **cấm thêm tệp `.rs` cấp 1** dưới `crates/*/tests/`) · `R1-mềm ≤ 1.000` (allowlist duy nhất `fast_exec.rs` 1.130) · commit tiếng Việt có dấu UTF-8 (`VD-453`) · tách `[ST-###]` mã khỏi `[ST-00]` sổ (`VD-279`).

---

## 0. Tổng kết đã hoàn thành & Gói quyết định A0 (`VD-850..VD-862`)

### 0.1 Đã hoàn tất & kiểm chứng xanh trên `main` (`ST-806..ST-826`)
- **Pha 1 Core Soundness (`ST-806..ST-813`)**: tách dự phòng R1-mềm (`ST-806`), chẩn đoán `enumerate` & kiểu dựng sẵn (`ST-807`), `self` thật mọi `impl` + kiểm gán phương thức (`ST-808`), đóng `#235` O(1) + vá `#225` (`ST-809`), đóng `#249` generic trait bounds `[T: Trait + ...]` (`ST-810`), vá `list[float]` rỗng `.sum()` + K3 ghi ngược `push` (`ST-811`), `const` nâng `Option` 1 lớp (`ST-812`), khép **`SO-NO = 0 mở / 246 đóng`** + mở rộng `vis-diff` (`ST-813`).
- **Pha 2 Cú pháp & Công thái học — Sóng E (`ST-814..ST-826`)**: 20 phương thức lõi `Option`/`Result` + vá soundness HOF (`ST-814..815`), sugar `bytes` (`ST-816`), pipe `|>` đa đối số + `_` (`ST-817`), `with` lồng đường dẫn chấm (`ST-818`), format spec mở rộng (`ST-819`), nối dòng `.method()`/`?.method()` (`ST-820`), `in`/`not in` (`ST-821`), cắt lát `xs[a..b]`/`..b`/`a..`/`a..=b` (`ST-822`), `Config()` toàn mặc định + unit variant theo `expect` (`ST-823`), REPL v2 (`ST-824`), chẩn đoán đa ngữ `MsgId` + `--lang` (`ST-825`), LSP inlay lambda + goto xuyên gói + VSIX dependency closure + grammar 40 từ khoá + CodeLens `vis.test.run` (`ST-826`).
- **Bằng chứng 3-OS mốc R160**: Linux `ps` (`gate --fast` PASS, `vis-host-linux` 21/21 Landlock, `vis-diff 100k` lech=0, `parity-sem --with-conformance` 1088/0), macOS `mps` (`4875/4875` nextest PASS tại `007cb5ab`), Windows `psvn` (`gate-windows-full3` rc=0 tại `cb4c6b62`).
- **Lưu ý kiểm toán quan trọng**: sau mốc `cb4c6b62`, đã có 4 commit mã VSCode (`6ee91c59..8f6669a7`) và sắp có thêm `ST-827` (`vis-lsp` + `bin/vis-release`) + `ST-828` (`bin/vis-wasm-sem`). Vì vậy **bắt buộc tái kiểm nhanh trên `H_code` đóng băng cuối cùng** ở cả 3 OS trước khi tạo tag `v0.5.0`.

### 0.2 Toàn bộ 10 mục A0 (`R160 §6`) đã chốt chính thức (`VD-850..VD-862`)

| Mục `R160 §6` | Quyết định A0 đã ghi (`DECISIONS.md`) | Hành động cho Agent 2 |
|---|---|---|
| `#1` Mở khoá `PAUSED` | **`VD-862` — Mở khoá CÓ ĐIỀU KIỆN (Conditional GO)** cho `v0.5.0` | Làm trọn `ST-827..ST-828` + đóng gói 13 asset + đẩy `origin/main`; chỉ gắn tag `v0.5.0` khi 5 điều kiện §1 xanh 100% và có xác nhận cuối của chủ dự án |
| `#2` `MsgId` fallback | **`VD-858`** — **Fallback im lặng** câu tiếng Việt gốc (KHÔNG thêm `[chưa dịch: vi]`); giữ 7+5 mẫu cho `v0.5.0` | Không sửa code `vis-diag` cho `v0.5.0`; dời phủ 100% sang `v0.6.0` (`ST-838`) |
| `#3` Mã Warning `must_use`/`if let` | **`VD-860`** — **HOÃN sang `v0.6.0`** (giữ `API-CODES = 57` ổn định; dự kiến `VS0417`/`VS0418`) | Không chạm `API-CODES` trong `v0.5.0` |
| `#4` `SPEC.md` & `SPEC-lex.md` | **`VD-861`** — **ĐÃ ĐỒNG BỘ XONG** (419/27 đủ 18 tên hàm, `stream` 8, `PHIEN_BAN`, EBNF, `SPEC-lex` §3/§4) | Không cần chờ A0 nữa |
| `#5` WASI sem oracle | **`VD-860`** — **DUYỆT** áp đúng 5 dòng TSV (`:29,37,317,472,473`) + `ORACLE_SHA` `7f3960be…a738` | Áp ở `ST-828`, **CẤM** regen toàn TSV, kiểm `./bin/vis-targets --wasm` **390/390, rc=0** |
| `#6` `VD-850..859` + Index | **ĐÃ GHI XONG** `VD-850..VD-862` & `DECISIONS-INDEX.md` (851 mục) | Đã sạch |
| `#7` CSPRNG Windows | **`VD-860`** — **GIỮ KNOWN-LIMITATION (`VS0604`)** theo `ADR-015` PA-A cho `v0.5.0` | Giữ skip test `crypto_random` trên `psvn`; dời ADR host Windows sang `v0.6.0` (`ST-839`) |
| `#8` Preflight `BLOCKED-ENV` | **`VD-860`** — **DUYỆT thiết kế**, không chặn `v0.5.0` | Triển khai ở `v0.5.1` (`ST-830`) |
| `#9` `tree-sitter` version | **`VD-860`** — **GIỮ `0.1.0`** (scaffold chưa sinh parser) | Không bump |
| `#10` Đổi nhãn đóng băng | **`VD-862`** — **DUYỆT** đổi nhãn `0.4.0 → 0.5.0` theo danh sách Bước 3 khi sẵn sàng đóng băng | Làm ở Bước 3 (§1), giữ nguyên link `releases/latest/download` và mốc lịch sử |
| Blocker LSP `VS0402` | **`VD-859`** — **TẮT quick-fix `VS0402`** cho `v0.5.0` (giữ `msg_args`, dời CST sang `v0.5.1`) | Làm ngay ở `ST-827` |
| `visup update` docs/code | **`VD-860`** — **GIỮ CODE + DOCS hiện tại** cho `v0.5.0` | Dời guard báo lỗi thân thiện sang `v0.5.1` (`ST-829`) |

---

## 1. Chặng Đóng băng & Phát hành `v0.5.0` (`ST-827..ST-828`, ~1 ngày)

### Bước 1 — `[ST-827]` Vá 2 chặn kỹ thuật cuối (`crates/vis-lsp` + `bin/vis-release`)

| Hạng mục | Chỗ sửa chính xác | Test & Tiêu chí đạt |
|---|---|---|
| **(1) Tắt LSP quick-fix `VS0402` (`VD-859`)** | [`crates/vis-lsp/src/features/code_action.rs`](../crates/vis-lsp/src/features/code_action.rs) (~dòng 850): gỡ lời gọi `quickfix_match(kq, uri)` (và xoá/comment sạch hoặc `#[cfg(test)]` các helper chỉ phục vụ nó để **0 warning clippy `-D warnings`**). **Giữ nguyên** `ChanDoan.msg_args` (`ebc7437e`), `quickfix_use_std`, `quickfix_cap`, `quickfix_goi_y`, inlay lambda, và goto xuyên gói. | Cập nhật [`crates/vis-lsp/tests/lsp_it/lsp_code_action.rs`](../crates/vis-lsp/tests/lsp_it/lsp_code_action.rs): khẳng định `VS0402` (gồm arm nhiều dòng / comment chứa `:` / 2-space / CRLF) **không** trả về quick-fix `match` lỗi; mọi ca quick-fix khác + `lsp_it` xanh 100%. |
| **(2) Sửa bug `date=1970-01-01` ở `bin/vis-release`** | [`bin/vis-release`](../bin/vis-release) (dòng 570–580): thay `"date": "1970-01-01"` khởi tạo cứng bằng ngày UTC hiện tại `datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d")` (và nếu `doc.get("date")` là `None`/`""`/`"1970-01-01"` thì điền lại ngày UTC thật). | Bổ sung kiểm tra trong [`test/release/run.sh`](../test/release/run.sh) (~dòng 256): `assert d.get('date') and d['date'] != '1970-01-01'` và khớp dạng `YYYY-MM-DD`; giữ kiểm tra tái lập `sha256` archive xanh 100%. |

### Bước 2 — `[ST-828]` Áp patch 5 dòng WASI oracle + Tái kiểm 3-OS trên `H_code`

1. Áp **đúng 5 dòng** đã xác minh trong `/home/ps/vislogs/sem-native-baseline.tsv:29,37,317,472,473` (tuyệt đối **không** regen toàn TSV — giữ mẫu số `390/390`).
2. Cập nhật `ORACLE_SHA` tại [`bin/vis-wasm-sem`](../bin/vis-wasm-sem) (dòng 46) sang hash mới đã đối chiếu (`7f3960be…a738`).
3. Xác nhận `H_code = $(git rev-parse --short HEAD)` vượt qua toàn bộ cổng:
   - **Linux `ps`**:
     ```bash
     ./vis-dev gate --fast </dev/null
     VIS_DIFF_N=100000 ./bin/vis-diff </dev/null                 # lech=0
     ./bin/vis-parity-sem --with-conformance --jobs 8 </dev/null # 0 lệch
     ./bin/vis-targets --wasm </dev/null                         # 390/390, rc=0
     ./bin/vis-vscode-check                                      # PASS
     cargo test -p vis-lsp                                       # 0 failed
     cargo test -p vis-host-linux                                # 21/21 Landlock
     ```
   - **macOS `mps`** & **Windows `psvn`**: chạy lại gate trên đúng `H_code` (vì sau `cb4c6b62` đã sửa `editors/vscode`, `vis-lsp`, `bin/vis-release`, `bin/vis-wasm-sem`) và lưu log + `sha256sum` ngoài repo (`/home/ps/vislogs/`).

### Bước 3 — `[ST-00]` Đổi nhãn `0.4.0 → 0.5.0` ở 11 tệp + Chốt `R161` + Push `origin/main`

1. Đổi nhãn phiên bản hiện hành `0.4.0 → 0.5.0` ở đúng danh sách tệp tài liệu (mục 2 runbook `docs/phat-hanh-v0.5.0.md`) (`README.md`, `web/index.html`, `editors/vscode/README.md`, `docs/getting-started.md`, `docs/cli.md`, `docs/COMPATIBILITY.md`, `CHEAT-SHEET-ViScript.md`, `docs/VISUP.md`, `docs/SPEC.md` dòng trạng thái, v.v. — giữ nguyên mọi link `releases/latest/download` và các mốc lịch sử `v0.1.0..v0.4.0`).
2. Tách 2 commit `[ST-00]` chuẩn (`QUEUE.md` `ST-827..828` + `VD` nếu phát sinh → `R161-viscript.{md,json,json.license}` + `ACTIVE.md`/`STATE.md`/`ROADMAP.md`).
3. Chạy `./bin/vis-state-check`, `./bin/vis-docs-check`, `python3 test/report/check_report.py --all`, `./vis-dev check </dev/null` → **100% PASS**, rồi `git push origin main` (**chưa tạo tag**).

### Bước 4 — Đóng gói & kiểm sống đủ 13 asset `v0.5.0` (tại `H_release`)

Đóng gói đầy đủ **13 asset** (cùng chuẩn `v0.4.0`, lưu ngoài repo tại `/home/ps/vislogs/release-v0.5.0/`):
- **4 archive `vis`**: Linux x86_64, macOS aarch64, macOS x86_64 (nếu có) / Windows x86_64 (đúng 4 triple chuẩn, **0 có `test-child`**).
- **4 archive `visup`**: **BẮT BUỘC build `--features net-sig`** (tránh lỗi HTTPS fail-closed mặc định).
- **1 gói `.vsix`**: đóng từ `editors/vscode/` đã có dependency closure của `vscode-languageclient` + `vis.test.run` + 40 từ khoá; kiểm `unzip -l` có closure và không lọt file rác.
- **2 script cài đặt**: `install.sh` và `install.ps1`.
- **1 `channel-stable.json`**: xác nhận `"version": "0.5.0"`, **`"date"` là ngày UTC thật (≠ `"1970-01-01"`)**, đủ targets và sha256 khớp từng archive.
- **1 `SHA256SUMS`**: đúng **12 dòng** (băm 12 tệp kia, không tự băm chính nó).

**Kiểm sống bắt buộc trước khi bấm nút tag**:
- `sha256sum -c SHA256SUMS` → **12/12 OK**.
- Dựng HTTP server cục bộ trỏ vào thư mục 13 asset: chạy `visup update stable --dist-server http://127.0.0.1:<port>` và kiểm `vis --version` ra `0.5.0`.
- Chạy `install.sh` dry-run / thư mục tạm.

### Bước 5 — Điểm bấm nút phát hành `v0.5.0`

Khi Bước 1–4 xanh 100%, báo cáo chủ dự án (kèm `H_release`, kết quả 3-OS, bảng 13 asset + `SHA256SUMS`) để xác nhận lệnh cuối:
```bash
git tag -a v0.5.0 -m "ViScript v0.5.0 — Core Soundness + Ergonomics"
git push origin v0.5.0
gh release create v0.5.0 ...
```

---

## 2. Sóng Hậu-`v0.5.0` — `v0.5.1` Dọn nợ thực chiến từ audit R160 (`ST-829..ST-831`, ~3–4 ngày)

*Gom gọn các điểm chưa hoàn hảo mà audit R160 phát hiện vào 1 bản bảo trì nhanh `v0.5.1` trước khi sang Pha 3 Hiệu năng, giúp trải nghiệm IDE/REPL/CLI không còn vết gợn:*

| Task | Mục tiêu & Giải pháp chuẩn | Tiêu chí xong |
|---|---|---|
| **ST-829** | **(1) Viết lại LSP quick-fix `VS0402` trên CST**: định vị `NodeKind::MatchExpr` / `MatchArm` từ cây CST thay vì quét chuỗi; phát hiện đúng EOL (`\r\n`/`\n`) của buffer và đơn vị thụt lề thật (2 hay 4 dấu cách); chèn an toàn với arm nhiều dòng, comment chứa `:`, guard `if`, record pattern và `match` trong ngoặc (`VD-859`).<br>**(2) Guard thân thiện cho `visup update`**: trong [`crates/vis-up/src/self_cmd.rs`](../crates/vis-up/src/self_cmd.rs), nếu `spec` không thuộc `stable|beta|nightly` (kể cả khi `default_toolchain` đang là số version `"0.5.0"`), in thông báo rõ *"chỉ nhận tên kênh (`stable`), không nhận số phiên bản"* (exit 2) thay vì gọi HTTP nhận 404 khó hiểu (`VD-860`). | Test âm tính đủ 5 ca biên (`VS0402` nhiều dòng, comment `:`, 2-space, CRLF, trong ngoặc) + kiểm mã sau edit parse & `vis check` sạch; unit test `visup update 0.5.0` trả exit 2 kèm hướng dẫn. |
| **ST-830** | **(1) REPL v2 state bền (`ST-824b`)**: thêm API duy trì môi trường biến sống giữa các lượt trong `vis-interp` để đột biến sinh trong hàm/vòng lặp (`inc()`, `for` cộng dồn) và `:load` phụ thuộc không bị mất qua lượt.<br>**(2) Preflight `BLOCKED-ENV` (exit 3)**: thêm bước kiểm tra công cụ/target (`wasm32-wasip1`, `wasm32-unknown-unknown`, `wasmtime`/`node`) trả **exit 3** kèm `BLOCKED-ENV:` cho `bin/vis-gate-macos`, `bin/vis-gate-windows`, `bin/vis-targets`, `bin/vis-wasm-suite` (`VD-860`). | Test `repl_term`: `var c = 0; fn inc(): c = c + 1` → gọi `inc()` 2 lần in `2`; fixture âm tính `A6` xác nhận thiếu target trả exit 3 thay vì FAIL giả. |
| **ST-831** | **Khép nốt soundness biên HOF + `ADR-019` (`http.head`)**: rà soát lại carve `Unknown`/generic `T` từ `hof-review-muse.md` (kiểm tham số closure khi suy được từ bối cảnh gọi hoặc instantiation đơn giản) và chốt danh nghĩa kiểu trả về `http.head` (`ADR-019`) tránh rò `{error}` trên hover/docs. | Test đỏ-trước ở `types_it` + `lang_it`; `vis-diff 100k lech=0`; `parity-sem` 0 lệch. |

---

## 3. Pha 3 — Hiệu năng VM & Runtime → `v0.6.0` (`ST-832..ST-837`)

*Mục tiêu: thắng Python ≥ 9/11 bài benchmark runtime. Luật cứng (`VD-511`): mỗi tối ưu phải đo A/B thực tế ≥ 5%, hồi quy bài khác ≤ 2%, stdout sha256 12/12 không đổi, `vis-diff 100k lech=0`.*

- **ST-832**: Tối ưu `str_transform` (2,23× Python) — ASCII fast-path cho `split`/`trim`/`replace`/`upper`/`lower`, xác minh `+=` trên `str` khớp `StrAppendLocal`, tái dùng scratch buffer.
- **ST-833**: **Direct `derives Json`** (`to_json_str` / `from_json_str`) + tối ưu single-pass JSON parser/serializer trong `vis-core/src/json` (tăng tốc `json_roundtrip` và workload REST/ETL thật).
- **ST-834**: `VisMap::from_entries_sized` cấp phát `HashIndex` 1 lần + tối ưu đường nóng khoá `str`/`int` tránh `Value::clone` (`map_build` & `set_ops`).
- **ST-835**: Fused `stream.map + filter` giảm đóng gói frame + nhận diện key-extractor đơn giản (`r => r.field`) cho `sort_by`/`group_by`/`min_by`/`max_by` (`stream_pipeline` & `sort_records`).
- **ST-836**: Tách [`crates/vis-vm/src/vm/fast_exec.rs`](../crates/vis-vm/src/vm/fast_exec.rs) (1.130 dòng → ≤ 950 dòng, giữ hot-loop `#[inline(always)]`, tách cold fallback, đo A/B hồi quy ≤ 2%) → đưa allowlist `R1-mềm` về **0 mục**.
- **ST-837**: Nghiên cứu & thử nghiệm **Monomorphic Inline Cache (IC)** trong RAM (hoặc đề xuất ADR `VBC1 VERSION = 3` **chỉ khi** A/B ≥ 10%) cho `GetField`/`CallMethod` trên record và `dyn Trait`.

---

## 4. Pha 4 — Thư viện chuẩn sản xuất, Warning, Đa ngữ 100% → `v0.6.0 / v1.0.0` (`ST-838..ST-846`)

- **ST-838**: **Warning K3/`if let` + Đa ngữ `MsgId` 100%** — ADR cấp mã **`VS0417`** (`must_use` bỏ kết quả phương thức thuần) & **`VS0418`** (`if let` irrefutable), đồng bộ `API-CODES.txt` (57→59) ↔ `SPEC.md §7.2` (R10) ↔ `explain` vi/en/ja; mở rộng `MsgId` phủ toàn bộ `VS01xx..VS07xx` (kể cả trap runtime `VS05xx`).
- **ST-839**: **CSPRNG Windows + Chuẩn hoá API di sản** — ADR riêng cho host CSPRNG Windows (gỡ known-limitation `VS0604` của `v0.5.0`); bổ sung `fs.read_raw`/`fs.write_raw` dùng `bytes` thật (thay `list[int]` 32B/byte) và `ProcOut{code: int, stdout: str, stderr: str}` cho `std.proc`.
- **ST-840**: **Streaming I/O O(1) RAM** — `fs.read_lines_stream(p) -> stream[str]`, `csv.stream`, `json.decode_lines_stream`.
- **ST-841**: **`std.bit`** (7 phép bit từ `SPEC.md §12`) + đọc/ghi số nhị phân `u16/u32/u64` LE/BE trên `std.bytes`.
- **ST-842**: **`sqlite.transaction(h, fn(): ...)`** (tự `COMMIT`/`ROLLBACK`) + helper `as_bool` / decode record gọn.
- **ST-843**: **HTTP server sản xuất** — router param `/users/:id`, query parser, body size limit, CORS, graceful shutdown (`SIGINT`/`SIGTERM`).
- **ST-844**: **CLI / DevOps** — `fs.temp_file` / `fs.temp_dir` (`0700`), `proc.spawn` streaming, `std.term` (bảng/màu tôn trọng `NO_COLOR`, tái dùng `vish-term`).
- **ST-845**: **Kiểm thử & Benchmark người dùng** — `assert_eq(a, b)` / `assert_ne` / `assert_err` in diff rõ, `vis test --filter`, `bench fn`.
- **ST-846**: **Hệ sinh thái & `v1.0.0` readiness** — registry mẫu `vis pkg`, gỡ legacy `--vm` theo chính sách deprecate, chốt `COMPATIBILITY.md` 1.0 + Pre-Freeze 3-OS + soak 24h + fuzz 8h.

---

## 5. Nhắc việc vận hành & Bẫy kỹ thuật cho Agent 2

- **Luôn truyền `</dev/null`** cho `./vis-dev check`, `./vis-dev gate --fast`, `test/vi-du-smoke.sh` (tránh treo đọc stdin).
- **2 commit `[ST-00]` tách bạch**: commit 1 ghi `QUEUE.md`/`DECISIONS.md`/`DECISIONS-INDEX.md`/`SO-NO.md` → lấy `H_SO`; commit 2 ghi `R<n>-viscript.{md,json,json.license}` với `"head": H_SO` + đồng bộ `ACTIVE.md`/`STATE.md`/`ROADMAP.md`.
- **Không tự tạo tag hay đăng GitHub Release** khi chưa xanh đủ Bước 1–4 §1 và chưa có xác nhận bấm nút từ chủ dự án.
- **Quy tắc fleet (`AGENTS.md` §7)**: mọi việc giao model khác `opencode-go/muse-ember-1.1-free` bắt buộc có bản đối chiếu Muse Ember 1.1; luôn xác minh lại bằng công cụ chạy thật trên `ps`/`mps`/`psvn`.
