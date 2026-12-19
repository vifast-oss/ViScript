<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-041 — ViShell và chế độ lệnh VS1 an toàn

- **Trạng thái**: `ACCEPTED` (2026-12-19, `v0.13.0`, `VD-1006`/`VD-1007`).

## Quyết định

1. **Phạm vi VS1**: hoàn thiện phần thực dụng của `.vish`/shell: biến phiên `$x`, biến môi trường `$env.NAME`, `^cmd` gọi chương trình ngoài theo allowlist/cap[Proc], chạy nền `&` + job control cơ bản (`jobs`/`fg`/`bg`/`kill` theo host), pipeline exit code/redirection/heredoc theo mức ADR, `cmd` libs `std/shell`, REPL/shell dùng chung state.
2. **An toàn lệnh**: không nội suy chuỗi `$x` vào dòng lệnh shell; mọi lệnh ngoài truyền `argv` riêng; escaping/quoting chuẩn POSIX và `CreateProcess` Windows; từ chối CTL/NUL; cap[Proc] allowlist + che secret env.
3. **Giới hạn nền**: POSIX hỗ trợ job/PTY mức cơ bản; Windows process group theo host; WASI báo lỗi rõ cho phần không hỗ trợ. Phần chưa đạt (full interactive `fg`/`bg`/`SIGTSTP` hoặc Windows job control đầy đủ) ghi non-goal tường minh.
4. Không còn mã `VS0604`/`VS0605`/`VS0606` treo cho phần đã cam kết; mã cũ giữ cho phần non-goal/tính năng chưa hỗ trợ khác.

## Hệ quả & kiểm chứng

- Test argv/quoting/injection/POSIX/Windows, PTY nếu có, REPL state chung; tài liệu `docs/vi/cli.md`/`docs/vi/guide` 5 ngữ; `vis test` fixture shell.
