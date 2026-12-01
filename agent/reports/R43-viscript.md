<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R43 — ViScript, vòng 43 (Sóng 79 · nộp R43 + hoàn thiện hồ sơ tag `v1.0.0` GA, phủ 660 hàng QUEUE)

> **Trạng thái**: đã nộp bởi **Builder Agent 2**, lane **docs/report**, worktree
> `/home/ps/viswt/st390d`, nhánh `plan/st390d`, nền lấy bằng `git rev-parse HEAD`
> (**không gõ hash cứng vào docs** — `VD-419` §2.3; SHA đầy đủ nằm ở `R43-viscript.json:head`).
> Không merge, không push, không tag, không đụng repo chính. Phạm vi đúng `VD-444 §3` W4:
> `agent/reports/R43-viscript.{md,json,.json.license}`, `agent/JOURNAL/tag-v100.md`,
> `CHANGELOG.md`; **0 dòng** `Cargo.toml`/`crates/`/`bin/`/`test/`, không sửa
> `agent/{ACTIVE,STATE,ROADMAP,QUEUE,DECISIONS}.md`, sổ `SO-NO.md` hay `ST-309`.
>
> **Số liệu chốt**: baseline **4002/4002** (`VD-441`, lượt 1 `ST-390c` exit thật từ tệp
> `.exit`); phiên bản **vis 1.0.0** trên cả 3 OS; sổ **215 = 0 mở / 195 đóng / 16 VS3 /
> 3 không làm / 1 điều hướng**; `ST-309 = DONE` (`VD-439`, `VD-444` Q5 giữ nguyên);
> Sóng **75–79**; R43 phủ **660/660 hàng `QUEUE.md`** (R42 dừng ở 656; `VD-444` thêm 4 hàng
> `ST-390a..d`). **Pre-Freeze 3-OS lượt 1**: `ps` **4002** / `mps` **3973** / `psvn` **3916**,
> tất cả **`[exit=0]` đọc từ tệp `.exit` trên máy đích**, **0 flake `10053`**, **0 mục sai**.
> **Bench `VD-444` Q4**: **0/10 ca** `>+2 ms` và `>+2,0%`; 1 ca `trim-matches/interp` `42→43`
> `= +1 ms / +2,4%` (đúng 1 tick) **nằm trong ngưỡng**. Cổng: `check_report.py --all`
> **PASS 41 báo cáo / 660 hàng**, `./vis-dev rules` **OK**, `git diff --check` **sạch**.
> **HOLD đúng 1 Sóng theo `VD-444` Q6** (`v1.0.0-rc1` vẫn là tag mới nhất);
> phiếu Q1–Q6 trong `tag-v100.md` **để trống chờ A0 ký**; **KHÔNG tự tag GA, KHÔNG mở Sóng 80** —
> **DỪNG trình A0**.

## 1. Bối cảnh & phạm vi R43

`R42-viscript.*` chốt ở Sóng 78 với **656 hàng QUEUE** và dừng trước tag GA. Tiếp đó:
`VD-443` chốt Sóng 78 `DONE` (`ST-389a` bump `1.0.0` xanh gate **4002** + diff `lech=0`;
`ST-389b` `psvn` lượt cũ **exit 1 thật** ở `test/release/run.sh`, 6 mục sai trước L0;
`ST-389c` bench yên tĩnh 1/10 ca `mapbench/interp +1,5%` = 1 tick + `fuzz_mutate` 5p
`1.256.990` ca `vi_pham=0` + `security_it` 79/79; `ST-389d` `R42` PASS 40/656).
`VD-444` phán quyết **NO-GO TẠM** (Q1=B, Q2=C, Q3=C, Q5=A, Q6=C — hoãn tag đúng 1 Sóng),
điều chỉnh ngưỡng bench (Q4=A: `0` ca `>+2,0%` **hoặc** `>+2 ms` ở benchmark `≤ 70 ms`),
ban hành **Luật 2 Pha** vĩnh viễn và mở Sóng 79 `ST-390a..d` (QUEUE **660 hàng**).

| Luồng | Task | Phạm vi | Kết quả tại nền R43 |
|---|---|---|---|
| W1 · PHA 1 | `ST-390a` | FIX THẬT harness đóng gói MINGW (`test/release/run.sh`, fallback Python `bin/vis-release`) | **xong, đã merge**: `test/release/run.sh` PASS 100% trên `ps` + `psvn`, `--- release: OK` 0 mục sai, gate 4002 (`JOURNAL/st390a`) |
| W2 · PHA 1 | `ST-390b` | đồng bộ `test/csv-join-smoke.sh` với hợp đồng exit `1.0` | **xong, đã merge**: 22/22 trên `vis 1.0.0`, gate 4002 (`JOURNAL/st390b`) |
| W3 · PHA 2 | `ST-390c` | Pre-Freeze 3-OS lượt 1 + staging `1.0.0` thật + bench xác nhận, trên đúng `H_code 1.0.0` | **xong, đã merge**: exit thật 3 OS, 0 flake `10053`, 0 mục sai; bench Q4 0/10 ca (`JOURNAL/st390c`) |
| W4 · PHA 2 | `ST-390d` | nộp `R43` + hoàn thiện `tag-v100.md` & `CHANGELOG.md` — **DỪNG trình A0** | báo cáo này; QUEUE@head vẫn `READY`, A0 chốt `DONE` riêng |

JSON ghi **nguyên trạng `QUEUE@head`** (không tự lật `READY → DONE` của 4 hàng Sóng 79, không mở
lại `ST-309`): 660 hàng = 652 `DONE` + 8 `READY` (4 hàng lịch sử `ST-212`/`ST-241`/`ST-243`/
`ST-248` + `ST-390a..d`), 0 `BLOCKED`/`REVIEW`. `head` lấy từ `git rev-parse HEAD` của lane —
chính là `H_code vis 1.0.0` mà `ST-390c` đã đo (`JOURNAL/st390c` §0) — và là tổ tiên của HEAD
khi máy kiểm chạy; `build_id = r43-song79-report-<head7>`.

## 2. Nền HEAD, cổng đã chạy & bằng chứng

| Hạng mục | Giá trị / nguồn |
|---|---|
| Nền | `git rev-parse HEAD` / `--short HEAD` (SHA đầy đủ tại `R43-viscript.json:head`); cây sạch trước khi nộp |
| Baseline gate | **4002 passed / 4 skipped**, `--- release: OK`, `--- rustdoc: OK`, `--- luật R1..R10: OK`, `--- L0 test: OK`; exit **0** từ `st390c-ps-gate-fast-*.log.exit` |
| Phiên bản | **`vis 1.0.0`** (`Cargo.toml` + 2 `Cargo.lock` + `cache::PHIEN_BAN` bump ở `ST-389a`/`VD-443`); `vis --version` trúng hợp đồng trên artifact cả 3 OS |
| Pre-Freeze 3-OS | **lượt 1 duy nhất, không re-run để che**: `ps` **4002** [exit=0], `mps` **3973** [exit=0], `psvn` **3916** [exit=0] — tất cả đọc từ tệp `.exit` trên máy đích; `mps`/`psvn` đọc riêng qua `*-exit-read.log`. `psvn`: **0** dòng `10053`, **0** mục sai, `--- release: OK`, `--- L0 test: OK` |
| WASI / targets / diff | WASI **400 ca × 2 engine** (373 `.out` + 27 `.trap`), sem **390/390** eligible (100%, tổng 525/excluded 135), 28/28 node; `vis-targets` core 47 PASS / sqlite 45 PASS + 2 đỏ đúng nợ #156; `VIS_DIFF_N=100000` `lech=0` — đều [exit=0] |
| Staging thật | `bin/vis-release --out-dir … --force` sinh `vis` + 2 license + `SHA256SUMS`; `sha256sum -c SHA256SUMS` **3/3 OK**, artifact `--version == vis 1.0.0`, `test-child=0` — [exit=0] |
| Bench `VD-444` Q4 | 5 vòng đan xen A `v0.6.0` vs B `vis 1.0.0` thật, pin `taskset -c 6`, load `0,12..0,48` (1p) < 2,0; **0/10 ca fail**; **1 ca** `trim-matches/interp` `42→43 = +1 ms / +2,4%` (1 tick, `≤2 ms`) **nằm ngưỡng**; `mapbench/vm −1 ms/−1,5%` cũng 1 tick ⇒ **không tuyên bố cải thiện** |
| Report-check | `/home/ps/vislogs/st390d-report-check.log` → **PASS (41 báo cáo, 660 hàng QUEUE phủ đủ)** |
| JSON sinh từ HEAD | `/home/ps/vislogs/st390d-gen-json.log` → `660 tasks, 0 blocked, head=<git rev-parse HEAD>, build_id=r43-song79-report-<head7>` |
| Luật / sạch diff | `/home/ps/vislogs/st390d-rules.log` → `--- rules: OK`; `/home/ps/vislogs/st390d-diff-check.log` → `git diff --check` exit 0, không output |
| Disk | **11 G** trước và sau lane (> ngưỡng dừng 5 G) |

R43 **không đo lại** baseline: lane này đổi đúng 3 tệp tài liệu/báo cáo, 0 byte mã sản phẩm;
mọi số ở trên là số thật đã chốt bởi `ST-390c` (log `.exit`/`.sha256` ngoài repo) và `VD-441`,
không phải placeholder. Không fuzz 8h, không soak 24h, không lặp 3× full gate (`VD-289`/`VD-444 §5`).

## 3. Các fix thật Sóng 75–79 (nguồn: `QUEUE.md` + `VD-435`…`VD-444`)

| Sóng | VD | Kết quả thật | Gate |
|---:|---|---|---|
| 75 | `VD-435`/`VD-436` | 4/4 luồng: bump `1.0.0-rc1` + vô hiệu cache `0.6.0`; +8 ca VBC1 `Span.file_id`/`int`/`float`/`Shape.Circle`; docs/editor; `COMPATIBILITY-v1.md` | 3997 |
| 76 | `VD-437`/`VD-438` | 3-OS rc1 (`ps` 3997/`mps` 3968/`psvn` 3911 sau 1 re-run flake `10053`); `fuzz_mutate` 5p 636.997 ca 0 vi phạm; `landlock` 20/20; `security_it` 79/79; bench nhiễu ⇒ không chứng nhận; `R41` 648/648 | 3997 |
| 77 | `VD-440`/`VD-441` | 4/4, không P0/P1: vá `set_nonblocking(false)` 2 chỗ (triệt `10053`), `vis-release` `.exe`+`SHA256SUMS` 47/47, +5 dogfooding E2E, `MIGRATION-v06-to-v1.md`; `VD-439` đóng `ST-309` | **4002** |
| 78 | `VD-442`/`VD-443` | bump `1.0.0` xanh, diff `lech=0`; `psvn` exit 1 thật (6 mục `run.sh`); bench 1 tick `+1,5%`; `R42` PASS 40/656 ⇒ `VD-444` **NO-GO TẠM**, HOLD 1 Sóng | 4002 |
| 79 | `VD-444` | PHA 1 `ST-390a/b` fix harness MINGW + smoke (merge xong) ⇒ PHA 2 `ST-390c` Pre-Freeze lượt 1 xanh **3/3 OS** + staging thật + bench Q4 sạch; `ST-390d` = `R43` này | **4002** / 3973 / 3916 |

**R43 không tự đóng nợ**: sổ giữ `215 = 0/195/16/3/1`; 16 mục VS3 hoãn `v1.1+`/VS4
(`VD-419 §5`/`VD-434` Q4); `ST-309` giữ `DONE` (`VD-439`/`VD-444` Q5); 4 hàng `READY` lịch sử
được ghi nguyên trạng trong JSON.

## 4. Cổng định kỳ & luật `VD-419`/`VD-439`/`VD-444`

**Luật 2 Pha (`VD-444 §2`, hiệu lực từ Sóng 79)**: mọi Sóng có sửa mã/script/bump **phải** merge
PHA 1 xong mới chạy Pre-Freeze/bench/báo cáo ở PHA 2 trên đúng `HEAD` cuối. Sóng 79 tuân thủ:
`ST-390a/b` merge trước, `ST-390c` đo trên `H_code vis 1.0.0`, `ST-390d` nộp R43 sau khi `c` xong.

**Cổng định kỳ (`VD-289` chế độ Phát triển Kiến trúc)**: **1 chu kỳ** Pre-Freeze, không soak 4h/24h,
không fuzz 8h, không lặp 3× full gate; khung Cao điểm 0-LLM `VD-287` (không polling đốt token);
bench chạy **tuần tự sau 3-OS**, `loadavg < 2,0`, pin CPU — cấm chạy song tải nặng (`VD-439` Q4).
R43 không khởi động `psvn`/`mps`, không phát minh số đo.

**Luật cấm vĩnh viễn (`VD-419 §2`)**: cấm VS3-HOLD lặp (không ADR riêng), cấm audit rustdoc tay,
cấm HEAD-chase (không gõ hash vào docs, dùng `git rev-parse`). Ngưỡng giá trị Sóng (`≥ 3/4` luồng
thật từ Sóng 68): Sóng 75 **4/4**, 76 **3/4**, 77 **4/4**, 78 **4/4** (sau `VD-443`), 79 **4/4**.

**Feature-freeze `1.x` (`VD-439` Q7 / `VD-444 §5`)**: `0` đổi `API-STD` (167), `API-CODES` (56),
`API-VBC1` (53 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (=1), `LOCK_PHIEN_BAN` (=2), exit
`0/1/2/101/130`, `cap[*]`; `BLOCK_COUNT = 31`, R8 **39/40**, 0 `.rs` cấp 1 mới.

**Điểm dừng cứng `VD-444 §4`**: HOLD `v1.0.0` GA đúng 1 Sóng (Sóng 79), tag mới nhất vẫn
`v1.0.0-rc1`. Sau khi `ST-390a..d` xanh 4/4, **A0** tự ký phiếu Q1–Q6 và cắt tag annotated
`v1.0.0` trên commit `[ST-00]` riêng, tách khỏi commit `[ST-390a..c]`. R43 chỉ nộp hồ sơ
`agent/JOURNAL/tag-v100.md` (phiếu trống), **không tự tag, không mở Sóng 80**.

## 5. Bảng bằng chứng (log ngoài repo theo R7)

| Cổng / nguồn | Log hoặc tệp | Kết quả |
|---|---|---|
| Pre-Freeze `ps` gate | `/home/ps/vislogs/st390c-ps-gate-fast-*.log` + `.exit` | **4002/4**, [exit=0], 4 skip, release/rustdoc/L0 OK |
| Pre-Freeze `mps` gate | `st390c-mps-gate.log` + `st390c-mps-exit-read.log` | **3973/3** (1 slow), `MPS_EXIT_FILE_CONTENT=0` [exit=0]; sha tệp `.exit` `9a271f2a…` |
| Pre-Freeze `psvn` gate | `st390c-psvn-gate.log` + `st390c-psvn-exit-read.log` | **3916/3**, `PSVN_EXIT_FILE_CONTENT=0` [exit=0], 0 `10053`, 0 mục sai |
| WASI / targets / diff | `st390c-ps-wasm.log`, `st390c-ps-targets.log`, `st390c-ps-diff100k.log` | 400×2 / sem 390/390; 47+45 PASS; `lech=0` — đều [exit=0] |
| Staging / checksum | `st390c-ps-release.log`, `st390c-ps-release-verify.log` | `SHA256SUMS` 3/3 OK, `vis 1.0.0`, [exit=0] |
| Bench | `st390c-bench.log`, `st390c-bench-aggregate.txt`, `st390c-bench-{A1..B5}.json` | 10/10 `rc=0`, Q4 0/10 fail, 1 ca `+1 ms/+2,4%` nằm ngưỡng |
| Report-check | `/home/ps/vislogs/st390d-report-check.log` | **PASS 41 báo cáo / 660 hàng** (40 cũ + R43) |
| JSON sinh từ HEAD | `/home/ps/vislogs/st390d-gen-json.log` | `660 tasks, 0 blocked, head=<git rev-parse HEAD>` |
| Luật / diff-check | `/home/ps/vislogs/st390d-rules.log`, `st390d-diff-check.log` | `--- rules: OK`; `git diff --check` sạch |
| Sổ nợ / `ST-309` | `agent/SO-NO.md` §8, `agent/QUEUE.md` | `215 = 0/195/16/3/1`; `ST-309 = DONE` — không đổi |
| Hồ sơ tag | `agent/JOURNAL/tag-v100.md` | điền số thật `ST-390c`, nêu HOLD 1 Sóng; phiếu Q1–Q6 trống; **không tự tag** |

Mọi số có nguồn máy kiểm được (`QUEUE.md`, `DECISIONS.md`, log `.exit`/`.sha256` ngoài repo,
output cổng); Không dùng placeholder, không tuyên bố phát hành GA khi chưa có lệnh ký của A0.

## 6. Checklist chốt R43

- [x] `R43-viscript.{md,json,.json.license}` nộp tại `agent/reports/`; `R42` giữ nguyên (`VD-142`).
- [x] JSON phủ **660/660** hàng `QUEUE@head`, đúng 11 khoá, `project=viscript`, `round=43`;
      head lấy `git rev-parse HEAD` (không hardcode trong docs — `VD-419` §2.3).
- [x] Nền ghi rõ baseline **4002/4002**, version **vis 1.0.0**, sổ **0/195/16/3/1**, Sóng **75–79**.
- [x] Pre-Freeze lượt 1: `ps` **4002** / `mps` **3973** / `psvn` **3916**, tất cả `[exit=0]` từ
      tệp `.exit` máy đích, **0 flake `10053`**, **0 mục sai**; WASI 400×2, diff `lech=0`, staging verify.
- [x] Bench `VD-444` Q4: **0/10** ca `>+2 ms/+2%`; 1 ca `42→43 = +1 ms / +2,4%` nằm ngưỡng;
      **không tuyên bố cải thiện**.
- [x] `check_report.py --all` **PASS 41/660**; `./vis-dev rules` **OK**; `git diff --check` sạch.
- [x] `ST-309 = DONE` ghi nguyên trạng; không tự đóng nợ, không đụng QUEUE/sổ, không mở Sóng 80.
- [x] `tag-v100.md` điền số thật `ST-390c`, nêu rõ **HOLD đúng 1 Sóng (`VD-444` Q6)**; phiếu
      Q1–Q6 để trống; `CHANGELOG.md` mục `v1.0.0` cập nhật Pre-Freeze + R43.
- [x] **KHÔNG tự tag GA**, không merge/push, không đụng repo chính; **DỪNG trình A0**.
- [x] Disk `/home/ps` **11 G** (> ngưỡng dừng 5 G) — lane chạy trọn vẹn.

**Kết luận**: R43 là bản chụp đầu tiên phủ toàn bộ 660 hàng QUEUE của Sóng 79, ghi nhận
Pre-Freeze 3-OS lượt 1 xanh thật trên đúng `H_code vis 1.0.0` và bench `VD-444` Q4 đạt ngưỡng.
Việc ký phiếu Q1–Q6, cắt/đẩy tag annotated `v1.0.0` GA và mở track `v1.1.0` thuộc quyền A0 —
R43 chỉ nộp hồ sơ và **dừng trước thao tác tag**.
