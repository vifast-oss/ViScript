<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-333b — repro-first `#18`: `Chan` không truyền qua biên host — **đúng thiết kế, không tái lập lỗi**

- **Nhánh** `plan/st333b`, worktree `/home/ps/viswt/st333b`, HEAD `c5d9fa84` (điểm rẽ;
  task giao tại nền `main` `e1b05e03` = `[ST-00] QUEUE: them 4 hang ST-333a..d (VD-327)`;
  hiện `main` `43347af2` sau ST-333d). **Không** đụng repo chính, **không** merge/push,
  **không** sửa `agent/SO-NO.md` (VD-279), **không** đổi dòng mã sản phẩm nào.
- **Lane**: journal + repro. 0 tệp `.rs` mới trong repo, R8 giữ nguyên. Ca repro nằm **ngoài repo**
  tại `/home/ps/vislogs/st333b-repro/`.
- **Môi trường**: toolchain **1.100.0** (`/home/ps/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/bin`,
  `cargo 1.100.0 (3acc79c0c)` / `rustc 1.100.0 (0ef1bc386)`), `CARGO_BUILD_JOBS=2`,
  `TMPDIR=/home/ps/vislogs/st333b-tmp` (đĩa, riêng — tránh race với tiến trình khác dùng
  `/home/ps/vislogs/tmp`). Đĩa đầu **23 G**, cuối **15 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** bằng `cargo build --bin vis -p vis-cli`, `BUILD_EXIT=0`
  (`st333b-build.log`, sha256 `2617e666ecf7ca810eb523b05e59fd9bf4bc323511e08211a6ba572a5fab8dc2`).
  Binary lúc repro: sha256 `0514e19d44c8aaa2278c52ef14d4558c72260a70ef81f37a926a0c96a424eb70`.
  Sau `gate --fast` binary build lại thành `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`;
  repro lặp lại với binary cuối cho kết quả y hệt (§3).

## 1. Phương pháp repro (ghi rõ vì ngôn ngữ không có cú pháp gọi plugin trực tiếp)

Biên host của ViScript là **plugin ABI**: `vis_plugin_host::convert::tu_value`
(`Value` → `PluginValue`), dùng chung cho registry tĩnh lẫn loader WASI. Không có cú pháp
`use plugin`/gọi hàm plugin từ tệp `.vis`; `vis plugin run` chỉ nhận giá trị dạng
`unit|int:|float:|bool:|bytes:|str:` (`crates/vis-cli/src/cli/plugin.rs:51-82`) — **không có**
dạng `chan`, nên bản thân CLI đã đóng biên. Vì vậy dùng hai đường:

1. **Trực tiếp biên ABI** (quyết định): crate ngoài repo dựng `Value::Chan` thật (cùng biến thể
   `vis-runtime` tạo ra), gọi `tu_value(...)`. Đây đúng là hàm chuyển đổi mà mọi đường plugin đi qua.
2. **Script `.vis` qua CLI**: tạo/gửi/nhận/in Chan, chạy `vis check` + `vis run` +
   `vis run --vm --no-cache` để chứng minh Chan là giá trị **VM nội bộ**, hai engine byte-bằng.

## 2. Kết quả repro

| Ca | Nguồn | Kết quả |
|---|---|---|
| A `tu_value(chan)` | `Value::Chan(Rc<RefCell<Chan{id:1,cap:1,…}>))` → `tu_value` | **BỊ CHẶN**: `VS0501: plugin cần \`giá trị thuần\` nhưng nhận \`<kênh>\``; `show(chan) = <kênh>` |
| B `tu_value(list[1, chan])` | kênh **lồng** trong `list` | **BỊ CHẶN**: cùng `VS0501` — `tu_value` đệ quy nên không có đường vòng qua biên |
| C đối chứng `tu_value(Value::Int(7))` | giá trị thuần | qua biên bình thường `Int(7)` ⇒ đây là kiểm soát, không phải lỗi loader |
| D `st333b-chan.vis` (check) | `chan[int](1)`, `send(7)`, `nhan(c)`, `print(c)` | exit **0**, TAP `ok 1 - …`, stderr rỗng |
| D `st333b-chan.vis` (interp) | cùng tệp | exit **0**, stdout `Some(7)\n<kênh>\n`, stderr rỗng |
| D `st333b-chan.vis` (`--vm --no-cache`) | cùng tệp | exit **0**, stdout `Some(7)\n<kênh>\n` — **byte-bằng** interp |

Log đầy đủ stdout/stderr/exit + sha binary:
- `/home/ps/vislogs/st333b-repro-abi.log` — sha256 `3ba0d931151a66ecba560a52d8f5327e77bc4e7ad89368c7a96f248454d47a82`
  (`show = <kênh>`, A `VS0501`, B `VS0501`, C `Int(7)`, `EXIT=0`).
- `/home/ps/vislogs/st333b-repro-cli.log` — sha256 `769d7abed62ccd6cda59de51509d2388b7bf4912433f9a03ed5ece4cd4ac1a6b`
  (binary `0514e19d…`, check/run/VM exit 0/0/0, stdout `Some(7)` + `<kênh>`).
- `/home/ps/vislogs/st333b-repro-postgate.log` — sha256 `79e7503d2a1b9f71251a2ed267d3482732ffd48fc0a7e80d253c7c9e8abb8992`
  (binary `b669ebc9…`, y hệt).

**Kết luận repro**: đúng thiết kế. `Chan` không qua biên host là **hành vi được cưỡng chế**,
không phải lỗi: plugin guest `PluginValue` không có biến thể `Chan` (chỉ dữ liệu thuần),
host `tu_value` trả `VS0501` cho mọi giá trị không thuần (kể cả kênh lồng), và CLI không có cú
pháp truyền kênh. Trong VM, Chan chạy bình thường ở cả hai engine. Theo lệnh: **không tái lập lỗi
⇒ không sửa mã, không đổi API công khai**. Không có blast radius ⇒ **HOLD không cần thiết**,
không mở nợ mới.

## 3. Giải thích ngắn (đọc mã, không sửa)

- `crates/vis-plugin-abi/src/lib.rs`: `PluginValue` gồm `Unit/Bool/Int/Float/Str/Bytes/List/Map/
  Option/Result/Cap` — **không có `Chan`**; doc dòng 6: “hàm/task/kênh không qua biên”.
- `crates/vis-plugin-host/src/convert.rs` (`tu_value`): mọi nhánh đệ quy (`List`/`Map`/`Record`/
  `Option`/`Result`) đều gọi lại `tu_value`; nhánh cuối `other => Err(Error::type_mismatch(
  "giá trị thuần", &show(&other)))` chặn Chan. `crates/vis-core/src/value/show_eq.rs:84`:
  `Value::Chan(_) => "<kênh>"` ⇒ đúng thông điệp đã repro.
- `grep tu_value` toàn workspace: chỉ `convert.rs` (một nguồn) + test ⇒ không có đường plugin nào
  bypass phép chuyển đổi này. `crates/vis-cli/src/cli/plugin.rs:51-82`: `gia_tri` không nhận `chan`.

## 4. Cổng xác nhận (log `/home/ps/vislogs/st333b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2 | `2617e666…dc2` |
| Repro ABI + CLI (trước gate) | A/B `VS0501`, D check 0 / run 0 / VM 0 byte-bằng | `3ba0d931…7a82` / `769d7abe…6b` |
| `./vis-dev gate --fast` | **PASS exit 0** — clippy OK, luật R1..R10 OK, DAG/self-test OK, **L0 OK** (lần đầu fail do TMPDIR dùng chung bị race; chạy lại với TMPDIR riêng ⇒ PASS) | `30aeac28…c4` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0, `lech=0`** (`tong=100000`, `chay=94425`, `loi_tinh=5575`, seed `3523158054`) | `ea206802…ae8` |
| Repro lại sau gate | y hệt | `79e7503d…992` |

Sha đầy đủ:
- `st333b-gate-fast.log` — `30aeac287541fd88d4748b8c29aefc1aba679ea326dc76e69d98149e317354c4`
- `st333b-vis-diff-100k.log` — `ea2068029742032688c8aecc6a2fd20414e69bb8092e47beb2fd9e513d40aae8`

Clippy nằm trong `gate --fast` (`check`) và PASS — không chạy riêng. `vis-diff` chạy dù không đổi
mã sản phẩm vì repro chạm đường runtime/VM (theo tiền lệ ST-328c); `lech=0`. `git status` sạch
trước khi commit journal.

## 5. Đề xuất Agent 0

- Đóng nợ **`#18` dạng "đúng thiết kế"** trong `agent/SO-NO.md:105` (`| 18 | \`Chan\` không truyền
  qua biên host. | R11 §5 + R12 §5 | mở |`): căn cứ §2 — `PluginValue` không có biến thể Chan,
  `tu_value` chặn `VS0501` (kể cả kênh lồng), CLI plugin không có dạng truyền kênh; Chan là giá trị
  VM nội bộ, chạy interp≡VM byte-bằng. Builder **không** tự sửa sổ (VD-279).
- Không tuyên bố gì thêm về các nợ kênh khác (#15/#16/#19/#20/#71/#72): lát này chỉ phủ `#18`.
- Không merge/push, không tag phát hành. VD-289 tiếp diễn. Không nợ mới từ lát này.
