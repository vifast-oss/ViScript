<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-377b — Audit repro-first VS3 `#114` (`source_hash` ≠ khoá cache) — journal-only, giữ VS3, đề xuất A0

- **Nhánh** `plan/st377b`, worktree `/home/ps/viswt/st377b`, HEAD
  `8f6feec5896099925c36ca7ad38363e5ca9de339` (`[ST-00] VD-415: chot Song 65 (#12 HOLD, so 0/195) + VD-416 mo Song 66`).
  Nền giao `main` `3abe1115` theo brief; `git merge-base main HEAD` = HEAD (không đụng repo chính).
  **Không** merge/push/tag, **không** đổi sổ (`agent/SO-NO.md` §5/§6 A0-owned), **không** đụng
  `DECISIONS.md`/`QUEUE.md`/`SPEC*`/`R<n>`, **không** chạm lane `a/c/d`.
- **Lane**: journal này + log **ngoài repo** (R7):
  `/home/ps/vislogs/st377b-repro-114.log`, `/home/ps/vislogs/st377b-gate-fast.log`,
  `TMPDIR=/home/ps/vislogs/st377b-tmp` (đĩa riêng, không tmpfs). `CARGO_BUILD_JOBS=2`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** `vis-diff` (không đụng
  compiler/runtime/VM).
- **Nguồn sự thật**: `crates/vis-loader/src/cache.rs`, `crates/vis-bytecode/src/{codegen,format,verify,decode,encode}.rs`,
  `crates/vis-cli/tests/cli_it/st246_cache_compat.rs`, journal `agent/archive/journal-pre-v040/st126-dong-bang-api.md` §8
  (đường dẫn cũ `JOURNAL/st126` trong sổ), `agent/SO-NO.md` dòng 202/322, `agent/DECISIONS.md` VD-405
  (dòng 5345) + VD-416 (dòng 5471), `agent/JOURNAL/st371b-audit-vs3-st126-129.md`.

## 1. Repro-first — bằng chứng chạy thật (log `st377b-repro-114.log`)

Chạy `vis run --vm` trên nguồn `print(42)\n` với `XDG_CACHE_HOME` riêng, rồi đọc/ghi byte artifact:

| Đại lượng | Giá trị | Ý nghĩa |
|---|---|---|
| `H = source_hash(text)` (byte `6..38` của `.vbc`, do `codegen.rs:224` ghi) | `58a44735ffdfa6b14977516ad6e6e642d477999cd361537028f2d6b99e07ad68` | đúng `sha256(b"print(42)\n")` — `stored == H` |
| `K = khoá cache` (= tên tệp `158b8b…vbc`, do `cache.rs:136` `source_hash(&s)` trên chuỗi closure) | `158b8b11d57bde8700d4b651f2b3b8cbda580569d375549a8d0ec6b23aebdc2f` | **khác H**; `H == K ? False` |

**Ca tamper**: giữ nguyên tên tệp (khoá `K`) và mọi byte khác, ghi `source_hash = 0xAA*32` vào byte
`6..38`, rồi chạy lại `vis run --vm` ⇒ **vẫn in `42\n`, exit 0**; artifact sau chạy vẫn mang `0xAA*32`
(runtime không từ chối, không ghi đè, không đối chiếu). Kết luận trực tiếp: **verifier/loader bỏ qua
trường `source_hash`** — đúng lời `st126-dong-bang-api.md` §8: *"verifier đọc `source_hash` rồi bỏ qua"*.

## 2. Đối chiếu mã — đã xử lý / thu hẹp hay còn VS3

| Mặt | Trạng thái | Bằng chứng |
|---|---|---|
| Hậu quả "bytecode cũ dùng nhầm" | **Đã thu hẹp** | `cache.rs::khoa_multi_voi_version` đưa `vis_bytecode::VERSION` vào khoá; `PHIEN_BAN` mang 20+ nhãn đổi ngữ nghĩa (`vd241…st367a`); `load_verified`/`load_verified_with_fee` từ chối artifact v1. `st246_cache_compat.rs::cache_v1_bi_bo_source_bien_dich_lai_chay_dung_hai_engine` cài artifact v1 in sai `999` ⇒ lần sau vẫn in `42` (VM + interp). |
| Core #114 — đối chiếu `source_hash` ↔ khoá cache khi nạp | **Còn VS3** | `codegen.rs:224` vẫn `hash: source_hash(text)` (văn bản tệp chính); `cache.rs:136` vẫn là hash closure riêng (có `bang_the_hash()`, `VERSION`, `PHIEN_BAN`, chế độ). `grep -n source_hash crates/vis-bytecode/src/verify.rs` = **0 hit** ⇒ `verify()`/`load_verified()` (verify.rs:513-517) chỉ decode+verify cấu trúc, **không đụng** `source_hash`. Artifact v1 giả trong `st246_cache_compat.rs` dùng `source_hash: [7;32]` tuỳ ý mà vẫn bị chặn **nhờ `VERSION`, không phải nhờ `source_hash`**. |

`SO-NO.md:202` giữ nguyên dòng `| 114 | hash nguồn VBC1 ≠ khoá cache … | chuyển VS3 |`.
`DECISIONS.md:5345` (VD-405) đã chốt sau `ST-371b`: **"partial ≠ resolved ⇒ giữ nguyên VS3, KHÔN auto-đóng"**.
`VD-416` (`:5471`) giao `ST-377b` audit lại, **không tự đổi sổ**.

## 3. Kết luận + đề xuất A0 (chỉ đề xuất, sổ giữ nguyên)

**Kết luận: `#114` CÒN VS3** (thu hẹp một phần như `ST-371b`; repro lần này xác nhận trực tiếp
`tamper source_hash ⇒ vẫn load`). Không tự đóng, không tự đổi trạng thái sổ.

Đề xuất A0 (tuỳ chọn, cần VD riêng nếu muốn chốt):
1. **Giữ VS3** như VD-405; đính chính diễn đạt thành "hậu quả tái dùng artifact cũ đã bị chặn bởi
   ST-246 `VERSION` + `bang_the_hash`; riêng trường `source_hash` vẫn là bản sao không ai kiểm".
2. Nếu muốn đóng: cần VD riêng cho phép đối chiếu `source_hash` với nguồn/khoá lúc nạp, hoặc đưa
   khoá closure vào header (VBC2) — **thay đổi định dạng/API**, không làm trong lane journal-only.
3. Không mở lại `#113/#115/#118/#119` (đã audit ở `ST-371b`, không thuộc phạm vi `ST-377b`).

## 4. Cổng + phạm vi

- `TMPDIR=/home/ps/vislogs/st377b-tmp CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/ps/ViScript/target
  ./vis-dev gate --fast` ⇒ **EXIT 0 / PASS**: `vis-dev check: PASS`, `report-check: PASS (37 báo cáo,
  604 hàng QUEUE)`, `L0 summary: 3973 tests run: 3973 passed, 4 skipped` — khớp baseline 3973.
- Log `/home/ps/vislogs/st377b-gate-fast.log`, sha256
  `4fc88724fba2682e21fbdd35ecf409169fc09e3efa055eee8e5f6f18768ef84d`.
- Log repro `/home/ps/vislogs/st377b-repro-114.log` (51 dòng, có sha/HEAD/byte values).
- **R8 39/40** (đếm `*.rs` cấp 1: 39/40, `vis-cli` 8/15; self-test "tổng > 40 bị bắt" PASS ở dòng 96
  của log gate). **0** tệp `.rs` cấp 1 mới, **0** tệp `crates/` đổi.
- Disk trước gate `/` **12G** avail, sau gate **10G** — đều > ngưỡng dừng 5G ⇒ không dừng.
- `ST-309` vẫn `BLOCKED`, không tag; A0 chốt riêng `[ST-00]`.
