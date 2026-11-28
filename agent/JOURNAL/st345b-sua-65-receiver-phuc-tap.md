<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-345b — Sửa #65 (phần receiver phức tạp): completion sau `(p).`/`f().`/`a.b.`/generic ra đúng thành viên — **FIX THẬT, lane tối thiểu xác nhận**

- **Nhánh** `plan/st345b`, worktree `/home/ps/viswt/st345b`, HEAD trước làm việc
  `15aad3a8cdb416affd362a1bf15e39ad8f5c143b` (`[ST-00] VD-350: chot Song 33 ... + VD-351 mo Song 34`).
  `main` `83ee57a848c2bef7276d10dc3e0a03f015aa6542` là **con** của HEAD (merge-base = HEAD) — cùng mẫu
  ST-344b: worktree đứng ở cha, **không** rebase/merge/push, **không** đụng repo chính.
- **Lane**: 3 tệp mã + test trong aggregator có sẵn; **0** tệp `.rs` cấp 1 mới (R8 vẫn **39/40**),
  **0** bảng phương thức mới, **0** sửa HIR/`TypeTable`, **0** impl alias-enum, **0** SPEC/DECISIONS/
  QUEUE/SO-NO. Journal + log/driver nằm ngoài repo (R7).
- **Môi trường**: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` ⇒
  `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` (`/usr/bin/cargo` là 1.93.1 ⇒ không dùng).
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st344b` (đĩa, không
  tmpfs). Đĩa **17 G → 11 G** sau toàn bộ build/gate/diff — trên ngưỡng dừng 5 G.

## 1. Quyết định lane: **TỐI THIỂU — không HOLD**

ST-344b/VD-350 từng kết luận “gap lớn, HOLD”. VD-351 mở Sóng 34 yêu cầu thử lại lane tối thiểu.
Kết quả thử nghiệm: **chỉ cần** (a) tách biểu thức receiver ở `nhan_sau_cham`, (b) suy kiểu từ dữ liệu
`ThanhVien` đã có (biến → `kieu_bien`; gọi hàm → `fn_kieu` **mới, chỉ đọc** `HFn::ret`; chain → `truong`),
(c) mở một lớp generic khi kiểu ngoài không có bảng thành viên. **Không** cần bảng phương thức mới,
**không** sửa HIR, **không** đụng impl alias-enum/SPEC ⇒ đúng điều kiện lane tối thiểu của lệnh.

## 2. Repro TRƯỚC (`/home/ps/vislogs/st345b-repro-before.log`)

Build `cargo build -p vis-cli --bin vis` trong worktree: `BUILD_EXIT=0`, log
`/home/ps/vislogs/st345b-build.log` (sha `7e7a65d57325a7d67d9aa80214035833a2c889b716f10381e82f03e772e237ed`).
Binary `target/debug/vis` sha **`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`**
— trùng hệt ST-344b ⇒ cùng nguồn, build tái lập được.

Driver `/home/ps/vislogs/st344b-repro65-driver.py` (không đổi), log sha
`6eaac27ad36cf3de821c4d50f1beaa7b92c2f15d6edeb4353c2dacf983fd84eb`: A `MEMBER_SCOPED`; B/C/F
`FALLBACK_GENERIC` (55 mục); D/E `EMPTY`; G `EMPTY`. `VERDICT: GAP_CAN_A0` — tái lập đúng nợ #65.

## 3. Sửa (3 tệp, **228 dòng thêm / 26 dòng bớt**)

1. `crates/vis-lsp/src/features/goi_y.rs`
   - `nhan_sau_cham` không còn trả một định danh: quét ngược có đếm ngoặc ⇒ trả cả biểu thức
     `a` / `(e)` / `f(e)` / `a.b` (và tổ hợp), vẫn chặn tiền tố không phải định danh.
   - `ten_cuoi_sau_cham` tách riêng để `goi_y_module` giữ nguyên hành vi `std.`/`fs.` (ST-276/305).
   - `boc_ngoac`, `kieu_receiver`, `thanh_vien_cua`, `kieu_con`: suy kiểu receiver rồi lấy trường +
     phương thức; nếu kiểu ngoài không có bảng (`list[P]`, `P?`) thì mở một lớp lấy kiểu con.
2. `crates/vis-lsp/src/analysis/thanh_vien.rs` — thêm `fn_kieu: Vec<(String, String)>`, điền từ
   `HItem::Fn::ret` qua `TypeTable::show` trong `gom`. **Chỉ đọc HIR**, không đổi cấu trúc HIR/bảng.
3. `crates/vis-lsp/tests/lsp_it/lsp/lsp_part2.rs` — 7 ca mới trong aggregator có sẵn: `(p).`,
   `id(p).`, `a.p.`, `xs: list[P]`, `o: Option[P]`, đối chứng `list[int]`, lọc tiền tố `(p).sh`.

## 4. Repro SAU (binary cuối sau gate)

Binary cuối `target/debug/vis` sha **`287682f0d347b494d006ea13bbe7047dcf68169d7e1fc2f1bca458e94f563f33`**.
Log `/home/ps/vislogs/st345b-repro-after.log` sha
`a6030280d9cb07005f6dd177599c7c422187291e87b55d6062ea2501fbfaf30a`: A + B + C + D + E + F đều
`MEMBER_SCOPED` với đúng `["show","ten","x"]` (kind `2/5/5`, detail `fn show(self) -> str` /
`ten: str` / `x: int`); G vẫn `EMPTY` (đối chứng đúng — kiểu đã biết, không bảng thành viên).
`CONCLUSION: DA_HO_TRO (khong tai lap)` / `VERDICT: DA_XU_LY`.

## 5. Cổng xác nhận

| Kiểm | Kết quả | sha256 log / ghi chú |
|---|---|---|
| Build repro TRƯỚC / SAU (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0` cả hai | `st345b-build.log` / `st345b-build-after.log`; binary `decdc567…` → `287682f0…` |
| Repro 7 ca × `lsp --stdio` trước / sau | gap → **đã xử lý** | `st345b-repro-before.log` / `st345b-repro-after.log` (hash ở §2/§4), `DRIVER_EXIT=0` |
| `cargo clippy -p vis-lsp --all-targets -- -D warnings` | **PASS exit 0** (sửa 1 lint `question_mark` ở `kieu_receiver`) | chạy riêng trước gate |
| `./vis-dev gate --fast` | **PASS exit 0** — `--- fmt: OK`, clippy OK, luật R1..R10/DAG/self-test/toolchain/release/build/doc-examples/readme-examples: OK; nextest **3963 passed / 4 skipped** (tăng 7 so với 3956), doc-tests OK | `/home/ps/vislogs/st345b-gate.log` — `6a7feef480e8aa75d230d3e963376b4c9acbbacd1e368649796c8824f540e7d3` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **PASS** — `tong=100000 chay=94425 lech=0` (và lượt 2000 `lech=0`), 7 test OK | `/home/ps/vislogs/st345b-visdiff.log` — `a49c0f4c1521184f19fe73182d7a9b75debdf010b934e3765a675105ccfed551` |
| R8 (VD-290) | **39/40** — `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 | không thêm tệp cấp 1 |

## 6. Phạm vi vẫn nợ (không nằm trong repro VD-351)

`fn_kieu` chỉ lấy hàm cấp tệp; chưa suy kiểu gọi phương thức `impl` (`self.foo().`), generic tổng quát
(`map[K,V]`/`Result[T,E]`/TypeRef tuỳ biến chỉ mở đối số đầu), và **vẫn chưa** mở thành viên cho
`impl` alias/enum hay bảng phương thức lõi `std.str` — đây là vế còn lại của nợ #65, cần A0 quyết định
riêng. Trong lát này **không** tự tuyên bố đóng #65; `agent/SO-NO.md` giữ nguyên để A0 cập nhật.

## 7. Kết luận

Lane tối thiểu **đúng**: sửa được phần receiver phức tạp của #65 mà không đụng bảng phương thức, HIR,
impl alias-enum hay SPEC. Repro trước/sau, gate và diff 100k đều xanh; `lech=0`. **Không HOLD**,
giữ nợ mở cho phần còn liệt kê ở §6. Không merge/push/tag, không đụng repo chính.
