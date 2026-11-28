<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-338b — repro-first `#47`: trợ giúp `explain` **đã có nguồn chung** trong `vis-diag` — **không tái lập, không sửa mã, đề xuất A0 đóng dạng hết hạn**

- **Nhánh** `plan/st338b`, worktree `/home/ps/viswt/st338b`, HEAD
  `421a4d3a0be22e4ba37139b70e638edfd01c06a2` (`[ST-00] VD-336: chot Song 26 (dong #38/#41, so 47/148) + VD-337 mo Song 27`).
  Nền theo lệnh: `main` `c4ad917495da544312b93318a33e1b0200295c2a`;
  `merge-base(HEAD, main) = HEAD` ⇒ worktree đứng ở **cha** của `main` (cùng mẫu với các lát
  repro-first `ST-335b`/`ST-337b`). **Không** đụng repo chính, **không** merge/push/tag,
  **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` / `agent/QUEUE.md` / SPEC (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40**), `git status --porcelain` và `git diff --stat` **rỗng** trước khi commit.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH` ⇒ rustc/cargo **1.100.0**
  (`0ef1bc386`/`3acc79c0c`; `/usr/bin/cargo` là 1.93.1 nên **không** dùng — build đầu tiên dùng
  `/usr/bin/cargo` bị từ chối `rustc 1.93.1 is not supported`, log
  `/home/ps/vislogs/st338b-build-20261128T163432Z.log`), `CARGO_BUILD_JOBS=2`,
  `TMPDIR=/home/ps/vislogs/tmp-st338b` (đĩa, riêng — `/tmp` là tmpfs chỉ 5,1 G).
  Đĩa đầu **19 G** → cuối **13 G** (> ngưỡng dừng 5 G — không dừng).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli -j 2`, `BUILD_EXIT=0`,
  `/home/ps/vislogs/st338b-build-20261128T163506Z.log` sha
  `aeba35663f92357d98ebf8f66523c1f85cc2492893408ab813ff1394f39c3680`), sha256 lúc repro
  `76d72a46dabc097cb060b84403cda7be7c4a8ad3d7aae574f7d9cd37b7dd4fd4`. Sau `gate --fast`
  (vis-dev build lại `CARGO_PROFILE_DEV_DEBUG=0`) sha256
  `02d1feec165b85c4ab49c98bae9469b00fdcecfdf0b6efd90576d81e169f14d7` — **trùng** binary chuẩn
  của `ST-333a/b/c`, `ST-334a/b/c`, `ST-337b` ⇒ nguồn không đổi; chạy lại 6 ca trên binary đó
  cho **kết quả y hệt** (§2).

## 1. Điểm mấu chốt — nguồn dữ liệu chung **đã tồn tại**

Nợ `agent/SO-NO.md:134` mô tả: *"câu vi/en/ja viết trong `main.rs`; thêm mã mới phải sửa 3 chỗ;
chưa có nguồn dữ liệu chung với `vis explain`"*. Đây **không còn đúng** trên nền hiện tại:

- `crates/vis-diag/src/explain.rs:19` — `pub fn explain_help(lang: Lang) -> ExplainHelp`:
  **một nguồn** cho cả 3 ngôn ngữ (vi `dùng:`/`sổ mã: {khoi} khối, {ma} mã`, en
  `usage:`/`code book: {khoi} blocks, {ma} codes`, ja `使い方:`/`コード帳: {khoi} ブロック、{ma} コード`),
  số khối/mã **đếm động** qua `BLOCKS_RESERVED.len()`/`all_codes().count()` (7/57).
  Header tệp ghi rõ `:3` *"Tách nguyên văn từ `lib.rs` (ST-318d)"*, `:8-9` gắn **`ST-316b (#47)`**.
- `crates/vis-diag/src/lib.rs:22` — `pub use explain::{explain_help, severity_label, ExplainHelp};`
  (đường gọi công khai `vis_diag::explain_help`), test khớp chuỗi 3 ngôn ngữ tại `:261-291`.
- `crates/vis-cli/src/main.rs:35-41` — `fn usage_explain(lang)` chỉ gọi
  `let h = vis_diag::explain_help(lang);` rồi `eprintln!("{}", h.usage)` / `eprintln!("{}", h.book)`;
  comment `:35` ghi **"ST-316b (`#47`): chuỗi vi/en/ja nằm một nguồn trong `vis_diag::explain_help`;
  CLI chỉ in"**. Grep `使い方|code book|sổ mã|7 khối|57 mã|blocks, .* codes|ブロック、` trong
  `main.rs` ⇒ **không có kết quả** (0 bản dịch tay còn lại).
- Lịch sử: `git log -S 'vis_diag::explain_help' -- crates/vis-cli/src/main.rs` ⇒
  `da5590e3 [ST-316b] #199 lowering O(N) + #48 is_pub + #7 Eq long + #186 parity + #145 + #47`;
  `git log -- crates/vis-diag/src/explain.rs` ⇒
  `7be2eabc [ST-318d] vis-diag: tach lib.rs 1070 dong thanh {codes,books,tra_cuu,explain,render}.rs`.
  `agent/QUEUE.md:2233` (hàng `ST-316b`) ghi rõ đóng **`#47`**: *"`vis explain` vi/en/ja về
  `vis-diag`"*.

⇒ `agent/SO-NO.md:134` vẫn ghi `#47` **"mở"** là **sổ stale**, không phải gap kỹ thuật. Theo lệnh:
**không tái lập**, **KHÔNG sửa mã**, đề xuất A0 đóng dạng **hết hạn** (cập nhật sổ). Blast radius
= **0** (0 dòng mã) ⇒ **không HOLD**.

## 2. Ca tối thiểu (repro-first, chạy trong worktree)

Lệnh: `vis explain --lang <vi|en|ja>` (đường **trợ giúp**, không đối số mã — chính là đường
`usage_explain` của nợ `#47`) và `vis explain VS0504 --lang <vi|en|ja>` (đường in mã, đối chứng
3 ngôn ngữ vẫn tới từ `vis-diag`). Log đầy đủ stdout/stderr/exit + sha binary:

- `/home/ps/vislogs/st338b-repro-20261128T163553Z.log` — sha256
  `db3cabd0951e0213ea9f78c6c44acf73264baf65cf39d45a2a90e0855aa035ae` (binary `76d7…fd4`).
- `/home/ps/vislogs/st338b-repro-postgate-20261128T164033Z.log` — sha256
  `df9df6964a68985cffcb9b5afec89f34020c4f886fd297e4bae5779b43414b47`
  (binary sau gate `02d1…f14d7`).

| Ca | Exit | stdout / stderr |
|---|---|---|
| `explain --lang vi` (help) | **2** | stderr `dùng: vis explain [--json] <VSxxxx> [--lang vi|en|ja] \| vis explain --list [--json] [--lang vi|en|ja]` + `sổ mã: 7 khối, 57 mã — \`vis explain --list\` in toàn bộ (mã + câu ngắn); \`--json\` in một dòng máy đọc`; stdout rỗng |
| `explain --lang en` (help) | **2** | stderr `usage: …` + `code book: 7 blocks, 57 codes — …`; stdout rỗng |
| `explain --lang ja` (help) | **2** | stderr `使い方: …` + `コード帳: 7 ブロック、57 コード — …`; stdout rỗng |
| `explain VS0504 --lang vi` | **0** | `VS0504 — lỗi: gửi vào kênh đã \`close\` (không nhận thêm phần tử)` |
| `explain VS0504 --lang en` | **0** | `VS0504 — error: send on a closed channel (no more elements accepted)` |
| `explain VS0504 --lang ja` | **0** | `VS0504 — エラー: 閉じたチャネルへの送信（これ以上受け付けません）` |

**Đọc kết quả**: 3 help khác ngôn ngữ, đúng cú pháp/mã khối từ `explain_help`; 3 câu mã khác
ngôn ngữ; **không có lệch** để vá. Mọi ca chạy lại sau gate cho output y hệt ⇒ nguồn chung ổn định.

## 3. Cổng

- `./vis-dev gate --fast` (`PATH=/home/ps/.cargo/bin:$PATH`, `TMPDIR=/home/ps/vislogs/tmp-st338b`,
  `CARGO_BUILD_JOBS=2`): **PASS**, `GATE_EXIT=0`, log
  `/home/ps/vislogs/st338b-gate-20261128T163620Z.log` sha256
  `41ed81b07f26c665e8ddfdc04791669d9424b43e99919f6ba77e01d3937a6144`;
  nextest `Summary [63.244s] 3956 tests run: 3956 passed, 4 skipped`, L0 OK,
  `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- **Không** chạy `vis-diff` — không đổi mã (VD-289: đổi mã mới bắt buộc diff 100k).

## 4. Kết luận / đề xuất A0

- **`#47` hết hạn**: nguồn dữ liệu chung `vis_diag::explain_help(lang)` đã có từ `da5590e3`
  (ST-316b) và được tách tệp tại `7be2eabc` (ST-318d); CLI chỉ in, 0 bản dịch tay trong `main.rs`.
  Đề xuất A0 **đóng `#47`** tại `agent/SO-NO.md:134` (`mở → đóng`, ghi "hết hạn — nguồn chung
  `vis_diag::explain_help` từ ST-316b/ST-318d, repro 6 ca y hệt, 0 dòng mã"), cập nhật §8 theo
  quy định. Builder **không** tự sửa sổ (VD-279).
- Commit của lát này **chỉ journal** (`[ST-338b] journal: #47 da co nguon chung`); **0 dòng mã**,
  không test mới, không nhánh/tag phát hành; `ST-309` vẫn `BLOCKED`, VD-289 tiếp diễn.
