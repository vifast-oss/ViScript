// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — helper tách cơ cấu khỏi tệp cha.
use super::*;

/// **ST-1064** — đọc tệp `:load` có trần: từ chối FIFO/không phải tệp thường trước khi mở,
/// đọc handle `take(max+1)`, UTF-8 giữ nguyên thông điệp chuẩn thư viện.
pub(super) fn doc_tep_load(path: &str) -> io::Result<String> {
    // **ST-1172**: helper fsio chung (O_NONBLOCK + kiểm handle + trần), giữ thông điệp cũ.
    vis_core::host::fsio::doc_chuoi_thuong_co_tran(
        std::path::Path::new(path),
        MAX_LOAD_BYTES as u64,
        false,
    )
}

pub(super) fn help() -> Vec<&'static str> {
    vec![
        ":help          trợ giúp",
        ":type <expr>   in kiểu tĩnh của biểu thức",
        ":doc <tên>     in chữ ký std/builtin/method (vd :doc str.split, :doc map.entries)",
        ":env           liệt kê tên + kiểu tĩnh của phiên",
        ":load <tệp>    nộp cả tệp như một khối (không in giá trị cuối)",
        ":reset         xoá trạng thái phiên",
        ":quit          thoát",
    ]
}

/// **ST-824** — in giá trị biểu thức: chuỗi bọc nháy kép, còn lại `Value::show()`.
pub(super) fn hien_gia_tri(v: &vis_core::Value) -> String {
    match v {
        vis_core::Value::Str(s) => format!("{s:?}"),
        other => other.show(),
    }
}

pub(super) fn usage_text() -> &'static str {
    "dùng: vis repl [--lang vi|en|ja|zh|ko] [--format text|viterm]"
}

/// **ST-1216** — ngôn ngữ mặc định: `VIS_LANG` > `[diagnostics] lang` trong `vis.toml`
/// (parent-walk từ cwd) > `vi`; `--lang` trên CLI thắng vòng này.
pub(super) fn lang_mac_dinh() -> Lang {
    if let Some(l) = std::env::var("VIS_LANG").ok().and_then(|v| Lang::parse(&v)) {
        return l;
    }
    vis_pkg::pkg::vis_toml::doc_vis_toml(std::path::Path::new("."))
        .ok()
        .flatten()
        .and_then(|(_, t)| t.diag_lang.as_deref().and_then(Lang::parse))
        .unwrap_or(Lang::Vi)
}

pub(super) fn usage() -> ExitCode {
    eprintln!("{}", usage_text());
    ExitCode::from(2)
}

pub(super) fn su_kien_loi_runtime(d: &Diagnostic) -> SuKien {
    SuKien::ChanDoan(ChanDoan {
        path: None,
        line: d.line,
        col: d.col,
        code: d.code.short.to_string(),
        message: d.message.clone(),
        msg_id: d.msg_id,
        args: d.args.clone(),
    })
}
