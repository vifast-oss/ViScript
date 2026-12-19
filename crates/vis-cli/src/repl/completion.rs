// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1193 (VD-927 0.8-C)** — Tab completion cho `vis repl` (chỉ đường TTY): lệnh `:`,
//! path `:load`, ngữ cảnh kiểu từ prefix phiên, tên phiên và đối số `:doc` (`ST-1315`).

use super::{ten_trong_pat, Phien};
use vis_hir::hir::{HItem, HStmt};
use vish_edit::completion::{prefix_range, Candidate, CandidateKind, CompletionContext};

/// Lệnh REPL chuẩn (alias `:q/:h/:d/:t` vẫn gõ tay được nhưng không đề xuất để tránh mơ hồ).
const LENH_REPL: &[&str] = &["doc", "env", "help", "load", "quit", "reset", "type"];

/// Tên phiên từ cache prefix (fn/type + let/var), không chạy probe kiểm kiểu.
pub(super) fn lay_ten_phien(phien: &Phien) -> Vec<String> {
    let mut ten: Vec<String> = Vec::new();
    if let Some((loaded, checked)) = &phien.cache {
        ten.extend(checked.item_types.iter().map(|(n, _)| n.clone()));
        for st in &loaded.hir.stmts {
            match st {
                HStmt::Let { pat, .. } => ten.extend(ten_trong_pat(pat)),
                HStmt::Var { name, .. } => ten.push(name.clone()),
                _ => {}
            }
        }
    }
    ten.sort();
    ten.dedup();
    ten
}

/// **ST-1315 (VD-957)** — tên ứng viên cho `:doc`: khai báo người dùng trong phiên
/// (hàm/type/enum/alias/const/trait + `Type.method` của impl/trait + trường bản ghi + biến thể enum)
/// và toàn bộ tên std/builtin/method.
pub(super) fn lay_ten_doc_phien(phien: &Phien) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some((loaded, _)) = &phien.cache {
        for it in &loaded.hir.items {
            match it {
                HItem::Fn(f) => out.push(f.name.clone()),
                HItem::Rec(r) => {
                    out.push(r.name.clone());
                    // **ST-1331 (VD-970)**: hoàn thành `Type.field` cho `:doc`.
                    for f in &r.fields {
                        out.push(format!("{}.{}", r.name, f.name));
                    }
                }
                HItem::Enum(e) => {
                    out.push(e.name.clone());
                    // **ST-1331 (VD-970)**: hoàn thành `Enum.Variant` cho `:doc`.
                    for v in &e.variants {
                        out.push(format!("{}.{}", e.name, v.name));
                    }
                }
                HItem::Alias(a) => out.push(a.name.clone()),
                HItem::Extern(x) => out.push(x.name.clone()),
                HItem::Const(c) => out.push(c.name.clone()),
                HItem::Trait(t) => {
                    out.push(t.name.clone());
                    for m in &t.methods {
                        out.push(format!("{}.{}", t.name, m.name));
                    }
                }
                HItem::Impl(i) => {
                    let chu = loaded.types.show(&i.ty);
                    for m in &i.methods {
                        out.push(format!("{chu}.{}", m.name));
                    }
                }
                HItem::Use(_) => {}
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

fn ten_std_doc() -> &'static [String] {
    static TEN: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
        let mut v: Vec<String> = vis_hir::stdlib::FUNCS
            .iter()
            .map(|f| f.name.to_string())
            .collect();
        for m in vis_hir::builtin_method::METHODS.iter() {
            if m.recv_ten != "*" {
                v.push(format!("{}.{}", m.recv_ten, m.ten));
            }
        }
        v.push("panic".to_string());
        // **ST-1413**: method sugar của 7 kiểu thời gian (`Instant.epoch_ms`, `PlainDate.add_days`, …)
        // để Tab sau `:doc Instant.` hoàn thành.
        for (ten, kind) in vis_hir::stdlib::TIME_TYPE_KINDS {
            for nhan in [*ten, *kind] {
                v.push(nhan.to_string());
                for (method, _) in vis_hir::stdlib::time_method_aliases(kind) {
                    v.push(format!("{nhan}.{method}"));
                }
            }
        }
        v.sort();
        v.dedup();
        v
    });
    &TEN
}

pub(super) fn hoan_thanh(
    ctx: &CompletionContext,
    ten_phien: &[String],
    ten_doc: &[String],
    buf: &str,
    cursor: usize,
) -> Vec<Candidate> {
    let mut cur = cursor.min(buf.len());
    while !buf.is_char_boundary(cur) {
        cur -= 1;
    }
    let (s, e) = prefix_range(buf, cur);
    let pfx = &buf[s..e];
    let line_start = buf[..cur].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_truoc = &buf[line_start..s];
    let trim = line_truoc.trim_start();
    if let Some(sau) = trim.strip_prefix(':') {
        if !sau.contains(char::is_whitespace) {
            return LENH_REPL
                .iter()
                .filter(|t| t.starts_with(pfx))
                .map(|t| Candidate {
                    text: (*t).to_string(),
                    kind: CandidateKind::ReplCommand,
                })
                .collect();
        }
        let (cmd, _rest) = sau.split_once(char::is_whitespace).unwrap_or((sau, ""));
        return match cmd {
            "load" => ctx.path_candidates(pfx),
            "doc" => {
                let line_now = &buf[line_start..cur];
                let arg = line_now
                    .trim_start()
                    .strip_prefix(":doc")
                    .map(|r| r.trim_start())
                    .unwrap_or("");
                let mut out: Vec<Candidate> = Vec::new();
                let (tien, duoi) = match arg.rfind('.') {
                    Some(i) => (&arg[..=i], &arg[i + 1..]),
                    None => ("", arg),
                };
                for t in ten_doc.iter().chain(ten_std_doc().iter()) {
                    if arg.is_empty() {
                        continue;
                    }
                    if tien.is_empty() {
                        if t.starts_with(arg) {
                            out.push(Candidate {
                                text: t.clone(),
                                kind: CandidateKind::Name,
                            });
                        }
                    } else if let Some(rest) = t.strip_prefix(tien) {
                        if rest.starts_with(duoi) {
                            out.push(Candidate {
                                text: rest.to_string(),
                                kind: CandidateKind::Name,
                            });
                        }
                    }
                }
                out.sort_by(|a, b| a.text.cmp(&b.text));
                out.dedup_by(|a, b| a.text == b.text);
                out.truncate(256);
                return out;
            }
            "type" => ctx.complete(buf, cur),
            _ => Vec::new(),
        };
    }
    let mut out = ctx.complete(buf, cur);
    let sau_dot = buf[..s].ends_with('.');
    if !sau_dot && pfx.chars().all(|c| c.is_alphanumeric() || c == '_') && !pfx.is_empty() {
        out.extend(
            ten_phien
                .iter()
                .filter(|t| t.starts_with(pfx))
                .map(|t| Candidate {
                    text: t.clone(),
                    kind: CandidateKind::Name,
                }),
        );
    }
    out.sort_by(|a, b| a.text.cmp(&b.text));
    out.dedup_by(|a, b| a.text == b.text);
    out.truncate(256);
    out
}
