<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ROADMAP — ViScript (dòng `0.x`, chưa vội `1.0.0`)

> **Cập nhật**: 2026-12-19 (`VD-950..VD-1005`). **`v0.12.0` ĐÃ PHÁT HÀNH** (tag annotated `v0.12.0` trỏ `9079e4735`, GitHub Release `Latest` 14 asset ký Ed25519, web `build-20261219110823`; `VD-1000`/`VD-1005`). Kế tiếp: **`v0.13.0`** theo `VD-1001` ([`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md), chưa code trước ADR-034). Chi tiết hiện hành: [`ACTIVE.md`](ACTIVE.md), [`STATE.md`](STATE.md), [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md), [`reports/R202-viscript.md`](reports/R202-viscript.md).

## 1. Nguyên tắc & bất biến

- **Bất biến**: `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài mới (ngoại lệ lịch sử duy nhất `regex-lite`), `R8 ≤ 40` (hiện 37/40), R1 cứng 1500 dòng/tệp, **0 tệp >1.000** dòng trong `crates/*/src` (max 985 dòng `crates/vis-lsp/src/features/goi_y.rs`), không `vis migrate`.
- **Quy trình**: Agent 0 (Architect, chat-only handoff một tệp) + Agent 2 (Builder); Agent 1 đã nghỉ; `antigravity-planner`/`agy` không phải Agent 0, mặc định `gemini-helium-xhigh` (`VD-1002`), chỉ tham khảo. Commit tiếng Việt có dấu, tách `[ST-###]`/`[ST-00]`; nhánh `plan/<việc>`, merge `--ff-only`, xoá nhánh. Không sửa `agent/archive/**` (`VD-142`); không retag `v0.1.0..v0.11.0` (và `v0.12.0` sau khi công bố).
- **Phát hành**: Pre-Freeze đầy đủ (`gate --fast`, `vis-diff 100k lech=0`, clippy workspace `-D warnings`, `vis-targets`/`--wasm`, 3-OS native full `ps`/`mps`/`psvn`, web-build/docs/state/report/web-sync, soak 10 vòng, fuzz parser/lex ngắn, browser QA, staging/asset ký Ed25519). **Không tuyên bố soak 24h/fuzz 8h khi chưa thực sự chạy** — hai bộ dài này để dành cho mốc `1.0.0`.

## 2. `v0.12.0` — ĐÃ PHÁT HÀNH (`VD-1000`, `VD-1005`)

1. **Đã xong (DONE)**: `0.12-0` an toàn/ổn định (`ST-1290` TOCTOU fsio, `ST-1291` flake); `0.12-1` kiểu `path` (`ST-1292`); `0.12-2` hiệu năng có đo (`ST-1293`; `ST-1299` nốt Pha 8); `0.12-3` web toàn bộ `docs/` + DX (`ST-1287`, `ST-1294`); 46 sóng bổ sung `0.12-5..0.12-50` (`VD-952..999`, `ST-1297..1360`) gồm `PathLike`/method sugar `path`, website tìm kiếm 5 ngữ, mở rộng LSP/REPL/CLI, REPL `:doc` bí danh `std.`, và các lát hiệu năng/an toàn.
2. **Sóng `0.12-4` (`ST-1361..1368`, `VD-1000..1005`) — DONE**: `ST-1361` bump `0.11.0 → 0.12.0` + nhãn cache `0.12.0+v012-2026-12-19-0.12-pathlike-docs-lsp-repl` + khoá cache `e0303eda…`; `ST-1362` tài liệu nâng cấp/CHANGELOG/COMPATIBILITY/SPEC/README/docs/web 5 ngữ; `ST-1363` Pre-Freeze local PASS (gate/diff 80.8s/clippy/targets/WASI `390/390`+`30/30`+`404×2`/web-build `ec953d0f…`/soak `10/10` 858s/fuzz parser 300s+lex 60s/browser QA/staging self-test); `ST-1364` 3-OS native full **PASS** trên `9079e4735` (macOS `gate-macos-full3.log` `a15611df…`; Windows `gate-windows-full2.log` `0b1172e7…`; Linux local) sau `ST-1367`/`VD-1003` (flake timeout macOS) và `ST-1368`/`VD-1004` (tương thích Windows); `ST-1365` 4 host + VSIX `cc1ecfd7…` + ký Ed25519 14 asset (`SHA256SUMS` `04a527cf…`, `channel-stable.json` `3a4ca5f2…`, `.sig` `2941d4af…`, `sha256sum -c` 13/13); `ST-1366` tag annotated `v0.12.0` (object `a6e361d5…` → `9079e4735`), push `main`+tag, GitHub Release `Latest` 14 asset, tải lại verify 13/13 + E2E cài live PASS, deploy web `build-20261219110823` + live check PASS (`VD-1005`).
3. **Bất biến giữ nguyên**: `API-STD 461/29`, `API-CODES 59`, `VBC1 2`, `vis.lock` v4, `Value 32B`, 0 `unsafe`, 0 dep mới, không `vis migrate`; không đụng tag `v0.1.0..v0.11.0`.
4. **Ghi chú phát hành**: `v0.12.0` đã phát hành xong, không retag; nếu sau này phát hiện lỗi nghiêm trọng thì phát hành bản vá `0.12.x` mới theo quy trình, không sửa tag đã công bố. **Chưa chạy soak 24h/fuzz 8h** — không tuyên bố hoàn tất bộ cổng đóng băng đầy đủ.

## 3. `v0.13.0` — kế hoạch `ref[T]`/`weak[T]` sau ADR (`VD-1001`)

- **Mục tiêu**: giải quyết khoảng trống ngôn ngữ lớn nhất còn lại của dòng `0.x` — tham chiếu chia sẻ `ref[T]` và yếu `weak[T]` — theo nguyên tắc **ADR trước, triển khai sau**; chưa code sản phẩm trước khi `ADR-034` được chốt.
- **4 sóng** ([`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md)):
  - `0.13-0`: `ADR-034` (`docs/adr/ADR-034-ref-weak-va-o-nho.md`) so sánh A (ô nhớ + borrow động, khuyến nghị nghiên cứu)/B (kiểm soát tĩnh)/C (giữ identity), chốt `Value 32B`/VBC1/ABI, vòng đời/chu trình, `Send`/worker/WASM, cú pháp/desugaring; cập nhật SPEC/COMPATIBILITY/docs 5 ngữ sau khi ADR `ACCEPTED`; chưa đổi code sản phẩm.
  - `0.13-1`: lõi runtime/kiểu `ref[T]`/`weak[T]` (`Value`/heap ô nhớ, `Ty::Ref`/`Ty::Weak`, lower/tyck, đọc/ghi/nâng cấp yếu, `Show`/`eq`/`clone`/pattern/match, parity interp/VM, test `vis-diff`, `Send`/worker/WASM).
  - `0.13-2`: LSP/REPL/fmt/docs/chẩn đoán 5 ngữ/benchmark + kiểm rò rỉ/chu trình bằng `weak`.
  - `0.13-3`: Pre-Freeze + phát hành `v0.13.0` khi đủ điều kiện (chỉ mở khi ADR `ACCEPTED` và toàn bộ test/rủi ro bộ nhớ xanh).
- **Điểm chờ Agent 0 (Q1–Q5)**: (Q1) mô hình A/B/C; (Q2) cú pháp/API `ref(x)`/`ref[T]`/`weak[T]` + `get`/`set`/`upgrade` hay toán tử, lỗi borrow `Result`/trap, có thêm `std.*` không (mặc định không, giữ `461/29`); (Q3) bố cục `Value` 32B hay mở rộng (kèm ADR/đo); (Q4) chu trình qua `ref` + phá bằng `weak`, hành vi khi đối tượng chết, tương tác `Send`/worker/WASM; (Q5) có mở `0.13-3` phát hành hay chỉ land thử nghiệm sau cờ.
- **Không làm trong `0.13.0`**: `datetime`/`instant` (giữ `std/time` epoch `int` ms UTC), `Future`/`Iterator` tổng quát, `select {}`, `ST-1288`, `1.0.0`, phá API `std.*` đã đóng băng khi chưa có VD/ADR, thêm dependency Cargo/`unsafe`.

## 4. Điều kiện mở `1.0.0` (để sau)

- Hoàn tất `0.13.0` (hoặc quyết định dừng có ghi VD) + ít nhất một chu kỳ dùng thử thực tế; chốt các quyết định còn mở (`datetime`/`instant`, `Future`/`Iterator`, `ST-1288`) bằng VD riêng; chạy đủ soak 24h/fuzz 8h + 3-OS native + WASI/clippy/`vis-diff` trên đúng commit phát hành.

## 5. Lịch sử

- Lộ trình dài `0.1–0.10`: [`archive/state/ROADMAP-2026-12-18.md`](archive/state/ROADMAP-2026-12-18.md); lịch sử trạng thái: [`archive/state/ACTIVE-2026-12-18.md`](archive/state/ACTIVE-2026-12-18.md), [`archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md), [`archive/INDEX.md`](archive/INDEX.md).
- Các bản đã phát hành gần đây: `v0.11.0` (2026-12-18, `VD-943`/`VD-948`/`VD-949`), `v0.10.0` (`VD-939`), `v0.9.0` (`VD-929`), `v0.8.0` (`VD-927`); xem `CHANGELOG.md` và `docs/COMPATIBILITY.md`.
