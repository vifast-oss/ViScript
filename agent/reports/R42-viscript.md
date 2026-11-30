<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R42 — ViScript, vòng 42 (Sóng 78 · nộp báo cáo + hồ sơ tag `v1.0.0` GA, phủ 656 hàng QUEUE)

> **Trạng thái**: đã nộp bởi **Builder Agent 2**, lane **docs/report**, worktree
> `/home/ps/viswt/st389d`, nhánh `plan/st389d`, nền `main` **đọc bằng `git rev-parse HEAD`**
> (nguồn sự thật; **không gõ hash cứng vào docs** — `VD-419` §2.3). Không merge, không push,
> không tag, không đụng repo chính. Lane này **disjoint** với a/b/c: 0 dòng `Cargo.toml`/
> `CHANGELOG.md`/`crates/`/`bin/`/`test/` (`ST-389a/b/c`), cũng không sửa
> `agent/{ACTIVE,STATE,ROADMAP,QUEUE,DECISIONS}.md` và sổ `SO-NO.md`.
>
> **Số liệu chốt**: nền **baseline gate 4002/4002** (`VD-441`, Sóng 77 — fresh gate sau 5 ca
> dogfooding E2E của `ST-388c`); phiên bản mục tiêu **1.0.0 GA** (`VD-440`/`VD-442`, Sóng 78;
> tại nền `git rev-parse HEAD` workspace vẫn đọc `1.0.0-rc1` vì `ST-389a` — bump `1.0.0` — còn
> `READY`, R42 không đụng mã); sổ **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng**
> (`VD-403`, giữ nguyên — R42 **không tự đóng nợ**); `ST-309 = DONE` (`VD-439`, A0 đã ký Q1–Q7 —
> R41 còn `BLOCKED`); R42 phủ **656/656 hàng `QUEUE.md`** (R41 dừng ở 648; `VD-440` thêm 4 hàng
> `ST-388a..d` cho Sóng 77 ⇒ 652; `VD-442` thêm 4 hàng `ST-389a..d` cho Sóng 78 ⇒ 656). Cổng:
> `check_report.py --all` **PASS**, `./vis-dev rules` **OK**, `git diff --check` **sạch**.
> **KHÔNG tự tag `v1.0.0` GA**; hồ sơ tag trình A0 tại `agent/JOURNAL/tag-v100.md`; **DỪNG trình A0**.

## 1. Bối cảnh & phạm vi R42

`R41-viscript.*` chốt ở Sóng 76 với **648 hàng QUEUE**. Từ đó A0 liên tiếp chốt `VD-438` (Sóng 76
`DONE`, gate **3997**, `R41` PASS 39/648, dừng trước tag rc1), `VD-439` (ký Q1–Q7, cắt & đẩy tag
annotated `v1.0.0-rc1`, chuyển `ST-309: BLOCKED → DONE`, kích hoạt **feature-freeze `1.x`**),
`VD-440` (mở Sóng 77 `ST-388a..d` + khung Sóng 78 — vá flake Windows `10053`, đóng gói 3-OS,
dogfooding E2E), `VD-441` (chốt Sóng 77, gate **4002**, **không P0/P1**, QUEUE **652 hàng**) và
`VD-442` (mở Sóng 78 `ST-389a..d`, QUEUE **656 hàng**). R42 là bản chụp đầu tiên phủ trọn 656 hàng
đó và là **điểm dừng cứng trước tag GA**.

Nền HEAD của R42 là HEAD hiện hành của `main` tại thời điểm sinh JSON, lấy bằng
`git rev-parse HEAD` / `git rev-parse --short HEAD`; trường `head` của JSON mang SHA đầy đủ để máy
kiểm đối chiếu, còn tài liệu này **không ghi hash cứng** (`VD-419` §2.3: hash dễ cũ,
`git rev-parse` mới là nguồn sự thật). `build_id` ở dạng `r42-song78-report-<head7>`.

Phân công Sóng 78 (3 luồng kiểm chứng/cập nhật + 1 luồng báo cáo) — R42 chỉ nhận luồng W4:

| Luồng | Task | Phạm vi | Trạng thái tại nền R42 |
|---|---|---|---|
| W1 | `ST-389a` | MÃ THẬT GA: bump `1.0.0-rc1 → 1.0.0` (`Cargo.toml`, 2×`Cargo.lock`, `cache::PHIEN_BAN` + re-pin `khoa_cache_ghim` + `assert_ne!` rc1, version tests, README/vscode); `vis --version == vis 1.0.0`; gate 4002 + diff 100k `lech=0`; feature-freeze **0 đổi API/VBC1** | `READY` — luồng mã a; R42 không tự quy kết kết quả |
| W2 | `ST-389b` | Pre-Freeze 3-OS full gate (`ps`/`mps`/`psvn`, kỳ vọng lượt 1 PASS 0 flake `10053`) + WASI `400×2` + `bin/vis-release` thật staging & verify `SHA256SUMS`; exit từ `.exit`, khung 0-LLM `VD-287` | `READY` — luồng mã b; R42 không tự tuyên bố 3-OS xanh |
| W3 | `ST-389c` | **Tuần tự sau b, `loadavg < 2.0`**: bench yên tĩnh A/B `1.0.0` vs `v0.6.0` (pin CPU, 0 hồi quy `>+1%`) + smoke `fuzz_mutate` 5p + `security_it`; `CHANGELOG.md` mục `1.0.0` | `READY` — luồng mã c; R42 không tự tuyên bố bench sạch |
| W4 | `ST-389d` | nộp `R42-viscript.{md,json,.json.license}` + `agent/JOURNAL/tag-v100.md` | báo cáo này; QUEUE@head còn `READY`, A0 chốt `DONE` riêng |

JSON ghi **nguyên trạng `QUEUE@head`** (không tự lật `READY → DONE` của 4 hàng Sóng 78, không mở
lại `ST-309`): mọi status khớp QUEUE hoặc có trường `queue` chứa giá trị raw khi đã chuẩn hoá
(cơ chế `gen_report_json.py`). `check_report.py --all` vì thế kiểm được **656/656** task không
sai lệch. `ST-309` được ghi `DONE` đúng như QUEUE sau `VD-439`.

## 2. Nền HEAD, cổng đã chạy & bằng chứng

| Hạng mục | Giá trị / nguồn |
|---|---|
| Nền | `main` tại `git rev-parse --short HEAD` (SHA đầy đủ nằm ở `R42-viscript.json:head`) |
| Baseline gate | **4002 passed / 4 skipped**, `--- rustdoc: OK`, `--- release: OK`, `GATE_RC=0` (`VD-441`, log `/home/ps/vislogs/final-s77/gate-fresh.log`) |
| Phiên bản | mục tiêu **1.0.0 GA** (`VD-440`/`VD-442`); tại nền `git rev-parse HEAD` vẫn `1.0.0-rc1` (`Cargo.toml`) vì `ST-389a` còn `READY` — R42 không đụng mã |
| Diff parser | `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (kế thừa Sóng 75–77; `ST-389a` sẽ chạy lại ở Sóng 78) |
| R8 / rustdoc | **39/40**, 0 `.rs` cấp 1 mới; **23/23 crate** rustdoc sạch — số lịch sử, không đo lại ở R42 |
| Report-check | `python3 test/report/check_report.py --all` → **PASS** (39 báo cáo cũ + R42 = 40 báo cáo, **656 hàng QUEUE** phủ đủ) |
| Luật | `./vis-dev rules` → `--- rules: OK` (R1..R10) |
| Sạch diff | `git diff --check` → không có output, exit 0 |
| Log lane | `/home/ps/vislogs/st389d-*.log` (xem §5) |

R42 **không đo lại** baseline vì lane này không đổi mã sản phẩm; số 4002/4002 là số thật đã chốt
tại `VD-441` và vẫn là mốc khởi tạo của Sóng 78. Không có số fuzz/soak/3-OS/bench mới được
tuyên bố trong báo cáo này — trước thao tác chốt, chúng thuộc phạm vi `ST-389b/c` và phải có log
`.exit`/sha riêng; hồ sơ `tag-v100.md` chỉ nêu **điều kiện** cần có, không gán kết quả tương lai.

## 3. Các fix thật Sóng 75–78 (nguồn: `QUEUE.md` + `VD-419`…`VD-442`)

Tiền đề: `VD-419` đưa `R40` phủ 620 hàng và thiết lập luật cấm VS3-HOLD/rustdoc tay/HEAD-chase;
`VD-434` ký Go, tag `v0.6.0` và hoạch định `v1.0.0-rc1 → v1.0.0` GA. Từ đó đến R42:

| Sóng | VD | Kết quả thật | Gate |
|---:|---|---|---|
| 75 | `VD-435`/`VD-436` | **4/4 luồng thật**: `ST-386a` bump `1.0.0-rc1` + vô hiệu cache `0.6.0`; `ST-386b` +8 ca VBC1 `Span.file_id`/diff `int`/`float`/`Shape.Circle`; `ST-386c` docs/editor; `ST-386d` `docs/COMPATIBILITY-v1.md` hợp đồng ổn định `1.x` | 3997 |
| 76 | `VD-437`/`VD-438` | `ST-387a` 3-OS + packaging (`ps` 3997 / `mps` 3968 / `psvn` 3911 sau 1 re-run flake `10053`; SHA256SUMS=N/A lúc dry-run); `ST-387b` smoke fuzz 200k + `fuzz_mutate` 5p 636.997 ca `0` vi phạm + `landlock` 20/20 + `security_it` 79/79; `ST-387c` bench nhiễu (1/10 ca `>+1%`, load 6,68→10,56) ⇒ **không chứng nhận** tiêu chí 4; `ST-387d` `R41` 648/648 | 3997 |
| 77 | `VD-440`/`VD-441` | **4/4 luồng thật, không P0/P1**: `ST-388a` vá triệt `set_nonblocking(false)` 2 chỗ `net_http.rs` (20/20 Linux + psvn thật); `ST-388b` `bin/vis-release` `.exe` + `SHA256SUMS` thật (`test/release/run.sh` 47/47); `ST-388c` +5 ca dogfooding E2E trong aggregator `cli_it`; `ST-388d` `MIGRATION-v06-to-v1.md` + dọn hash cứng; `VD-439` đã đóng `ST-309` | **4002** |
| 78 | `VD-442` | `ST-389a/b/c` đang `READY` (bump GA / Pre-Freeze 3-OS / bench yên tĩnh — bằng chứng thuộc luồng tương ứng); `ST-389d` = `R42` này | baseline 4002 |

**R42 không tự đóng nợ**: sổ giữ `215 = 0/195/16/3/1`; 16 mục VS3 vẫn hoãn sang `v1.1+`/VS4
theo `VD-419` §5 / `VD-434` Q4; `ST-309` giữ `DONE` theo `VD-439` (R42 không mở lại, không tự
đóng thêm ca nào). `ST-212`/`ST-241`/`ST-243`/`ST-248` là 4 hàng `READY` lịch sử, được ghi nguyên
trạng trong JSON.

## 4. Cổng định kỳ & luật `VD-419`/`VD-434`/`VD-440`

**Cổng định kỳ (`VD-289`, chế độ Phát triển Kiến trúc)**: không soak 4h/24h, không fuzz 8h, không
lặp 3× full gate. Mỗi lát `./vis-dev gate --fast` (baseline **4002**); nếu chạm
compiler/runtime/VM thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0` — `ST-389a`); cuối mỗi Sóng
chạy 1× clippy `--all-targets -D warnings` + `bin/vis-targets` + WASI smoke. Phần Pre-Freeze 3-OS
của `ST-389b` được xếp vào **khung Cao điểm 0-LLM `VD-287`** (AGENTS.md §5); bench yên tĩnh
`ST-389c` chạy **tuần tự sau khi b kết thúc hoàn toàn, `loadavg < 2.0`** theo lệnh cấm bench song
tải nặng của `VD-439` Q4. R42 không khởi động `psvn`/`mps`, không phát minh số đo.

**Luật cấm `VD-419` §2 (hiệu lực vĩnh viễn)** — R42 tuân thủ từng điều:

1. **Cấm VS3-HOLD lặp**: không mở task *"FIX có điều kiện ≤ 6 tệp, 0 API công khai đổi"* trên
   16 mục VS3 khi chưa có ADR riêng; R42 không mở task nào dạng này.
2. **Cấm rustdoc tay**: không mở `ST-XXXc` audit rustdoc theo nhóm crate; R42 không audit rustdoc tay.
3. **Cấm HEAD-chase**: không mở `ST-XXXd` chỉ để cập nhật hash stale trong
   `agent/{ACTIVE,STATE,ROADMAP}.md`; R42 không sửa 3 tệp đó và không gõ hash cứng vào docs.
4. **Ngưỡng giá trị Sóng**: từ Sóng 68, **≥ 3/4 luồng** phải là mã sản phẩm/test thật/tối ưu đo
   được/tự động hoá cổng. Sóng 75 **4/4**, Sóng 76 **3/4** kiểm chứng, Sóng 77 **4/4** (`VD-441`);
   Sóng 78 có `a`/`b`/`c` là mã/kiểm chứng thật + `d` là báo cáo.

**Feature-freeze `1.x` (`VD-439` Q7, `VD-440` §3, `VD-442`)**: 0 đổi `API-STD`/`API-CODES`/
`API-VBC1`/`VIS_PLUGIN_ABI_V1`/`LOCK_PHIEN_BAN`, 0 `.rs` cấp 1 mới (R8 = 39/40). `R42` nộp hồ sơ
tag GA nhưng **không tự cắt/đẩy tag**; 4 tiêu chí thoát `VD-289` đã đạt 4/4 tại `VD-431` và được
duy trì (`VD-439` Q2), còn **điều kiện cắt tag `v1.0.0`** gồm: (1) `R42` PASS `check_report.py --all`
← **báo cáo này**; (2) `ST-389a` bump `1.0.0` xanh (gate 4002 + diff `lech=0`); (3) Pre-Freeze
3-OS `ST-389b` lượt 1 PASS 0 flake `10053` + WASI `400×2` + `SHA256SUMS` verify; (4) bench yên
tĩnh `ST-389c` tuần tự, 0 ca `>+1%` (không tuyên bố cải thiện). Cả (2)–(4) là **điều kiện cần**,
không phải kết quả R42 đã có — A0 kiểm log `.exit`/sha thật trước khi ký.

## 5. Bảng bằng chứng (log ngoài repo theo R7)

| Cổng / nguồn | Log hoặc tệp | Kết quả |
|---|---|---|
| Baseline Sóng 77 | `/home/ps/vislogs/final-s77/gate-fresh.log` | **4002/4002**, 4 skip, rustdoc OK, release OK, exit 0 |
| Diff parser | `VIS_DIFF_N=100000 ./bin/vis-diff` (Sóng 75–77) | `lech=0` |
| Report-check | `/home/ps/vislogs/st389d-report-check.log` | **PASS** (39 cũ + `R42` = 40 báo cáo, **656 hàng QUEUE** phủ đủ) — output cổng là nguồn sự thật; brief ghi 39 báo cáo theo `R41`, nhưng nền `R42` đã có `R41` nên máy đọc 39 cũ + `R42` |
| JSON sinh từ HEAD | `/home/ps/vislogs/st389d-gen-json.log` | `656 tasks, 0 blocked, head=<git rev-parse HEAD>, build_id=r42-song78-report-<head7>` |
| Luật R1..R10 | `/home/ps/vislogs/st389d-rules.log` | `--- rules: OK` |
| Sạch diff | `/home/ps/vislogs/st389d-diff-check.log` | `git diff --check` exit 0, không output |
| Cổng định kỳ | `VD-289`/`VD-287`/`VD-439` Q4 | `gate --fast` mỗi lát; Pre-Freeze 3-OS ở khung 0-LLM, bench yên tĩnh tuần tự `loadavg < 2.0` sau b (`ST-389b/c`) |
| Sổ nợ | `agent/SO-NO.md` §8 (`VD-403`) | **215 = 0/195/16/3/1** — không đổi |
| `ST-309` | `agent/QUEUE.md` (`VD-439`) | **DONE** — R42 giữ nguyên, không mở lại |
| Hồ sơ tag | `agent/JOURNAL/tag-v100.md` | trình A0; **không tự tag**, phiếu trả lời để trống Q1–Q6 |

Mọi số trong báo cáo đều có nguồn máy kiểm được (`QUEUE.md`, `DECISIONS.md`, log ngoài repo,
output cổng); không dùng placeholder, không tuyên bố 3-OS hay phát hành GA khi chưa có log tương ứng.

## 6. Checklist chốt R42

- [x] `R42-viscript.{md,json,.json.license}` nộp tại `agent/reports/`, `R41` giữ nguyên (`VD-142`).
- [x] JSON phủ **656/656** hàng `QUEUE@head`, đúng 11 khoá, `project=viscript`, `round=42`.
- [x] `head` lấy từ `git rev-parse HEAD` (không hardcode trong docs — `VD-419` §2.3).
- [x] Nền ghi rõ baseline **4002/4002**, phiên bản mục tiêu **1.0.0 GA** (tại nền vẫn `rc1` vì
      `ST-389a` còn `READY`) và sổ **0/195/16/3/1**.
- [x] Tổng hợp fix thật Sóng 75–78 + cổng định kỳ (`VD-289`/`VD-287`) + luật
      `VD-419`/`VD-434`/`VD-440` + feature-freeze `VD-439` Q7.
- [x] `check_report.py --all` **PASS**; `./vis-dev rules` **OK**; `git diff --check` sạch.
- [x] `ST-309 = DONE` ghi nguyên trạng theo `VD-439`; không tự đóng nợ, không mở Sóng 79.
- [x] Hồ sơ tag `v1.0.0` nộp trình A0 tại `agent/JOURNAL/tag-v100.md`; **không tự tag**,
      không merge/push, không đụng repo chính; **DỪNG trình A0**.
- [x] Disk `/home/ps` **16 G** (> ngưỡng dừng 5 G) — lane chạy trọn vẹn.

**Kết luận**: R42 là bản chụp báo cáo đầu tiên phủ toàn bộ 656 hàng QUEUE của Sóng 78, giữ nguyên
mọi số liệu lịch sử và không can thiệp vào 3 luồng `ST-389a/b/c`. Việc chốt `ST-389d → DONE`,
hoàn tất bump `1.0.0` + Pre-Freeze 3-OS + bench yên tĩnh, cắt tag `v1.0.0` GA thuộc quyền
A0/người dùng — R42 chỉ nộp hồ sơ và dừng trước thao tác tag.
