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
/// Trần một dòng streaming (`fs.read_lines_stream`, `proc.spawn`) và `IoHostNative::read_line`.
pub const IO_LINE_MAX_BYTES: usize = 8 * 1024 * 1024;

/// Trần số tệp trong một gói `.visb`.
pub const BUNDLE_MAX_FILES: usize = 8192;
/// Trần kích thước một tệp trong gói `.visb` (32 MiB).
pub const BUNDLE_MAX_FILE_BYTES: usize = 32 * 1024 * 1024;
/// Trần tổng kích thước giải nén gói `.visb` (128 MiB).
pub const BUNDLE_MAX_TOTAL_BYTES: usize = 128 * 1024 * 1024;
/// Trần độ dài đường dẫn tương đối trong gói `.visb`.
pub const BUNDLE_MAX_REL_BYTES: usize = 1024;

/// Trần buffer chờ đa dòng của REPL (1 MiB).
pub const REPL_MAX_PENDING_BYTES: usize = 1024 * 1024;
/// Trần kích thước tệp `:load` của REPL (16 MiB).
pub const REPL_MAX_LOAD_BYTES: usize = 16 * 1024 * 1024;

/// Sàn trần đầu ra các hàm regex tích luỹ kết quả (16 MiB).
pub const REGEX_OUTPUT_FLOOR_BYTES: usize = 16 * 1024 * 1024;
/// Trần `rand.bytes(n)` (1 MiB).
pub const RAND_MAX_BYTES: i64 = 1 << 20;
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
        assert_eq!(SLEEP_MAX_MS, 86_400_000);
    }
}
