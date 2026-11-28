<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-327b — repro-first nợ `#29`: lower/tyck khi lex/parse lỗi — **KHÔNG tái lập**

- **Nhánh** `plan/st327b`, worktree `/home/ps/viswt/st327b`, HEAD `741a2935`
  (`[ST-00] VD-314`, gần nhất trước `main` `52579a63` = `[ST-00] QUEUE ST-327a..d`).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` (VD-279).
- **Môi trường**: cargo/rustc **1.100.0** (`rust-toolchain.toml` + `~/.cargo/bin`),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st327b`
  (đĩa, không tmpfs). Đĩa đầu **26 G**, cuối **20 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build --jobs 2 -p vis-cli --bin vis`,
  `BUILD_EXIT=0`, `/home/ps/vislogs/st327b-build.log`). Log cuối cùng chạy **một binary duy nhất**:
  `/home/ps/viswt/st327b/target/debug/vis`, sha256
  `0392625d14329daecb38c5abc56367c478493f5d016a86cbf8cd2746b239c635`
  (build ban đầu `62956706…cbfa`; `gate --fast` build lại ra sha mới như trên — cùng nguồn, không đổi mã).

## 1. Repro (trước khi sửa — thực tế **không** sửa mã)

Log đầy đủ stdout/stderr/exit + sha binary: `/home/ps/vislogs/st327b-repro-final-20261128T133246Z.log`
(sha256 `47c62c0edf5fb687b60cdb1b07f3816324978d90e1ae37f5f7179aa753aedb2e`).
Các tệp ca nằm **ngoài repo** tại `/home/ps/vislogs/st327b-repro/`; chạy trực tiếp binary debug.

| Ca | Nguồn tối thiểu | `vis check` | `vis check --json` |
|---|---|---|---|
| A | `let x = ;` + `let y: int = "s"` (parse lỗi rồi sai kiểu) | exit 1, **chỉ** `VS0201 2:9 mong biểu thức, thật ';'` | 1 diagnostic, **chỉ** `VS0201`; không `VS0412` |
| B | `let x = ;` (đối chứng parse) | exit 1, chỉ `VS0201` | chỉ `VS0201` |
| C | `let y: int = "s"` (đối chứng tyck) | exit 1, `VS0412 2:14 khai báo 'let': cần int, được str` | chỉ `VS0412` ⇒ tyck **có** phát lỗi khi chạy |
| D | `x = 50%` (lỗi **lex** `VS0202`) + `let y: int = "s"` | exit 1, **chỉ** `VS0202 2:7` | chỉ `VS0202`; không `VS0412` |
| F | đảo thứ tự: sai kiểu trước, parse lỗi sau | exit 1, **chỉ** `VS0201 3:9` | chỉ `VS0201`; không `VS0412` |
| G | thiếu `:` sau `fn main()` | exit 1, **chỉ** `VS0201 2:10 mong ':'` | chỉ `VS0201` |
| E (ngoài ca tối thiểu) | `main.vis`: `use ./bad` + `let y: int = "s"`; `bad.vis`: `let x = ;` | exit 1, **chỉ** `VS0201` của `bad.vis` (TAP lấy diagnostic đầu) | 2 diagnostic: `VS0412` của `main.vis` + `VS0201` của `bad.vis` |

Mọi ca stderr đều **rỗng**; exit 1 đúng kỳ vọng. Log bổ sung (cùng kết luận):
`/home/ps/vislogs/st327b-repro-20261128T132451Z.log`, `...-extra-20261128T133229Z.log`.

**Kết luận repro**: ca tối thiểu theo lệnh ST-327b (A/D/F/G — lex/parse lỗi **cùng tệp** với chỗ sai kiểu)
cho **đúng 1 chẩn đoán parse/lex**, **không có chẩn đoán tyck**: `tyck` **không chạy** khi lex/parse lỗi.
Đối chứng C chứng minh `VS0412` vẫn phát được nếu tyck chạy — nên sự vắng mặt ở A/D/F/G không phải
do ca sai kiểu viết sai. Theo mục 2 của lệnh: **không tái lập**, không sửa mã.

## 2. Giải thích ngắn (đọc mã, không sửa)

- `crates/vis-syntax/src/parse/api.rs:79-89`: `parse_file` gộp **lex diagnostic** vào
  `ParseOutput::diagnostics` rồi mới trả ⇒ mọi lỗi từ vựng đều đi cùng lỗi cú pháp.
- `crates/vis-loader/src/modules/nap.rs:174-180`: ngay khi `parsed.diagnostics` không rỗng,
  `Nap::tham` đẩy chẩn đoán, đánh dấu `Mau::Xong` rồi **`return`** — không giải `use`, không
  `lower_into`, không đưa item vào HIR.
- `nap.rs:492-501`: `check(...)` vẫn được gọi trên HIR hợp nhất, nhưng HIR rỗng ⇒ không có
  chẩn đoán tyck (xác nhận bằng A/B/D/F/G). Vậy "lower/tyck chạy khi lex/parse lỗi" **không còn đúng**
  trên đường `check`/`check --json`.
- Nợ gốc nằm ở nhánh **LSP** (`R11/R12` §5.C #29); `R12` #26 ghi chẩn đoán LSP đã đi cùng đường
  `vis check` (ST-80). LSP **không** nằm trong lệnh repro của lát này (chỉ `check`/`--json`) ⇒ không
  đo riêng; A0 có thể yêu cầu repro LSP nếu muốn chốt cả nhánh đó.

### Lưu ý ca E (không sửa, chỉ báo A0)

Khi lỗi parse nằm ở **module phụ**, module chính parse tốt nên vẫn được hạ + tyck: `check --json`
in cả `VS0412` (lỗi kiểu thật của `main.vis`) lẫn `VS0201` (lỗi parse của `bad.vis`); TAP vẫn chỉ
báo `VS0201` đầu. Đây **không** phải nhiễu do parse sinh ra — `main.vis` parse hợp lệ và `VS0412`
là lỗi kiểu độc lập, đúng thiết kế `ST-101` (JSON lấy mọi chẩn đoán). Bỏ tyck trong trường hợp này
sẽ **giấu lỗi kiểu thật**, blast radius lớn ⇒ Builder **không** sửa; nếu A0 muốn tách thành nợ riêng,
cần một phán quyết riêng, không gán vào `#29`.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st327b-*.log`)

| Cổng | Kết quả | sha256 log |
|---|---|---|
| Repro cuối (7 ca × 2 chế độ) | A/B/D/F/G: 1 parse/lex; C: `VS0412`; E: TAP 1 / JSON 2 — theo §1 | `47c62c0e…edb2e` |
| Build binary repro | `BUILD_EXIT=0`, toolchain **1.100.0** | `558c54c2…cfd42` |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955 passed / 4 skipped**, R1..R10 + self-test + 20 ca âm + L0 OK | `b8795dfb…427b9b` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0, `lech=0`** (`tong=100000`, `chay=94425`, `loi_tinh=5575`, seed `3523158054`) | `1b4b5c02…f12579` |

Sha đầy đủ: `st327b-repro-final-20261128T133246Z.log`
`47c62c0edf5fb687b60cdb1b07f3816324978d90e1ae37f5f7179aa753aedb2e`;
`st327b-build.log` `558c54c2283ed5dcc9ff838e56d348e643a40f010938f03a3bb17e6762bcfd42`;
`st327b-gate-fast.log` `b8795dfb0ba50da87fe3450048b98954b24befd5ca51ce47e20efda15b427b9b`;
`st327b-vis-diff-100k.log` `1b4b5c020412535da88a60300e1527980d825b79125b4223c0f8850b78b3be8a`.
**Không** chạy clippy riêng: `gate --fast` đã gồm clippy `-D warnings` và PASS. Không có dòng mã sản
phẩm, test hay cờ nào bị đụng; R8 vẫn **39/40**, 0 binary test cấp 1 mới.

## 4. Đề xuất Agent 0

- Đóng nợ **`#29` dạng "đã hết hạn"** trong `agent/SO-NO.md` (Builder **không** tự sửa sổ):
  căn cứ §1 — khi lex/parse lỗi trong tệp đang kiểm, `Nap::tham` dừng trước lower/tyck,
  `check`/`--json` chỉ trả đúng một chẩn đoán parse/lex, không có chẩn đoán tyck đi kèm.
- Không tuyên bố "LSP đã hết" từ lát này: repro chỉ phủ `vis check` + `--json` theo lệnh; nếu A0
  muốn chốt nhánh LSP của #29, cần repro riêng (vd `didOpen` buffer có lỗi parse).
- Ca E nêu ở §2 là quan sát ngoài ca tối thiểu; Builder đề xuất **giữ nguyên hành vi** và, nếu cần,
  mở nợ riêng do A0 cấp số — không gộp vào #29.
- Không merge/push, không tag phát hành; VD-289 tiếp diễn. Không nợ mới từ lát này.
