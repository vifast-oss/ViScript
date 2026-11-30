<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tag `v1.0.0` GA — message đề xuất & hồ sơ trình A0 (`VD-442`, 2026-11-30)

> **Trạng thái: CHƯA KÝ — CHỜ QUYẾT ĐỊNH A0/NGƯỜI DÙNG. KHÔNG TỰ CẮT, KHÔNG TỰ ĐẨY TAG.**
> Builder Agent 2 (lane docs/report, `ST-389d`) chỉ lập hồ sơ này và nộp `R42`; **mọi thao tác
> `git tag`/`git push` thuộc quyền A0/người dùng**. Nền lấy bằng `git rev-parse HEAD`
> (**không gõ hash cứng vào docs** — `VD-419` §2.3); SHA đầy đủ nằm ở `R42-viscript.json:head`.
> Tag trước: `v1.0.0-rc1` (`VD-439`). Tag đề xuất: **`v1.0.0` GA**. Mốc dừng `VD-442`:
> `1796605200` (07/12 10:00 JST).

## 1. Cơ sở quyết định

| Căn cứ | Nội dung |
|---|---|
| `VD-434` | Ký phiếu Go Q1–Q6, tag `v0.6.0`, hoạch định lộ trình `v1.0.0-rc1 → v1.0.0` GA (Bước 3: feature-freeze, chỉ vá lỗi thực tế, 1 lượt Pre-Freeze 3-OS đầy đủ trước tag GA). |
| `VD-439` | Ký Q1–Q7, cắt & đẩy tag annotated `v1.0.0-rc1`, chuyển `ST-309: BLOCKED → DONE`, **kích hoạt feature-freeze `1.x`** (`docs/COMPATIBILITY-v1.md` §4.1); Q4 ban hành luật **cấm chạy `vis-bench` song song gate/fuzz trên cùng host `ps`**. |
| `VD-440` | Mở Sóng 77 (vá flake Windows `10053`, đóng gói 3-OS `.exe`/`SHA256SUMS`, dogfooding E2E) và khung Sóng 78; **điểm dừng cứng: KHÔNG tự tag `v1.0.0` GA**. |
| `VD-441` | Chốt Sóng 77 `DONE`, gate **4002/4002**, **không P0/P1 ở mã lõi** ⇒ được uỷ quyền mở Sóng 78. |
| `VD-442` | Mở Sóng 78 `ST-389a..d` — Pre-Freeze `v1.0.0` GA; baseline **4002**; **KHÔNG tự tag GA**, trình `R42` + 3-OS + bench sạch để A0 ký. |
| `R42-viscript.{md,json,.json.license}` | Bản chụp **656/656 hàng QUEUE**, `check_report.py --all` PASS, `rules` OK, `git diff --check` sạch; `ST-309 = DONE`. |

**Feature-freeze `1.x` (hiệu lực từ `VD-439` Q7)**: `0` đổi `API-STD` (167 hàm), `API-CODES`
(56 mã), `API-VBC1` (53 opcode nền + mở rộng `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`=1`),
`LOCK_PHIEN_BAN` (`=2`), exit CLI `0/1/2/101/130`, cap[*]; `BLOCK_COUNT = 31`; **0 `.rs` cấp 1
mới (R8 = 39/40)**; 16 mục VS3 hoãn sang `v1.1+`/VS4 (`VD-419` §5 / `VD-434` Q4).

## 2. Bốn tiêu chí tại mốc trình GA

| # | Tiêu chí | Bằng chứng đã có | Điều kiện GA còn phải kiểm |
|---|---|---|---|
| 1 | Sổ `SO-NO.md` = `0 mở` | `215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng`, R5 OK (`VD-403`, giữ qua `VD-439`/`VD-441`) | giữ nguyên; `ST-309 = DONE` (`VD-439`) |
| 2 | `≥ 3/4` luồng thật liên tiếp | Sóng 75 **4/4**, Sóng 76 **3/4** kiểm chứng + `R41`, Sóng 77 **4/4** (`VD-441`); `R42` = W4 Sóng 78 | `ST-389a/b/c` hoàn tất như đã hoạch định `VD-442` |
| 3 | Full gate 3-OS tươi (`.exit` thật) + WASI + bảo mật | rc1: `ps` **3997/4**, `mps` **3968/3**, `psvn` **3911/3** (sau 1 re-run); WASI `400×2` / sem `390/390`; `st309_fuzz_verify` 200k + `fuzz_mutate` 5p `636.997` ca `vi_pham=0`; `landlock` 20/20; `security_it` 79/79. Sóng 77: `net_http.rs` vá 2 chỗ → 20/20 Linux + psvn exit 0; `vis-release` `.exe` + `SHA256SUMS` thật, `test/release/run.sh` 47/47 | **Pre-Freeze `ST-389b` lượt 1 PASS, 0 flake `10053`** + `SHA256SUMS` verify exit 0, số đo lấy từ tệp `.exit` máy đích không `$?` giả |
| 4 | Bench không hồi quy | `ST-383b` yên tĩnh: **0/10 ca `>+1%`**, load phẳng `1,42 → 1,43`; `vis-diff 100k lech=0`. `ST-387c` bị nhiễu (load `6,68→10,56`, 1/10 ca `>+1%` = 1 tick) ⇒ **không dùng làm chứng nhận** (`VD-439` Q4). **Không tuyên bố cải thiện có ý nghĩa** | **`ST-389c` bench yên tĩnh tuần tự, `loadavg < 2.0`, 0 ca `>+1%`** + smoke `fuzz_mutate` 5p/`security_it`; tuyệt đối không chạy song `ST-389b` |

## 3. Điều kiện cắt tag `v1.0.0` (phải có log `.exit`/sha thật trước khi ký)

1. **`R42` PASS**: `python3 test/report/check_report.py --all` → PASS, **656 hàng QUEUE** phủ đủ;
   `./vis-dev rules` OK; `git diff --check` sạch. ← **đã nộp trong hồ sơ này**.
2. **`ST-389a` bump xanh**: `Cargo.toml` + 2 `Cargo.lock` + `cache::PHIEN_BAN` (`1.0.0+`) re-pin
   `khoa_cache_ghim` + `assert_ne!` khoá rc1; `vis --version == vis 1.0.0`; gate **4002**;
   `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`; feature-freeze 0 đổi API/VBC1.
   *Hiện trạng tại nền `R42`: `Cargo.toml` vẫn đọc `1.0.0-rc1`, task còn `READY` — không tự sửa.*
3. **`ST-389b` Pre-Freeze 3-OS sạch**: `ps`/`mps`/`psvn` full gate **lượt 1 PASS, 0 flake `10053`**
   (exit đọc từ tệp `.exit` trên máy đích), WASI `400×2`, `bin/vis-release` thật sinh artifact +
   `SHA256SUMS` verify exit 0; log ngoài repo `/home/ps/vislogs/` kèm `sha256sum` ở cuối;
   **không soak 24h, không fuzz 8h**.
4. **`ST-389c` bench yên tĩnh sạch**: chạy **tuần tự sau `ST-389b` kết thúc hoàn toàn**,
   `loadavg < 2.0`, pin CPU, **0 ca hồi quy `>+1%`**, **không tuyên bố cải thiện**; smoke
   `fuzz_mutate` 5p + `cargo build -p vis-cli --bins` rồi `security_it`/`landlock`;
   `CHANGELOG.md` có mục `v1.0.0`.
5. **A0 ký phiếu Q1–Q6** dưới đây, **tách commit `[ST-00]`** riêng khỏi các commit `[ST-389a..c]`,
   rồi tự cắt & đẩy tag annotated `v1.0.0` trên commit chốt đã ký. **Builder không thực hiện bước này.**

> Nếu `ST-389b/c` chưa có log thật hoặc có lỗi P0/P1 ở mã lõi: **DỪNG**, trình A0 để cân nhắc
> `v1.0.0-rc2` trước GA (`VD-439` Q7), **không** tự lát status sang `DONE`, **không** tự tag.

## 4. Message tag đề xuất (nháp — A0 điền số thật từ log `.exit`/sha trước khi ký)

```text
ViScript v1.0.0 GA — 2026-11-30 (Feature-Freeze 1.x, 0 Nợ Mở, Hợp đồng Ổn định 1.x)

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
- Sóng 78 (VD-442, Pre-Freeze v1.0.0 GA — số điền từ log .exit/sha thật):
  + ST-389a: bump 1.0.0; gate 4002; vis-diff 100k lech=0;
  + ST-389b: Pre-Freeze 3-OS lượt 1 PASS 0 flake 10053 (ps __ / mps __ / psvn __
    theo tệp .exit), WASI 400x2, bin/vis-release thật + SHA256SUMS verify exit 0;
  + ST-389c: bench yên tĩnh tuần tự loadavg < 2.0, 0/10 ca > +1% (không tuyên bố
    cải thiện), fuzz_mutate 5p + security_it sạch, CHANGELOG mục 1.0.0;
  + ST-389d: R42-viscript.{md,json,.json.license} PASS 656/656 hàng QUEUE
    + hồ sơ JOURNAL/tag-v100.md trình A0.
- Sổ nợ SO-NO.md: 215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng;
  0 unsafe; DAG 23 crate / 5 tầng OK; R8 = 39/40; 23/23 crate rustdoc sạch;
  BLOCK_COUNT = 31. 16 mục VS3 + tính năng nặng hoãn v1.1+/VS4 (VD-419/VD-434).
- ST-309: DONE từ VD-439 (hoàn tất v0.6.0 + v1.0.0-rc1). Tag trước: v1.0.0-rc1.
  Dòng 1.x đóng băng ở mốc GA này; track v1.1.0 mở có chọn lọc bằng ADR riêng.
```

## 5. Phiếu trả lời A0/người dùng — ĐỂ TRỐNG (Builder KHÔNG tự điền)

- **Q1 — Cắt tag `v1.0.0` GA**: [ ] A. GO (cắt & đẩy annotated `v1.0.0` trên commit `[ST-00]` đã ký) · [ ] B. NO-GO (giữ `v1.0.0-rc1`, chờ bổ sung bằng chứng) · [ ] C. Cắt `v1.0.0-rc2` trước GA.
- **Q2 — Đánh giá 4 tiêu chí §2**: [ ] A. Đạt 4/4 · [ ] B. Đạt có điều kiện (ghi rõ caveat) · [ ] C. Chưa đạt (nêu tiêu chí thiếu).
- **Q3 — Pre-Freeze 3-OS `ST-389b`**: [ ] A. Chấp nhận lượt 1 PASS 0 flake `10053` + `SHA256SUMS` verify · [ ] B. Yêu cầu đo lại lượt yên tĩnh · [ ] C. Từ chối, điều tra thêm.
- **Q4 — Bench `ST-389c`**: [ ] A. Chấp nhận 0 ca hồi quy `>+1%`, không tuyên bố cải thiện · [ ] B. Yêu cầu lặp lại (load chưa phẳng) · [ ] C. Từ chối.
- **Q5 — `ST-309` / sổ nợ**: [ ] A. Giữ `ST-309 = DONE`, sổ `215 = 0/195/16/3/1` · [ ] B. Yêu cầu rà soát lại sổ trước tag.
- **Q6 — Head & thực thi**: [ ] A. A0 tự cắt & đẩy tag annotated `v1.0.0` trên commit `[ST-00]`, tách khỏi commit `[ST-389a..c]` · [ ] B. Uỷ quyền Builder thực hiện (cần chỉ thị rõ) · [ ] C. Hoãn, không tag.
- **Ngày chốt**: `________` · **Người chốt**: `________` (để A0/người dùng điền).
