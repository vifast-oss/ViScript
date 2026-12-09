<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-510` · **HOÀN TẤT SÓNG 115 `ST-428c` + `ST-429a..d` · `sieve` −33,9% · 10 BÀI GEOMEAN −6,2% · `gate --fast` PASS + `vis-diff 100k lech=0` · `790/794` QUEUE `DONE` + 4 `READY` LỊCH SỬ · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-510`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-510` | **ỔN ĐỊNH** | Sóng 115 ghép `--ff-only` từ `plan/perf-v6`; 3 patch mã + 1 task đối chiếu. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/perf-v6`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate trong `crates/`**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng** (0 tệp > 1.000), `BLOCK_COUNT = 31`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO` = `0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 115 đã hoàn tất (`VD-510` — tối ưu `sieve`/`set_ops`/`json` + đối chiếu `str`)

> Chi tiết & số đo: [`DECISIONS.md`](DECISIONS.md) (`VD-510`) · [`reports/R49-viscript.md`](reports/R49-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-428c` + `ST-429a`** | **DONE** | `FastOp::SetListStrideConstBool` cho vòng marking `sieve` pc53–66 (14 lệnh): `preflight`/`commit` từng vòng, `checked_add`, fallback đầy đủ; thân vòng tách `#[inline(never)]` để giữ `exec_fast_loop` gọn. **`sieve` 3,982→2,633 ms (−33,9%)**; 2 unit test mới. |
| **`ST-429b`** | **DONE** | `bam_so` băm thẳng bit `f64` qua `mix64` thay FNV 9 byte. **`set_ops` 0,674→0,586 ms (−13,1%)**. |
| **`ST-429c`** | **DONE** | Đối chiếu `str_transform`, chốt **KHÔNG vá**: `char` split chậm hơn `&str` (memchr), `trim` không thể no-alloc với `Value::Str(String)`, join/replace đã tối ưu. `4,388→4,389 ms` (nhiễu). |
| **`ST-429d`** | **DONE** | `boc` dùng `Rc::make_mut` + `VisMap::map_values_mut`, `json_strict` 1024 B. **`json_roundtrip` −0,8…−2,4%** (3 lần đo). |

- **A/B 10 bài** (`ps` i5-1235U, `taskset -c 6`, `runs=9`, `warmup=2`, `vis-vm`, base `4525016a`): geomean **4,268→4,003 ms (−6,2%)**; 4 bài đích geomean **−13,1%**; stdout sha256 **10/10 không đổi**.
- **Bài học icache**: nhúng thân vòng sieve vào `exec_fast_loop` làm `fib_rec` **+11,8%**; tách hàm `#[inline(never)]` đưa `fib_rec` về **+1,4%** (nhiễu) và `sieve` còn nhanh hơn.
- **Cổng**: `./vis-dev gate --fast` **PASS**; `VIS_DIFF_N=100000 ./bin/vis-diff` **lech=0** (95.471 chương trình, 66,3 s); test đích `vis-vm` 18/18, `vis-core json` 12/12, `value::map` 10/10, `vis-core value::` 45/45.

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag `v0.1.0`, tag `v0.1.1` và 2 GitHub Release tương ứng; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`**, `BLOCK_COUNT = 31`, R7 lưu log đo ngoài repo `/home/ps/vislogs/`, 1 `CARGO_TARGET_DIR` chung, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Giờ DeepSeek (`VD-287`)**: trong giờ cao điểm chỉ chạy nặng 0-LLM; phát triển/refactor mới vào giờ thấp điểm. Không polling tiến trình nền.
- **Sóng 115 (`VD-510`, `plan/perf-v6`)**: 3 patch mã (`sieve`, `bam_so`, `json`) + 1 task đối chiếu (`str`) đã `DONE`; gate `--fast` PASS, `vis-diff 100k lech=0`; stdout sha 10 bài không đổi.
