<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-327d — repro-first nợ `#24`: thiếu `use std.http` — **TÁI LẬP & ĐÓNG (mã)**

- **Nhánh**: `plan/st327d`, nền `main` = `52579a63` (điểm tách/worktree HEAD `741a2935`).
  Worktree `/home/ps/viswt/st327d`. **Không** đụng repo chính, **không** merge/push (VD-279).
- **Môi trường**: cargo/rustc **1.100.0** (`rust-toolchain.toml`; `bin/vis` tự chọn
  `~/.cargo/bin/cargo` vì cargo trên PATH là 1.93.1), `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp/st327d` (đĩa, không tmpfs).
  Đĩa đầu **26 G**, cuối **19 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`),
  `/home/ps/viswt/st327d/target/debug/vis`.
  - trước sửa sha256 `629567066f1a3c27d78832cabdffbeffdaea3bc2291f0cefd51d65554525cbfa`;
  - sau sửa sha256 `05ba41172ae0b69bf7b5df815bbe4d91cbe80bb421856e598f6c02dbb3376e1f`.

## 1. Repro (trước sửa — triệu chứng **tái lập**)

Ca tối thiểu nằm **ngoài repo**: `/home/ps/vislogs/st327d-repro-cases/thieu-use.vis`
(cùng dạng với ca đã có trong `net_pkg_it/http.rs::http_sai_kieu`):

```vis
print(http.get("http://127.0.0.1:1"))
```

| Lệnh | Exit | stdout / stderr |
|---|---|---|
| `vis check` | **0** | TAP `ok 1 - thieu-use.vis` |
| `vis run` (interp) | **101** | `error VS0501: tên \`http\` chưa hỗ trợ ở VS0` |
| `vis run --vm --no-cache` | **101** | **byte-bằng** interp, cùng `VS0501` |

Log `/home/ps/vislogs/st327d-repro-20261128T223000Z.log`, sha256
`afd554d23ca933bad810cdaaaede28546ac321e5ba8278a857692b5d80f2ce1b`.

Biến thể `print(std.http.get(...))` (viết **literal** tiền tố `std.`, không phải cú pháp hợp lệ
của VS0 — `std` chỉ xuất hiện trong `use`) cũng `check 0 / run 101 VS0501 tên \`std\``; không phải
dạng nợ §8 mô tả ("thiếu `use std.http`" trên chương trình đang dùng `http.get(...)` hợp lệ).
Biến thể này **không** được sửa trong lát này — xem §4.

Sau sửa, cùng ca (log `/home/ps/vislogs/st327d-repro-final-20261128T224500Z.log`, sha256
`1fe357d0e0cfdef2469485d701abd66352bd539cc9f538a6a9a5d96e9b7c7d75`):

| Lệnh | Exit | Kết quả |
|---|---|---|
| `vis check` | **1** | `# VS0301 1:7 không thấy tên \`http\`: module \`std.http\` chưa được \`use\`` |
| `vis run` | **2** | cùng `VS0301`, cùng vị trí `1:7` (lỗi tĩnh ⇒ exit 2 theo VD-216) |
| `vis run --vm --no-cache` | **2** | **byte-bằng** interp |
| đối chứng: có `use std.http` | `check 0 / run 0 / run --vm --no-cache 0` | in `Err(…Connection refused…)` bình thường |

## 2. Nguyên nhân & bản vá (lane tyck/name-res)

- `vis-loader/src/modules/nap.rs` chỉ đưa tên module vào `LowerOptions::std_mods` khi tệp có
  `use std.<m>`. `lower_var_use` dưới `NamePolicy::Permissive` (tệp đơn không `use` ai) cố tình
  giữ `sym = None` **không chẩn đoán** (VD-45) ⇒ `check` xanh; đến runtime mới trap `VS0501`.
- Sửa tại `crates/vis-types/src/lower/expr.rs`, nhánh `Call` có callee `Field { base: Var(m), … }`:
  nếu `m` là module std đã biết (`vis_hir::stdlib::module_ho_tro`) **mà không có** trong
  `std_mods`, phát `VS0301` `"không thấy tên \`m\`: module \`std.m\` chưa được \`use\`"` với span
  của tiền tố. Giữ nguyên `HExpr` khi không bật cờ ⇒ không đổi VBC1/API/opcode. Tên đã bind
  (`sym: Some`) không bị báo oan (VD-223).
- **Hai cờ mới trong `LowerOptions`** (`crates/vis-types/src/lower/options.rs`), cả hai mặc định
  `false`, chỉ bật bởi đường nạp CLI (`nap.rs`):
  - `kiem_tra_use_std: true` — chỉ `vis check`/`vis run` (qua `load_full`/`load_with`) phát chẩn
    đoán mới. Gọi thư viện `lower()` trực tiếp giữ **0 chẩn đoán** trên khối tài liệu
    (bất biến **VD-44 #1**, `types_it::hir::ha_15_khoi_tai_lieu_0_chan_doan_va_dung_so_khai_bao`).
  - `che_do_lenh: mode == Mode::Command` — `.vish` tự phân giải builtin như `time.now()` trong
    khối `vish-session` của tài liệu; không áp luật `use std.*` (nếu không có cờ này, cổng
    `doc-examples` đỏ oan ở `ViScript-thiet-ke.md:1519`).
- Cả `check` và `run` dùng **cùng** `load_full(..., kiem_kieu = true)` ⇒ cùng chẩn đoán, không cần
  sửa `run_cmd.rs`. Chế độ `check --syntax` vẫn lọc `VS0301` của tệp chính (QD §7.4), nên cổng
  doc-examples giữ nguyên 5 ngoại lệ.
- Blast radius đo được: 2 tệp sản phẩm (lower + options) + 1 tệp loader, **~37 dòng** sản phẩm;
  không thêm opcode/tag, không đổi SPEC, không chạm interp/VM/codegen. R8 giữ **39/40**
  (không tệp `.rs` cấp 1 mới).

## 3. Test & cổng

- **Không tạo binary test mới**. Cập nhật ca có sẵn trong aggregator
  `crates/vis-cli/tests/net_pkg_it/http.rs::http_sai_kieu`: phần "thiếu `use`" giờ khẳng định
  `check 1 / VS0301` và `run` (`run`, `run --vm`, `run --vm --no-cache`) `exit 2 / VS0301` cùng
  chẩn đoán; phần `http.get(42) ⇒ VS0412` giữ nguyên.
  `cargo test -p vis-cli --test net_pkg_it http_sai_kieu` ⇒ **1 passed / 0 failed**.
- `git diff --check` sạch; `cargo fmt` + `cargo clippy` sạch.

| Cổng | Kết quả | sha256 log |
|---|---|---|
| `./vis-dev gate --fast` | **PASS exit 0** — nextest **3955 passed / 4 skipped**, fmt/clippy/R1..R10/DAG/toolchain/release/doc-examples/readme/self-test/L0 OK | `d374fda2a6bc798b69ccb4c57ca0edd9732642b504621a38bca4d1879562c2bd` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0, `lech=0`** (`tong=100000`, `chay=94425`, `loi_tinh=5575`, 93,3 s, seed `3523158054`) | `db33e048dc76baaff21d49dc4c1c8c1a6c2bfdd3355b645874fbf6f6be3e8f96` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0** | `aee28e555c185ba8bb1725172cb898ebcfab6278575197b39b2c28af034cf86c` |
| Repro sau sửa (§1) | `check 1 / run 2 / VM 2` cùng `VS0301`; đối chứng có `use` xanh | `1fe357d0e0cfdef2469485d701abd66352bd539cc9f538a6a9a5d96e9b7c7d75` |

Log trung gian: `st327d-repro-fix-20261128T223600Z.log` sha `90f5450137ef40d44b6ccc31ae3aeb41dac192581979f3bfb56ebcced476c76f`
(ngay sau bản vá trước khi thu hẹp phạm vi), `st327d-gate.log` sha `d374fda2…2bd`.

## 4. Đề xuất Agent 0

- Đóng **`#24`** trong `agent/SO-NO.md` (Builder **không** tự sửa sổ) với căn cứ §1–§3: dạng
  "`check` xanh / `run` trap `VS0501`" đã hết; `check` exit 1 và `run` exit 2 **cùng `VS0301`
  byte-bằng** trên cả hai engine; có `use std.http` ⇒ xanh như cũ. **Không** tuyên bố đã hạ
  tính năng hay đã làm "check strict với mọi tên cấp tệp" — chỉ riêng tiền tố module std
  được chẩn đoán tĩnh; tên tự do khác vẫn theo `NamePolicy::Permissive` (VD-45).
- **Caveat ghi rõ cho A0**: (a) cú pháp `std.http.get(...)` (viết literal tiền tố `std.`) vẫn
  `VS0501` — đó là tên lạ, không phải idiom `use std.http` + `http.get(...)`; nếu A0 muốn chẩn
  đoán cả dạng này ⇒ mở nợ riêng (cần sửa các chỗ `std.*` trong vish/shell sugar, blast radius lớn
  hơn). (b) Cờ `kiem_tra_use_std` tạo khác biệt giữa CLI và `lower()` thư viện để giữ bất biến
  VD-44 #1; nếu A0 muốn **mọi** caller đều chặt, cần duyệt lại invariant đó trước.
- Không merge/push; chờ Gatekeeper/A0. Không tag phát hành; VD-289 tiếp diễn. Không cấp số nợ mới.
