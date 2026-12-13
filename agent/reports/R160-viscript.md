<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R160 — Báo cáo ViScript (Sóng E `ST-811..826`, chuẩn bị `v0.5.0`, tag/release PAUSED)

- **Round:** R160 (nối R159; `VD-846..849` đã có trong DECISIONS; các số `VD-850..859` đang chờ A0 ghi)
- **Mốc mã 3-OS:** Linux/Windows `cb4c6b62`, macOS `007cb5ab`; commit sau chỉ sửa docs/test
- **Ngày:** 2026-12-14
- **Phạm vi:** Sóng E — đóng 4 nợ SO-NO qua `ST-811..813`, cú pháp/công thái học `ST-814..823`,
  REPL v2 `ST-824`, chẩn đoán đa ngữ `MsgId` `ST-825`, LSP nâng cao `ST-826`; chuẩn bị
  `v0.5.0` (version/CHANGELOG/COMPATIBILITY) nhưng **không tạo tag**.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-STD = 419/27`;
  `API-CODES = 57`; 1 dependency ngoài (`regex-lite`); `R8 = 37/40`; `PHIEN_BAN` =
  `0.5.0+v050-2026-12-14-optresult-pipe-in-slice-ctor-enum-repl2-msgid-lspmatch`
  (ghim `c67a1bcc…`).

## 1. Việc đã xong

| Task | Commit | Nội dung | Bằng chứng |
|---|---|---|---|
| **ST-811** | `029a2b8f` | `list[float]` rỗng `.sum()` → `0.0` (remap `$sum_float`); K3 chỉ ghi ngược `push` ở câu lệnh độc lập | golden `sum_float`; `vis-diff` lech=0 |
| **ST-812** | `4b0a15c1` | `const X: T? = value` nâng đúng **một** lớp `Option` như `let` (tyck/interp/frame/codegen) | test types/bytecode; parity |
| **ST-813** | `225a0c98` | `vis-diff` sinh thêm nhóm generic, dyn dispatch, `Option`/`Result` | `vis-diff 100k` lech=0 |
| **ST-814** | `0ffdcbaf` | 9 phương thức lõi `Option[T]` + `RecvKind::Option`; LSP completion | `types_it` 229; lang_it |
| **ST-815** | `74a0c3ea`, `dcf55035`, `0f0a6527`, `be1f29ed` | Test/golden + LSP cho 11 phương thức lõi `Result[T, E]`; `unwrap_or_else` buộc closure trả cùng `T` + promotion/nới `dyn`; HOF kiểm **tham số** closure/hàm với phần tử (đóng lỗ hổng `and_then`/`map_err`, non-fn `filter`/`any`/`all`/`find`) | `types_it`; `lang_it` 750 |
| **ST-816** | `80574f0e` | sugar R5c cho `bytes`: `hex()/to_str()/slice()` hai engine | golden bytes; parity |
| **ST-817** | `7d4f3d84`, `01df8495`, `2464d9c0`, `807b1347` | pipe `|>` đa đối số + **một** `_`; `x |> f()` ≡ `f(x)`; pipe vào hàm 0 đối số báo `VS0401` tĩnh | `st783_pipe*`; docs sửa |
| **ST-818** | `ba93b4f2` | `with` lồng đường dẫn `a with b.c.d: 1` | golden `with`; parity |
| **ST-819** | `d5542b48`, `26468478` | format spec: căn/fill, `0`, `,`, `x/X/b/o` | golden format; fmt roundtrip |
| **ST-820** | `063c87fb` | nối dòng `.method()`/`?.method()` | golden; fmt |
| **ST-821** | `895141b6`, `e3fb52ae` | `in`/`not in` list/set/map/str/range; `ha_sugar` bỏ qua từ khoá `in` | `st821_toantu_in`; parity |
| **ST-822** | `4ca14113`, `129933e1`, `34c88d8a` | cắt lát `..b`/`a..`/`a..=b`; sexp in `_` cho vế thiếu; `..=` cận âm quá sâu → rỗng | `st822_slice` 11 ca + `cat_lat_incl_am_sau` |
| **ST-823** | `c9823f03` | `Config()` khi mọi trường có mặc định; unit variant theo kiểu đích | `types_it`; parity |
| **ST-824** | `5589731c`, `dcdc5d4e`, `6e74622e`, `69d45d01` | REPL v2: nhập đa dòng, tự in `=> v : T`, tách khai báo, `:env`, `:load` nguyên tử | `cli_it::repl_term`; docs giới hạn |
| **ST-825** | `8d43c79e`, `5739f371`, `5c31204e`, `d60ead78`, `87050aba`, `ebc7437e` | `Diagnostic.msg_id/args`; renderer vi/en/ja 7+5 mẫu; 20 điểm phát; `ctx_en` 15 ngữ cảnh; `--lang` trên `check`/`run` + `[diagnostics] lang`; JSON/TAP/LSP `msg_args` | `cli_it::st825_*` 5 ca; mặc định vi byte-identical |
| **ST-826** | `48911fce`, `b89e0942`, `c4baea72`, `830df923` | LSP quick-fix `VS0402` (**đã tắt ở `v0.5.0`** theo chốt A0 2026-12-14, CST dời `v0.5.1`/`v0.6.0`); inlay kiểu tham số lambda; goto xuyên gói không cần `rootUri` | `lsp_it` 196; `lsp_code_action` 17; `lsp_inlay_hint` 12 |

## 2. Bất biến & phạm vi

Không đổi `VBC1 VERSION = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, ABI plugin
hay schema JSON diagnostics. Bump phiên bản `0.4.0 → 0.5.0` là **chuẩn bị phát hành**: workspace
+ VS Code extension + `vis-host-wasm` (workspace riêng) + 2 lockfile; cache key đổi **có chủ ý**
(VD-129), cache 0.4.0 tự vô hiệu. `ST-825` chỉ **thêm** `msg_id/args`, không sửa câu `message`
tiếng Việt, nên mặc định `vi` byte-identical với toàn bộ golden/test cũ.

## 3. Cổng và kiểm chứng

Đo trên `ps` (Linux x86_64, toolchain 1.100.1):
- `./vis-dev gate --fast </dev/null`: **PASS** (sau `be1f29ed`, HEAD `cb4c6b62`: `gate-final-r160.log`; `gate-hof2.log` là lượt giữa; các commit `b5c81622`/`f0d97f95`/`5d6ef57d` chỉ sửa script/test cổng) (fmt + clippy `--workspace --all-targets -D warnings`
  + R1..R11 + state/docs/report/doc-examples + build + vi-du-smoke 256/256).
- `VIS_DIFF_N=100000 ./bin/vis-diff </dev/null`: **10 passed**, `lech=0` (100.000 ca;
  `/home/ps/vislogs/st826/vis-diff-final-r160.log`).
- `./bin/vis-parity-sem --with-conformance --jobs 8 </dev/null`: **1088 ca, lệch 0**
  (`/home/ps/vislogs/st826/parity-final-r160.log`).
- `target/debug/vis fmt --check --stat test vi-du`: **1150 tệp, 0 cần sửa**.
- `cargo test -p vis-host-linux`: **21/21** (Landlock trên kernel `ps`).
- `cargo test -p vis-lsp`: **35 lib + 196 `lsp_it`**; `cargo test -p vis-types`: **229**;
  `cargo test -p vis-diag`: **16**; `cli_it check`: **90** (`st826/cli-check.log`); `lang_it` **750**.
- `./bin/vis-targets --wasm`: ma trận check **core PASS=49/FAIL=0**, sqlite **PASS=47 +
  2 EXPECTED_RED/FAIL=0**; WASI runtime suite **30/30**, conformance **404×2 / 0 hỏng**,
  sem **385/390**; lệnh tổng **rc=1** vì 5 ca sem (`vis-targets-final-r160.log`). 5 ca đó là
  **artifact harness/oracle**,
  không phải hồi quy:
  3 fixture `.err` bị so raw rc/hash (wasm trả đúng `VS0412`/`VS0405`) và 2 fixture `Show`
  có oracle cũ (`{x: 1}`) trong khi wasm khớp byte `.out` hiện tại. Chi tiết:
  `ST-822b-*.md`, `wasi-triage-*.md`.
- Khối mã tài liệu: **303 khối ViScript trong 62 tệp — 302 xanh**, 1 khối thiếu context
  `thongke.vis` (`docs/xu-ly-du-an-mau.md:91`, đã có marker `# doc-smoke: skip`).
- `./bin/vis-state-check`, `./bin/vis-docs-check`, `./bin/vis-vscode-check`,
  `./bin/vis-release --dry-run`: **OK** (release script không tag/push).

## 4. Tài liệu & phát hành `v0.5.0`

- `Cargo.toml` workspace + 24 crate = `0.5.0`; `editors/vscode/package.json` = `0.5.0`;
  `vis-host-wasm` = `0.5.0`; `CHANGELOG` có mục `v0.5.0` gồm `ST-811..826`; `COMPATIBILITY`
  API-STD 419/27; README/CHEAT-SHEET/web guide đồng bộ 419/27; `docs/han-che-ngon-ngu.md`
  gỡ hạn chế đã xong (bound `T: Trait`, `self`, Option/Result, `in`, slice, pipe, REPL, LSP).
- **CHEAT-SHEET đủ 419/27**: bảng hàm khớp máy với `agent/API-STD.txt` (0 thiếu/0 thừa),
  sau khi bổ sung 19 tên còn thiếu (`051dfaaa`).
- **Tag/release vẫn PAUSED** (`VD-600`/`VD-640`/`VD-601`): chưa tạo `v0.5.0`, chưa push tag,
  chưa `gh release`; link tải/vsix trong README vẫn trỏ bản phát hành thật `v0.4.0`.
  `vis-release --dry-run` chỉ sinh `vis` + archive 3 triple + `channel-stable.json`; 13 asset
  `v0.4.0` (4 `vis`, 4 `visup`, `.vsix`, `install.sh/.ps1`, `channel-stable.json`, `SHA256SUMS`)
  vẫn phải đóng gói tay. Bốn `visup` phải build `--features net-sig` (mặc định HTTPS fail-closed);
  `SHA256SUMS` có **12 dòng** (không tự hash); sửa `date` trong channel mới (mặc định
  `1970-01-01` tại `bin/vis-release:575-580`) trước khi sinh hash.
- Pre-Freeze 3-OS: `ps` xanh. **macOS `mps` chạy được** qua Tailscale (`mps@mps`/`root@mps`):
  `vis-gate-macos --full` **PASS** (`gate-macos-full5.log` sinh trên `mps`, `rc=0`, sha256 `bc833c30…`) —
  `vis-dev check` + `gate --fast` + nextest **4875/4875** (3 skip) + doc-test + `vis-host-wasm`
  (17+12) + WASI suite. Ba lỗi môi trường đã vá: script doc bỏ qua `CARGO_TARGET_DIR`
  (`b5c81622`, `f0d97f95`), test `ulimit` abort trong dyld (`5d6ef57d`), thiếu target
  `wasm32-wasip1` (cài trên `mps`, không đổi mã).
- `psvn` (Windows): `--quick` **PASS**; `--full` lần đầu đỏ **7 ca portability** (tag tên tệp
  chứa `(`/`"`/`:`, `path.join` trả `\`, CSPRNG host thiếu) — đã vá test `9ecec64a`. Lượt
  `--full` tại `007cb5ab` còn đỏ `vis-targets` vì `psvn` thiếu `wasm32-unknown-unknown`
  (0 ca test cargo đỏ); đã cài `wasm32-unknown-unknown` + `wasm32-wasip1` trên `psvn` và
  chạy lại tại **`cb4c6b62`: PASS, `rc=0`** (`gate-windows-full3.log`) — clippy + workspace
  test 0 failed + `host_conformance` + `vis-targets` core 49/0, sqlite 48/1 EXPECTED_RED.
- **3-OS đủ bằng chứng**: Linux `gate-final-r160.log`/`vis-diff-final-r160.log`/
  `parity-final-r160.log`; macOS `gate-macos-full5.log` (mã `007cb5ab`, docs sau chỉ đổi chữ);
  Windows `gate-windows-full3.log` (`cb4c6b62`). Code từ `cb4c6b62` tới tip R160 chỉ đổi tài liệu
  (md/html/json), nên bằng chứng máy vẫn dùng được cho mã; mọi commit mã mới phải chạy lại cổng.
  `main` đang **ahead `origin` hơn 80 commit
  (chưa push)**. Tag/release vẫn PAUSED; đây là bằng chứng Pha Phát hành, không phải lỗi mã.

## 5. Ghi nợ & giới hạn đã biết

- **REPL `ST-824`**: đột biến phát sinh **bên trong** biểu thức/lệnh (`inc()`, `for` cộng dồn,
  `:load` phụ thuộc) mất qua lượt do REPL phát lại prefix; gán cấp tệp + `let`/`var`/`fn` vẫn
  giữ. Cần API state bền ở `vis-interp` (`ST-824b-*.md`), đã ghi `docs/cli.md` + QUEUE.
- **HOF soundness (`ST-815` `be1f29ed`)**: `map`/`and_then`/`map_err`/`filter`/`any`/`all`/`find`
  nay kiểm tham số closure/hàm với phần tử; `and_then`/`map_err` chú thích sai (với kiểu đã suy được) không còn trả
  payload sai kiểu, non-fn đỏ tĩnh `VS0412`. Còn hạn chế đã biết: `E`/elem `Unknown`
  (`Ok(1).map_err((e:int)=>e)` nguyên văn) vẫn xanh vì chưa suy được kiểu; generic `T` trần
  và `Unknown` lồng được carve (không kiểm lại lúc instantiation — nợ chung của tyck generic);
  `[1].map((x: float) => x)` bị chối (coerce không ép `int` biến → `float`, nhất quán lời gọi
  thường). Audit độc lập: `hof-review-muse.md`.
- **LSP quick-fix `VS0402` (ST-826)**: bản hiện tại dò chuỗi thuần nên có thể sinh mã hỏng với
  arm nhiều dòng, comment/guard chứa `:`, record pattern, thụt lề 2 dấu cách, hoặc `match`
  trong ngoặc; CRLF chỉ bị trộn EOL. **A0 chốt 2026-12-14: TẮT quick-fix dò chuỗi cho
  `v0.5.0`** (nhánh `plan/v050-pre-release`, test khoá `lsp_code_action_vs0402_khong_sinh_quickfix`);
  bản CST + `eol` buffer dời sang `v0.5.1`/`v0.6.0` (`lsp-quickfix-*.md`).
- **`visup update` (docs vs code)**: docs đã sửa còn **tên kênh** (`stable|beta|nightly`) và
  cảnh báo gọi trần/`update 0.4.0` ⇒ 404; code vẫn ghép `channel-<spec>.json` từ spec thô và
  bare update dùng `default_toolchain` dạng số version. Release hiện chỉ có `channel-stable.json`
  và 4 triple `visup`; installer có nhánh `beta/nightly`/2 triple chưa có asset. A0 cần chốt
  code có nhận version hay không trước khi phát hành (`visup-docs-*.md`).
- **Windows CSPRNG host**: `std.crypto.random_bytes` trap `VS0604` trên `psvn` (host Windows
  chưa có CSPRNG); test `stdlib` bỏ ca này trên Windows, cần A0 quyết định có triển khai host
  hay giữ là khoảng trống đã biết.
- **WASI sem harness**: 5 ca artifact nêu trên; hai audit độc lập chốt **chỉ 5 dòng TSV**
  `/home/ps/vislogs/sem-native-baseline.tsv:29,37,317,472,473` (rc/hash) và `ORACLE_SHA` mới
  `7f3960be…a738`; repo hiện vẫn ghim `482b35c2…` (TSV hiện tại) và **chưa áp** patch. Hash
  `.out`/`.err` đã đối chiếu `sha256sum`, không phải bug WASI (golden đổi
  ở ST-513f/808/513h). Không regenerate toàn bộ (41 ca thiếu sẽ đổi mẫu số 390→431). Oracle
  QA-owned — chờ QA/A0 duyệt rồi áp 5 dòng + cập nhật `bin/vis-wasm-sem:46`.`
- **`MsgId` phủ rộng**: 7 mã + 5 mẫu phủ ca chuẩn; biến thể emitter còn lại fallback tiếng Việt.
  Marker `[chưa dịch: vi]`, phạm vi phủ toàn bộ, và trap runtime `VS05xx` vẫn **chờ A0**.
- **`must_use`/`if let` warning**: chờ A0 cấp mã Warning mới + đồng bộ `SPEC.md §7.2` ↔
  `API-CODES.txt` (R10) trước khi triển khai.
- `docs/SPEC.md` còn `API-STD = 401` và câu “v0.4.0 hiện hành” — **A0 sở hữu**, Agent 2 không sửa.

- **Go/no-go độc lập (2026-12-14)**: **NO-GO** nếu A0 mở khoá hôm nay. Ba điều kiện tối thiểu:
  (1) A0 chốt mở khoá + `VD-850..859` + `SPEC.md` 401→419 + known-limitations một lượt;
  (2) tắt hoặc vá CST quick-fix `VS0402`, `gate --fast` PASS tại HEAD đóng băng và push toàn bộ commit ahead;
  (3) đủ 13 asset đã kiểm sống (`visup update stable`, install dry-run). Ước 1,5–3 ngày theo
  đường tắt tắt quick-fix (`gonogo-*.md`).

## 6. Việc A0 cần chốt

1. Mở khoá tag/release `v0.5.0` theo `VD-601` (điều kiện 3-OS/soak) hay giữ PAUSED thêm.
2. Chốt dạng fallback `MsgId` (`[chưa dịch: vi]` hay im lặng) và phạm vi phủ (7+5 mẫu hay toàn bộ).
3. Cấp mã Warning cho `must_use`/`if let` + đồng bộ SPEC/API-CODES.
4. Đồng bộ `docs/SPEC.md` API-STD 401 → 419/27 và tuyên bố phiên bản hiện hành (v0.4.0 vẫn
   là bản công khai, v0.5.0 "chuẩn bị"); §8.3 còn thiếu (fs.replace, str.escape_html, list.dedup/min_max, map.values_sorted,
   time.parse_with/weekday/add_days/parts, crypto.random_bytes/random_token/uuid_v4,
   http.serve/serve_once/resp/json, proc.pid/exit). `stream` là **8** phương thức (`map/filter/filter_map/take/skip/collect/count/first`; SPEC:444 đã
   có 7, thiếu mỗi `filter_map`, các chỗ "7 phương thức lõi" ở SPEC:914/1212/1236 đổi thành 8);
   `PHIEN_BAN` tại SPEC:1042 thay bằng `0.5.0+v050-2026-12-14-optresult-pipe-in-slice-ctor-enum-repl2-msgid-lspmatch`.
   Cùng đợt: sửa `docs/SPEC-lex.md:59-60` (fmt spec cũ ghi ngược ST-819) và bổ sung văn phạm
   SPEC còn thiếu (`in`/`not in` ở `cmp_op`, `with` đường dẫn chấm, ngữ pháp format spec, lát
   `xs[a..b]`).
5. Quyết định sửa harness/oracle WASI (mục 5) để `vis-targets --wasm` dùng được làm cổng xanh.
6. Ghi `VD-846..859` vào `agent/DECISIONS.md` (hiện tệp mới tới `VD-849`, trong khi QUEUE/CHANGELOG
   đã dẫn chiếu `VD-850..859`); sửa `DECISIONS-INDEX` header và 10 hàng mới; khi ghi
   `VD-859` phải ghi cả quyết định tắt quick-fix `VS0402` cho `v0.5.0` (CST dời
   `v0.5.1`/`v0.6.0`).
7. Quyết định CSPRNG host trên Windows (`std.crypto.random_bytes` đang trap `VS0604`): triển khai
   host hay giữ khoảng trống đã biết và skip test `crypto_random` trên `psvn`.
8. Duyệt preflight `BLOCKED-ENV` (exit 3) cho `vis-gate-macos`/`vis-gate-windows`/`vis-targets`/
   `vis-wasm-suite` để lỗi thiếu target/runtime không bị đọc thành hồi quy mã.
9. Chốt bump `infra/linguist/tree-sitter-viscript/package.json` (đang `0.1.0`) lên `0.5.0` hay giữ.
10. Khi mở khoá tag: đổi nhãn `0.4.0` → `0.5.0` ở các tệp: README, `web/index.html`
    (kể cả hero `:63`), VS Code README, getting-started, `cli.md`, COMPATIBILITY,
    CHEAT-SHEET, VISUP, `CHANGELOG.md:6`, `docs/README.md:8`, `web/guide/tra-cuu.html`
    (`:6,47,126`), `docs/go-loi-viscript.md` (`:7,119`), `han-che-ngon-ngu.md:226`,
    `thu-vien-chuan.md:18`, `VISUP.md:142` (“(PAUSED)”), brand SVG (`og-viscript`,
    `fb-viscript-1080x1350` — hiện ghi 419/27 không nhãn version, giữ nguyên nếu không
    đổi thông điệp), `agent/ACTIVE.md`/`STATE.md` (dòng PAUSED) — danh sách `file:line` đầy đủ ở
    `version-switch-*.md` + `version-labels-final-*.md`; giữ nguyên mọi link
    `releases/latest/download` và lịch sử.
