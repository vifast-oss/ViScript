<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-328b — repro-first nợ `#3`: `x.f[i][j] = val` — **KHÔNG tái lập** (VD-268 đã hạ gán lồng)

- **Nhánh** `plan/st328b`, worktree `/home/ps/viswt/st328b`, HEAD `e834dd88171bc544f85568d342e17395806c8b98`
  (nền `main` 9ee4e781 theo lệnh; `merge-base(HEAD, main) = HEAD`).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` (VD-279).
- **Môi trường**: rustc/cargo **1.100.0** (`RUSTUP_TOOLCHAIN=1.100.0`, `rust-toolchain.toml`),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st328b`
  (đĩa, không tmpfs). Đĩa đầu **25 G**, cuối **17 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build --jobs 2 -p vis-cli --bin vis`,
  `BUILD_EXIT=0`, `/home/ps/vislogs/st328b-build.log`), sha256
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`.
  Mọi lệnh trong §1 chạy **một binary duy nhất** này. (`gate --fast` build lại cùng nguồn ⇒
  sha cuối `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`; không đổi mã.)

## 1. Repro — ca tối thiểu theo lệnh: bản ghi `x`, trường `f` là list, lệnh `x.f[i][j] = val`

Log đầy đủ stdout/stderr/exit + sha binary/nguồn: `/home/ps/vislogs/st328b-repro-final-20261128T135049Z.log`
(sha256 `b6609bdbc3bec9b78e82b9c530d238a77ece36c8f5b2cc234f945b788486abd9`).
Tệp ca nằm **ngoài repo** tại `/home/ps/vislogs/st328b-repro/`; chạy trực tiếp binary debug.

| Ca | Nguồn tối thiểu | `vis check` | `vis check --json` | `vis run` | `vis run --vm --no-cache` |
|---|---|---|---|---|---|
| **A** — `var`, `f: list[list[int]]` | `type X: f: list[list[int]]` · `var x: X = {f: [[1,2],[3,4]]}` · `x.f[0][1] = 9` · `print(x.f)` | **exit 0**, `ok 1`, stderr rỗng | **exit 0**, `"ok":true`, `diagnostics:[]` | **exit 0**, `[[1, 9], [3, 4]]\n`, stderr rỗng | **exit 0**, `[[1, 9], [3, 4]]\n`, stderr rỗng — **byte-bằng** interp |
| **B** — `let`, cùng `f` | chỉ đổi `var x` → `let x` | **exit 1**, `VS0412 7:5 chỉ gán được phần tử của var — let/tham số là bất biến (§4.1)` | **exit 1**, mã/message giống, `severity:"error"` | **exit 2**, stderr `VS0412` (stdout rỗng) | **exit 2**, stderr **byte-bằng** interp |
| **C** — `var`, `f: list[int]` (giữa đường là `int`) | `var x: X = {f: [1,2,3]}` · `x.f[0][1] = 9` | **exit 1**, `VS0412 7:5 không chỉ số được kiểu int trong đích gán (§4.1)` | **exit 1**, mã/message giống | **exit 2**, stderr `VS0412` | **exit 2**, stderr **byte-bằng** interp |

**Kết luận repro**: ca **A** — khớp trực tiếp mô tả nợ (`x.f` là list, `x.f[i][j] = val`, gốc `var`
hợp lệ) — **không** trả `VS0412`: `check`/`--json`/`run`/`--vm` đều **exit 0**, ghi đúng phần tử
và hai engine **byte-bằng**. Triệu chứng "*gán sâu hơn một tầng trường là VS0412 có chủ đích*" đã
**hết hạn**: gán lồng được hạ từ **VD-268**. `VS0412` trong ca **B/C** vẫn đúng thiết kế nhưng
**không phải vì độ sâu** — lần lượt là gốc bất biến (`let`/tham số) và kiểu giữa đường không phải
list/map (`int` không chỉ số được). Cả hai cho `check` 1 / `run` 2, interp ≡ VM byte-khớp.
Theo mục 2 của lệnh: **không tái lập lỗi**, **KHÔNG sửa mã**, không mở lane tối thiểu
(đưa `VS0412` trở lại cho ca A sẽ là hồi quy tính năng VD-268).

## 2. Giải thích ngắn (đọc mã, không sửa)

- `crates/vis-types/src/tyck/gan.rs` (VD-268): đích gán là **đường** từ biến `var`/`var self` đi qua
  `Field`/`Index` bất kỳ; `kiem_duong` đi từng bước, `kiem_truong_dich`/`kiem_chi_so_dich` kiểm
  kiểu. `VS0412`/`VS0413` chỉ phát cho **gốc bất biến**, **biểu thức tạm**, **`?.`**, hoặc **kiểu
  giữa đường sai** — không còn "độ sâu > 1 trường" làm lý do từ chối.
- Ca A đã được khoá sẵn trong `crates/vis-cli/tests/lang_it/vd268_nestassign.rs` (`chi_so_long_hai_tang`,
  `truong_ban_ghi_la_list_va_list_long`) và `crates/vis-host-native/tests/security_it/gan_hai_duong.rs`;
  header test ghi rõ trước VD-268 mọi ca sâu hơn một tầng bị chặn `VS0412 … chưa hỗ trợ`.
- Cache bytecode có nhãn riêng (`crates/vis-loader/src/cache.rs:331,393`: "VD-268: cache sinh trước
  gán lồng không được tái dùng" / "cache phải mang nhãn gán lồng") ⇒ ca A dùng `--no-cache` vẫn
  byte-khớp với interp, không phải artifact cache.
- Vì không có dòng sản phẩm/test/cờ nào bị đụng: R8 vẫn **39/40**, 0 tệp `.rs` cấp 1 mới,
  `API-CODES`/`API-STD`/VBC1 không đổi, 0 `unsafe`.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st328b-*.log`)

| Cổng | Kết quả | sha256 log |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain **1.100.0** | `67019909…2eb656d` |
| Repro cuối (3 ca × 4 chế độ) | A: `0/0/0/0` + stdout byte-bằng; B/C: `1/1/2/2` + `VS0412`, interp ≡ VM | `b6609bdb…486abd9` |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955 passed / 4 skipped**, clippy `-D warnings` OK, R1..R10 OK, self-test 20 ca âm OK, L0 OK | `7c351cc9…f2113e3e` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0, `lech=0`** (`tong=100000`, `chay=94425`, `loi_tinh=5575`, 77,6 s, seed `3523158054`) | `e409b0e0…c68eac` |

Sha đầy đủ: `st328b-build.log` `67019909dc959db02e53a00bd7c7515811f88975b0d82f6f71a8470b12eb656d`;
`st328b-repro-final-20261128T135049Z.log` `b6609bdbc3bec9b78e82b9c530d238a77ece36c8f5b2cc234f945b788486abd9`;
`st328b-gate-fast.log` `7c351cc97515bff87a9e3358d19b453ab6cfee1ffb30ed5eb819c723f2113e3e`;
`st328b-vis-diff-100k.log` `e409b0e0a99ddd31fba0f7822db177164f7cebd6dfa7434a63874979d7c68eac`.
**Không** chạy clippy riêng: `gate --fast` đã gồm clippy `-D warnings` và PASS. Diff chạy dù không
đụng compiler/runtime/VM — để đối chứng interp ↔ VM theo yêu cầu lát.

## 4. Đề xuất Agent 0

- Đóng nợ **`#3` dạng "đã hết hạn / tính năng đã có"** trong `agent/SO-NO.md` (Builder **không** tự
  sửa sổ, VD-279): căn cứ §1 — `x.f[i][j] = val` với gốc `var` và `f: list[list[int]]` chạy được,
  `check`/`--json` 0, `run`/`--vm --no-cache` 0, stdout byte-bằng, kể từ **VD-268**.
  **Không** đóng dạng "đúng thiết kế VS0412" như gợi ý ban đầu của lệnh: tuyên bố đó sẽ khẳng định
  điều đã sai sau VD-268. Phần còn đúng của thiết kế là `VS0412` cho **gốc `let`/tham số** và
  **kiểu giữa đường sai** (ca B/C) — đây là hai hạn chế khác, không phải nợ `#3`.
- Không nợ mới từ lát này; không merge/push, không tag phát hành; VD-289 tiếp diễn.
