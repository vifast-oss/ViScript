# ST-392a / ADR-003-B (#119) — thêm `deps` vào `vis.lock` (additive, `LOCK_PHIEN_BAN = 2`)

**Ngày**: 2026-12-01 (Sóng 81, autonomous per A0 directive "A0 review sau"; mps bận).
**Commit**: `97948cb8` `[ST-392a] ADR-003-B (#119): them deps vao vis.lock (additive, LOCK=2)`.
**Phạm vi**: chỉ `vis-loader` + `vis-pkg` + test con `net_pkg_it/pkg_lock.rs`. Không chạm `docs/COMPATIBILITY-v1.md`, `docs/MIGRATION-v06-to-v1.md`, `docs/adr/**`, `Cargo.toml`, `.github/workflows/`.

## Thay đổi

1. `crates/vis-loader/src/lock_meta.rs`
   - `Khoa` thêm `pub deps: BTreeMap<String, String>` (map `name → req`, cùng bộ chuẩn hoá với `roots`).
   - Helper `doc_map_req(kv, field)` dùng chung cho `roots`/`deps`; khoá vắng ⇒ map rỗng (tương thích ngược); sai kiểu/req hỏng ⇒ lỗi rõ.
   - `doc_lock`: `roots = doc_map_req(kv, "roots")?`, `deps = doc_map_req(kv, "deps")?`.
   - Hai literal `Khoa { ... }` (NotFound & cuối) cập nhật `deps`.
   - `can_migrate`/`nang_cap_lock` **không** đụng `deps` ⇒ `LOCK_PHIEN_BAN` giữ `2`.
2. `crates/vis-pkg/src/pkg/khoa.rs`
   - `gia_tri_khoa`: ghi `deps` sau `roots`, trước `packages`, `BTreeMap` đã sắp ⇒ same-byte.
   - `tao_khoa`: `deps: BTreeMap::new()` (lời giải mới chưa gán cạnh dep; `install` đọc lock cũ ⇒ giữ nguyên `deps`).
3. `crates/vis-cli/tests/net_pkg_it/pkg_lock.rs` — 3 ca mới:
   - `deps_duoc_doc_va_giu_nguyen_qua_install`
   - `lock_1_0_khong_co_deps_van_doc_va_ghi_lai`
   - `deps_sai_kieu_va_req_hong_bi_tu_choi`

## Bằng chứng

- `./vis-dev gate --fast` → **PASS 4017** (baseline 4014 + 3), log `/home/ps/vislogs/st392a-gate.log`, sha256 `f856cf6eecfbdd1c8c2a1260dc39b9628b2031490a100d9f6c4cd7274f4ccab0`.
- `VIS_DIFF_N=100000 ./bin/vis-diff` → **lech=0** (100 000 ca), log `/home/ps/vislogs/st392a-diff.log`, sha256 `2d51bceef2e0652739e059e9629738b0dfc5bd91eed8f0885565bedb66755f05`.
- `cargo test -p vis-cli --test net_pkg_it` → **136/136** pass (R8 vẫn 39/40, không thêm `.rs` cấp 1).
- `bin/vis-targets` → **PASS** (exit 0), log `/home/ps/vislogs/st392d-targets.log`, sha256 `778dcfb63395b503915cf45101008b5a98d53f3154e47b45e3c0eaffda175c4a`.
- `cargo clippy --workspace --all-targets -- -D warnings` → exit 0 (log `/home/ps/vislogs/st392d-clippy.log`).
- `LOCK_PHIEN_BAN` vẫn `2`; không thêm mã lỗi (`VS*`), không opcode mới, không `unsafe`, không hardcoded HEAD hash mới.

## Trạng thái Sóng 81

- `ST-392a` **DONE** (commit `97948cb8`).
- `ST-392b` (ADR-002 Step 1, envelope fast path) và `ST-392c` (ADR-003-A, `cmd --help`) **đang chạy** trong worktree riêng (`/home/ps/vis-wt/st392b-fast`, `/home/ps/vis-wt/st392c-help`), chưa merge vào `main`. ADR-002/ADR-003 vẫn chờ A0 phê duyệt chính thức dù triển khai đã bắt đầu theo chỉ thị mới của A0 ("A0 review sau"; máy `mps` bận).