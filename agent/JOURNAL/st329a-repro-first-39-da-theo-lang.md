<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-329a — repro-first nợ `#39`: trợ giúp `vis explain` **đã theo `--lang`** — KHÔNG tái lập (hết hạn)

- **Nhánh** `plan/st329a`, worktree `/home/ps/viswt/st329a`, HEAD `7effc58a75cef7863c5bb79f48bd9506df3715a5`
  (nền `main` `5ce5738b` theo lệnh; HEAD thực tế là `[ST-00] VD-318` nằm trong `main`,
  `merge-base(HEAD, main) = HEAD`, `main` hiện `0a524222`).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` (VD-279).
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH` +
  `RUSTUP_TOOLCHAIN=1.100.0`; `/usr/bin/cargo` là 1.93.1 nên **không** dùng),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st329a`
  (đĩa, không tmpfs). Đĩa đầu **25 G** → cuối **18 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build --jobs 2 -p vis-cli --bin vis`,
  `BUILD_EXIT=0`, `/home/ps/vislogs/st329a-build.log`), sha256
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`.
  Mọi lệnh trong §1 chạy **một binary duy nhất** này; `gate --fast` build lại cùng nguồn.

## 1. Repro — đúng các lệnh của yêu cầu

Log đầy đủ stdout/stderr/exit + sha binary/nguồn:
`/home/ps/vislogs/st329a-repro-final-20261128T140729Z.log`
(sha256 `6439d723928ef593f3d71dfb26c0a639c6a2a8225367fc7d52779169fa8dd87d`;
bản chụp sơ bộ cùng nội dung: `st329a-repro-20261128T140722Z.log`).

| Lệnh | stderr (stdout rỗng trừ dòng có ghi) | exit |
|---|---|---|
| `vis explain --help` | `vis explain: không hỗ trợ cờ \`--help\`` + **`dùng:`** (vi) + `sổ mã: 7 khối, 57 mã …` | 2 |
| `vis --help` | **`dùng:`** toàn cục (vi) + dòng `vis test --timeout <ms>` | 2 |
| `vis explain --lang en` | **`usage:`** + `code book: 7 blocks, 57 codes — …` | 2 |
| `vis explain --lang ja` | **`使い方:`** + `コード帳: 7 ブロック、57 コード — …` | 2 |
| `vis --lang en --help` | **`dùng:`** toàn cục (vi) — cờ cấp cao nhất không có `--lang`, rơi `_ => usage()` | 2 |
| `vis explain --lang en --help` (đối chứng thứ tự cờ) | lỗi cờ lạ, nhưng trợ giúp **tiếng Anh** (`usage:`/`code book:`) | 2 |

Bổ sung trong cùng log: `vis explain --list --lang en` và `--lang ja` in đủ **57 dòng**,
câu ngắn **và cột severity đã dịch** (`error`/`warning`, `エラー`/`警告`), exit 0;
`vis explain --json --lang en VS0101` ⇒ `{"code":"VS0101","severity":"error","title":"unterminated string","body":"VS0101 — error: unterminated string"}`
(severity ổn định cho máy đọc theo VD-270), exit 0.

**Kết luận repro**: cả ba vế của nợ `#39` đều **không tái lập**.
Trợ giúp `explain` theo `--lang` (vi/en/ja), số khối/mã **đếm động** (7/57, không còn “32 mã”),
và `--list` đã dịch cả nhãn severity. Theo mục 2 của lệnh: **KHÔNG sửa mã**, không mở lane
`cli/`, không đụng SPEC/data, không mở nợ mới (`vis --lang` toàn cục không tồn tại là hành vi
khác, ngoài phạm vi `usage_explain` của nợ này). R8 giữ **39/40**, 0 tệp `.rs` cấp 1 mới.

## 2. Giải thích (đọc mã, không sửa)

- `crates/vis-cli/src/main.rs:36` — `fn usage_explain(lang: Lang)` nhận ngôn ngữ, gọi
  `vis_diag::explain_help(lang)` rồi in `h.usage`/`h.book`. Nhận `--lang` ở vòng lặp cờ
  (`main.rs:118`), `None` ⇒ `usage_explain(lang)` (`main.rs:167`); cờ lạ cũng đi qua
  `usage_explain(lang)` nên thứ tự cờ tự do.
- `crates/vis-diag/src/explain.rs:19` — `explain_help` là **một nguồn** cho cả 3 ngôn ngữ;
  `khoi = BLOCKS_RESERVED.len()`, `ma = all_codes().count()` (⇒ 7/57), không viết cứng số.
  Chuyển khỏi `main.rs` ở **ST-316b (`#47`)**, tách tệp ở **ST-318d**.
- `severity_label(sev, lang)` (`explain.rs:52`) dịch nhãn ở chế độ người đọc; `severity_json`
  (`main.rs:44`) giữ `error`/`warning` cho máy đọc (VD-270).
- Có sẵn test khoá hành vi: `crates/vis-diag/src/lib.rs::explain_help_khop_chuoi_cu` (3 ngôn
  ngữ, khớp nguyên văn) và `crates/vis-cli/tests/cli_it/explain_moi.rs::tro_giup_neu_du_so_ma`
  (số mã động + “7 khối”).

## 3. Cổng xác nhận (log `/home/ps/vislogs/st329a-*.log`)

| Cổng | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (`BUILD_EXIT=0`, 1.100.0) | OK | `a7342bc31fc24ae9400b3130fa6850236a4e0f28b9231029c5d292afe6be2c93` |
| Repro cuối (7 lệnh, stdout/stderr/exit + sha binary) | en/ja theo `--lang`, 7 blocks/57 codes; KHÔNG tái lập | `6439d723928ef593f3d71dfb26c0a639c6a2a8225367fc7d52779169fa8dd87d` |
| `./vis-dev gate --fast` | **PASS exit 0** — clippy `-D warnings` OK, R1..R10 OK, DAG self-test OK, self-test case âm OK, L0 nextest **3955 passed / 4 skipped** + doc-tests OK | `93b9ca93e3e2f197325011fc9bc9e8840b8f49895341bb6d032a2dbcc879ce69` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0, `lech=0`** (`tong=100000`, `chay=94425`, `loi_tinh=5575`, 177,9 s, seed `3523158054`) | `85bcf51462f1a5a111cef9593f2508168edda2cc26fb553376d316b2ea704693` |

Clippy riêng **không cần**: `gate --fast` đã chạy `cargo clippy --workspace --all-targets --
-D warnings` và PASS. Diff vẫn chạy dù **không đụng** compiler/runtime/VM, để đối chứng
interp ↔ VM cùng yêu cầu lát; không có thay đổi mã sản phẩm nào.

## 4. Đề xuất Agent 0

- Đóng nợ **`#39` dạng "đã hết hạn"** trong `agent/SO-NO.md` (Builder **không** tự sửa sổ,
  VD-279): căn cứ §1 — `vis explain --lang en|ja` trả `usage:`/`code book:` và
  `使い方:`/`コード帳:` với số đếm động **7 khối/57 mã**, `--list` dịch cả severity;
  hành vi này có từ **ST-316b (`#47`)** rồi tách nguồn ở ST-318d.
- Gợi ý sửa dòng sổ thành dạng đã hết hạn, ví dụ: *“đóng ở ST-329a — `usage_explain(lang)` theo
  vi/en/ja, số khối/mã đếm động, `--list` severity dịch (ST-316b/ST-318d)”*.
- Không nợ mới, không merge/push, không tag; VD-289 tiếp diễn.
