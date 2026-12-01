<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tag `v1.0.0` GA — message chính thức & hồ sơ A0 đã ký (`VD-446`, 2026-12-01)

> **Trạng thái: ĐÃ KÝ GO (`VD-446`) — A0 ĐÃ CẮT & ĐẨY TAG ANNOTATED `v1.0.0` GA TRÊN COMMIT `[ST-00]` `VD-446`.**
> `H_code` giữ **đồng nhất 100%** với commit `015bcd18` đã qua Pre-Freeze 3-OS lượt 1 (`ST-390c`) (**0 byte đổi** trong `crates/`/`vis-host-linux/`/`vis-host-wasm/`/`bin/`/`test/`/`Cargo.toml`/`Cargo.lock`).
> Căn cứ: `VD-434` (`v0.6.0`), `VD-439` (`v1.0.0-rc1` & `ST-309 = DONE`), `VD-441` (Sóng 77), `VD-443` (Sóng 78), `VD-444` (Luật 2 Pha & Sóng 79), `VD-445` (chốt Sóng 79, `R43` PASS 41/660), `VD-446` (A0 ký GO Q1–Q6). Tag trước: `v1.0.0-rc1`. Mốc kế tiếp: track **`v1.1.0`** (ADR-gated, SemVer `1.x` additive-only).

## 1. Tag message chính thức (nguyên văn, dùng cho `git tag -a v1.0.0`)

```text
ViScript v1.0.0 GA — 2026-12-01 (Hợp đồng Ổn định SemVer 1.x, 0 Nợ Mở, 3-OS Tier 1 Xanh Lượt 1)

- Phiên bản & cache: workspace 1.0.0-rc1 -> 1.0.0 (Cargo.toml + 2 Cargo.lock);
  cache::PHIEN_BAN = "1.0.0+...+v100-2026-11-30", re-pin khoa_cache_ghim
  + assert_ne! khoá 1.0.0-rc1 để cache rc1 tự vô hiệu. vis --version == vis 1.0.0.
- Hợp đồng ổn định dòng 1.x (docs/COMPATIBILITY-v1.md, có hiệu lực chính thức từ GA):
  API-STD (167 hàm), API-CODES (56 mã đang phát), API-VBC1 (53 opcode nền +
  Format/IndexOpt + Span.file_id), VIS_PLUGIN_ABI_V1 (= 1), LOCK_PHIEN_BAN (= 2),
  exit CLI 0/1/2/101/130, mô hình quyền cap[Dir/Net/Env/Proc/File/Term].
- Gia cố GA (Sóng 77-79, VD-440..VD-445, 0 lỗi P0/P1 mã lõi):
  + ST-388a: set_nonblocking(false) sau accept() ở tcp_server/http_server (net_http.rs)
    — triệt tận gốc flake Windows os error 10053 (20/20 Linux + psvn thật);
  + ST-388b + ST-390a: bin/vis-release hỗ trợ .exe Windows/MINGW + sinh & tự verify
    SHA256SUMS thật (kèm fallback Python split(None,1)), test/release/run.sh PASS 100%
    trên Linux, macOS và MINGW Windows (0 mục sai);
  + ST-388c + ST-390b: +5 ca dogfooding E2E trong aggregator cli_it (interp == VM)
    & test/csv-join-smoke.sh PASS 22/22 trên vis 1.0.0;
  + ST-388d: docs/MIGRATION-v06-to-v1.md + dọn docs/COMPATIBILITY-v1.md.
- Pre-Freeze 3-OS Lượt 1 duy nhất trên đúng H_code vis 1.0.0 (ST-390c, không re-run):
  + Linux ps: 4002 passed / 4 skipped (rustdoc OK, release OK, exit 0 từ .exit);
    staging ./bin/vis-release thật: vis (12.071.712 B) + 2 license + SHA256SUMS
    verify 3/3 OK, vis --version == vis 1.0.0, không có test-child;
  + macOS mps: 3973 passed / 3 skipped (release OK, st289_version PASS, .exit = 0);
  + Windows psvn: 3916 passed / 3 skipped (release OK 0 mục sai, st289_version PASS,
    0 flake os error 10053, .exit = 0 lượt 1);
  + WASI: 400x2 (373 .out + 27 .trap) / sem 390/390 eligible / suite 28/28;
    vis-targets core 47 + sqlite 45 PASS; vis-diff 100k lech=0;
  + Bảo mật/độ bền (cùng mã engine ST-389c/ST-387b): st309_fuzz_verify 200.000 ca
    vi_pham=0, fuzz_mutate 5p 1.256.990 ca vi_pham=0, worker_leak_it 2/2 (50k task),
    landlock 20/20 (ABI::V3 kernel-enforced), security_it 79/79;
  + Bench yên tĩnh tuần tự (ST-390c, loadavg 0.12..0.48, pin taskset -c 6, 5 vòng
    A v0.6.0 vs B vis 1.0.0 thật): 0/10 ca vi phạm ngưỡng VD-444 Q4 (>+2ms & >+2%),
    8/10 ca 0.0% (mapbench/interp 68->68), mapbench/vm -1ms, trim-matches/interp
    +1ms (wall giảm 48.215->48.183 ms); không tuyên bố cải thiện;
  + Báo cáo R43-viscript.{md,json}: PASS (41 báo cáo / 660 hàng QUEUE).
- Kiến trúc & sổ nợ: 23 crate / 5 tầng DAG (0 cạnh cấm) + vis-host-wasm; 0 unsafe;
  0 tệp > 1.000 dòng (R1 max 958); R8 = 39/40; 23/23 crate rustdoc sạch; BLOCK_COUNT=31;
  SO-NO.md: 215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng; ST-309 = DONE.
- 16 mục VS3 + tính năng nặng hoãn chính thức sang v1.1+/VS4 (ADR-gated, SemVer 1.x).
  Tag trước: v1.0.0-rc1.
```

## 2. Tổng kết 4 tiêu chí tại mốc `VD-446`

| # | Tiêu chí | Bằng chứng thật (`ST-390c` / `VD-445`) | Phán quyết A0 (`VD-446`) |
|---|---|---|---|
| 1 | Sổ `SO-NO.md` = `0 mở` | `215 = 0/195/16/3/1`, R5 OK; `ST-309 = DONE` | **ĐẠT** |
| 2 | `≥ 3/4` luồng thật liên tiếp | Sóng 75–79: **5 Sóng liên tiếp** đạt chuẩn (`VD-436`..`VD-445`) | **ĐẠT** |
| 3 | Pre-Freeze 3-OS lượt 1 (`.exit` thật) + WASI + bảo mật | `ps` **4002/4** · `mps` **3973/3** · `psvn` **3916/3** (`release: OK` 0 mục sai, **0 flake `10053`**, lượt 1 duy nhất) · WASI `400×2` / sem `390/390` · `vis-diff 100k lech=0` · staging `ps` + `SHA256SUMS` 3/3 OK · `csv-join-smoke` 22/22 · fuzz 200k + 1.256.990 `vi_pham=0` · `landlock` 20/20 · `security_it` 79/79 | **ĐẠT** |
| 4 | Bench yên tĩnh tuần tự trên `vis 1.0.0` thật | `loadavg 0,12..0,48`, pin `taskset -c 6`, 5 vòng: **0/10 ca vi phạm Q4 `VD-444`** (8/10 ca `0,0%`, `mapbench/vm −1 ms`, `trim-matches/interp +1 ms` nhưng wall giảm); không tuyên bố cải thiện | **ĐẠT** |

## 3. Phiếu A0 đã ký (`VD-446`, 2026-12-01)

- **Q1 — Cắt tag `v1.0.0` GA**: **[x] A. GO** (cắt & đẩy annotated `v1.0.0` trên commit `[ST-00]` `VD-446`).
- **Q2 — Đánh giá 4 tiêu chí §2**: **[x] A. Đạt 4/4** trên đúng `H_code vis 1.0.0` (`015bcd18`).
- **Q3 — Pre-Freeze 3-OS `ST-390c`**: **[x] A. Chấp nhận lượt 1 PASS 3/3 OS** (`ps` 4002 / `mps` 3973 / `psvn` 3916), `0` flake `10053`, `0` mục sai `release`, `SHA256SUMS` verify OK.
- **Q4 — Bench `ST-390c`**: **[x] A. Chấp nhận đạt ngưỡng Q4 `VD-444`**, không tuyên bố cải thiện.
- **Q5 — `ST-309` / sổ nợ**: **[x] A. Giữ `ST-309 = DONE`**, sổ `215 = 0/195/16/3/1`.
- **Q6 — Head & thực thi**: **[x] A. A0 tự cắt & đẩy tag annotated `v1.0.0`** trên commit `[ST-00]` `VD-446`, tách riêng khỏi `VD-447` mở track `v1.1.0`.
- **Ngày chốt**: `2026-12-01` · **Người chốt**: **Agent 0 (Architect, toàn quyền người dùng uỷ quyền)**.
