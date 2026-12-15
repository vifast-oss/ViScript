<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R180: `ST-880c` — `visup` v2 thuần `$VIS_HOME`, `visup-channel2`, đóng gói phát hành & tài liệu 5 ngữ

- **Round:** R180 (nối R179)
- **HEAD nghiệm thu:** mã `[ST-880c]` `c5f94b95` (docs `[ST-00]` chốt `VD-908`/`R180` kế sau)
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-880c` **DONE**; `VD-908`; `API-STD = 457/29`, `API-CODES = 59`; **Pha 5 (`ST-878..880c`) hoàn tất**; `ST-881..882` giữ **BLOCKED** chờ chủ dự án duyệt mở Pha Phát hành `v0.7.0` (không tự tag/Release hoặc bump `0.7.0`); `v0.6.0` Latest giữ nguyên (không retag)

## 1. Tóm tắt `ST-880c`

| Hạng mục | Trạng thái | Kết quả chính |
|---|---|---|
| Gốc `$VIS_HOME` duy nhất | DONE | `home.rs` bỏ `VISUP_HOME`/`~/.visup`, mặc định `~/.vis` (`%USERPROFILE%\.vis` trên Windows); mọi lệnh `visup` và shim dùng chung `$VIS_HOME`. |
| Phân giải toolchain | DONE | Giữ 5 bậc: `+spec` > `VIS_TOOLCHAIN` > `override` > **`vis.toml [toolchain].vis`** (parent-walk tối đa 8 bậc, dừng tại `.git`/`$HOME`/gốc/symlink) > `default_toolchain`; bỏ `vis-toolchain.toml`/`.vis-version` (enum `NguonChon::VisToml`). |
| `settings.toml` v2 | DONE | Thêm `auto_install` và `default_registry` (đọc/ghi/round-trip); `[overrides]` giữ nguyên. |
| `auto_install` proxy | DONE | Khi toolchain chọn bởi `vis.toml` chưa cài và `auto_install = true` hoặc `VIS_AUTO_INSTALL=1`, proxy tự tải qua `cai_online` rồi nạp lại phân giải (hỗ trợ cả spec kênh `stable` sau khi ghi `channels/<kênh>`); mặc định tắt, báo lỗi gợi ý `visup install <spec>`. |
| Lệnh `visup` v2 | DONE | **`visup install <ver|channel>`** tải online từ `visup-channel2` (alias `visup toolchain install`; vẫn `--from-dir`/`--from-archive`, `--dist-server`, `--key`, `--force`); **`visup check [<spec>]`**; **`visup doctor [--json]`**; **`visup update`** idempotent (không còn 404 khi default là số phiên bản; in "đã là bản mới nhất"); **`visup self update`** 1 lệnh mặc định từ `channel-stable.json` (nhận `--dist-server`, kiểm size/sha256/Ed25519 khi có khoá); **`visup --version`** in `(+net-sig)` khi bật feature. |
| Kênh `visup-channel2` | DONE | `net.rs` parse/validate `format:"visup-channel2"`, `version` cấp 1, `targets[triple] = { vis:{url,archive,sha256,size}, visup:{url,file,sha256,size} }`; kênh v1 bị từ chối rõ. `tai_manifest`/`cai_online` dùng chung cho `install`, `check`, `self update`, `auto_install`. |
| `bin/vis-release --with-visup` | DONE | Build thêm `cargo build --release -p vis-up --features net-sig --bin visup`, stage `visup(.exe)` + `SHA256SUMS`, archive kèm `bin/visup`, xuất `visup-<ver>-<triple>` cạnh archive và ghi target kênh v2 (`vis`+`visup`); `--channel` yêu cầu `--with-visup`. |
| `bin/vis-release-assets` | DONE | Kiểm tra per-host channel2 (`vis`+`visup` khớp sha/size/file/url), archive nội bộ có `bin/visup`, gộp 4 host + VSIX thành channel2; thêm **`--self-test`** sinh stage giả 4 host + `.vsix` rồi lắp thử 13 asset ngoài repo. |
| `install.sh` / `install.ps1` | DONE | Thuần `$VIS_HOME`/`.vis`, chọn profile theo `$SHELL` (`~/.zshrc`, `~/.bashrc`/`~/.profile`, fish) và in lệnh nạp `PATH`; gọi thẳng `visup install` (không còn `update` + `default` hai bước); `install.ps1` thay `visup.exe` an toàn qua `.old` (khôi phục khi lỗi). |
| VS Code | DONE | `resolveVisCommand`: `configuredPath` → `$VIS_HOME/bin/vis(.exe)` → `~/.vis/bin/vis(.exe)` → `PATH`; `bin/vis-vscode-check` smoke cả 3 nhánh; cập nhật `editors/vscode/README.md`. |
| Tài liệu 5 ngữ | DONE | Viết lại `docs/SPEC.md` §8.2/§9 (gói v2, lock v4, 4 nguồn, CLI cấp 1, `visup` v2, gỡ `--vm`), `docs/VISUP.md`, `README.{md,en,ja,zh,ko}.md`, web `index.html` 5 ngữ (thuần `$VIS_HOME`, `visup doctor`, profile theo `$SHELL`); `web/server/static/worker.js` bỏ `--vm`; cập nhật `docs/cli.md` + bản dịch, `docs/getting-started.md`; giữ nguyên lịch sử `docs/phat-hanh-v0.5.0.md` và ADR. |

## 2. Cổng & bằng chứng

- `./vis-dev gate --fast`: **PASS** (`/tmp/opencode/gate_880c_2.log`), gồm `vis-dev check` (fmt, clippy, luật R1..R4, self-test, build, doc-examples, readme-examples 55/55, web-sync 5 ngữ), L0 test và web-lessons 145/145.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`/tmp/opencode/clippy_ws_880c.log`); `cargo fmt --all -- --check`: **PASS**.
- `cargo test -p vis-up`: **48 ca PASS**; `cargo test -p vis-up --features net-sig`: **50 ca PASS** — gồm module mới `st880c_visup_v2` (install version+channel từ channel2, `check`, `update` idempotent, `self update` channel2, `doctor` text/JSON, `auto_install` theo `vis.toml` version & kênh) và các ca `net_update`/`proxy_resolve` chuyển sang channel2 + `vis.toml`.
- `test/visup/install_test.sh`: **PASS** (mock HTTP channel2 + archive thật, doctor, `VIS_HOME`, không còn `VISUP_HOME/.visup`, `.old`); `test/release/run.sh`: **PASS** (dry-run `--with-visup`, `--channel` thiếu `--with-visup` bị từ chối, pack tái lập sha256, schema channel2, `bin/visup` trong archive).
- `./bin/vis-release-assets --self-test`: **PASS** (`visup-channel2, 4 host, 13 asset`); `./bin/vis-vscode-check`: **PASS**; `./bin/vis-targets --wasm`: **PASS** (sem 390/390, suite 30, conformance 404×2); `./bin/vis-docs-check`: **OK** (971 liên kết / 165 tệp); `./bin/vis-state-check`: **OK**; `gen_decisions_index.py --check`: **OK (897 mục)**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=83.1 toc_do=1203/s seed=3523158054`; dải 2000 seed `20261115` `lech=0` (log `/tmp/opencode/visdiff_880c.log`).

## 3. Lỗi phát hiện & sửa trong sóng

- **Phân giải channel trong `auto_install`**: proxy giữ `ket_qua.vis_bin` cũ nên với `vis.toml vis = "stable"` sau khi cài vẫn tìm `toolchains/stable-<target>` (không tồn tại); sửa bằng nạp lại `resolve::giai_quyet` sau `cai_online` (đọc `channels/stable`), thêm test `auto_install_proxy_tu_vis_toml_channel`.
- **`visup install` idempotent chưa đặt default**: nhánh đã cài đúng version trả sớm mà không đặt `default_toolchain` khi còn trống; bổ sung set default.
- **`self update` thiếu `--dist-server`**: parser `cmd_self_update` bị chèn nhầm arm vào `cmd_update` (trùng arm gây unreachable); tách đúng hàm, thêm `--dist-server`, test `self_update_tu_channel2`.
- **`bin/vis-release --channel` không còn tạo channel1**: chuyển sang `visup-channel2` + `--with-visup`; cập nhật `test/release/run.sh` và `net_update::s4_lien_thong...` (bỏ `--channel` cho test chỉ cần archive).
- **Gate lần 1 gặp ca flaky** `http_server::tran_giao_thuc_va_server_van_song` (lỗi `left: 0, right: 501` khi tranh tài nguyên); chạy đơn lẻ PASS và gate lần 2 PASS toàn bộ — ca này không bị sóng này sửa và không thay đổi hành vi HTTP.
- **Tài liệu lệch legacy**: `docs/SPEC.md`, `docs/VISUP.md`, `docs/cli.md` (+ bản dịch), `editors/vscode/README.md` còn `VISUP_HOME`/`.visup`/`--vm`/`vis pkg lock|install` — đã cập nhật đồng bộ; `web/worker.js` còn truyền `--vm` (giờ bị từ chối) — đã bỏ.

## 4. Số đo & bất biến

- Không mở tối ưu hiệu năng mới (`VD-892` tạm hoãn). `ST-880c` chỉ chạm `vis-up`, script đóng gói/installer/docs/web nên không đổi compiler/runtime/VM; chạy lại `vis-diff 100k` xác nhận parity `lech=0` (83,1 s, seed `3523158054`).
- Bất biến: **0 `unsafe`**, **0 dependency Cargo mới**, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `FastOp ≤ 32 B`, `API-STD = 457/29`, `API-CODES = 59`, **R8 = 37/40**, R1-mềm **0 mục**, max `src/` **995** dòng (`crates/vis-types/src/tyck/expr/goi.rs`), `QUEUE = 1420`.

## 5. Test / tài liệu đã thêm hoặc viết lại

- Mã: `crates/vis-up/src/{home.rs,resolve.rs,settings.rs,net.rs,cli.rs,proxy.rs,self_cmd.rs,components.rs,store.rs}`, `crates/vis-up/tests/visup_it/st880c_visup_v2.rs` (mới), cập nhật `net_update.rs`/`proxy_resolve.rs`/`store_cli.rs`/`visup_it.rs`.
- Đóng gói/installer: `bin/vis-release`, `bin/vis-release-assets` (`--self-test`), `bin/vis-vscode-check`, `install.sh`, `install.ps1`, `editors/vscode/extension.js`, `editors/vscode/README.md`, `test/release/run.sh`, `test/visup/install_test.sh`.
- Tài liệu: `docs/SPEC.md`, `docs/VISUP.md`, `docs/cli.md` + `docs/{en,ja,zh,ko}/cli.md`, `docs/getting-started.md`, `README.{md,en,ja,zh,ko}.md`, `web/server/static/{index.html,en/index.html,ja/index.html,zh/index.html,ko/index.html,worker.js,examples-i18n.json}`.
- Sổ: `agent/DECISIONS.md` `VD-908`, `agent/DECISIONS-INDEX.md` (897 mục), `agent/reports/R180-viscript.{md,json,json.license}`, cập nhật `QUEUE/ACTIVE/STATE/ROADMAP/KE-HOACH`.

## 6. Chặn & bước kế

- **DỪNG trước `ST-881..882`**: cả hai giữ `BLOCKED` chờ chủ dự án duyệt mở Pha Phát hành **`v0.7.0`** (`VD-288`/`VD-902`/`VD-903`); **không tự tạo tag/Release**, không bump `0.7.0` (`Cargo.toml`/VSIX vẫn `0.6.0`), không đẩy web build mới.
- Xin duyệt: (1) mở `ST-881` bump `0.6.0→0.7.0` + `PHIEN_BAN` + `COMPATIBILITY/CHANGELOG` + Pre-Freeze 3-OS (`ps`/`mps`/`psvn`) + soak 24h + fuzz 8h + WASI parity; (2) sau khi `ST-881` xanh, mở `ST-882` đóng gói 3-OS (`bin/vis-release --with-visup`, `vis-vscode-pack`, `vis-release-assets`) + smoke 3 máy + `vis-web-build` + chốt tag/Release `v0.7.0`.
