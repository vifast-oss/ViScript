<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-343a — Repro-first `#52`: `dong_thut_sai` heuristic văn bản (ST-85b) — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st343a`, worktree `/home/ps/viswt/st343a`, HEAD `3cc2556079a1a85ccf7808df7e00af9550d89f5e`
  (`[ST-00] VD-346: chot Song 31 (dong #42/#54, so 38/157) + VD-347 mo Song 32`). Nền theo lệnh
  `main` `acab2437d159b7647d1b0cc1876d021d65f2c8e1` (`[ST-00] QUEUE: them 4 hang ST-343a..d (VD-347)`)
  là commit `[ST-00]` **docs-only** đứng **sau** HEAD 1 bước (worktree ở cha của nó); **0 dòng mã** đổi
  giữa HEAD và nền. Cây sạch trước/sau. **Không** đụng repo chính, **không** merge/push.
- **Lane**: journal này + `/home/ps/vislogs/st343a-build.log`, `/home/ps/vislogs/st343a-repro-52.log`,
  `/home/ps/vislogs/st343a-repro-52-postgate.log`, `/home/ps/vislogs/st343a-gate-20261128T174911Z.log`
  (ngoài repo, R7). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng
  `agent/SO-NO.md` (`#52` giữ nguyên trạng `mở` để A0 đóng), `agent/DECISIONS.md`, `agent/QUEUE.md`
  (VD-279), **không** cập nhật sổ nợ.
- **Môi trường**: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`).
  Build dùng thẳng `$TC/cargo` với `TC=/home/ps/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/bin`
  và `PATH="$TC:$PATH"` (nếu không, `rustc` PATH rơi về 1.93.1 và cargo từ chối `rust-version = 1.100.0`);
  gate dùng `PATH="$HOME/.cargo/bin:$PATH"` + `RUSTUP_TOOLCHAIN=1.100.0`.
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st343a` (build/repro)
  và `/home/ps/vistmp/st343a-gate` (gate) — **đĩa**, không tmpfs `/tmp`.
  Đĩa **17 G → 13 G** sau build, **13 G → 11 G** sau gate (> ngưỡng dừng 5 G).

## 1. Repro (binary debug trong worktree)

`cargo build --jobs 2 -p vis-cli --bin vis` → `BUILD_EXIT=0`
(2026-11-28T17:47:20Z→17:47:51Z, 31,44 s; log `/home/ps/vislogs/st343a-build.log`, sha256
`96b2e93305ae778e1e1411d6b9359952471b5b5d4bf8d2809c38302ebcf3ac8e`). Binary
`/home/ps/viswt/st343a/target/debug/vis`, sha256 **`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`**
— trùng hệt ST-341a/ST-342b (cùng nguồn, build tái lập được).

**Ca tối thiểu** (đúng lệnh giao: `.vish` có `cmd f(): x` một dòng + `:` ở cột 1 trong comment/chuỗi)
và các ca biên kèm theo, nằm **ngoài repo** tại `/home/ps/vistmp/st343a/repro52/`. Mọi ca chạy
`vis fmt --indent-report <f>` + `vis check <f>`; stdout/stderr/exit + sha từng nguồn ghi tại
`/home/ps/vislogs/st343a-repro-52.log` (sha256 `8d53c045160dae6eec7b598ae822ef164e5b31f8df9f58218407e1ed82f57a12`).

| Ca (nguồn `.vish`) | `fmt --indent-report` / exit | `vis check` / exit | Đọc |
|---|---|---|---|
| A `a_cmd_mot_dong.vish` — `cmd f(): x` + `print(f())` | `0 tệp, 0 dòng lệch` / **0** | `not ok 1` + `# VS0201 1:1 thân \`cmd\` rỗng — cần biểu thức script hoặc một pipeline lệnh` / **1** | `cmd f(): x` **không phải khối một dòng hợp lệ** ⇒ không có khối để mở |
| B `b_cmd_mot_dong_indent.vish` — `cmd f(): x` + dòng thụt | `1 dòng lệch` / **0** | `not ok 1` + `# VS0201 2:3 câu lệnh cấp tệp không được thụt lề` / **1** | heuristic **không** mở khối (dòng kết thúc bằng `x`, không phải `:`) ⇒ đúng |
| C `c_comment_colon.vish` — `# cmd g():` + dòng thụt | `1 dòng lệch` / **0** | `not ok 1` + `# VS0201 2:3 …` / **1** | `:` trong comment `#` bị bỏ (`trim.starts_with('#')`) ⇒ **không** nhầm mở khối |
| D `d_string_colon.vish` — `print("cmd g():")` + dòng thụt | `1 dòng lệch` / **0** | `not ok 1` + `# VS0201 2:3 …` / **1** | từ đầu dòng là `print`, không phải từ khoá khối ⇒ **không** nhầm mở khối |
| E `e_slash_comment_colon.vish` — `cmd x // a:` + dòng thụt | `1 dòng lệch` / **0** | `not ok 1` + `# VS0201 1:7 mong \`(\`, thật \`//\`` / **1** | heuristic **có** gán `trong=true` từ `:` cuối `//` comment (xem §2.1), nhưng tệp tự sai cú pháp ⇒ không ảnh hưởng chương trình hợp lệ |
| F `f_noi_dong_ngoai_ngoac.vish` — `let x = 1 + \` + `  2` | `1 dòng lệch` / **0** | `not ok 1` + `# VS0201 2:3 …` / **1** | dòng thụt không thuộc khối/ngoặc ⇒ chặn đúng (`\` không phải nối dòng, §2.3) |
| G `g_khoi_chuan.vish` — `cmd f():` + thân thụt + `print(f())` | `1 dòng lệch` (thụt 2, chuẩn 4) / **0** | `ok 1` / **0** | baseline hợp lệ: khối mở đúng, thân không bị báo oan |

**Ổn định**: chạy lại **7/7** với binary sau gate `/home/ps/viswt/st343a/target/debug/vis` sha
`02d1feec165b85c4ab49c98bae9469b00fdcecfdf0b6efd90576d81e169f14d7` → stdout/exit **byte-bằng**
logic (`/home/ps/vislogs/st343a-repro-52-postgate.log`, sha256
`a208ce64f5e42f8ecae752befa2d82a72c2125d8aec0ce3bbf048b99af2e6ec3`). `fmt --indent-report` exit 0
và **không sửa tệp** ở mọi ca (đúng `#51`/VD-320); `check` chạy TAP, không treo, không panic.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#52` (`SO-NO.md:139`, nguồn `R13 §5`, còn `mở`) ghi: *“`dong_thut_sai` heuristic văn bản (ST-85b):
dấu `:` cột 1 trong chuỗi/comment có thể bị coi mở khối; khối một dòng `cmd f(): x` không mở khối;
nối dòng `\` ngoài ngoặc chưa hỗ trợ”*. Đây là mô tả **giới hạn cố hữu của một heuristic văn bản**,
không phải lệch so với thiết kế đã chốt. Phép đo §1 + đọc mã cho thấy:

**2.1 — `:` trong chuỗi/comment ở cột 1.** `crates/vis-types/src/lower/khai.rs:135-191`
(`dong_thut_sai`) chỉ dùng để **sinh chẩn đoán** `VS0201` tại
`crates/vis-types/src/lower/co_so.rs:89-98` (gọi ở dòng 91, **trước** `khai::tach` dòng 101) —
không sửa parse/lower/run. Luật: bỏ dòng trống/`#`/`//` (dòng 153), dòng cột 1 lấy
`code = t.split('#').next().trim_end()` rồi `trong = code.ends_with(':') && mo_khoi(code)`
(dòng 159-160; `mo_khoi` chỉ nhận `cmd|fn|impl|type|enum|trait|extern|alias|newtype`, dòng 136-145).
Vì vậy comment `#` (ca C), chuỗi sau từ khoá không phải khối (ca D), và `cmd x # a:` (được `split('#')`
cắt còn `cmd x ` → không kết thúc `:`) đều **không** bị nhầm mở khối. Ca E là trường hợp duy nhất
heuristic gán `trong=true` từ `:` cuối comment `//` (`//` **không** bị strip) ⇒ dòng thụt sau đó
không bị `VS0201` — nhưng `cmd x // a:` tự nó bị parser từ chối (`VS0201 1:7 mong (, thật //`), nên
**không có chương trình hợp lệ nào** bị đổi hành vi. Đây là giới hạn tiềm ẩn đã được A0 chấp nhận
tại `VD-328` khi chọn **không dọn gốc** (xem 2.4).

**2.2 — Khối một dòng `cmd f(): x`.** Heuristic không mở khối vì dòng không kết thúc bằng `:`
(đúng điều nợ mô tả), và **trình biên dịch cũng không chấp nhận dạng này**: ca A cho `VS0201 1:1
thân \`cmd\` rỗng — cần biểu thức script hoặc một pipeline lệnh`, `vis run` exit 2 kèm `VS0301 f chưa
được khai báo`. `grep 'cmd [a-z_]*(.*): ' test/cmd/` → **0** fixture dùng dạng một dòng; thân `cmd`
phải đứng ở dòng thụt sau `cmd f():` (ca G `ok`). Do đó “không mở khối” là đúng, không có ca hợp lệ
nào bị sai.

**2.3 — Nối dòng `\` ngoài ngoặc.** `\` trong ngôn ngữ chỉ là `PUNCT` và ký tự escape **trong chuỗi**
(`docs/SPEC-lex.md:33,57`); **không có luật nối dòng `\`**, cơ chế nối dòng là `|>` ở độ sâu 0
(`docs/SPEC.md:1073`) hoặc nhóm `( … )`. heuristic đếm độ sâu ngoặc **ngoài chuỗi** (`sau`, dòng
164-187) nên dòng tiếp nối trong `( 1 + \` / `  2 )` được phép thụt (đã kiểm `j_cont_block.vish`:
`check ok` exit 0), còn ca F `let x = 1 + \` + `  2` (ngoài ngoặc) bị `VS0201 2:3` — đúng vì không
có khối/ngoặc đang mở. Không phải gap: tính năng nối dòng `\` chưa từng được hứa.

**2.4 — Cùng nguồn với các nợ ST-85b đã xử lý.** Cả bốn nợ là một phát hiện `ST-85b (VD-109)` / §9.5:
`#51` **đúng thiết kế** (VD-320 / ST-329d — fallback văn bản của `fmt --indent-report` chỉ là đếm);
`#53` **không làm có lý do** (VD-328 / ST-333c — dọn gốc `khai::tach` đụng **94 fixture `.vish`** +
**39 `test/cmd`** + 7 ca `vish_indent.rs` + 6 ca `fmt_indent.rs` + **nợ `#52`**, blast radius vượt
tầm `VD-289`; giữ chặn `VS0201` đã đúng); `#54` **đúng thiết kế / hết hạn** (VD-346 / ST-342b).
Hành vi khoá bằng regression test `crates/vis-cli/tests/cli_it/vish_indent.rs` (7 ca, header
“ST-85b (VD-109) — `.vish` **không có block cấp tệp** (§9.5)”), gate hôm nay chạy xanh.

Theo đúng quy tắc lệnh giao — *“Nếu đúng thiết kế/hết hạn ⇒ KHÔNG sửa mã … đề xuất A0 đóng dạng hết
hạn (liên quan `#53` VD-328 đã chọn không dọn gốc)”* — verdict là **đúng thiết kế / hết hạn**.
Blast radius = **0** (không đổi mã, không đụng sổ nợ, không đụng fixture) ⇒ **không** vào diện DỪNG
HOLD; **không** có gap cần A0 vá gấp. Dù ca E có giới hạn tiềm ẩn, sửa nó chính là dọn gốc đã bị
`VD-328` từ chối ⇒ Builder **không tự sửa heuristic**.

**Đề xuất A0**: đóng `#52` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế:

> …đúng thiết kế / hết hạn — ST-85b (VD-109) heuristic văn bản `dong_thut_sai` (`khai.rs:135-191`)
> chỉ sinh chẩn đoán `VS0201` (`co_so.rs:89-98`); repro ST-343a 7 ca: `cmd f(): x` bị `VS0201 1:1
> thân cmd rỗng` (không phải khối một dòng hợp lệ), `# cmd g():` / `print("cmd g():")` + dòng thụt →
> `VS0201 2:3` đúng (không nhầm `:`), `cmd x // a:` gán `trong=true` từ `:` cuối `//` comment nhưng tự
> sai cú pháp `VS0201 1:7 mong (, thật //` ⇒ không ảnh hưởng chương trình hợp lệ, `let x = 1 + \` +
> dòng thụt → `VS0201 2:3` (`\` không phải nối dòng; nối bằng `|>`/ngoặc); baseline `cmd f():` + thân
> thụt `ok` exit 0; `fmt --indent-report` 0/1 lệch exit 0, 7/7 ổn định với binary trước/sau gate (sha
> `decdc567…` / `02d1feec…`). Cùng nguồn `#51`/`#54` (đúng thiết kế) và `#53` (VD-328 chọn không dọn
> gốc, 94 fixture + 39 test/cmd); không sửa mã, không nợ mới.

Lệnh giao yêu cầu **đề xuất A0** nên giữ nợ nguyên trạng `mở`.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật
  QUEUE/DECISIONS, **không** merge/push, **không** tag.
- **Không diff `vis-diff`** (không đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz
  dài, không lặp 3× full gate.
- Ca tối thiểu + log nằm **ngoài repo** (`/home/ps/vistmp/st343a*/...`, `/home/ps/vislogs/st343a-*.log`)
  theo R7 ⇒ không thêm tệp vào cây.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2, TMPDIR đĩa | `/home/ps/vislogs/st343a-build.log`, sha256 `96b2e93305ae778e1e1411d6b9359952471b5b5d4bf8d2809c38302ebcf3ac8e`; binary sha `decdc567…` |
| Repro 7 ca `fmt --indent-report` + `check` | A 0/1 · B 1/1 · C 1/1 · D 1/1 · E 1/1 · F 1/1 · G 1/0 (fmt lệch / check exit); stdout/exit ổn định | `/home/ps/vislogs/st343a-repro-52.log`, sha256 `8d53c045160dae6eec7b598ae822ef164e5b31f8df9f58218407e1ed82f57a12` |
| Repro lặp với binary sau gate | byte-bằng logic **7/7** | `/home/ps/vislogs/st343a-repro-52-postgate.log`, sha256 `a208ce64f5e42f8ecae752befa2d82a72c2125d8aec0ce3bbf048b99af2e6ec3`; binary sha `02d1feec…` |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T17:49:11Z→17:53:38Z) | `/home/ps/vislogs/st343a-gate-20261128T174911Z.log`, sha256 `7185336ae30ffc20f02ecd580518cac209e8d97f85dee43ea343c379676871b3` |
| L0 nextest | **3956/3956 passed (2 slow), 4 skipped**, 0 failed (`Summary [126.034s]` trong log) | cùng log gate; `--- fmt/clippy/luật R1..R10/DAG/self-test/build/doc-examples: OK` |
| R8 | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' | wc -l` = 39 trước **và** sau gate; 0 tệp cấp 1 mới) | `VD-290` |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước/sau (`git status --short` rỗng); 0 tệp `crates/`, 0 fixture, 0 dòng mã sản phẩm | — |

Môi trường cổng: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` (cargo/rustc 1.100.0),
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st343a-gate` (đĩa).
Đĩa đầu/cuối **13 G → 11 G** (> ngưỡng dừng 5 G).
