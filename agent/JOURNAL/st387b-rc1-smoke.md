# ST-387b — RC1 security/resilience smoke (VD-437 §2 / Sóng 76)

- **Khung**: Cao điểm 0-LLM `VD-287` — chạy tải nặng/thử nghiệm, không mở refactor tính năng.
- **Worktree / nhánh**: `/home/ps/viswt/st387b`, `plan/st387b`, nền `main` `e5294ccd` (1.0.0-rc1).
- **Thời gian**: 2026-11-30T01:15Z → 01:25Z (~10 phút; đúng yêu cầu ~15 phút, **không** chạy 8h).
- **Toolchain**: `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`.
- **Env**: `PATH=/home/ps/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`,
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st387b-tmp`.
- **Đĩa**: 16G lúc bắt đầu → 7,8G lúc kết thúc (vẫn > ngưỡng dừng 5G; trong khung cao điểm có
  job nền khác cùng consume đĩa — không dừng giữa chừng).

## 1. Bảng exit code + sha256 (log ngoài repo `/home/ps/vislogs/`)

| # | Lệnh | Exit code thật | Kết quả | Log | sha256 |
|---|---|---|---|---|---|
| 1 | `VBC_FUZZ_CA=200000 cargo test -p vis-bytecode --test st309_fuzz_verify -- --nocapture` | **0** | `ca=200000 decode_ok=24550 verify_ok=21762 vi_pham=0` — 0 panic decoder/verifier (`Span.file_id`, #99) | `st387b-st309-fuzz-verify.log` | `38a9d287433218d2acf46be557b323a6f3322ae26cdd9a0a1df219582553b75f` |
| 2 | `VBC_FUZZ_PHUT=5 cargo test -p vis-vm --test fuzz_mutate -- --nocapture` | **0** | `tong=636997 decode_tu_choi=391306 verify_tu_choi=17948 chay_duoc=227743 vi_pham=0 max_case_ms=53228 giay=316.2` — **0 vi phạm**, đúng ~5 phút, **không** chạy 8h | `st387b-fuzz-mutate.log` | `d75c726ff04c7a716c995a6f5021d37a18fe0b3df432f2cbd8c4312603b54951` |
| 3 | `VS3_W5_MEASURE=1 cargo test -p vis-conformance --test worker_leak_it -- --nocapture` | **0** | 2/2 pass; `muoi_vong` threads=3 fd=4 rss=9392kB; stress 5×10k (50k task) `secs=11.31 threads0=3→threads1=2 rss0=9400→rss1=12728kB` — không rò (ST-317b/379c) | `st387b-worker-leak-it.log` | `145430e56b03c6d78ea066788d4d4381517d3daea053f21f581b1a44731e57bc` |
| 4a | `cargo test -p vis-host-native --test security_it -- --nocapture` **(lần 1)** | **101** | **ĐỎ — 0 passed / 79 failed trong 0.02s.** Nguyên nhân: chưa build binary `vis` / `test-child` (`test/support/vis_test_support.rs:65`: `ST-310e: không thấy binary \`vis\`…`). **Không phải regression bảo mật.** | `st387b-security-it-attempt1.log` | `df3691b73be5c833617a4714c0fc21a98128a8b95fd28350ba1b45ad5459fca4` |
| 4b | `cargo build -p vis-cli --bins` rồi `cargo test -p vis-host-native --test security_it -- --nocapture` **(lần 2)** | **0** | **79 passed / 0 failed** — cap/--grant/sandbox/Landlock/cấm ghi ngoài/strict caps đều xanh | `st387b-security-it.log` | `c017db639b5b4aa190f9157126cb540c4d9574eafccfbc56263c36e24fd7676c` |
| 5 | `cargo test -p vis-host-linux --test landlock -- --nocapture` | **0** | 20/20 pass — kernel cưỡng chế ĐẦY ĐỦ (ABI=3), tiến trình con `exec /bin/cat` ngoài grant bị `EACCES` | `st387b-landlock.log` | `1fd004229d142ee2d618a6174fdb8fe46fe59f144b1350e4c9fea227fa34a743` |
| 6 | `./vis-dev gate --fast` | **0** | xem §2 | `st387b-gate-fast.log` | `67546f6836338d77edd901e541bb8fce7c162b2d8390f0ac4a25970a13faf606` |

> Mọi exit code ở bảng là **exit code thật** của tiến trình con, được ghi vào dòng cuối `# EXIT_CODE=<n>`
> của chính log tương ứng (không suy từ `test result`). Log/sidecar `.sha256` nằm ngoài repo, tuân R7;
> tệp journal này là tóm tắt `.md` nhỏ (< 15 KB), không chứa log thô.

## 2. Cổng `ps` (khớp baseline)

| Hạng mục | Kết quả | Bằng chứng trong `st387b-gate-fast.log` |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, exit 0 | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |
| L0 test | **3997/3997 passed, 4 skipped** | `Summary [60.981s] 3997 tests run: 3997 passed, 4 skipped` — đúng baseline **3997** |
| luật R1..R10 | **OK** | `--- luật R1..R10: OK` |
| check_report | **PASS 38/648** | `report-check: PASS (38 báo cáo, 648 hàng QUEUE phủ đủ)` |
| toolchain / DAG / release / fixture / doc / readme / build | đều OK | `toolchain: OK`, `DAG self-test: OK`, `release: OK`, `self-test case âm: OK`, `doc-examples: OK`, `readme-examples: OK`, `build: OK` |
| `git diff --check` | **exit 0** (sạch) | chạy lại sau khi ghi journal, vẫn exit 0 |

## 3. Kết luận

- Không phát hiện vi phạm bảo mật/độ bền: `fuzz_mutate` và `st309_fuzz_verify` đều **0 vi phạm**,
  worker pool không rò tài nguyên, sandbox/Landlock chặn thật ở mức kernel.
- Lần đỏ duy nhất (#4a) là **lỗi tiền điều kiện của harness** (thiếu binary), đã sửa bằng
  `cargo build -p vis-cli --bins` và chạy lại xanh (#4b) — ghi rõ ở đây để không "giả xanh".
- **Không** tự tag `rc1`, **không** đụng mã/ST-309 (chỉ chạy test có sẵn), **không** merge/push.
- Commit duy nhất trong worktree này: `[ST-387b] journal: RC1 security smoke`.
