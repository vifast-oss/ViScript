<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R41 — ViScript, vòng 41 (Sóng 76 · nộp báo cáo + hồ sơ tag `v1.0.0-rc1`, phủ 648 hàng QUEUE)

> **Trạng thái**: đã nộp bởi **Builder Agent 2**, lane **docs/report**, worktree
> `/home/ps/viswt/st387d`, nhánh `plan/st387d`, nền `main` **đọc bằng `git rev-parse --short HEAD`**
> (nguồn sự thật; **không gõ hash cứng vào docs** — `VD-419` §2.3). Không merge, không push,
> không tag, không đụng repo chính. Lane này **disjoint** với a/b/c: 0 dòng `README.md`/
> `CHANGELOG.md` (`ST-387c`/W3), `crates/` (`ST-387b`/W2), mã sản phẩm (`ST-387a`/W1), cũng
> không sửa `agent/{ACTIVE,STATE,ROADMAP,QUEUE,DECISIONS}.md` và sổ `SO-NO.md`.
>
> **Số liệu chốt**: nền **baseline gate 3997/3997** (`VD-436`, Sóng 75 — fresh gate sau 8 ca
> mới của `ST-386b`); phiên bản **1.0.0-rc1** (`Cargo.toml`, `vis --version`); sổ
> **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** (`VD-403`, giữ nguyên —
> R41 **không tự đóng nợ**); R41 phủ **648/648 hàng `QUEUE.md`** (R40 dừng ở 620; A0 thêm 28
> hàng `ST-381a..d`…`ST-387a..d` cho Sóng 70–76 — `VD-436` ghi 644, `VD-437` thêm 4 ⇒ 648).
> Cổng: `check_report.py --all` **PASS**, `./vis-dev rules`
> **OK**, `git diff --check` **sạch**. `ST-309` giữ **BLOCKED**; **KHÔNG tự tag rc1**; hồ sơ tag
> trình A0 tại `agent/JOURNAL/tag-v100-rc1.md`; R40 giữ nguyên lịch sử (`VD-142`).

## 1. Bối cảnh & phạm vi R41

`R40-viscript.*` chốt ở Sóng 69 với **620 hàng QUEUE**. Từ đó A0 liên tiếp chốt `VD-434`
(ký phiếu Go Q1–Q6, cắt & đẩy tag annotated `v0.6.0`, hoạch định `v1.0.0-rc1 → v1.0.0` GA),
`VD-435` (mở Sóng 75 `ST-386a..d`), `VD-436` (chốt Sóng 75: 4 merge, gate **3997/3997**,
`vis --version == vis 1.0.0-rc1`, QUEUE **644 hàng**) và `VD-437` (mở Sóng 76 `ST-387a..d`,
QUEUE **648 hàng**). R41 là bản chụp đầu tiên phủ trọn 648 hàng đó.

Nền HEAD của R41 là HEAD hiện hành của `main` tại thời điểm sinh JSON, lấy bằng
`git rev-parse HEAD` / `git rev-parse --short HEAD`; trường `head` của JSON mang SHA đầy đủ để
máy kiểm đối chiếu, còn tài liệu này **không ghi hash cứng** (`VD-419` §2.3: hash dễ cũ,
`git rev-parse` mới là nguồn sự thật). `build_id` ở dạng `r41-song76-report-<head7>`.

Phân công Sóng 76 (3 luồng kiểm chứng + 1 luồng báo cáo) — R41 chỉ nhận luồng W4:

| Luồng | Task | Phạm vi | Trạng thái tại nền R41 |
|---|---|---|---|
| W1 | `ST-387a` | 3-OS full gate (`ps`/`mps`/`psvn`, exit thật từ `.exit`) + WASI `400×2` + packaging dry-run/SHA256SUMS — khung 0-LLM `VD-287` | `READY` — luồng mã a; R41 không tự quy kết kết quả |
| W2 | `ST-387b` | RC1 security/resilience smoke ~15p (`st309_fuzz_verify`, `fuzz_mutate` 5p, `worker_leak_it`, `vis-diff 100k`) — khung 0-LLM | `READY` — luồng mã b; R41 không tự quy kết kết quả |
| W3 | `ST-387c` | Bench yên tĩnh A/B `1.0.0-rc1` vs `v0.6.0` (0 hồi quy `>+1%`) + `CHANGELOG.md` mục rc1 | `READY` — luồng mã c; lane này **không đụng** `CHANGELOG.md` |
| W4 | `ST-387d` | nộp `R41-viscript.{md,json,.json.license}` + `agent/JOURNAL/tag-v100-rc1.md` | báo cáo này; QUEUE@head còn `READY`, A0 chốt `DONE` riêng |

JSON ghi **nguyên trạng `QUEUE@head`** (không tự lật `READY → DONE` của 4 hàng Sóng 76, không
đóng `ST-309`): mọi status khớp QUEUE hoặc có trường `queue` chứa giá trị raw khi đã chuẩn hoá
(cơ chế `gen_report_json.py`). `check_report.py --all` vì thế kiểm được **648/648** task không
sai lệch.

## 2. Nền HEAD, cổng đã chạy & bằng chứng

| Hạng mục | Giá trị / nguồn |
|---|---|
| Nền | `main` tại `git rev-parse --short HEAD` (SHA đầy đủ nằm ở `R41-viscript.json:head`) |
| Baseline gate | **3997 passed / 4 skipped**, `--- rustdoc: OK`, `--- release: OK`, `GATE_RC=0` (`VD-436`, log `/home/ps/vislogs/final-s75/gate-fresh.log`) |
| Phiên bản | **1.0.0-rc1** (`Cargo.toml`; `vis --version == vis 1.0.0-rc1`, `vis version --json` theo `VD-436`) |
| Diff parser | `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (kế thừa `ST-386a/b`, `VD-436`) |
| R8 / rustdoc | **39/40**, 0 `.rs` cấp 1 mới; **23/23 crate** rustdoc sạch — số lịch sử, không đo lại ở R41 |
| Report-check | `python3 test/report/check_report.py --all` → **PASS (39 báo cáo, 648 hàng QUEUE phủ đủ)** — 38 báo cáo cũ + R41 |
| Luật | `./vis-dev rules` → `--- rules: OK` (R1..R10) |
| Sạch diff | `git diff --check` → không có output, exit 0 |
| Log lane | `/home/ps/vislogs/st387d-*.log` (xem §5) |

R41 **không đo lại** baseline vì lane này không đổi mã sản phẩm; số 3997/3997 là số thật đã chốt
tại `VD-436` và vẫn là mốc khởi tạo của Sóng 76. Không có số fuzz/soak/3-OS/bench mới được
tuyên bố trong báo cáo này — chúng thuộc phạm vi `ST-387a/b/c` và phải có log `.exit`/sha riêng.

## 3. Các fix thật Sóng 69–76 (nguồn: `QUEUE.md` + `VD-419`…`VD-437`)

Tiền đề: Sóng 69 (`VD-419`) đưa `R40` phủ 620 hàng và giữ nguyên sổ **0 mở / 195 đóng**
(16 mục VS3 đã hoãn v1.1+/VS4). Từ đó đến Sóng 76:

| Sóng | VD | Kết quả thật | Gate |
|---:|---|---|---|
| 69 | `VD-419` | `ST-380a/b/c` 3 luồng mã thật; `ST-380d` = `R40`; thiết lập luật cấm VS3-HOLD/rustdoc tay/HEAD-chase | 3974 |
| 75 | `VD-435`/`VD-436` | **4/4 luồng thật**: `ST-386a` bump `1.0.0-rc1` + `cache::PHIEN_BAN`/khoá cache; `ST-386b` +8 ca VBC1 `Span.file_id`/diff `int`/`float`/`Shape.Circle`; `ST-386c` README/CHEAT-SHEET/VS Code; `ST-386d` `docs/COMPATIBILITY-v1.md` hợp đồng ổn định `1.x`; tag `v0.6.0` trước đó (`VD-434`) | **3997** |
| 76 | `VD-437` | `ST-387a/b/c` đang chạy (3-OS/fuzz smoke/bench — bằng chứng thuộc luồng tương ứng); `ST-387d` = `R41` này | baseline 3997 |

**R41 không tự đóng nợ**: các mục HOLD lịch sử và 16 mục VS3 vẫn giữ nguyên, hoãn chính thức
sang `v1.1+`/VS4 theo `VD-419` §5 và `VD-434` Q4; `ST-309` giữ `BLOCKED` theo `VD-434` Q3b.

## 4. Cổng định kỳ & luật `VD-419`/`VD-434`

**Cổng định kỳ (`VD-289`, chế độ Phát triển Kiến trúc)**: không soak 4h/24h, không fuzz 8h,
không lặp 3× full gate. Mỗi lát `./vis-dev gate --fast` (baseline **3997**); nếu chạm
compiler/runtime/VM thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`); cuối mỗi Sóng chạy 1×
clippy `--all-targets -D warnings` + `bin/vis-targets` + WASI smoke. Phần 3-OS/fuzz 15 phút/bench
của Sóng 76 được xếp vào **khung Cao điểm 0-LLM `VD-287`** (AGENTS.md §5) để tối ưu chi phí
token — R41 không khởi động `psvn`/`mps`, không phát minh số đo.

**Luật cấm `VD-419` §2 (hiệu lực vĩnh viễn)** — R41 tuân thủ từng điều:

1. **Cấm VS3-HOLD lặp**: không mở task *"FIX có điều kiện ≤ 6 tệp, 0 API công khai đổi"* trên
   16 mục VS3 khi chưa có ADR riêng; R41 không mở task nào dạng này.
2. **Cấm rustdoc tay**: không mở `ST-XXXc` audit rustdoc theo nhóm crate; R41 không audit rustdoc tay.
3. **Cấm HEAD-chase**: không mở `ST-XXXd` chỉ để cập nhật hash stale trong
   `agent/{ACTIVE,STATE,ROADMAP}.md`; R41 không sửa 3 tệp đó và không gõ hash cứng vào docs.
4. **Ngưỡng giá trị Sóng**: từ Sóng 68, **≥ 3/4 luồng** phải là mã sản phẩm/test thật/tối ưu đo
   được/tự động hoá cổng. Sóng 75 đạt **4/4** (`VD-436`); Sóng 76 có `a`/`b`/`c` là kiểm chứng
   thật + `d` là báo cáo.

**`VD-434`** (Q1tag `v0.6.0` đã ký, message tại `JOURNAL/tag-v060.md`; Q3b giữ `ST-309` BLOCKED
đến sau Sóng 75–76; Q4 hoãn 16 mục VS3; Q6 Bước 2: `R41` → A0 tag `v1.0.0-rc1` + đóng
`ST-309`). **Tiêu chí thoát `VD-289` (`VD-419` §4)**: (1) sổ giữ `0 mở` ✓; (2) Sóng 75 `DONE` ✓,
Sóng 76 đang chạy; (3) `R41` PASS `check_report.py --all` ← **báo cáo này**; (4) Sóng 76 3-OS +
bench xanh trên cùng `H_code` — chờ `ST-387a/c`. R41 **không** tự tuyên bố đã thoát `VD-289`,
**không tag**, giữ `ST-309` **BLOCKED**; hồ sơ tag trình A0 tại `agent/JOURNAL/tag-v100-rc1.md`.

## 5. Bảng bằng chứng (log ngoài repo theo R7)

| Cổng / nguồn | Log hoặc tệp | Kết quả |
|---|---|---|
| Baseline Sóng 75 | `/home/ps/vislogs/final-s75/gate-fresh.log` | **3997/3997**, 4 skip, rustdoc OK, release OK, exit 0 |
| Diff parser | `VIS_DIFF_N=100000 ./bin/vis-diff` (`ST-386b`) | `lech=0` |
| Report-check | `/home/ps/vislogs/st387d-report-check.log` | **PASS (39 báo cáo, 648 hàng QUEUE phủ đủ)** — output cổng là nguồn sự thật; brief ghi 38 nhưng nền R41 đã có R40, nên máy đọc 38 cũ + R41 = 39 |
| Luật R1..R10 | `/home/ps/vislogs/st387d-rules.log` | `--- rules: OK` |
| Sạch diff | `/home/ps/vislogs/st387d-diff-check.log` | `git diff --check` exit 0, không output |
| Cổng định kỳ | `VD-289`/`VD-287` | `gate --fast` mỗi lát; 3-OS/fuzz 15p/bench ở khung 0-LLM (`ST-387a/b/c`) |
| Sổ nợ | `agent/SO-NO.md` §8 (`VD-403`) | **215 = 0/195/16/3/1** — không đổi |
| Hồ sơ tag | `agent/JOURNAL/tag-v100-rc1.md` | trình A0; **không tự tag**, phiếu trả lời để trống |

Mọi số trong báo cáo đều có nguồn máy kiểm được (`QUEUE.md`, `DECISIONS.md`, log ngoài repo,
output cổng); không dùng placeholder, không tuyên bố 3-OS hay phát hành khi chưa có log tương ứng.

## 6. Checklist chốt R41

- [x] `R41-viscript.{md,json,.json.license}` nộp tại `agent/reports/`, R40 giữ nguyên.
- [x] JSON phủ **648/648** hàng `QUEUE@head`, đúng 11 khoá, `project=viscript`, `round=41`.
- [x] `head` lấy từ `git rev-parse HEAD` (không hardcode trong docs — `VD-419` §2.3).
- [x] Nền ghi rõ baseline **3997/3997**, version **1.0.0-rc1** và sổ **0/195/16/3/1**.
- [x] Tổng hợp fix thật Sóng 75–76 + cổng định kỳ (`VD-289`/`VD-287`) + luật `VD-419`/`VD-434`.
- [x] `check_report.py --all` **PASS**; `./vis-dev rules` **OK**; `git diff --check` sạch.
- [x] Hồ sơ tag `v1.0.0-rc1` nộp trình A0; **không tự tag**, `ST-309` giữ **BLOCKED**, không
      merge/push, không đụng repo chính.
- [x] Disk `/home/ps` **16 G** (> ngưỡng dừng 5 G) — lane chạy trọn vẹn.

**Kết luận**: R41 là bản chụp báo cáo đầu tiên phủ toàn bộ 648 hàng QUEUE của Sóng 76, giữ nguyên
mọi số liệu lịch sử và không can thiệp vào 3 luồng kiểm chứng đang chạy. Việc chốt `ST-387d →
DONE`, cắt tag `v1.0.0-rc1` và chuyển `ST-309 → DONE` vẫn thuộc quyền A0/người dùng.
