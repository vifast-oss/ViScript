// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — helper quickfix match tách cơ cấu từ `features/code_action.rs`.
use super::*;

/// **ST-835 (`VD-859`#3)** — quick-fix `VS0402` trên **CST** (không quét chuỗi):
/// - định vị `MatchExpr`/`MatchStmt` sâu nhất chứa `diag.span.start` rồi lấy `Suite` của nó;
/// - danh sách nhánh thiếu đọc từ `ChanDoan.msg_id`/`msg_args` (`MatchMissing`), không bóc
///   câu tiếng Việt;
/// - EOL thật lấy từ `KetQua.eol` (buffer CRLF đã chuẩn hoá ở `text`), thụt lề lấy nguyên
///   văn dòng của arm cuối;
/// - chèn ngay sau dòng cuối của arm cuối, thân arm lấy **dòng đầu** của suite qua span CST
///   nên không cắt nhầm ở `:` trong comment/guard/record pattern.
pub(super) fn quickfix_match(
    kq: &KetQua,
    mode: Mode,
    uri: &str,
    lang: vis_diag::Lang,
) -> Vec<Value> {
    if !kq.ds.iter().any(|d| d.ma == "VS0402") {
        return Vec::new();
    }
    let parsed = vis_syntax::parse(&kq.text, mode);
    let cst = parsed.cst;
    let mut da: BTreeSet<(usize, String)> = BTreeSet::new();
    let mut actions = Vec::new();
    for d in kq.ds.iter().filter(|d| d.ma == "VS0402") {
        let Some(mat) = tim_match(&cst.root, d.span.start) else {
            continue;
        };
        let Some(suite) = mat.child(vis_syntax::NodeKind::Suite) else {
            continue;
        };
        let arms: Vec<&vis_syntax::Node> = suite
            .children()
            .filter(|n| n.kind == vis_syntax::NodeKind::MatchArm)
            .collect();
        let Some(last) = arms.last() else {
            continue;
        };
        let ds_ten = nhan_thieu(d);
        if ds_ten.is_empty() {
            continue;
        }
        let pats: Vec<String> = ds_ten.iter().map(|n| pattern_match(kq, n)).collect();
        let le_arm = thut_le_arm(&kq.text, mat, last);
        let than = than_arm(&kq.text, last);
        let Some(chen) = cuoi_dong_arm(&kq.text, last) else {
            continue;
        };
        if !da.insert((chen, pats.join(", "))) {
            continue;
        }
        let mut moi = String::new();
        for p in &pats {
            moi.push_str(kq.eol);
            moi.push_str(&le_arm);
            moi.push_str(p);
            moi.push_str(": ");
            moi.push_str(&than);
        }
        let Some(edit) = edit_goi_y(&kq.text, vis_syntax::Span::new(chen, chen), &moi) else {
            continue;
        };
        let tieu_de_goc = if pats.len() == 1 {
            format!("Thêm nhánh `{}` cho `match`", pats[0])
        } else {
            format!("Thêm {} nhánh còn thiếu cho `match`", pats.len())
        };
        let tieu_de = vis_diag::dich_tieu_de_goi_y(&tieu_de_goc, lang);
        actions.push(m(vec![
            ("title", s(&tieu_de)),
            ("kind", s(LOAI_QUICKFIX)),
            (
                "edit",
                m(vec![("changes", m(vec![(uri, Value::list(vec![edit]))]))]),
            ),
        ]));
    }
    actions
}

/// Node `match` sâu nhất chứa `pos` (byte, văn bản đã chuẩn hoá).
pub(super) fn tim_match(n: &vis_syntax::Node, pos: usize) -> Option<&vis_syntax::Node> {
    if pos < n.span.start || pos >= n.span.end {
        return None;
    }
    for c in n.children() {
        if let Some(m) = tim_match(c, pos) {
            return Some(m);
        }
    }
    matches!(
        n.kind,
        vis_syntax::NodeKind::MatchExpr | vis_syntax::NodeKind::MatchStmt
    )
    .then_some(n)
}

/// Tên nhánh thiếu từ mẫu câu có cấu trúc (`MatchMissing`) hoặc nhánh `_` cho subject
/// chưa xác định (`MatchUndetermined`/`MatchGenericUndetermined`).
pub(super) fn nhan_thieu(d: &super::super::phan_tich::ChanDoan) -> Vec<String> {
    match d.msg_id {
        Some(vis_diag::MsgId::MatchMissing) => d
            .msg_args
            .first()
            .map(|s| {
                s.split(',')
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        Some(vis_diag::MsgId::MatchUndetermined | vis_diag::MsgId::MatchGenericUndetermined) => {
            vec!["_".to_string()]
        }
        _ => Vec::new(),
    }
}

/// Pattern cho một tên biến thể: tra enum cùng tệp để lấy arity; `Option`/`Result`/`bool`
/// dùng bảng cứng; không rõ ⇒ tên trần.
pub(super) fn pattern_match(kq: &KetQua, ten: &str) -> String {
    for it in &kq.hir.items {
        if let HItem::Enum(e) = it {
            if let Some(v) = e.variants.iter().find(|v| v.name == ten) {
                return if v.fields.is_empty() {
                    ten.to_string()
                } else {
                    let ds = vec!["_"; v.fields.len()].join(", ");
                    format!("{ten}({ds})")
                };
            }
        }
    }
    match ten {
        "Some" => "Some(_)".to_string(),
        "Ok" => "Ok(_)".to_string(),
        "Err" => "Err(_)".to_string(),
        "True" => "true".to_string(),
        "False" => "false".to_string(),
        _ => ten.to_string(),
    }
}

/// Thụt lề **nguyên văn** của arm cuối (so với dòng chứa `match`); fallback 4 dấu cách.
pub(super) fn thut_le_arm(text: &str, mat: &vis_syntax::Node, last: &vis_syntax::Node) -> String {
    let le_match = thut_le_dong(text, mat.span.start);
    let le_arm = thut_le_dong(text, last.span.start);
    if le_arm.len() > le_match.len() && le_arm.starts_with(&le_match) {
        le_arm
    } else {
        format!("{le_match}    ")
    }
}

/// Chuỗi khoảng trắng/tab đầu dòng chứa `pos`.
pub(super) fn thut_le_dong(text: &str, pos: usize) -> String {
    let dau = text[..pos].rfind('\n').map_or(0, |i| i + 1);
    text[dau..]
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect()
}

/// Byte cuối dòng vật lý của arm cuối (ngay trước `\n`, hoặc EOF) — nơi chèn arm mới.
pub(super) fn cuoi_dong_arm(text: &str, last: &vis_syntax::Node) -> Option<usize> {
    if last.span.end > text.len() {
        return None;
    }
    let mut pos = last.span.end;
    // Suite một-dòng nuốt luôn NEWLINE cuối ⇒ lùi về trước nó để chèn **trước** EOL,
    // không tạo dòng trống (đặc biệt với CRLF, nơi `\r` không có trong `text` đã chuẩn hoá).
    if pos > 0 && text[..pos].ends_with('\n') {
        pos -= 1;
    }
    while pos < text.len() && !text[pos..].starts_with('\n') {
        pos += 1;
    }
    Some(pos)
}

/// Dòng đầu có nội dung của suite arm (qua span CST, không tách theo `:`).
pub(super) fn than_arm(text: &str, arm: &vis_syntax::Node) -> String {
    let Some(suite) = arm.child(vis_syntax::NodeKind::Suite) else {
        return "0".to_string();
    };
    let Some(raw) = text.get(suite.span.start..suite.span.end) else {
        return "0".to_string();
    };
    for dong in raw.lines() {
        let t = dong.trim();
        if !t.is_empty() && !t.starts_with('#') {
            return t.to_string();
        }
    }
    "0".to_string()
}
