// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1192 (VD-927 0.8-B/#5)** — bảng trần tài nguyên tập trung một chỗ.
//!
//! Mỗi miền giữ tên riêng (không gộp theo giá trị trùng) để có thể chỉnh độc lập; các module
//! dùng `use`/`pub use ... as <tên cũ>` giữ nguyên đường dẫn công khai. Đổi giá trị tại đây
//! áp dụng cho mọi tiêu thụ, nhớ rà các chuỗi thông điệp hard-code nhắc số cũ.

/// Trần kích thước chuỗi (byte) và bytes cho các phép ghép/thay/lặp (`stdlib/helper`).
pub const STR_MAX_BYTES: usize = 10_000_000;
/// Trần kích thước `bytes` cho phép ghép/lặp.
pub const BYTES_MAX_LEN: usize = 10_000_000;
/// Trần số phần tử danh sách cho phép ghép/lặp.
pub const LIST_MAX_ELEMS: usize = 10_000_000;

/// Trần độ sâu đệ quy decoder JSON.
pub const JSON_MAX_DEPTH: usize = 128;
/// Trần độ sâu đệ quy encoder JSON.
pub const JSON_MAX_ENCODE_DEPTH: usize = 512;

/// Trần lồng giá trị TOML (cùng bậc JSON).
pub const TOML_MAX_DEPTH: usize = 128;
/// Trần số đoạn đường khoá chấm TOML (`a.b.c…`).
pub const TOML_MAX_KEY_PATH: usize = 128;
/// Trần tổng số giá trị/node TOML (chặn khuếch đại RAM từ vis.lock/vis.toml 16 MiB).
pub const TOML_MAX_NODES: usize = 1_000_000;

/// Trần số khung gọi lồng của VM.
pub const VM_MAX_FRAMES: usize = 2_000;
/// Trần số bộ lặp `for` lồng nhau đồng thời trên ngăn xếp VM.
pub const VM_MAX_ITER_DEPTH: usize = 1_024;
/// Trần lồng `await`/task.
pub const TASK_MAX_NEST: usize = 256;

/// Trần đầu ra mỗi chiều stdout/stderr của một tiến trình ngoài (8 MiB).
pub const PROC_OUT_MAX_BYTES: usize = 8 * 1024 * 1024;
/// Trần đọc tệp qua `fs.read`/`read_bytes`/`read_lines`/`read_raw` (16 MiB).
pub const FS_READ_MAX_BYTES: usize = 16 * 1024 * 1024;
/// Trần stdin mỗi stage tiến trình ngoài (8 MiB).
pub const PROC_STDIN_MAX_BYTES: usize = 8 * 1024 * 1024;
/// **ST-1243** — tag lỗi ổn định cho `proc.spawn_with` (dữ liệu `Err` / trap giữa luồng).
pub const PROC_SPAWN_BAD_ARG_TAG: &str = "[proc.spawn.bad-arg]";
pub const PROC_SPAWN_TIMEOUT_TAG: &str = "[proc.spawn.timeout]";
pub const PROC_SPAWN_IDLE_TIMEOUT_TAG: &str = "[proc.spawn.idle-timeout]";
pub const PROC_SPAWN_OUTPUT_LIMIT_TAG: &str = "[proc.spawn.output-limit]";
/// Trần một dòng streaming (`fs.read_lines_stream`, `proc.spawn`) và `IoHostNative::read_line`.
pub const IO_LINE_MAX_BYTES: usize = 8 * 1024 * 1024;

/// Trần HTTP body/response (8 MiB, client và server dùng chung).
pub const HTTP_MAX_BODY_BYTES: usize = 8 * 1024 * 1024;
/// Trần tổng header HTTP (64 KiB).
pub const HTTP_MAX_HEADER_BYTES: usize = 64 * 1024;
/// Trần số header HTTP trong một yêu cầu/đáp.
pub const HTTP_MAX_HEADERS: usize = 100;
/// Trần số yêu cầu trên một kết nối keep-alive.
pub const HTTP_MAX_REQ_CONN: usize = 1000;
/// Trần số kết nối HTTP mở đồng thời (event loop một luồng).
pub const HTTP_MAX_CONN: usize = 64;
/// Trần trailer chunked HTTP (64 KiB).
pub const HTTP_MAX_TRAILER_BYTES: usize = 64 * 1024;
/// Trần dòng kích thước chunk HTTP.
pub const HTTP_MAX_CHUNK_LINE_BYTES: usize = 8192;
/// Trần số đáp tạm 1xx trước đáp cuối.
pub const HTTP_MAX_1XX: u8 = 8;
/// Hạn tuyệt đối cho pha đọc header/yêu cầu HTTP (giây).
pub const HTTP_HEADER_TIMEOUT_SECS: u64 = 5;
/// Hạn tuyệt đối cho pha đọc thân HTTP (giây).
pub const HTTP_BODY_TIMEOUT_SECS: u64 = 5;
/// Hạn tuyệt đối cho pha ghi đáp HTTP (giây).
pub const HTTP_WRITE_TIMEOUT_SECS: u64 = 30;
/// Hạn chờ byte đầu của yêu cầu kế tiếp trên keep-alive HTTP (giây).
pub const HTTP_IDLE_TIMEOUT_SECS: u64 = 20;

/// Trần kích thước artifact cache bytecode một tệp (64 MiB).
pub const CACHE_MAX_BYTES: u64 = 64 * 1024 * 1024;
/// Trần kích thước tệp lịch sử ViShell (16 MiB).
pub const HISTORY_MAX_BYTES: u64 = 16 * 1024 * 1024;
/// Trần kích thước một tệp nguồn LSP đọc từ đĩa (16 MiB).
pub const LSP_MAX_TEP_BYTES: u64 = 16 * 1024 * 1024;

/// Trần số tệp trong một gói `.visb`.
pub const BUNDLE_MAX_FILES: usize = 8192;
/// Trần kích thước một tệp trong gói `.visb` (32 MiB).
pub const BUNDLE_MAX_FILE_BYTES: usize = 32 * 1024 * 1024;
/// Trần tổng kích thước giải nén gói `.visb` (128 MiB).
pub const BUNDLE_MAX_TOTAL_BYTES: usize = 128 * 1024 * 1024;
/// Trần độ dài đường dẫn tương đối trong gói `.visb`.
pub const BUNDLE_MAX_REL_BYTES: usize = 1024;
/// Trần đọc container `.visb` (tổng nội dung + header/khoảng dư an toàn).
pub const BUNDLE_MAX_GOI_BYTES: u64 = (BUNDLE_MAX_TOTAL_BYTES + 16 * 1024 * 1024) as u64;
/// Trần đọc `vis.toml`/`vis.lock` khi đóng gói (16 MiB).
pub const BUNDLE_MAX_MANIFEST_BYTES: usize = 16 * 1024 * 1024;
/// Trần đọc stdin cho `vis fmt/check/run --stdin` (16 MiB).
pub const CLI_STDIN_MAX_BYTES: usize = 16 * 1024 * 1024;

/// Trần buffer chờ đa dòng của REPL (1 MiB).
pub const REPL_MAX_PENDING_BYTES: usize = 1024 * 1024;
/// Trần kích thước tệp `:load` của REPL (16 MiB).
pub const REPL_MAX_LOAD_BYTES: usize = 16 * 1024 * 1024;

/// Sàn trần đầu ra các hàm regex tích luỹ kết quả (16 MiB).
pub const REGEX_OUTPUT_FLOOR_BYTES: usize = 16 * 1024 * 1024;
/// Trần `rand.bytes(n)` (1 MiB).
pub const RAND_MAX_BYTES: i64 = 1 << 20;
/// **ST-1373 (VD-1007/ADR-039)** — trần đầu ra giải nén `std/compress` (64 MiB) chống zip-bomb.
pub const COMPRESS_MAX_OUTPUT_BYTES: usize = 64 * 1024 * 1024;
/// Trần `time.sleep_ms` (24 giờ).
pub const SLEEP_MAX_MS: i64 = 86_400_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1192_gia_tri_tran_trung_tam_on_dinh() {
        assert_eq!(STR_MAX_BYTES, 10_000_000);
        assert_eq!(BYTES_MAX_LEN, 10_000_000);
        assert_eq!(LIST_MAX_ELEMS, 10_000_000);
        assert_eq!(JSON_MAX_DEPTH, 128);
        assert_eq!(JSON_MAX_ENCODE_DEPTH, 512);
        assert_eq!(TOML_MAX_DEPTH, 128);
        assert_eq!(TOML_MAX_KEY_PATH, 128);
        assert_eq!(TOML_MAX_NODES, 1_000_000);
        assert_eq!(VM_MAX_FRAMES, 2_000);
        assert_eq!(VM_MAX_ITER_DEPTH, 1_024);
        assert_eq!(TASK_MAX_NEST, 256);
        assert_eq!(PROC_OUT_MAX_BYTES, 8 * 1024 * 1024);
        assert_eq!(FS_READ_MAX_BYTES, 16 * 1024 * 1024);
        assert_eq!(PROC_STDIN_MAX_BYTES, 8 * 1024 * 1024);
        assert_eq!(IO_LINE_MAX_BYTES, 8 * 1024 * 1024);
        assert_eq!(BUNDLE_MAX_FILES, 8192);
        assert_eq!(BUNDLE_MAX_FILE_BYTES, 32 * 1024 * 1024);
        assert_eq!(BUNDLE_MAX_TOTAL_BYTES, 128 * 1024 * 1024);
        assert_eq!(BUNDLE_MAX_REL_BYTES, 1024);
        assert_eq!(REPL_MAX_PENDING_BYTES, 1024 * 1024);
        assert_eq!(REPL_MAX_LOAD_BYTES, 16 * 1024 * 1024);
        assert_eq!(REGEX_OUTPUT_FLOOR_BYTES, 16 * 1024 * 1024);
        assert_eq!(RAND_MAX_BYTES, 1 << 20);
        assert_eq!(COMPRESS_MAX_OUTPUT_BYTES, 64 * 1024 * 1024);
        assert_eq!(SLEEP_MAX_MS, 86_400_000);
        assert_eq!(HTTP_MAX_BODY_BYTES, 8 * 1024 * 1024);
        assert_eq!(HTTP_MAX_HEADER_BYTES, 64 * 1024);
        assert_eq!(HTTP_MAX_HEADERS, 100);
        assert_eq!(HTTP_MAX_REQ_CONN, 1000);
        assert_eq!(HTTP_MAX_CONN, 64);
        assert_eq!(HTTP_MAX_TRAILER_BYTES, 64 * 1024);
        assert_eq!(HTTP_MAX_CHUNK_LINE_BYTES, 8192);
        assert_eq!(HTTP_MAX_1XX, 8);
        assert_eq!(HTTP_HEADER_TIMEOUT_SECS, 5);
        assert_eq!(HTTP_BODY_TIMEOUT_SECS, 5);
        assert_eq!(HTTP_WRITE_TIMEOUT_SECS, 30);
        assert_eq!(HTTP_IDLE_TIMEOUT_SECS, 20);
        assert_eq!(CACHE_MAX_BYTES, 64 * 1024 * 1024);
        assert_eq!(HISTORY_MAX_BYTES, 16 * 1024 * 1024);
        assert_eq!(LSP_MAX_TEP_BYTES, 16 * 1024 * 1024);
        assert_eq!(BUNDLE_MAX_GOI_BYTES, 144 * 1024 * 1024);
        assert_eq!(BUNDLE_MAX_MANIFEST_BYTES, 16 * 1024 * 1024);
        assert_eq!(CLI_STDIN_MAX_BYTES, 16 * 1024 * 1024);
    }
}
