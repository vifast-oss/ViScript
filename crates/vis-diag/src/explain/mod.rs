// SPDX-License-Identifier: MIT OR Apache-2.0
//! Trợ giúp i18n: [`ExplainHelp`]/[`explain_help`] cho `vis explain` + [`severity_label`].
//! Tách nguyên văn từ `lib.rs` (ST-318d).

use super::books::{all_codes, BLOCKS_RESERVED};
use super::codes::{Lang, Severity};

/// **ST-770a (VD-804)** — mô tả dài cho **mã hay gặp**: nguyên nhân + cách sửa, năm ngôn ngữ (zh/ko dùng bản EN).
/// Mã không có trong bảng vẫn dùng câu ngắn; bảng là *bổ sung*, không thay sổ mã.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LongHelp {
    pub cause: &'static str,
    pub fix: &'static str,
}

/// Nhãn `Nguyên nhân`/`Cách sửa` theo ngôn ngữ (một nguồn cho CLI).
pub fn long_labels(lang: Lang) -> (&'static str, &'static str) {
    match lang {
        Lang::Vi => ("Nguyên nhân", "Cách sửa"),
        Lang::En => ("Cause", "Fix"),
        Lang::Ja => ("原因", "修正"),
        Lang::Zh => ("原因", "修复"),
        Lang::Ko => ("원인", "수정"),
    }
}

mod vs01;
mod vs02;
mod vs03;
mod vs04;
mod vs05;
mod vs06;
mod vs07;
mod vs08;

pub fn long_help(short: &str, lang: Lang) -> Option<LongHelp> {
    // **ST-870 (ADR-025)**: zh/ko có bản dịch dài riêng cho toàn bộ sổ mã; fallback về EN
    // chỉ khi mã ngoài sổ (trong thực tế không xảy ra).
    if matches!(lang, Lang::Zh | Lang::Ko) {
        if let Some(h) = super::explain_zh_ko::long_help_zh_ko(short, lang) {
            return Some(h);
        }
        return long_help(short, Lang::En);
    }
    let pair = vs01::tra(short, lang)
        .or_else(|| vs02::tra(short, lang))
        .or_else(|| vs03::tra(short, lang))
        .or_else(|| vs04::tra(short, lang))
        .or_else(|| vs05::tra(short, lang))
        .or_else(|| vs06::tra(short, lang))
        .or_else(|| vs07::tra(short, lang))
        .or_else(|| vs08::tra(short, lang))?;
    Some(LongHelp {
        cause: pair.0,
        fix: pair.1,
    })
}

/// **ST-316b (`#47`)** — trợ giúp `vis explain` theo ngôn ngữ: **một nguồn** trong `vis-diag`
/// (`vis-cli` chỉ in ra, không giữ bản sao chuỗi). Số khối/mã **đếm động**, không viết cứng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainHelp {
    /// Dòng cú pháp (`dùng:`/`usage:`/`使い方:`).
    pub usage: String,
    /// Dòng số khối/mã + gợi ý `--list`/`--json`.
    pub book: String,
}

/// Trợ giúp `vis explain` cho `lang` (vi/en/ja) — nguồn chính; zh/ko ở `explain_zh_ko.rs`.
pub fn explain_help(lang: Lang) -> ExplainHelp {
    let khoi = BLOCKS_RESERVED.len();
    let ma = all_codes().count();
    let (usage, book) = match lang {
        Lang::Vi => (
            "dùng: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|zh|ko|all] | vis explain --list [--json] [--lang vi|en|ja|zh|ko|all] | vis explain --search <từ khoá>".to_string(),
            format!(
                "sổ mã: {khoi} khối, {ma} mã — `vis explain --list` in toàn bộ (mã + câu ngắn); `--json` in một dòng máy đọc; `--lang all` in cùng lúc vi/en/ja/zh/ko"
            ),
        ),
        Lang::En => (
            "usage: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|zh|ko|all] | vis explain --list [--json] [--lang vi|en|ja|zh|ko|all] | vis explain --search <keyword>".to_string(),
            format!(
                "code book: {khoi} blocks, {ma} codes — `vis explain --list` prints all (code + short text); `--json` prints one machine-readable line; `--lang all` prints vi/en/ja/zh/ko together"
            ),
        ),
        Lang::Zh => (
            "用法: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|zh|ko|all] | vis explain --list [--json] [--lang vi|en|ja|zh|ko|all] | vis explain --search <关键词>".to_string(),
            format!("代码簿: {khoi} 个区段, {ma} 个代码 — `vis explain --list` 打印全部（代码 + 短文本）; `--json` 输出机器可读的一行; `--lang all` 同时打印 vi/en/ja/zh/ko")
        ),
        Lang::Ko => (
            "사용법: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|zh|ko|all] | vis explain --list [--json] [--lang vi|en|ja|zh|ko|all] | vis explain --search <키워드>".to_string(),
            format!("코드북: {khoi}개 블록, {ma}개 코드 — `vis explain --list`는 전체를 출력합니다 (코드 + 짧은 설명); `--json`은 기계가 읽을 수 있는 한 줄을 출력합니다; `--lang all`은 vi/en/ja/zh/ko를 함께 출력합니다")
        ),
        Lang::Ja => (
            "使い方: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|zh|ko|all] | vis explain --list [--json] [--lang vi|en|ja|zh|ko|all] | vis explain --search <キーワード>".to_string(),
            format!(
                "コード帳: {khoi} ブロック、{ma} コード — `vis explain --list` で全件表示（コード + 短い説明）、`--json` は機械可読な1行、`--lang all` は vi/en/ja/zh/ko を同時に表示"
            ),
        ),
    };
    ExplainHelp { usage, book }
}

/// Nhãn mức theo ngôn ngữ.
pub fn severity_label(sev: Severity, lang: Lang) -> &'static str {
    match (sev, lang) {
        (Severity::Error, Lang::Vi) => "lỗi",
        (Severity::Warning, Lang::Vi) => "cảnh báo",
        (Severity::Error, Lang::En) => "error",
        (Severity::Warning, Lang::En) => "warning",
        (Severity::Error, Lang::Ja) => "エラー",
        (Severity::Warning, Lang::Ja) => "警告",
        (Severity::Error, Lang::Zh) => "错误",
        (Severity::Warning, Lang::Zh) => "警告",
        (Severity::Error, Lang::Ko) => "오류",
        (Severity::Warning, Lang::Ko) => "경고",
    }
}
