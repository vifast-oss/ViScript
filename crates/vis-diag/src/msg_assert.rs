// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1244** — renderer `MsgId::AssertDiff` tách khỏi `msg.rs` để giữ trần R1-mềm
//! (hợp đồng args xem variant trong `msg.rs`).

use crate::codes::Lang;

/// Dựng thông điệp `assert_eq`/`assert_ne` theo mẫu diff; args hỏng ⇒ `fallback`, không panic.
pub(super) fn render_assertdiff(args: &[String], lang: Lang, fallback: &str) -> String {
    let a = |i: usize| args.get(i).map(String::as_str);
    // Kiểm chứng nghiêm (xem hợp đồng variant): lệch ⇒ fallback câu ngắn VS0501.
    let (Some(kind), Some(detail)) = (a(0), a(1)) else {
        return fallback.to_string();
    };
    if kind != "assert_eq" && kind != "assert_ne" {
        return fallback.to_string();
    }
    let truncated = match a(3) {
        Some("0") => false,
        Some("1") => true,
        _ => return fallback.to_string(),
    };
    let count: usize = match a(4).and_then(|c| c.parse().ok()) {
        Some(n) if n <= 8 => n,
        _ => return fallback.to_string(),
    };
    if args.len() != 5 + 5 * count || (kind == "assert_ne" && count != 0) {
        return fallback.to_string();
    }
    // `truncated` chỉ thật khi đủ 8 mục (MAX_DIFF ở emitter); lệch ⇒ args hỏng.
    if truncated && count != 8 {
        return fallback.to_string();
    }
    // Token `len` bắt buộc hai độ dài là số (ngang hàng `bytes` ở dưới).
    if args[5..].as_chunks::<5>().0.iter().any(|rec| {
        rec[0] == "len" && (rec[2].parse::<usize>().is_err() || rec[3].parse::<usize>().is_err())
    }) {
        return fallback.to_string();
    }
    let suffix = if detail.is_empty() {
        String::new()
    } else {
        format!(": {detail}")
    };
    let mut out = match (kind, lang) {
        ("assert_eq", Lang::En) => format!("assert_eq failed{suffix}: left ≠ right"),
        ("assert_eq", Lang::Ja) => format!("assert_eq 失敗{suffix}：左 ≠ 右"),
        ("assert_eq", Lang::Zh) => format!("assert_eq 失败{suffix}：左 ≠ 右"),
        ("assert_eq", Lang::Ko) => format!("assert_eq 실패{suffix}: 왼쪽 ≠ 오른쪽"),
        ("assert_ne", Lang::En) => {
            format!(
                "assert_ne failed{suffix}: left == right = {}",
                a(2).unwrap_or("")
            )
        }
        ("assert_ne", Lang::Ja) => {
            format!("assert_ne 失敗{suffix}：左 == 右 = {}", a(2).unwrap_or(""))
        }
        ("assert_ne", Lang::Zh) => {
            format!("assert_ne 失败{suffix}：左 == 右 = {}", a(2).unwrap_or(""))
        }
        ("assert_ne", Lang::Ko) => {
            format!(
                "assert_ne 실패{suffix}: 왼쪽 == 오른쪽 = {}",
                a(2).unwrap_or("")
            )
        }
        _ => return fallback.to_string(),
    };
    for rec in args[5..].as_chunks::<5>().0 {
        let (token, path, l, r, x) = (
            rec[0].as_str(),
            rec[1].as_str(),
            rec[2].as_str(),
            rec[3].as_str(),
            rec[4].as_str(),
        );
        let line = match (token, lang) {
            ("len", Lang::En) => format!("  at {path}: left length {l} ≠ right length {r}"),
            ("len", Lang::Ja) => {
                format!("  {path}: 左の長さは {l}、右の長さは {r} と異なります")
            }
            ("len", Lang::Zh) => format!("  在 {path}：左长度 {l} ≠ 右长度 {r}"),
            ("len", Lang::Ko) => format!("  {path}: 왼쪽 길이 {l} ≠ 오른쪽 길이 {r}"),
            ("only_left", Lang::En) => format!("  at {path}: only on the left = {l}"),
            ("only_left", Lang::Ja) => format!("  {path}: 左側にのみあります = {l}"),
            ("only_left", Lang::Zh) => format!("  在 {path}：仅左侧有 = {l}"),
            ("only_left", Lang::Ko) => format!("  {path}: 왼쪽에만 있음 = {l}"),
            ("only_right", Lang::En) => format!("  at {path}: only on the right = {r}"),
            ("only_right", Lang::Ja) => format!("  {path}: 右側にのみあります = {r}"),
            ("only_right", Lang::Zh) => format!("  在 {path}：仅右侧有 = {r}"),
            ("only_right", Lang::Ko) => format!("  {path}: 오른쪽에만 있음 = {r}"),
            ("missing_right", Lang::En) => {
                format!("  at {path}: missing on the right (left = {l})")
            }
            ("missing_right", Lang::Ja) => {
                format!("  {path}: 右側にありません（左 = {l}）")
            }
            ("missing_right", Lang::Zh) => format!("  在 {path}：右侧缺失（左 = {l}）"),
            ("missing_right", Lang::Ko) => format!("  {path}: 오른쪽에 없음 (왼쪽 = {l})"),
            ("missing_left", Lang::En) => {
                format!("  at {path}: missing on the left (right = {r})")
            }
            ("missing_left", Lang::Ja) => format!("  {path}: 左側にありません（右 = {r}）"),
            ("missing_left", Lang::Zh) => format!("  在 {path}：左侧缺失（右 = {r}）"),
            ("missing_left", Lang::Ko) => format!("  {path}: 왼쪽에 없음 (오른쪽 = {r})"),
            ("bytes", Lang::En) if x.parse::<usize>().is_ok() => {
                format!("  at {path}: bytes differ from position {x} (left = {l}, right = {r})")
            }
            ("bytes", Lang::Ja) if x.parse::<usize>().is_ok() => {
                format!("  {path}: バイトが位置 {x} から異なります（左 = {l}、右 = {r}）")
            }
            ("bytes", Lang::Zh) if x.parse::<usize>().is_ok() => {
                format!("  在 {path}：字节自位置 {x} 起不同（左 = {l}，右 = {r}）")
            }
            ("bytes", Lang::Ko) if x.parse::<usize>().is_ok() => {
                format!("  {path}: 바이트가 위치 {x}부터 다릅니다 (왼쪽 = {l}, 오른쪽 = {r})")
            }
            ("value", Lang::En) => format!("  at {path}: left = {l}, right = {r}"),
            ("value", Lang::Ja) => format!("  {path}: 左 = {l}、右 = {r}"),
            ("value", Lang::Zh) => format!("  在 {path}：左 = {l}，右 = {r}"),
            ("value", Lang::Ko) => format!("  {path}: 왼쪽 = {l}, 오른쪽 = {r}"),
            _ => return fallback.to_string(),
        };
        out.push('\n');
        out.push_str(&line);
    }
    if truncated {
        out.push_str(match lang {
            Lang::En => "\n  … (more differences)",
            Lang::Ja => "\n  …（その他にも差異があります）",
            Lang::Zh => "\n  …（还有其他差异）",
            Lang::Ko => "\n  … (다른 차이 더 있음)",
            _ => return fallback.to_string(),
        });
    }
    out
}

/// **ST-1258** — renderer `MsgId::PercentOverflow` tách khỏi `msg.rs` (R1-mềm).
pub(super) fn render_percent_overflow(args: &[String], lang: Lang, fallback: &str) -> String {
    let a = |i: usize| args.get(i).map(String::as_str);
    let Some(kind) = a(0) else {
        return fallback.to_string();
    };
    match (kind, lang) {
        ("mul", Lang::En) => {
            "percent multiplication overflowed the representable range".to_string()
        }
        ("mul", Lang::Ja) => "percent 乗算が表現範囲を超えました".to_string(),
        ("mul", Lang::Zh) => "percent 乘法超出可表示范围".to_string(),
        ("mul", Lang::Ko) => "percent 곱셈이 표현 범위를 초과했습니다".to_string(),
        ("create", Lang::En) => "percent result exceeds the representable range".to_string(),
        ("create", Lang::Ja) => "percent の結果が表現範囲を超えています".to_string(),
        ("create", Lang::Zh) => "percent 结果超出可表示范围".to_string(),
        ("create", Lang::Ko) => "percent 결과가 표현 범위를 초과했습니다".to_string(),
        _ => fallback.to_string(),
    }
}
