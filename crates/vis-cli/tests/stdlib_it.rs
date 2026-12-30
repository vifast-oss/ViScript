// SPDX-License-Identifier: MIT OR Apache-2.0
//! Test tích hợp `std.*`: mỗi miền một tệp trong `stdlib_it/`, gắn bằng `#[path]`.

use std::sync::atomic::{AtomicU32, Ordering};

/// **Sóng 127 (VD-524)** — thư mục tạm RAII: tự xoá cả khi test panic (trước đây mỗi
/// tệp tự `remove_dir_all` sau lệnh, panic giữa chừng để lại rác trên `/tmp` tmpfs).
pub(crate) struct TamDir(pub std::path::PathBuf);

impl TamDir {
    pub(crate) fn moi(tag: &str) -> Self {
        static DEM: AtomicU32 = AtomicU32::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("tạo thư mục tạm");
        Self(p)
    }
}

impl Drop for TamDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[path = "stdlib_it/args.rs"]
mod args;
#[path = "stdlib_it/bytes.rs"]
mod bytes;
#[path = "stdlib_it/crypto512.rs"]
mod crypto512;
#[path = "stdlib_it/csv.rs"]
mod csv;
#[path = "stdlib_it/csv_delim.rs"]
mod csv_delim;
#[path = "stdlib_it/duration.rs"]
mod duration;
#[path = "stdlib_it/env_io.rs"]
mod env_io;
#[path = "stdlib_it/env_utils.rs"]
mod env_utils;
#[path = "stdlib_it/fs_json.rs"]
mod fs_json;
#[path = "stdlib_it/hash.rs"]
mod hash;
#[path = "stdlib_it/ini.rs"]
mod ini;
#[path = "stdlib_it/json_helpers.rs"]
mod json_helpers;
#[path = "stdlib_it/json_patch.rs"]
mod json_patch;
#[path = "stdlib_it/list_analytics.rs"]
mod list_analytics;
#[path = "stdlib_it/st1373_text_compress.rs"]
mod st1373_text_compress;
#[path = "stdlib_it/st1380_shell.rs"]
mod st1380_shell;
#[path = "stdlib_it/st1382_blake3.rs"]
mod st1382_blake3;

#[path = "stdlib_it/goi_y_kieu.rs"]
mod goi_y_kieu;
#[path = "stdlib_it/list_filter_map.rs"]
mod list_filter_map;
#[path = "stdlib_it/list_flat_map.rs"]
mod list_flat_map;

#[path = "stdlib_it/list_reduce.rs"]
mod list_reduce;
#[path = "stdlib_it/list_sort_desc.rs"]
mod list_sort_desc;
#[path = "stdlib_it/log.rs"]
mod log;
#[path = "stdlib_it/map_entries.rs"]
mod map_entries;
#[path = "stdlib_it/map_filter.rs"]
mod map_filter;
#[path = "stdlib_it/map_insert.rs"]
mod map_insert;
#[path = "stdlib_it/map_invert.rs"]
mod map_invert;
#[path = "stdlib_it/math.rs"]
mod math;
#[path = "stdlib_it/math_int.rs"]
mod math_int;
#[path = "stdlib_it/proc.rs"]
mod proc;
#[path = "stdlib_it/proc_with.rs"]
mod proc_with;
#[path = "stdlib_it/rand.rs"]
mod rand;
#[path = "stdlib_it/regex.rs"]
mod regex;
#[path = "stdlib_it/regex_captures.rs"]
mod regex_captures;
#[path = "stdlib_it/semver.rs"]
mod semver;
#[path = "stdlib_it/sort_by_str.rs"]
mod sort_by_str;
#[path = "stdlib_it/stream_adapters.rs"]
mod stream_adapters;
#[path = "stdlib_it/stream_filter_map.rs"]
mod stream_filter_map;
#[path = "stdlib_it/sum_group_khoa.rs"]
mod sum_group_khoa;

#[path = "stdlib_it/str_chars.rs"]
mod str_chars;
#[path = "stdlib_it/str_parse_fixed.rs"]
mod str_parse_fixed;

#[path = "stdlib_it/fs_replace.rs"]
mod fs_replace;
#[path = "stdlib_it/st553_common.rs"]
mod st553_common;
#[path = "stdlib_it/st557_fs_remove.rs"]
mod st557_fs_remove;
#[path = "stdlib_it/st560_common.rs"]
mod st560_common;
#[path = "stdlib_it/st564_common.rs"]
mod st564_common;
#[path = "stdlib_it/st565_common.rs"]
mod st565_common;
#[path = "stdlib_it/st566_common.rs"]
mod st566_common;
#[path = "stdlib_it/st567_common.rs"]
mod st567_common;
#[path = "stdlib_it/st569_common.rs"]
mod st569_common;
#[path = "stdlib_it/st609_common.rs"]
mod st609_common;

#[path = "stdlib_it/st607_common.rs"]
mod st607_common;

#[path = "stdlib_it/st606_common.rs"]
mod st606_common;

#[path = "stdlib_it/st603_common.rs"]
mod st603_common;

#[path = "stdlib_it/st600_common.rs"]
mod st600_common;

#[path = "stdlib_it/st597_common.rs"]
mod st597_common;

#[path = "stdlib_it/st594_common.rs"]
mod st594_common;

#[path = "stdlib_it/st585_common.rs"]
mod st585_common;

#[path = "stdlib_it/st583_common.rs"]
mod st583_common;

#[path = "stdlib_it/st580_common.rs"]
mod st580_common;

#[path = "stdlib_it/st579_common.rs"]
mod st579_common;

#[path = "stdlib_it/st575_common.rs"]
mod st575_common;
#[path = "stdlib_it/stdlib.rs"]
mod stdlib;
#[path = "stdlib_it/time_io.rs"]
mod time_io;
#[path = "stdlib_it/toml.rs"]
mod toml;
#[path = "stdlib_it/url.rs"]
mod url;
#[path = "stdlib_it/url2.rs"]
mod url2;
#[path = "stdlib_it/vd270_ascii_preds.rs"]
mod vd270_ascii_preds;
#[path = "stdlib_it/vd270_binary_search.rs"]
mod vd270_binary_search;
#[path = "stdlib_it/vd270_char_at.rs"]
mod vd270_char_at;
#[path = "stdlib_it/vd270_chunks_exact.rs"]
mod vd270_chunks_exact;
#[path = "stdlib_it/vd270_flatten.rs"]
mod vd270_flatten;
#[path = "stdlib_it/vd270_indexof.rs"]
mod vd270_indexof;
#[path = "stdlib_it/vd270_is_blank.rs"]
mod vd270_is_blank;
#[path = "stdlib_it/vd270_list_contains.rs"]
mod vd270_list_contains;
#[path = "stdlib_it/vd270_list_mean.rs"]
mod vd270_list_mean;
#[path = "stdlib_it/vd270_list_median.rs"]
mod vd270_list_median;
#[path = "stdlib_it/vd270_list_sum_float.rs"]
mod vd270_list_sum_float;
#[path = "stdlib_it/vd270_list_sum_product.rs"]
mod vd270_list_sum_product;
#[path = "stdlib_it/vd270_map_contains_key.rs"]
mod vd270_map_contains_key;
#[path = "stdlib_it/vd270_minmax_float.rs"]
mod vd270_minmax_float;
#[path = "stdlib_it/vd270_parse_float.rs"]
mod vd270_parse_float;
#[path = "stdlib_it/vd270_parse_int.rs"]
mod vd270_parse_int;
#[path = "stdlib_it/vd270_replace_first.rs"]
mod vd270_replace_first;
#[path = "stdlib_it/vd270_replace_last.rs"]
mod vd270_replace_last;
#[path = "stdlib_it/vd270_replace_n.rs"]
mod vd270_replace_n;
#[path = "stdlib_it/vd270_rsplit.rs"]
mod vd270_rsplit;
#[path = "stdlib_it/vd270_rsplit_once.rs"]
mod vd270_rsplit_once;
#[path = "stdlib_it/vd270_split_inclusive.rs"]
mod vd270_split_inclusive;
#[path = "stdlib_it/vd270_split_once.rs"]
mod vd270_split_once;
#[path = "stdlib_it/vd270_split_terminator.rs"]
mod vd270_split_terminator;
#[path = "stdlib_it/vd270_splitn.rs"]
mod vd270_splitn;

#[path = "stdlib_it/st1376_coll_testing.rs"]
mod st1376_coll_testing;
#[path = "stdlib_it/st1393_time_types.rs"]
mod st1393_time_types;
#[path = "stdlib_it/st1706_tinh_nang_v091.rs"]
mod st1706_tinh_nang_v091;
#[path = "stdlib_it/st873_stdlib.rs"]
mod st873_stdlib;
#[path = "stdlib_it/st874_stream_io.rs"]
mod st874_stream_io;
#[path = "stdlib_it/st875_bit_bytes.rs"]
mod st875_bit_bytes;
#[path = "stdlib_it/st876_sqlite.rs"]
mod st876_sqlite;
#[path = "stdlib_it/st877_cli_devops.rs"]
mod st877_cli_devops;
#[path = "stdlib_it/st878_assert_bench.rs"]
mod st878_assert_bench;
#[path = "stdlib_it/st897_caps.rs"]
mod st897_caps;
#[path = "stdlib_it/sync.rs"]
mod sync;
#[path = "stdlib_it/vd270_str_is_ascii.rs"]
mod vd270_str_is_ascii;
#[path = "stdlib_it/vd270_str_strip.rs"]
mod vd270_str_strip;
#[path = "stdlib_it/vd270_str_title.rs"]
mod vd270_str_title;
#[path = "stdlib_it/vd270_str_trim.rs"]
mod vd270_str_trim;
#[path = "stdlib_it/vd270_strfind.rs"]
mod vd270_strfind;
#[path = "stdlib_it/vd270_strlen.rs"]
mod vd270_strlen;
