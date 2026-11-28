<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-342b — Repro-first `#54`: `topmix2` đổi hành vi (ST-85b) — **`VS0201` đúng §9.5 / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st342b`, worktree `/home/ps/viswt/st342b`, HEAD `a9770812fdcb86d11d1cae3ebafed9c060f00e3f` (nền theo lệnh `main` `ea84523a1b22fa586fe312bbc1ee1577bfb42995` = commit `[ST-00]` **docs-only** ngay sau HEAD này: 4 dòng QUEUE cho ST-342a..d, **0 dòng mã** đổi giữa HEAD và nền). Cây sạch trước/sau. **Không** đụng repo chính, **không** merge/push (kể cả khi `main` đã tiến các lane song song).
- **Lane**: journal này + `/home/ps/vislogs/st342b-build.log`, `/home/ps/vislogs/st342b-repro-54.log`, `/home/ps/vislogs/st342b-gate-20261128T173604Z.log` (ngoài repo, R7). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng sổ nợ (`agent/SO-NO.md` giữ `#54` nguyên trạng `mở` để A0 đóng), **không** cập nhật QUEUE.
- **Môi trường**: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`); build dùng thẳng `$TC/cargo` với `PATH="$TC:$PATH"` (nếu không, `rustc` trên PATH rơi về 1.93.1 và cargo từ chối `rust-version = 1.100.0`), gate dùng `PATH="$HOME/.cargo/bin:$PATH"` + `RUSTUP_TOOLCHAIN=1.100.0`. `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st342b` (build/repro) và `/home/ps/vistmp/st342b-gate` (gate) — **đĩa**, không phải tmpfs `/tmp`. Đĩa **17 G → 14 G** sau build, **14 G → 11 G** sau gate (> ngưỡng dừng 5 G).

## 1. Repro (binary debug trong worktree)

Build `cargo build -p vis-cli --bin vis` → `BUILD_EXIT=0` (2026-11-28T17:34:30Z→17:35:06Z, 36,73 s; log `/home/ps/vislogs/st342b-build.log`, sha256 `fd4d15acf4465cb57824cea54aecb542f07b84fe915f020196d78aef328b88af`). Binary `/home/ps/viswt/st342b/target/debug/vis`, sha256 **`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`** — trùng hệt ST-341a/ST-340b (cùng nguồn, build tái lập được).

**Ca tối thiểu** (đúng wording #54: 2 dòng cấp tệp, dòng 2 thụt **1** dấu cách) — tệp ngoài repo `/home/ps/vistmp/st342b/repro54/topmix2.vish`, sha256 `6acd3aaaf582b6dff11a84ddb24865173146af9b70295bc60bcfde835ab77981`, bytes (`cat -A`):

```
print("y")$
 print("x")$
```

Log tổng hợp (sha binary + sha ca + stdout/stderr/exit từng lệnh): `/home/ps/vislogs/st342b-repro-54.log`, sha256 `741e8ecb76e545fe09d1acdeb144bbbb07ae5f22f2261d24068fac5b2e5e763f`.

| Lệnh | exit | stdout | stderr | Kết luận |
|---|---|---|---|---|
| `vis check <f>` | **1** | TAP `1..1` / `not ok 1` + `# VS0201 2:2 câu lệnh cấp tệp không được thụt lề (\`.vish\` không có block cấp tệp)` | rỗng | chặn đúng, không chạy dòng sai |
| `vis run <f>` | **2** | rỗng | `topmix2.vish:2:2: error VS0201: câu lệnh cấp tệp không được thụt lề (\`.vish\` không có block cấp tệp)` | interp: `VS0201` dòng 2 |
| `vis run --vm --no-cache <f>` | **2** | rỗng | **byte-bằng** interp (sha stderr `231079904a53e5c96a5b362e8eaaad4729fe9ca6870c0b41d4376d86538a8819` ở cả hai) | VM trùng interp |

**Không in `y`/`x`** ở cả ba đường — tức dòng thụt **không** còn chạy như lệnh ngoài.

## 2. Kết luận: **`VS0201` đúng §9.5 (hết hạn / đúng thiết kế)** ⇒ KHÔNG sửa mã

`#54` (`SO-NO.md:141`, nguồn `R13 §5`, còn `mở`) ghi: *“`topmix2` đổi hành vi (ST-85b): dòng cấp tệp thứ hai thụt lề trước đây chạy như lệnh ngoài, nay báo `VS0201` (đúng §9.5 nhưng đổi hành vi với tệp sai thiết kế)”*. Phép đo §1 khớp thiết kế đã chốt, năm nguồn độc lập:

1. **§9.5 / ST-85b (VD-109) chốt nhánh A**: `.vish` **không có block cấp tệp** ⇒ dòng thụt cấp tệp là `VS0201`. Hiện thực tại `crates/vis-types/src/lower/co_so.rs:85-98` (comment nguyên văn: *“ST-85b (VD-109): dòng cấp tệp thụt lề **không** thuộc khối nào ⇒ `VS0201` rõ (trước đây bị `khai::tach` nuốt im lặng). `.vis` (script) không đi nhánh này.”*) — kiểm chạy **trước** `khai::tach`, trên cả hai engine.
2. **Regression test khoá hành vi**: `crates/vis-cli/tests/cli_it/vish_indent.rs` header *“ST-85b (VD-109) — `.vish` **không có block cấp tệp** (§9.5)”* + ca `dong_thut_sau_bao_loi` (dòng 77-88) đúng `topmix2`: `ghi("a.vish", "print(\"y\")\n print(\"x\")\n")` ⇒ exit 2, stdout `""`, chứa `:2:2:`; helper `hai_duong` so **byte-bằng** interp↔VM. Gate hôm nay chạy ca này xanh (`(672/3956) PASS`, 3956/3956 chung).
3. **Repro hôm nay** (§1): `check` exit 1 / `run` + `run --vm --no-cache` exit 2, cùng `VS0201 2:2`, stderr hai engine byte-bằng, stdout rỗng. Binary sha `decdc567…` trùng ST-341a ⇒ cùng nguồn, tái lập được.
4. **Hành vi CŨ là bug, không phải thiết kế**: căn nguyên ghi ở `JOURNAL/st333c-repro-53-hold.md` §1/§2 và archive `2026-11-14.md` mục ST-85b — `khai::tach` (`khai.rs:23-30/104-120`, `la_khai_bao_voi` trả `true` cho **mọi** dòng thụt) nuốt dòng thụt thành tiền tố khai báo; với `topmix2` `moc=0` ⇒ dòng thụt bị hạ như **lệnh ngoài** và chạy. Đây chính là *“tệp sai thiết kế”* trong wording #54: tệp có dòng thụt cấp tệp không hợp lệ. Đổi từ chạy im lặng sang báo lỗi là **sửa bug**, không phải regression hay gap.
5. **Cùng nguồn với `#53` đã xử lý**: `#53` (`khai::tach` chưa dọn gốc) được A0 chọn **không làm có lý do** tại `VD-328` / ST-333c vì `VS0201` đã chặn đúng, dọn gốc đụng 94 fixture `.vish` + 39 `test/cmd` + nợ `#52`. `#54` là vế *“đổi hành vi”* của cùng phát hiện ST-85b: chặn đã đúng, **không** cần đụng parser để đóng nợ này.

Theo đúng quy tắc lệnh giao — *“Nếu `VS0201` đúng §9.5 đã chốt (hết hạn/đúng thiết kế) ⇒ KHÔNG sửa mã … đề xuất A0 đóng”* — verdict là **đúng thiết kế / hết hạn**. Blast radius = **0** (không đổi mã, không đụng sổ nợ, không đụng fixture) ⇒ **không** vào diện DỪNG HOLD; **không** có gap cần A0 vá gấp.

**Đề xuất A0**: đóng `#54` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế:

> …đúng §9.5 / hết hạn — ST-85b (VD-109) chốt `.vish` không có block cấp tệp (`co_so.rs:85-98`, test `vish_indent.rs::dong_thut_sau_bao_loi` khoá cả 2 engine); repro ST-342b `print("y")` + ` print("x")`: `vis check` exit 1 TAP `not ok` + `VS0201 2:2`, `vis run` / `vis run --vm --no-cache` exit 2 stderr byte-bằng (sha `23107990…`), stdout rỗng, binary sha `decdc567…` trùng ST-341a. Hành vi cũ “chạy dòng thụt như lệnh ngoài” là bug `khai::tach` (`#53`), nay chặn đúng — không sửa mã, không nợ mới.

Lệnh giao yêu cầu **đề xuất A0** nên giữ nợ nguyên trạng `mở`.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật QUEUE, **không** merge/push.
- **Không diff `vis-diff`** (không đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài, không lặp 3× full gate.
- Ca tối thiểu + log nằm **ngoài repo** (`/home/ps/vistmp/st342b/...`, `/home/ps/vislogs/st342b-*.log`) theo R7 ⇒ không thêm tệp vào cây.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T17:36:04Z→17:40:10Z) | `/home/ps/vislogs/st342b-gate-20261128T173604Z.log`, sha256 `c612840098d630dd1667ba51eed70ec6d9f90f422df3e0d0fcb70e37471868aa` |
| L0 nextest | **3956/3956 passed, 4 skipped** (64,947 s, 0 failed) — dòng `Summary` của log gate | bao gồm `vis-cli::cli_it::vish_indent::dong_thut_sau_bao_loi` |
| R8 | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 trước **và** sau gate; 0 tệp cấp 1 mới) | `VD-290` |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước/sau (`git status --short` rỗng); `git diff --name-only ea84523a..HEAD -- '*.rs' '*.vis' '*.vish'` rỗng | 0 dòng mã sản phẩm |

Môi trường cổng: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` (cargo/rustc 1.100.0), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st342b-gate` (đĩa). Đĩa đầu/cuối **14 G → 11 G** (> ngưỡng dừng 5 G).
