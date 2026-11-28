<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-351a — Repro-first `#94`: `FUNCS` 52 cần review — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st351a`, worktree `/home/ps/viswt/st351a`, HEAD
  `53811fd2ede5b4bf2254326d52a3a22df4589e0c` (`[ST-00] VD-362: chot Song 39 (dong #37/#69, so
  24/171) + VD-363 mo Song 40`). Nền giao trong brief `main`
  `2309f031f183873ab17907b78e6dc3f82379e2e6` (`[ST-00] QUEUE: them 4 hang ST-351a..d (VD-363)`)
  là **hậu duệ cách 1 commit** của HEAD (`git merge-base HEAD <nền>` = HEAD) ⇒ **0 dòng mã đổi**
  giữa nền và HEAD. Trong lúc chạy, ref `main` tại repo chính tiến thêm 2 commit docs
  (`b220795b` → `336749b5`); **không** fetch/reset, **không** đụng repo chính, **không**
  merge/push/tag. Worktree của tôi vẫn đứng ở `53811fd2` (cách brief-base 1 commit, cách `main`
  hiện tại 3 commit — đều docs-only).
- **Lane (R7 — mọi nguồn/driver/log nằm **ngoài repo**)**: build log
  `/home/ps/vislogs/st351a-build.log` (sha256
  `18044dcb8081513a45ef1c492cc9230fc6b66d6dc741a0561f51a72d6ff3e155`); driver + `.vis`
  `/home/ps/vislogs/st351a-repro-94-driver.py` (sha256
  `6ccc866e2bfa0c3f1d6441d869f33c1cdc8bfb2e9e278f88ad19a5505410f3ca`) +
  `/home/ps/vislogs/st351a-repro-mod/`; repro stdout/exit + sha binary
  `/home/ps/vislogs/st351a-repro-94.log` (sha256
  `54aae67d8315997d39ce4404ab9623cc564c60c174384b211d06f056dc452372`); count locks
  `/home/ps/vislogs/st351a-repro-94-count.log` (sha256
  `33be9a1486efb96c082bb89c166aa9d710b17465a44ec4083bb84ae7afeb513d`); gate
  `/home/ps/vislogs/st351a-gate-fast.log` (sha256
  `cf34068e265c52c4e4c9f475c14c44fb31c651e943a5634acbc0f4876f9b0ef4`).
  `TMPDIR=/home/ps/vislogs/st351a-tmp` (build/repro/driver) và
  `/home/ps/vistmp/st351a/gate-tmp` (gate) — đều **đĩa, ngoài repo**; `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. **0 dòng mã sản phẩm**, **0 fixture/suite/test đổi**, **không**
  đụng `agent/SO-NO.md` (`#94` giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật
  `agent/DECISIONS.md`/`QUEUE.md`/SPEC/`API-STD.txt`, **không** diff, **không** vis-diff.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` (`/usr/bin/cargo` 1.93.1 **không** dùng; `rust-toolchain.toml` ghim
  1.100.0). Đĩa `/` **16 G → 9,2 G** sau build + count + gate (**> ngưỡng dừng 5 G**).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40** — `vis-dev rules` self-test R8 OK.

## 1. Repro (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis` ⇒ `BUILD_EXIT=0` (28,98 s). Binary
`/home/ps/viswt/st351a/target/debug/vis` sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** — **trùng hệt**
baseline ST-347b/ST-348a/ST-349a ⇒ cùng nguồn, build tái lập được.

Driver Python dựng server **loopback thật** trên `127.0.0.1:37973`:
`HEAD /x` → `203` + `X-Test: ST351A` + `Content-Length: 999999` **không gửi thân**;
`HEAD /slow` → ngủ 300 ms rồi mới trả (để ép `head_timeout=80`). Mọi script chạy **cả hai
đường** `vis run` (interp) và `vis run --vm --no-cache` (VM), so stdout/stderr/exit từng byte.

| id | Script | stdout (`EXIT=0` cả 2 đường) | Kết luận |
|---|---|---|---|
| 1 | `http.head(url/x)` → `Ok(m)`: in `m["status"]`, `m["headers"]["x-test"]` | `203\nST351A\n` (stderr rỗng) | `Ok(map)` có `status:int` + `headers:map[str,str]` đúng `ResultHead`; **không đọc thân** dù `Content-Length: 999999`; `VERDICT=INTERP_EQ_VM_BYTE` |
| 2 | `http.head_timeout(url/x, 2000)` → in `status`, `headers["x-test"]` | `203\nST351A\n` | Đường có timeout trả cùng shape; byte-bằng hai engine |
| 3 | `http.head_timeout(url/slow, 80)` → `Err(e)`: in `e.message` | `quá thời gian chờ dữ liệu từ \`C2\` sau 79 ms` | Hết giờ đi nhánh `Err` (bản ghi `Error`), không nuốt; byte-bằng hai engine |
| 4 | `vis check --json` trên `let x: int = http.head(url)` | `VS0412` dòng 4: `"khai báo \`let\`: cần \`int\`, được \`Result[map[str, {error}], Error]\`"` (exit 1) | **Bằng chứng kiểu tĩnh thật từ binary**: `Ty::ResultHead` hạ đúng chữ ký, không phải chỉ doc |

`ALL_OK=True`, `REPRO_EXIT=0`. Caveat đo: thông điệp timeout chứa số ms đo thật (79 ms) — lát
này chỉ so byte interp↔VM trong cùng lần chạy, **không** tuyên bố con số ms cố định (nợ flake
`#202` đã đóng ở ST-318b; không mở lại).

## 2. Số `FUNCS` / `api_std` — **167, khóa một nguồn, không còn "50→52" thủ công**

| Kiểm | Kết quả |
|---|---|
| Hàng khai báo trong `crates/vis-hir/src/stdlib/registry.rs` | **167** (`grep -cE '^    [A-Z][A-Za-z0-9]* => \"'`) |
| Mục trong `agent/API-STD.txt` (trừ 11 dòng comment) | **167** |
| `cargo test -p vis-types --test types_it stdlib_ty::moi_chu_ky_ha_duoc_va_bien_kieu_trong_0_3 -- --exact` | **ok** — assert `FUNCS.len() == 167` (`stdlib_ty.rs:58`) |
| `cargo test -p vis-runtime --lib stdlib::stdid_tests::std_id_dem_that_va_dispatcher_khong_co_nhanh_bat_tat_ca -- --exact` | **ok** — assert `StdId::COUNT == FUNCS.len() == StdId::ALL.len() == 167`, dispatcher không `_ =>` |
| `cargo test -p vis-conformance --test lib_api_it api_dong_bang::api_std_khop_code -- --exact` | **ok** — `API-STD.txt` (tệp do A0 sở hữu) khớt khít code; `VIS_FREEZE_REGEN` **không** set ⇒ test **không ghi tệp** |

> Ghi chú phương pháp: lần đầu gọi nhầm tên test (`moi_chu_ky…` thiếu tiền tố module, và lệnh
> `vis-runtime --lib` bị tách sai đối số) cho `0 test` / `unexpected argument ''` — đã chạy lại
> đúng tên đầy đủ, cả 3 test **ok**, exit 0; chi tiết cả 2 lần nằm trong count log (không giấu).

Con số **52 / "50→52" trong `#94` là số lịch sử của R19/ST-109** (`R19-viscript.md:23,33,51,
100-101`). Hiện bảng là **một nguồn** `std_registry!` (ST-317c): thêm hàm = 1 hàng registry +
1 nhánh dispatch, `FUNCS`/`StdId`/`API-STD.txt` sinh/collapse theo regen có kiểm soát; không
còn chỗ nào sửa tay "test đếm" cần review.

## 3. Kiểu trả `http.head`/`head_timeout` — spec ↔ runtime khớp

| Lớp | Bằng chứng |
|---|---|
| Đặc tả / API đóng băng | `docs/SPEC.md:832` liệt kê `get head get_timeout head_timeout`, `res.headers` kiểu `map[str, str]`; `agent/API-STD.txt:37-38`: `http.head (str) -> Result[map[str, {error}], Error]`, `http.head_timeout (str, int) -> Result[map[str, {error}], Error]` (VD-129/VD-222/VD-231) |
| Kiểu HIR | `crates/vis-hir/src/stdlib/ty.rs:28-30,178-181,237`: `Ty::ResultHead` → `Result(Map(Str, Error), Error)`, `as_str() = "Result[map[str, {error}], Error]"`; ghi rõ map có `status` (int) + `headers` (map) |
| Đăng ký chữ ký | `registry.rs:180-181`: `HttpHead => [Str] -> ResultHead`, `HttpHeadTimeout => [Str, Int] -> ResultHead` |
| Runtime | `vis-runtime/src/stdlib/fs_net/dispatch.rs:321-345`: `HttpHead | HttpHeadTimeout` dựng `Value::map([("status", int), ("headers", Value::map(str→str))])` rồi bọc `Ok`; `vis-http/src/client.rs:343+`: `http_head()` một request, deadline monotonic chung, **không đọc thân/không theo redirect** |
| Quan sát thật | Repro mục 1–4 ở trên (giá trị + chẩn đoán `VS0412` từ binary) |

**Không có gap**: nợ #94 viết `map[str, {error}]` là cách nói tắt của payload; chữ ký đầy đủ
(with `Result[…, Error]`) đã được chốt từ VD-222 và khớp cả 4 lớp. Phần "HEAD không theo redirect"
là nợ `#93` — đã đóng ở ST-348a (`VD-358`), nằm ngoài `#94`.

## 4. Gate xác nhận 0 đổi mã

`TMPDIR=/home/ps/vistmp/st351a/gate-tmp CARGO_BUILD_JOBS=2 ./vis-dev gate --fast` ⇒
`GATE_EXIT=0`: fmt / clippy / R1..R10 / DAG 5 tầng + self-test / toolchain / release / self-test
case âm / `vis explain` / báo cáo R* (**37 báo cáo, 500 hàng QUEUE**) / fixture âm / build /
doc-examples / readme-examples **đều OK**; nextest **3965 run / 3965 passed / 4 skipped**
(62,199 s) + doc-test 0 fail; `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
`git status --short` **rỗng** trước và sau gate; `git diff --stat` rỗng ⇒ **0 đổi mã**, không diff.

## 5. Kết luận & đề xuất A0

**Đúng thiết kế / hết hạn.** Đề xuất Agent 0 đóng `#94` (`mở → đóng`) dạng kèm caveat:

1. Hai hàm `http.head`/`head_timeout` **đã có** với chữ ký đúng nợ (`Ty::ResultHead`), kiểu trả
   `Result[map[str, {error}], Error]` được xác nhận ở 4 lớp (SPEC/API-STD/HIR/runtime) và bằng
   **chẩn đoán thật** `VS0412` từ binary; runtime trả `Ok(map{status, headers})` / `Err(Error)`,
   interp ≡ VM byte-bằng.
2. Yêu cầu "chốt API trước VS2" của R19 **đã hoàn tất**: `API-STD.txt` là tệp đóng băng do A0
   sở hữu, test `api_std_khop_code` khớt khít code; số hàm hiện **167** từ bảng registry một
   nguồn, không còn ca sửa tay "50→52" cần review. **Không** tuyên bố "52" là số hiện hành.
3. Caveat: repro chạy trên **Linux ps**, binary build tại HEAD `53811fd2` (brief-base
   `2309f031` + brief-base → `main` hiện tại chỉ khác docs-only); timeout message chứa ms đo
   thật nhưng không được dùng làm tiêu chí byte-fixed; HEAD không theo redirect thuộc `#93`
   (đã đóng), không gộp vào đây.

**Không** tự sửa API/SPEC/SO-NO.md, **không** diff, **không** merge/push/tag. Blast radius =
**0** (không đổi mã), không cần HOLD.
