<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tag `v1.0.0` GA — message đề xuất & hồ sơ trình A0 (`VD-442`/`VD-443`/`VD-444`, cập nhật Sóng 79 2026-12-01)

> **Trạng thái: CHƯA KÝ — CHỜ QUYẾT ĐỊNH A0/NGƯỜI DÙNG. KHÔNG TỰ CẮT, KHÔNG TỰ ĐẨY TAG.**
> Builder Agent 2 (lane docs/report, `ST-390d`) lập/cập nhật hồ sơ này và nộp `R43`; **mọi thao
> tác `git tag`/`git push` thuộc quyền A0/người dùng**. Nền lấy bằng `git rev-parse HEAD`
> (**không gõ hash cứng vào docs** — `VD-419` §2.3); SHA đầy đủ nằm ở `R43-viscript.json:head`.
> Tag trước (vẫn là tag mới nhất): `v1.0.0-rc1` (`VD-439`). Tag đề xuất: **`v1.0.0` GA**.
> `VD-444` Q1 = **NO-GO TẠM**, Q6 = **HOLD đúng 1 Sóng (Sóng 79)** — đã tuân thủ: trong Sóng 79
> không cắt tag. Sau khi `ST-390a..d` xanh 4/4 trên đúng `H_code vis 1.0.0`, hồ sơ này **sẵn sàng
> cho A0 ký**; phiếu Q1–Q6 ở §5 vẫn để trống chờ A0.

## 1. Cơ sở quyết định

| Căn cứ | Nội dung |
|---|---|
| `VD-434` | Ký phiếu Go Q1–Q6, tag `v0.6.0`, hoạch định lộ trình `v1.0.0-rc1 → v1.0.0` GA (Bước 3: feature-freeze, chỉ vá lỗi thực tế, 1 lượt Pre-Freeze 3-OS đầy đủ trước tag GA). |
| `VD-439` | Ký Q1–Q7, cắt & đẩy tag annotated `v1.0.0-rc1`, chuyển `ST-309: BLOCKED → DONE`, **kích hoạt feature-freeze `1.x`** (`docs/COMPATIBILITY-v1.md` §4.1); Q4 ban hành luật **cấm chạy `vis-bench` song song gate/fuzz trên cùng host `ps`**. |
| `VD-440` | Mở Sóng 77 (vá flake Windows `10053`, đóng gói 3-OS `.exe`/`SHA256SUMS`, dogfooding E2E) và khung Sóng 78; **điểm dừng cứng: KHÔNG tự tag `v1.0.0` GA**. |
| `VD-441` | Chốt Sóng 77 `DONE`, gate **4002/4002**, **không P0/P1 ở mã lõi** ⇒ được uỷ quyền mở Sóng 78. |
| `VD-442` | Mở Sóng 78 `ST-389a..d` — Pre-Freeze `v1.0.0` GA; baseline **4002**; **KHÔNG tự tag GA**, trình `R42` + 3-OS + bench sạch để A0 ký. |
| `VD-443` | Chốt Sóng 78 `DONE` tại nền bump `1.0.0`: `ST-389a` xanh (gate 4002/diff `lech=0`), `ST-389b` `psvn` exit 1 thật (6 mục `run.sh`), `ST-389c` bench 1 tick `+1,5%`, `ST-389d` `R42` PASS 40/656 — dẫn tới `VD-444` NO-GO TẠM. |
| `VD-444` | **NO-GO TẠM** (Q1=B, Q2=C, Q3=C, Q5=A, Q6=C — hoãn tag đúng **1 Sóng**); Q4 chỉnh ngưỡng bench GA: `0` ca `>+2,0%` **hoặc** `>+2 ms` (benchmark `≤70 ms`); ban hành **Luật 2 Pha**; mở Sóng 79 `ST-390a..d`. |
| `R42-viscript.{md,json,.json.license}` | Bản chụp **656/656 hàng QUEUE**, `check_report.py --all` PASS 40/656, `rules` OK, `git diff --check` sạch; `ST-309 = DONE` (giữ nguyên, `VD-142`). |
| `ST-390a/b` (PHA 1, Sóng 79) | Fix thật harness MINGW `test/release/run.sh` + fallback Python `bin/vis-release`, và `test/csv-join-smoke.sh` theo hợp đồng exit `1.0`; merge xong trước PHA 2: `run.sh` PASS 100% trên `ps` & `psvn`, smoke 22/22, gate 4002. |
| `ST-390c` (PHA 2, Sóng 79) | Pre-Freeze 3-OS **lượt 1** thật: `ps` **4002** / `mps` **3973** / `psvn` **3916**, tất cả `[exit=0]` từ tệp `.exit` máy đích, **0 flake `10053`**, **0 mục sai**; WASI `400×2`/sem `390/390`; diff `lech=0`; staging `vis 1.0.0` + `SHA256SUMS` verify exit 0; bench Q4 **0/10 ca** (1 ca `42→43 = +1 ms/+2,4%` nằm ngưỡng). Log/sha: `agent/JOURNAL/st390c-prefreeze-v100.md`. |
| `R43-viscript.{md,json,.json.license}` | Bản chụp **660/660 hàng QUEUE**, `check_report.py --all` **PASS 41 báo cáo / 660 hàng**, `rules` OK, `git diff --check` sạch; head lấy `git rev-parse HEAD` (SHA ở `R43-viscript.json:head`); `ST-309 = DONE`. |

**Feature-freeze `1.x` (hiệu lực từ `VD-439` Q7)**: `0` đổi `API-STD` (167 hàm), `API-CODES`
(56 mã), `API-VBC1` (53 opcode nền + mở rộng `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`=1`),
`LOCK_PHIEN_BAN` (`=2`), exit CLI `0/1/2/101/130`, cap[*]; `BLOCK_COUNT = 31`; **0 `.rs` cấp 1
mới (R8 = 39/40)**; 16 mục VS3 hoãn sang `v1.1+`/VS4 (`VD-419` §5 / `VD-434` Q4).

## 2. Bốn tiêu chí tại mốc trình GA — số thật đã điền (Sóng 79)

| # | Tiêu chí | Bằng chứng đã có (đọc từ log `.exit`/`.sha256` thật) | Trạng thái trước khi A0 ký |
|---|---|---|---|
| 1 | Sổ `SO-NO.md` = `0 mở` | `215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng`, R5 OK (`VD-403`, giữ qua `VD-439`/`VD-441`/`VD-444` Q5); `ST-309 = DONE` (`VD-439`) | **đạt** — giữ nguyên, `R43` không đụng sổ |
| 2 | `≥ 3/4` luồng thật liên tiếp | Sóng 75 **4/4**, 76 **3/4** (`R41`), 77 **4/4** (`VD-441`), 78 **4/4** (`VD-443`), 79 **4/4** (`ST-390a/b` PHA 1 + `ST-390c` PHA 2 + `R43`) | **đạt** — 5 Sóng liên tiếp |
| 3 | Full gate 3-OS tươi (`.exit` thật) + WASI + bảo mật | **Pre-Freeze `ST-390c` lượt 1 duy nhất**: `ps` **4002/4** [exit=0], `mps` **3973/3** [exit=0], `psvn` **3916/3** [exit=0] — tất cả đọc từ tệp `.exit` trên máy đích (`mps`/`psvn` qua `*-exit-read.log`, sha `9a271f2a…`); `psvn` **0 flake `10053`**, **0 mục sai**, `--- release: OK`, `--- L0 test: OK`. WASI **400 ca × 2 engine** / sem **390/390**; `vis-targets` core 47 + sqlite 45 PASS; `vis-diff 100k lech=0`; staging `vis` + 2 license + `SHA256SUMS` verify **3/3 OK**; `--version == vis 1.0.0` cả 3 OS. Smoke kế thừa `ST-389c`: `fuzz_mutate` 5p **1.256.990** ca `vi_pham=0`, `security_it` **79/79**, `landlock` 20/20 | **đạt** — A0 đối chiếu log/sha trong `JOURNAL/st390c-prefreeze-v100.md` §2–§4 trước khi ký |
| 4 | Bench không hồi quy theo ngưỡng `VD-444` Q4 | `ST-390c` tuần tự sau 3-OS, `loadavg 0,12..0,48` (< 2,0), pin `taskset -c 6`, **5 vòng đan xen** A `v0.6.0` vs B **`vis 1.0.0` thật**: **0/10 ca** `>+2 ms` **và** `>+2,0%`; **1/10 ca** `trim-matches/interp` `42→43 = +1 ms / +2,4%` = đúng 1 tick, `≤2 ms` ⇒ **nằm trong ngưỡng Q4**; `mapbench/vm −1 ms/−1,5%` cũng 1 tick ⇒ **không tuyên bố cải thiện**. `ST-383b`/`ST-387c` là lịch sử (nhiễu tải), không dùng chứng nhận | **đạt theo Q4 mới** — A0 chốt, không yêu cầu lặp lại lượt yên tĩnh |

## 3. Điều kiện cắt tag `v1.0.0` (phải có log `.exit`/sha thật trước khi ký)

1. **`R43` PASS** (kế thừa `R42` PASS 40/656): `python3 test/report/check_report.py --all` →
   **PASS 41 báo cáo / 660 hàng QUEUE**; `./vis-dev rules` OK; `git diff --check` sạch; head lấy
   `git rev-parse HEAD`, SHA đầy đủ ở `R43-viscript.json:head`. ← **đã nộp trong hồ sơ này**.
2. **Bump `1.0.0` xanh** (`ST-389a`/`VD-443`): `Cargo.toml` + 2 `Cargo.lock` + `cache::PHIEN_BAN`
   (`1.0.0+`) re-pin `khoa_cache_ghim` + `assert_ne!` khoá rc1; `vis --version == vis 1.0.0`; gate
   **4002**; `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`; feature-freeze 0 đổi API/VBC1.
   **Đã landed** — Sóng 78/79 chạy trên `H_code 1.0.0`, không còn ở trạng thái `rc1` như nền `R42`.
3. **Pre-Freeze 3-OS sạch** (`ST-390c` lượt 1, thay cho `ST-389b` lượt cũ đỏ): `ps` **4002** /
   `mps` **3973** / `psvn` **3916**, tất cả `[exit=0]` đọc từ tệp `.exit` trên máy đích
   (`mps`/`psvn` đọc riêng qua `*-exit-read.log`), **0 flake `10053`**, **0 mục sai**; WASI `400×2`;
   `bin/vis-release` thật sinh artifact + `SHA256SUMS` verify exit 0; log ngoài repo
   `/home/ps/vislogs/st390c-*` kèm `sha256sum`; **không soak 24h, không fuzz 8h, không re-run che lỗi**.
4. **Bench yên tĩnh sạch** (`ST-390c` theo ngưỡng `VD-444` Q4): tuần tự sau 3-OS hoàn toàn,
   `loadavg < 2,0`, pin `taskset -c 6`, **0/10 ca `>+2 ms` đồng thời `>+2,0%`**; 1 ca
   `trim-matches/interp 42→43 = +1 ms/+2,4%` (1 tick) **nằm ngưỡng**; **không tuyên bố cải thiện**;
   smoke `fuzz_mutate` 5p `1.256.990` ca `vi_pham=0` + `security_it` 79/79 kế thừa;
   `CHANGELOG.md` có mục `v1.0.0` cập nhật số liệu Pre-Freeze + `R43`.
5. **A0 ký phiếu Q1–Q6** dưới đây, **tách commit `[ST-00]`** riêng khỏi các commit `[ST-390a..c]`,
   rồi tự cắt & đẩy tag annotated `v1.0.0` trên commit chốt đã ký. **Builder không thực hiện bước này.**

> **Đã có log `.exit`/sha thật và 0 lỗi P0/P1 ở mã lõi** (`VD-444` Q1=B nhưng chỉ NO-GO *tạm*,
> Q6=HOLD đúng 1 Sóng — Sóng 79 đã hoàn tất). Hồ sơ **sẵn sàng cho A0 ký**; nếu A0 vẫn chọn
> NO-GO thì **DỪNG**, cân nhắc `v1.0.0-rc2`, **không** tự lát status sang `DONE`, **không** tự tag,
> **không** mở Sóng 80.

## 4. Message tag đề xuất (nháp — số thật từ log `.exit`/sha của `ST-390c`; A0 chốt trước khi ký)

```text
ViScript v1.0.0 GA — 2026-12-01 (Feature-Freeze 1.x, 0 Nợ Mở, Hợp đồng Ổn định 1.x)

- Phiên bản & cache: workspace 1.0.0-rc1 -> 1.0.0 (Cargo.toml + 2 Cargo.lock);
  cache::PHIEN_BAN = "1.0.0+...+v100-2026-11-30", re-pin khoa_cache_ghim
  + assert_ne! khoá 1.0.0-rc1 để cache rc1 tự vô hiệu. vis --version == vis 1.0.0.
  Feature-freeze 1.x: 0 đổi API-STD (167), API-CODES (56), API-VBC1 (53 + Span.file_id),
  VIS_PLUGIN_ABI_V1 (=1), LOCK_PHIEN_BAN (=2), exit CLI 0/1/2/101/130, cap[*].
- Sóng 77 (VD-440/VD-441, hardening GA, 4/4 luồng thật, không P0/P1):
  + ST-388a: set_nonblocking(false) sau accept() ở tcp_server/http_server của
    net_http.rs — triệt flake Windows os error 10053 (20/20 Linux + psvn thật);
  + ST-388b: bin/vis-release nhận diện .exe (MINGW/MSYS/CYGWIN hoặc --target windows)
    + sinh & verify SHA256SUMS thật; test/release/run.sh 47/47;
  + ST-388c: 5 ca dogfooding E2E trong aggregator cli_it (interp == VM);
  + ST-388d: docs/MIGRATION-v06-to-v1.md + dọn hash cứng COMPATIBILITY-v1.md.
- Sóng 78 (VD-442/VD-443, bump GA; dẫn tới NO-GO TẠM VD-444):
  + ST-389a: bump 1.0.0; gate 4002; vis-diff 100k lech=0;
  + ST-389b: lượt cũ psvn exit 1 thật (6 mục run.sh trước L0) -> VD-444 Q1=B/Q3=C;
  + ST-389c: bench 1 tick mapbench/interp +1,5% -> VD-444 Q4 chỉnh ngưỡng
    0 ca > +2,0% hoặc > +2 ms; fuzz_mutate 5p 1.256.990 ca vi_pham=0 + security_it 79/79;
  + ST-389d: R42-viscript.{md,json,.json.license} PASS 40/656 + hồ sơ tag-v100.md trình A0.
- Sóng 79 (VD-444, HOLD đúng 1 Sóng — Pre-Freeze cuối trên đúng H_code vis 1.0.0):
  + ST-390a: fix harness MINGW (test/release/run.sh + fallback Python bin/vis-release):
    run.sh PASS 100% trên ps & psvn, --- release: OK 0 mục sai, gate 4002;
  + ST-390b: đồng bộ csv-join-smoke.sh theo hợp đồng exit 1.0, PASS 22/22 trên vis 1.0.0;
  + ST-390c: Pre-Freeze 3-OS lượt 1 exit thật (ps 4002 / mps 3973 / psvn 3916, tất cả
    [exit=0] đọc từ tệp .exit trên máy đích; 0 flake 10053, 0 mục sai), WASI 400x2 /
    sem 390/390, vis-targets 47+45 PASS, diff 100k lech=0, staging vis 1.0.0 + SHA256SUMS
    verify 3/3 OK; bench tuần tự loadavg < 2.0, pin taskset -c 6: 0/10 ca > +2 ms/+2,0%
    (1 ca trim-matches/interp 42->43 = +1 ms/+2,4% nằm ngưỡng, không tuyên bố cải thiện);
  + ST-390d: R43-viscript.{md,json,.json.license} PASS 41/660 hàng QUEUE
    + tag-v100.md & CHANGELOG mục v1.0.0 điền số thật; phiếu Q1-Q6 để trống chờ A0.
- Sổ nợ SO-NO.md: 215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng;
  0 unsafe; DAG 23 crate / 5 tầng OK; R8 = 39/40; 23/23 crate rustdoc sạch;
  BLOCK_COUNT = 31. 16 mục VS3 + tính năng nặng hoãn v1.1+/VS4 (VD-419/VD-434).
- ST-309: DONE từ VD-439 (VD-444 Q5 giữ nguyên). Tag trước: v1.0.0-rc1
  (VD-444 Q1 NO-GO TẠM, Q6 HOLD đúng 1 Sóng). Sau A0 ký: v1.0.0 GA.
  Dòng 1.x đóng băng ở mốc GA này; track v1.1.0 mở có chọn lọc bằng ADR riêng.
```

## 5. Phiếu trả lời A0/người dùng — ĐỂ TRỐNG (Builder KHÔNG tự điền)

> `VD-444` đã ký Q1=B (NO-GO TẠM), Q2=C, Q3=C, Q4=A (ngưỡng mới), Q5=A, Q6=C (HOLD 1 Sóng)
> cho **Sóng 78**; Sóng 79 đã hoàn tất và `R43` nộp hồ sơ này. Các ô dưới đây vẫn **nguyên trạng,
> để trống** — Builder không tick thay A0; A0 ký lại phiếu GA trên nền Sóng 79.

- **Q1 — Cắt tag `v1.0.0` GA**: [ ] A. GO (cắt & đẩy annotated `v1.0.0` trên commit `[ST-00]` đã ký) · [ ] B. NO-GO (giữ `v1.0.0-rc1`, chờ bổ sung bằng chứng) · [ ] C. Cắt `v1.0.0-rc2` trước GA.
- **Q2 — Đánh giá 4 tiêu chí §2**: [ ] A. Đạt 4/4 · [ ] B. Đạt có điều kiện (ghi rõ caveat) · [ ] C. Chưa đạt (nêu tiêu chí thiếu).
- **Q3 — Pre-Freeze 3-OS `ST-389b`**: [ ] A. Chấp nhận lượt 1 PASS 0 flake `10053` + `SHA256SUMS` verify · [ ] B. Yêu cầu đo lại lượt yên tĩnh · [ ] C. Từ chối, điều tra thêm.
- **Q4 — Bench `ST-389c`**: [ ] A. Chấp nhận 0 ca hồi quy `>+1%`, không tuyên bố cải thiện · [ ] B. Yêu cầu lặp lại (load chưa phẳng) · [ ] C. Từ chối.
- **Q5 — `ST-309` / sổ nợ**: [ ] A. Giữ `ST-309 = DONE`, sổ `215 = 0/195/16/3/1` · [ ] B. Yêu cầu rà soát lại sổ trước tag.
- **Q6 — Head & thực thi**: [ ] A. A0 tự cắt & đẩy tag annotated `v1.0.0` trên commit `[ST-00]`, tách khỏi commit `[ST-389a..c]` · [ ] B. Uỷ quyền Builder thực hiện (cần chỉ thị rõ) · [ ] C. Hoãn, không tag.
- **Ngày chốt**: `________` · **Người chốt**: `________` (để A0/người dùng điền).
