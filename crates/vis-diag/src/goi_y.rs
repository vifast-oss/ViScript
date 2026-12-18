// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1254** — dịch tiêu đề gợi ý sửa/quick-fix đã sinh ở tầng trong (tiếng Việt) sang 5 ngữ.
//!
//! Tiêu đề gợi ý là chuỗi trình bày (không phải API/format ổn định); helper này giữ mặc định
//! `vi` **byte-identical** và chỉ đổi nhãn hiển thị cho `en/ja/zh/ko`. Tiêu đề lạ không khớp mẫu
//! được giữ nguyên (an toàn khi thêm gợi ý mới).

use crate::Lang;

/// Dịch một tiêu đề gợi ý sửa/quick-fix sang `lang`; `Lang::Vi` trả nguyên văn.
pub fn dich_tieu_de_goi_y(title: &str, lang: Lang) -> String {
    if lang == Lang::Vi {
        return title.to_string();
    }
    if title == "Định dạng tài liệu" {
        return match lang {
            Lang::En => "Format document".to_string(),
            Lang::Ja => "ドキュメントをフォーマット".to_string(),
            Lang::Zh => "格式化文档".to_string(),
            Lang::Ko => "문서 서식 지정".to_string(),
            Lang::Vi => unreachable!(),
        };
    }
    if title == "Sắp xếp `use`" {
        return match lang {
            Lang::En => "Organize imports".to_string(),
            Lang::Ja => "インポートを整理".to_string(),
            Lang::Zh => "整理导入".to_string(),
            Lang::Ko => "가져오기 정리".to_string(),
            Lang::Vi => unreachable!(),
        };
    }
    if let Some(m) = title
        .strip_prefix("Thêm `use std/")
        .and_then(|s| s.strip_suffix('`'))
    {
        return match lang {
            Lang::En => format!("Add `use std/{m}`"),
            Lang::Ja => format!("`use std/{m}` を追加"),
            Lang::Zh => format!("添加 `use std/{m}`"),
            Lang::Ko => format!("`use std/{m}` 추가"),
            Lang::Vi => unreachable!(),
        };
    }
    if let Some(caps) = title
        .strip_prefix("Thêm ")
        .and_then(|s| s.strip_suffix(" cho `main`"))
    {
        return match lang {
            Lang::En => format!("Add {caps} to `main`"),
            Lang::Ja => format!("`main` に {caps} を追加"),
            Lang::Zh => format!("为 `main` 添加 {caps}"),
            Lang::Ko => format!("`main`에 {caps} 추가"),
            Lang::Vi => unreachable!(),
        };
    }
    if let Some(pat) = title
        .strip_prefix("Thêm nhánh `")
        .and_then(|s| s.strip_suffix("` cho `match`"))
    {
        return match lang {
            Lang::En => format!("Add arm `{pat}` to `match`"),
            Lang::Ja => format!("`match` に分岐 `{pat}` を追加"),
            Lang::Zh => format!("为 `match` 添加分支 `{pat}`"),
            Lang::Ko => format!("`match`에 분기 `{pat}` 추가"),
            Lang::Vi => unreachable!(),
        };
    }
    if let Some(n) = title
        .strip_prefix("Thêm ")
        .and_then(|s| s.strip_suffix(" nhánh còn thiếu cho `match`"))
    {
        return match lang {
            Lang::En => format!("Add {n} missing arm(s) to `match`"),
            Lang::Ja => format!("`match` に不足している {n} 個の分岐を追加"),
            Lang::Zh => format!("为 `match` 添加 {n} 个缺失分支"),
            Lang::Ko => format!("`match`에 누락된 분기 {n}개 추가"),
            Lang::Vi => unreachable!(),
        };
    }
    if let Some(rest) = title.strip_prefix("Thay `") {
        if let Some((old, new)) = rest.split_once("` bằng `") {
            if let Some(new) = new.strip_suffix('`') {
                return match lang {
                    Lang::En => format!("Replace `{old}` with `{new}`"),
                    Lang::Ja => format!("`{old}` を `{new}` に置き換え"),
                    Lang::Zh => format!("将 `{old}` 替换为 `{new}`"),
                    Lang::Ko => format!("`{old}`을(를) `{new}`(으)로 바꾸기"),
                    Lang::Vi => unreachable!(),
                };
            }
        }
    }
    title.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dich_tieu_de_goi_y_giu_vi_va_dich_4_ngu() {
        for t in [
            "Thêm `use std/json`",
            "Thêm cap[Dir] cho `main`",
            "Thêm nhánh `B` cho `match`",
            "Thêm 2 nhánh còn thiếu cho `match`",
            "Thay `contains` bằng `has`",
            "Định dạng tài liệu",
            "tiêu đề lạ",
        ] {
            assert_eq!(dich_tieu_de_goi_y(t, Lang::Vi), t);
        }
        let cases = [
            (
                "Thêm `use std/json`",
                "Add `use std/json`",
                "`use std/json` を追加",
                "添加 `use std/json`",
                "`use std/json` 추가",
            ),
            (
                "Thêm cap[Dir] cho `main`",
                "Add cap[Dir] to `main`",
                "`main` に cap[Dir] を追加",
                "为 `main` 添加 cap[Dir]",
                "`main`에 cap[Dir] 추가",
            ),
            (
                "Thêm nhánh `B` cho `match`",
                "Add arm `B` to `match`",
                "`match` に分岐 `B` を追加",
                "为 `match` 添加分支 `B`",
                "`match`에 분기 `B` 추가",
            ),
            (
                "Thêm 2 nhánh còn thiếu cho `match`",
                "Add 2 missing arm(s) to `match`",
                "`match` に不足している 2 個の分岐を追加",
                "为 `match` 添加 2 个缺失分支",
                "`match`에 누락된 분기 2개 추가",
            ),
            (
                "Thay `contains` bằng `has`",
                "Replace `contains` with `has`",
                "`contains` を `has` に置き換え",
                "将 `contains` 替换为 `has`",
                "`contains`을(를) `has`(으)로 바꾸기",
            ),
            (
                "Định dạng tài liệu",
                "Format document",
                "ドキュメントをフォーマット",
                "格式化文档",
                "문서 서식 지정",
            ),
        ];
        for (vi, en, ja, zh, ko) in cases {
            assert_eq!(dich_tieu_de_goi_y(vi, Lang::En), en);
            assert_eq!(dich_tieu_de_goi_y(vi, Lang::Ja), ja);
            assert_eq!(dich_tieu_de_goi_y(vi, Lang::Zh), zh);
            assert_eq!(dich_tieu_de_goi_y(vi, Lang::Ko), ko);
        }
        assert_eq!(dich_tieu_de_goi_y("tiêu đề lạ", Lang::En), "tiêu đề lạ");
    }
}

#[cfg(test)]
mod tests_st1311 {
    use super::*;

    #[test]
    fn dich_tieu_de_sap_xep_use_5_ngu() {
        assert_eq!(
            dich_tieu_de_goi_y("Sắp xếp `use`", Lang::Vi),
            "Sắp xếp `use`"
        );
        assert_eq!(
            dich_tieu_de_goi_y("Sắp xếp `use`", Lang::En),
            "Organize imports"
        );
        assert_eq!(
            dich_tieu_de_goi_y("Sắp xếp `use`", Lang::Ja),
            "インポートを整理"
        );
        assert_eq!(dich_tieu_de_goi_y("Sắp xếp `use`", Lang::Zh), "整理导入");
        assert_eq!(
            dich_tieu_de_goi_y("Sắp xếp `use`", Lang::Ko),
            "가져오기 정리"
        );
    }
}
