<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R104 — Báo cáo ViScript (Sóng 170 · `list_entries` qua openat)

- **Round:** R104
- **HEAD:** `803d5b44`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-484a..b` trên `plan/std-list-entries` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

`FsGuard::list_entries` trước đây chỉ `kiem_fs(p)` rồi `std::fs::read_dir(p)` — theo symlink và
có TOCTOU nếu đường dẫn bị đổi sau khi kiểm (khác `list`/`walk` đã đi `goc_an_toan` + openat).

Sóng 170 thêm `quyen_mo::ds_muc_chi_tiet`:

1. mở thư mục bằng **fd dưới gốc cap** (`mo_thu_muc_hoac_goc`, `O_NOFOLLOW|DIRECTORY`);
2. `readdir`, bỏ `.`/`..`, `statat(dirfd, name, SYMLINK_NOFOLLOW)` lấy size/mode/mtime/is_file;
3. entry biến mất/không stat được ⇒ bỏ (không làm hỏng cả `ls`);
4. `guard.rs::list_entries` nhánh Unix dùng hàm này.

Symlink giờ hiện `is_file=false`, size = độ dài đích link (không đi theo).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `ls --long` trên cây file/subdir/symlink `/etc` | exit 0; `ngoai` hiện `is_file=false`, không đọc `/etc` |
| `cli_it/st240_std_cli::ls_symlink_khong_bi_di_theo` | PASS |
| `cargo build -p vis-cli` | OK |

## 3. Thay đổi

- `crates/vis-host-native/src/quyen/mo.rs` — `MucChiTiet` + `ds_muc_chi_tiet`.
- `crates/vis-host-native/src/quyen/guard.rs` — nhánh Unix cho `list_entries`.
- `crates/vis-cli/tests/cli_it/st240_std_cli.rs` — test symlink không bị đi theo.
- `agent/DECISIONS.md` — `VD-568`; `QUEUE` **911**; index **557**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4349/4349; smoke **48/48**.

## 4b. Cao điểm 0-LLM (đọc từ `run.log`)

- `vis-diff` 5×100k: **DIFF1..5_EXIT=0**.
- WASI conformance: **WASM_CONF_EXIT=0** — 373 ca hợp lệ trên WASI.
- Fuzz verify 5M: **FUZZV_EXIT=0** — `ca=5000000 decode_ok=613524 verify_ok=543618 vi_pham=0 giay=8.53`.
- Fuzz mutate 120 phút: **đang chạy** (bắt đầu `00:30:49Z`, ETA `02:30Z` = 09:30 ICT).
- `sha256` hiện tại của `run.log`: `68722fc7fa1a28e2c578ffeb5ac7721c913cdf3e5f92390b52750a2d289a7984` (bản cuối sau fuzz mutate).

## 5. Kiểm chứng subagent (`VD-511`)

- **Iceman security recheck** `ses_da313a7cb...`: chỉ ra `FsGuard::list_entries` chưa đồng nhất
  đường openat như `list`/`walk` — sóng này đóng nợ.
- **Subq dead code**: không còn item 0 refs trong nhóm đã xử lý S166–S168.

## 6. Việc tiếp theo

- **Cao điểm 08:00–11:00 ICT**: chỉ 0-LLM; fuzz mutate 2h đang chạy (kết thúc ~09:35), log
  `/home/ps/vislogs/highpeak-20261210/run.log` + sha256.
- **Sóng 171 (11:00 ICT)**: đọc kết quả fuzz mutate; gom `same_top_val`/`worker_tick`;
  `MapIndex`/`SetIndex`; `bind_pat_env` ↔ `bind_pat_bool`.
