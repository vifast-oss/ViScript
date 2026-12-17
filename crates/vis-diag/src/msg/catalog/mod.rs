// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1242** — catalog mẫu câu chi tiết Tier-1 (chẩn đoán biên dịch) đủ 5 ngữ.
//!
//! Mỗi mục là một mẫu có khoá `tNNNN`; placeholder `{0}`, `{1}`, … do emitter truyền `args`.
//! `vi` giữ nguyên câu tiếng Việt gốc; `en`/`ja`/`zh`/`ko` là bản dịch mẫu.

use crate::codes::Lang;

pub(super) struct Mau {
    pub key: &'static str,
    pub vi: &'static str,
    pub en: &'static str,
    pub ja: &'static str,
    pub zh: &'static str,
    pub ko: &'static str,
}

#[path = "rows.rs"]
mod rows;

fn tim(key: &str) -> Option<(u16, &'static Mau)> {
    rows::ROWS
        .binary_search_by(|m| m.key.cmp(key))
        .ok()
        .map(|i| (i as u16, &rows::ROWS[i]))
}

/// Thay `{N}` bằng `args[N]` trong một lượt (giá trị args chứa `{...}` không bị thay tiếp).
fn dien(tmpl: &str, args: &[String]) -> Option<String> {
    let cs: Vec<char> = tmpl.chars().collect();
    let mut out = String::with_capacity(tmpl.len());
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '{' {
            let mut j = i + 1;
            while j < cs.len() && cs[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j < cs.len() && cs[j] == '}' {
                let so: String = cs[i + 1..j].iter().collect();
                let idx: usize = so.parse().ok()?;
                let val = args.get(idx)?;
                out.push_str(val);
                i = j + 1;
                continue;
            }
        }
        out.push(cs[i]);
        i += 1;
    }
    Some(out)
}

pub(super) fn id(key: &str) -> Option<u16> {
    tim(key).map(|(i, _)| i)
}

pub(super) fn vi_mau(key: &str) -> Option<&'static str> {
    tim(key).map(|(_, m)| m.vi)
}

pub(super) fn mau_vi(key: &str, args: &[String]) -> Option<String> {
    dien(tim(key)?.1.vi, args)
}

pub(super) fn keys() -> Vec<&'static str> {
    rows::ROWS.iter().map(|m| m.key).collect()
}

pub(super) fn co_du_ngu(key: &str) -> bool {
    tim(key).is_some_and(|(_, m)| {
        !m.vi.is_empty()
            && !m.en.is_empty()
            && !m.ja.is_empty()
            && !m.zh.is_empty()
            && !m.ko.is_empty()
    })
}

pub(super) fn thu(id: u16, args: &[String], lang: Lang, fallback: &str) -> String {
    let Some(m) = rows::ROWS.get(id as usize) else {
        return fallback.to_string();
    };
    let tmpl = match lang {
        Lang::En => m.en,
        Lang::Ja => m.ja,
        Lang::Zh => m.zh,
        Lang::Ko => m.ko,
        Lang::Vi => return fallback.to_string(),
    };
    dien(tmpl, args).unwrap_or_else(|| fallback.to_string())
}
