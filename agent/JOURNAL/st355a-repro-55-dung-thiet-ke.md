<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-355a — repro-first `#55`: bộ sinh fuzz mẫu cố định — **đúng thiết kế / hết hạn, không sửa mã, đề xuất A0 đóng kèm caveat**

- **Nhánh** `plan/st355a`, worktree `/home/ps/viswt/st355a`, HEAD `f2f7d6f1` (`[ST-00] VD-370: chot Song 43 ...`);
  nền theo lệnh giao việc `main` `f9710a4a` (`[ST-00] QUEUE: them 4 hang ST-355a..d`, docs-only, hậu duệ trực tiếp
  của HEAD). **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` (VD-279),
  **không** đổi dòng mã sản phẩm nào, **không** tạo test/không `.rs` cấp 1 mới (R8 giữ **39/40** —
  `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = **39**, `crates/vis-cli/tests` cấp 1 = **8**).
- **Lane**: journal + repro. `crates/vis-vm/tests/diff_100k.rs` **không bị đụng** (0 dòng đổi). Không mở rộng
  bộ sinh (tổ hợp sâu / capacity ngẫu nhiên / `use pkg.*` thành công / cấp quyền runtime) — đó là **task riêng**.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0` (`rustc 1.100.0 (0ef1bc386)`,
  `cargo 1.100.0 (3acc79c0c)`), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/st355a-tmp` (đĩa, không tmpfs). Đĩa đầu **15 G**, cuối **11 G** (> ngưỡng dừng 5 G).
- **VD-289 tiếp diễn**: KHÔNG fuzz 8h / soak / 3× full gate; chỉ fuzz ngắn có sẵn + `gate --fast`.

## 1. Nợ `#55` (nguồn `agent/SO-NO.md:142`, `agent/reports/R13-viscript.md:113-114`)

> Bộ sinh fuzz mẫu cố định (ST-86): 8 nhóm là **mẫu cố định**, chưa ghép tổ hợp sâu; kênh chỉ cặp cân bằng;
> chưa sinh `use pkg.*` **thành công**; `@`/`(write)` mới ở mức cú pháp.

Bốn nhận định đều **đúng với mã hiện tại** (xem §3) — nhưng là **giới hạn phạm vi có chủ đích ngay từ thiết kế**,
không phải lỗi hành vi ngôn ngữ. Journal gốc ST-86 (`agent/archive/journal-pre-v040/2026-11-14.md:1438-1461`)
ghi rõ: *"8 nhóm `Nhom` **mẫu cố định, kết thúc được, tất định**"* và ngay dòng 1459 liệt các điểm trên thành
**"Nợ"** — tức đã được nhận diện là ranh giới harness, để dành cho task mở rộng riêng.

## 2. Repro — fuzz ngắn có sẵn, không vi phạm

Mọi stdout + exit + sha256 ngoài repo `/home/ps/vislogs/` (không commit).

| Lệnh | Kết quả | Log / sha256 |
|---|---|---|
| `cargo test -p vis-vm --test diff_100k -- --nocapture` | **7/7 PASS, 0 failed**; `DIFF tong=1000 ... lech=0`; `DIFF tong=2000 ... lech=0`; `NHOM_HON_HOP [228,204,144,111,110,135,28,42]` (đủ 8 nhóm) | `st355a-repro-tests.log` / `0619c517d01ff23632830358f7ccf9e1ac828ac50d21dc7bdc31d7a43ec3207a` |
| `VIS_DIFF_N=5000 VIS_DIFF_SEED=20261129 ./bin/vis-diff` | `tong=5000 loi_tinh=274 chay=4726 **lech=0** giay=3.0`, `DIFF_EXIT=0` | `st355a-repro-diff5k.log` / `f164a6e7cccfb4db6f95f3244914615bf62c707c9ee37ec916caa52a8d2124c7` |

`loi_tinh=274` là **mẫu âm cố ý** của bộ sinh hỗn hợp (frontend chặn), không phải lỗi — cùng giải thích với
`fuzz-v055.md` §4. Không có artifact/panic/lệch nào để lưu.

## 3. Đối chiếu 4 nhận định với mã `crates/vis-vm/tests/diff_100k.rs`

| # | Nhận định | Mã | Đánh giá |
|---|---|---|---|
| 1 | 8 nhóm mẫu cố định, chưa tổ hợp sâu | `Nhom` (9 biến thể, dòng 235-264) + `nhom_async/chan/cap/derives/trait/assert` (267-306) trả chuỗi hardcode; chỉ `loi_chay/loi_tinh/closure_cap_tep` chọn từ **tập biến thể cố định** (4/3/8) | **Đúng thiết kế**: cố định/tất định/kết thúc được là bất biến của harness chạy trong cổng (dòng 233-234, 426-434). Tổ hợp sâu = mở rộng coverage, task riêng. |
| 2 | Kênh chỉ cặp cân bằng | `nhom_chan()` (274-280): `chan[int](1)`, `chan[str](0)`, send/recv/close đan xen **có chủ đích**, không random capacity | Coverage limitation có chủ đích; hành vi kênh thật được phủ bởi `test/conformance`, `crates/vis-cli/tests/async_it/*`; "chưa `select`/timeout" đã là nợ riêng R13 §5. Không phải lỗi. |
| 3 | Chưa sinh `use pkg.*` **thành công** | `nhom_loi_chay()` (311) chỉ sinh `use pkg.khong_co` ⇒ `VS0701`; comment 706-707 nêu rõ gói do **CLI** phân giải, nên so hai đường thật ở `crates/vis-cli/tests/diff_loi.rs` | Harness in-process không có CLI/lock/store — nằm ngoài phạm vi. Đường **lỗi** đã phủ; đường **thành công** phủ bởi pkg test riêng (ST-71/ST-90). Không phải lỗi. |
| 4 | `@`/`(write)` mới mức cú pháp | `nhom_cap()` (282-286): `fn main(d: cap[Dir] @ p"./x" (write))` chỉ in `7`, so interp/VM cú pháp | Đúng phạm vi differential cú pháp; cấp quyền runtime được phủ riêng (ST-315c `#197` Landlock, `vis-plugin-host` cap_dir_ro_rw). Không phải lỗi. |

**Kết luận repro**: cả 4 là mô tả chính xác ranh giới của một **differential harness tất định**, không phải
correctness bug. Mọi tính năng tương ứng (async/chan/cap/`use pkg.*`/`@`/`(write)`) đều có test chuyên biệt
khác trong repo; mở rộng bộ sinh là tăng coverage ⇒ **task riêng**, không phải sửa nợ này tại chỗ.

## 4. Cổng

- `./vis-dev gate --fast` → **`3965 passed / 4 skipped`, `GATE_EXIT=0`**, dòng cuối
  `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- Log `/home/ps/vislogs/st355a-gate-fast.log`, sha256 `6b774610d3e53c8c5ed8d1d892ffa5ce65208724ee92dbc384e2dcbbcc3a92fc`.
- **KHÔNG chạy `vis-diff` 100k** ở bước cổng (VD-289; cũng không đụng compiler/runtime/VM — 0 dòng mã đổi).
  `vis-diff` N=5000 ở §2 chỉ là repro ngắn, không phải cổng.

## 5. Đề xuất A0

**Đóng `#55` (mở → đóng) kèm caveat**:

> `#55` là giới hạn phạm vi có chủ đích của bộ sinh differential ST-86 (mẫu cố định, tất định, kết thúc được),
> đã được ghi nhận ngay từ thiết kế — **không phải lỗi hành vi**. Repro: 7/7 test + differential N=5000 seed mới
> `lech=0`, gate 3965/3965. Đóng nợ này có nghĩa là **chấp nhận phạm vi mẫu cố định**; mọi mở rộng coverage
> (tổ hợp sâu, capacity kênh ngẫu nhiên, `use pkg.*` thành công, cấp quyền runtime `@`/`(write)`,
> fuzz `close`/spawn lồng sâu) phải mở **task riêng**, không gộp vào đây. Các tính năng tương ứng đã có test
> chuyên biệt ngoài harness này.

- Không cấp số nợ mới; sổ §8 giữ nguyên (`#9`/`#23`/`#57`/`#66`/`#99` GIỮ MỞ, gap `#205` giữ).
- `ST-309` vẫn `BLOCKED`; không tag, không tuyên bố phát hành.

## 6. Phạm vi lát

Journal-only, **0 dòng mã sản phẩm**, **0 test mới**, **0 diff**. R8 **39/40**.
