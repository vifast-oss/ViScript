<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R40 — ViScript, vòng 40 (Sóng 69 · nộp báo cáo, phủ 620 hàng QUEUE)

> **Trạng thái**: đã nộp bởi **Builder Agent 2**, lane **docs/report**, worktree
> `/home/ps/viswt/st380d`, nhánh `plan/st380d`, nền `main` **đọc bằng `git rev-parse --short HEAD`**
> (nguồn sự thật; **không gõ hash cứng vào docs** — `VD-419` §2.3). Không merge, không push,
> không đụng repo chính. Lane này **disjoint** với a/b/c: 0 dòng `crates/`, `bin/`,
> `agent/{ACTIVE,STATE,ROADMAP,QUEUE,DECISIONS}.md`, sổ `SO-NO.md`.
>
> **Số liệu chốt**: nền **baseline gate 3974/3974** (`VD-422`, Sóng 68 — fresh gate sau
> `cargo clean`); sổ **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng**
> (`VD-403`, giữ nguyên — R40 **không tự đóng nợ**); R40 phủ **620/620 hàng `QUEUE.md`**
> (R39 dừng ở 386; A0 thêm 4 hàng `ST-380a..d` cho Sóng 69). Cổng:
> `check_report.py --all` **PASS**, `./vis-dev rules` **OK**, `git diff --check` **sạch**.
> `ST-309` giữ **BLOCKED**; **không tag**; R38/R39 giữ nguyên lịch sử (`VD-142`).

## 1. Bối cảnh & phạm vi R40

`R39-viscript.*` chốt ở Sóng 9/10 với **386 hàng QUEUE** (`VD-306`). Từ Sóng 60 đến Sóng 68,
A0 liên tiếp chốt `VD-405`…`VD-422` và QUEUE tăng lên **616 hàng**; `VD-419` thiết lập luật vận
hành mới và mở lộ trình Sóng 68→70, trong đó `ST-380d` (W4 · Sóng 69) giao nộp **`R40`**. A0 thêm
4 hàng `ST-380a..d` trên `main` ⇒ **620 hàng**. R40 là bản chụp đầu tiên phủ trọn 620 hàng đó.

Nền HEAD của R40 là HEAD hiện hành của `main` tại thời điểm sinh JSON, lấy bằng
`git rev-parse HEAD` / `git rev-parse --short HEAD`; trường `head` của JSON mang giá trị SHA đầy
đủ để máy kiểm đối chiếu, còn tài liệu này **không ghi hash cứng** (VD-419 §2.3: hash dễ cũ,
`git rev-parse` mới là nguồn sự thật). `build_id` ở dạng `r40-song69-report-<head7>`.

Phân công Sóng 69 (3 luồng mã + 1 luồng báo cáo) — R40 chỉ nhận luồng W4:

| Luồng | Task | Phạm vi | Trạng thái tại nền R40 |
|---|---|---|---|
| W1 | `ST-380a` | ép kiểu lõi `int(x)`/`float(x)` (`int`/`float`/`bool`, không nhận `str`) | `READY` — luồng mã a |
| W2 | `ST-380b` | pattern enum tiền tố `Shape.Circle(r)` trong `match`/`if let`/`while let` | `READY` — luồng mã b |
| W3 | `ST-380c` | LSP completion sau `.` cho `std.str`/`list`/`map` từ `vis_hir::stdlib::FUNCS` | `READY` — luồng mã c |
| W4 | `ST-380d` | nộp `R40-viscript.{md,json,.json.license}` | báo cáo này; QUEUE@head còn `READY`, A0 chốt `DONE` riêng |

JSON ghi **nguyên trạng `QUEUE@head`** (không tự lật `READY → DONE` của 4 hàng trên): mọi status
khớp QUEUE hoặc có trường `queue` chứa giá trị raw khi đã chuẩn hoá (cơ chế `gen_report_json.py`).
`check_report.py --all` vì thế kiểm được **620/620** task không sai lệch.

## 2. Nền HEAD, cổng đã chạy & bằng chứng

| Hạng mục | Giá trị / nguồn |
|---|---|
| Nền | `main` tại `git rev-parse --short HEAD` (SHA đầy đủ nằm ở `R40-viscript.json:head`) |
| Baseline gate | **3974 passed / 4 skipped**, `--- rustdoc: OK`, `GATE_RC=0` (`VD-422`, log `/home/ps/vislogs/final-s68/gate-fresh.log`) |
| Diff parser | `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (kế thừa `ST-379b`, seed `3523158054`) |
| R8 / rustdoc | **39/40**, 0 `.rs` cấp 1 mới; **23/23 crate** rustdoc sạch (727 link, 0 hỏng) |
| Report-check | `python3 test/report/check_report.py --all` → **PASS (38 báo cáo, 620 hàng QUEUE phủ đủ)** — 37 báo cáo cũ + R40 |
| Luật | `./vis-dev rules` → `--- rules: OK` (R1..R10) |
| Sạch diff | `git diff --check` → không có output, exit 0 |
| Log lane | `/home/ps/vislogs/st380d-*.log` (xem §5) |

R40 **không đo lại** baseline vì lane này không đổi mã sản phẩm; số 3974/3974 là số thật đã chốt
tại `VD-422` và vẫn là mốc khởi tạo của Sóng 69.

## 3. Các fix thật Sóng 60–69 (nguồn: `QUEUE.md` + `VD-405`…`VD-422`)

Tiền đề: Sóng 53–59 đóng sạch toàn bộ nợ mở — `#66` cache `ThanhVien` (`55,73× → 1,28×`,
`VD-390`), `#9` map `Var(1)` (`VD-392`), `#99` `Span.file_id` (`VD-397`) — đưa sổ về
**0 mở / 195 đóng** (`VD-403`). Từ đó đến Sóng 69:

| Sóng | VD | Kết quả thật | Gate |
|---:|---|---|---|
| 60 | `VD-405` | audit VS3 `#109a/#116`, `#113/#114/#115/#118/#119` — giữ VS3, **không tự đóng** | 3973 |
| 61 | `VD-407` | `#113` **HOLD** (pub `Instr` + VBC1 cache, `E0658`); audit `#12/#16/#17/#19` | 3973 |
| 62 | `VD-409` | `#115` **HOLD** (`san()` đổi 0 là API pub + registry); repro `#33/#43` còn VS3 | 3973 |
| 63 | `VD-411` | **FIX THẬT** race `/tmp/vrepfx.out` (`mktemp`+`trap`, repro before + verify 2 song song); **FIX THẬT** 1 link rustdoc hỏng `landlock::RestrictionStatus` | 3973 |
| 64 | `VD-413` | **FIX THẬT** snapshot cố định `bin/vis-host-suite` thêm `$$`; **FIX THẬT** `bin/vis-gate-windows` timestamp thêm `-$$`; **cổng định kỳ xanh** (clippy fresh 89 dòng, `vis-targets`, WASI 390/390) | 3973 |
| 65 | `VD-415` | `#12` **HOLD** (cần SPEC + 28 golden, >6 tệp); audit `#30/#82` (registry yanked) còn | 3973 |
| 66 | `VD-417` | `#119` **HOLD** (`GoiKhoa` pub struct đổi API + lock format); audit `#114` còn; workspace rustdoc/fmt sạch | 3973 |
| 67 | `VD-420` | `#109a/#116` **HOLD** (`next_block()` 801 là API pub); audit `#71` stale / `#83` thu hẹp; **FIX THẬT** 7 fence không nhãn ngôn ngữ trong `docs/*.md` (link/anchor sạch) | 3973 |
| 68 | `VD-422` | **FIX THẬT automation**: khoá `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` vào `do_check` trong `bin/vis-dev`, negative-control bắt link hỏng; **FIX THẬT VM**: `CallBuiltin` pre-resolved (`StdId` + 3 tag resolve 1 lần tại `Vm::new`, bỏ so chuỗi ở `exec.rs`, `FUNCS`/`StdId` vẫn 167, 0 đổi VBC1/API-STD), +1 test, diff 100k `lech=0`, micro −13,5 % / −6,1 %; **HOLD có measurement** worker reuse (W=1 vs W=4 interp 5,39×, VM 6,77× > mục tiêu 1,8× — không phải VS3-HOLD); docs `SPEC.md` §12 đồng bộ, ranh giới `v1.0`/`v1.1+` | **3974** |
| 69 | `VD-419` | `ST-380a/b/c` 3 luồng mã thật đang chạy; `ST-380d` = báo cáo R40 này | baseline 3974 |

**R40 không tự đóng nợ**: các mục HOLD ở Sóng 61/62/65/66/67 và 16 mục VS3 vẫn giữ nguyên,
đã hoãn chính thức sang `v1.1+`/VS4 theo `VD-419` §5.

## 4. Cổng định kỳ & luật `VD-419`

**Cổng định kỳ (`VD-289`, chế độ Phát triển Kiến trúc)**: không soak 4h/24h, không fuzz 8h,
không lặp 3× full gate. Mỗi lát `./vis-dev gate --fast`; nếu chạm compiler/runtime/VM thêm
`VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`); cuối mỗi Sóng chạy 1× clippy `--all-targets -D warnings`
+ `bin/vis-targets` + WASI smoke. `ST-375c` (`VD-413`) đã ghi cổng định kỳ xanh: clippy fresh,
`vis-targets`, WASI **390/390** — R40 kế thừa kết quả này, không phát minh số mới.

**Luật cấm `VD-419` §2 (có hiệu lực từ Sóng 68)** — R40 tuân thủ từng điều:

1. **Cấm VS3-HOLD lặp**: không mở task *"FIX có điều kiện ≤ 6 tệp, 0 API công khai đổi"* trên
   16 mục VS3 khi chưa có ADR riêng. R40 không mở task nào dạng này; các HOLD cũ chỉ được ghi nhận.
2. **Cấm rustdoc tay**: sau `ST-379a` khoá `cargo doc -D warnings` vào `bin/vis-dev`, không mở
   `ST-XXXc` audit rustdoc theo nhóm 3 crate. R40 không audit rustdoc tay.
3. **Cấm HEAD-chase**: không mở `ST-XXXd` chỉ để cập nhật hash stale trong
   `agent/{ACTIVE,STATE,ROADMAP}.md`; dùng `git rev-parse --short HEAD`. R40 không sửa 3 tệp đó
   và không gõ hash cứng vào docs.
4. **Ngưỡng giá trị Sóng**: từ Sóng 68, **≥ 3/4 luồng** phải là mã sản phẩm/test thật/tối ưu đo
   được/tự động hoá cổng. Sóng 68 đạt (automation + VM + measurement thật + docs gắn mã, `VD-422`);
   Sóng 69 đang đạt với `a`/`b`/`c` là mã thật + `d` là báo cáo.

**Tiêu chí thoát `VD-289` (`VD-419` §4)**: (1) sổ giữ `0 mở` ✓; (2) Sóng 68+69 `DONE` (đang chạy);
(3) `R40` PASS `check_report.py --all` ← **báo cáo này**; (4) Sóng 70 Pre-Freeze 3-OS + WASI xanh
trên cùng `H_code`. R40 **không** tự tuyên bố đã thoát `VD-289`, không tag, giữ `ST-309` BLOCKED.

## 5. Bảng bằng chứng (log ngoài repo theo R7)

| Cổng / nguồn | Log hoặc tệp | Kết quả |
|---|---|---|
| Baseline Sóng 68 | `/home/ps/vislogs/final-s68/gate-fresh.log` | **3974/3974**, 4 skip, rustdoc OK, exit 0 |
| Diff parser | `VIS_DIFF_N=100000 ./bin/vis-diff` (`ST-379b`) | `lech=0` |
| Report-check | `/home/ps/vislogs/st380d-check-report.log` | **PASS (38 báo cáo, 620 hàng QUEUE phủ đủ)** |
| Luật R1..R10 | `/home/ps/vislogs/st380d-rules.log` | `--- rules: OK` |
| Sạch diff | `/home/ps/vislogs/st380d-diff-check.log` | `git diff --check` exit 0, không output |
| Cổng định kỳ Sóng 64 | `ST-375c` / `VD-413` | clippy fresh, `vis-targets`, WASI **390/390** |
| Sổ nợ | `agent/SO-NO.md` §8 (`VD-403`) | **215 = 0/195/16/3/1** — không đổi |

Mọi số trong báo cáo đều có nguồn máy kiểm được (`QUEUE.md`, `DECISIONS.md`, log ngoài repo, output cổng);
không dùng placeholder, không tuyên bố 3-OS hay phát hành khi chưa có log tương ứng.

## 6. Checklist chốt R40

- [x] `R40-viscript.{md,json,.json.license}` nộp tại `agent/reports/`, R38/R39 giữ nguyên.
- [x] JSON phủ **620/620** hàng QUEUE@head, đúng 11 khoá, `project=viscript`, `round=40`.
- [x] `head` lấy từ `git rev-parse HEAD` (không hardcode trong docs — VD-419 §2.3).
- [x] Nền ghi rõ baseline gate **3974/3974** và sổ **0 mở / 195 đóng / 16 VS3 / 3 / 1**.
- [x] Tổng hợp fix thật Sóng 60–69 + cổng định kỳ + luật VD-419 (cấm VS3-HOLD/rustdoc tay/HEAD-chase; ≥3/4 luồng mã).
- [x] `check_report.py --all` **PASS**; `./vis-dev rules` **OK**; `git diff --check` sạch.
- [x] **Không tự đóng nợ**, **không tag**, `ST-309` giữ **BLOCKED**, không merge/push, không đụng repo chính.
- [x] Disk `/home/ps` **14 G** (> ngưỡng dừng 5 G) — lane chạy trọn vẹn.

**Kết luận**: R40 là bản chụp báo cáo đầu tiên phủ toàn bộ 620 hàng QUEUE của Sóng 69, giữ nguyên
mọi số liệu lịch sử và không can thiệp vào 3 luồng mã đang chạy. Việc chốt `ST-380d → DONE`,
đóng Sóng 69 và mở lại `ST-309` vẫn thuộc quyền A0/người dùng.
