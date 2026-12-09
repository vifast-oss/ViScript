<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R60 — Báo cáo ViScript (Sóng 126 · `std.proc.run`)

- **Round:** R60
- **HEAD:** `578352bb`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-440a..b` trên `plan/std-proc` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 126 thêm `std.proc.run(cmd, args, stdin)` chạy chương trình ngoài **không qua
shell** bằng `Host::ngoai_day_du` sẵn có (native đã có timeout/allowlist/cap stdin).
Map trả về `{stdout, stderr, code, ok}` với `code`/`ok` dạng chuỗi; exit ≠ 0 vẫn
`Ok`. `co_ngoai` được mở cho **mọi chế độ** trừ `--no-extern`, strict-caps/`cap[Proc]`
vẫn cưỡng chế.

## 2. Audit Beam/Iceman (bắt buộc trước merge)

- **Beam** phát hiện `proc.run` thiếu guard frame async: `ngoai_day_du` blocking tới
  timeout có thể treo scheduler. Đã vá: frame bật ⇒ `Err` dữ liệu “không fallback
  blocking”; thêm unit test + CLI `--strict-caps` bị từ chối `VS0604`.
- **Iceman** xác nhận API-STD 253/20, Ty/dispatch/docs khớp; nêu nợ: comment “167”
  cũ, flake test đếm thread toàn process, tempdir test chưa RAII. Các nợ này sang Sóng 127.
- `co_ngoai = !co_no_extern` được Beam kiểm: vẫn qua `cho_phep_proc`/allowlist; không
  mở `exec.*` ngoài ý muốn.

## 3. Thay đổi

- **`std.proc.run`**: `(str, list[str], str) -> Result[map[str,str], Error]`.
  Exit ≠ 0 ⇒ `Ok` (`ok="false"`); lỗi spawn/timeout ⇒ `Err` dữ liệu; thiếu host hoặc
  `cap[Proc]` từ chối ⇒ trap `VS0604`; frame async ⇒ `Err` dữ liệu.
- **CLI**: `co_ngoai` mọi chế độ trừ `--no-extern` (trước chỉ Command mode).
- **Wiring**: `MODULES` 19 → **20**; dispatch mới `dispatch/proc.rs`; mock
  `HostGia::ngoai_day_du`.
- **Test**: unit map/exit 7/lỗi dữ liệu/thiếu host/frame; CLI parity interp≡VM chạy
  `vis --version` + cờ sai; CLI strict-caps bị chặn.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS** (lượt 2 sau vá guard).

## 5. Ghi chú / nợ

- `code`/`ok` là **chuỗi** để giữ `map[str,str]`; dùng `str.parse_int` nếu cần số.
  Muốn kiểu chặt hơn phải thêm record `ProcOut` (RecId mới) — chưa làm.
- Timeout kill chỉ tiến trình **con trực tiếp**, không kill cây cháu; ghi nợ.
- Test đếm thread toàn process và tempdir chưa RAII là nợ cổng (Sóng 127 xử lý).

## 6. Việc tiếp theo

- **Sóng 127 `plan/qa-debt`**: sửa comment 167→253, tempdir RAII cho test mới, dời
  test đếm thread sang `worker_leak_it` (process-isolated) để hết flake; kèm
  `time.parse_duration/format_duration` nếu còn thời gian.
- Sau đó mới cân nhắc mốc **`v0.2.0`**.
