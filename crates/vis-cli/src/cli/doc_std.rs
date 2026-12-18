// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1245** — sinh tài liệu `vis doc --std` từ **một nguồn duy nhất** `FUNCS`
//! (`crates/vis-hir/src/stdlib/registry.rs`), xuất md/json/html và tiêu đề 5 ngôn ngữ
//! (`--lang vi|en|ja|zh|ko`). JSON trung lập ngôn ngữ (chữ ký + tên) để tiêu thụ ổn định.

use vis_diag::Lang;

use super::doc_html::{esc_html, html_trang_ngon};
use super::esc;

pub(super) struct NhomStd {
    pub(super) module: String,
    items: Vec<(String, String)>,
}

pub(super) fn gom_std() -> Vec<NhomStd> {
    use vis_hir::stdlib::{chu_ky, FUNCS, MODULES};
    let mut out: Vec<NhomStd> = MODULES
        .iter()
        .map(|m| NhomStd {
            module: (*m).to_string(),
            items: Vec::new(),
        })
        .collect();
    for f in FUNCS {
        let module = f.name.split('.').next().unwrap_or("");
        let sig = chu_ky(f.name).unwrap_or_else(|| f.name.to_string());
        if let Some(n) = out.iter_mut().find(|n| n.module == module) {
            n.items.push((f.name.to_string(), sig));
        }
    }
    for n in &mut out {
        n.items.sort_by(|a, b| a.0.cmp(&b.0));
    }
    out.retain(|n| !n.items.is_empty());
    out
}

fn tong_std(nhom: &[NhomStd]) -> usize {
    nhom.iter().map(|n| n.items.len()).sum()
}

/// **ST-1308 (VD-953)** — lọc hàm theo từ khoá (không phân biệt hoa/thường) trên **tên đầy đủ**
/// hoặc **chữ ký**; **ST-1317 (VD-958)**: nhiều từ cách nhau bởi khoảng trắng là AND; bỏ module
/// rỗng sau lọc.
pub(super) fn loc_std(nhom: &mut Vec<NhomStd>, q: &str) {
    // **ST-1317 (VD-958)**: nhiều từ khoá cách nhau bởi khoảng trắng ⇒ AND; mỗi từ khớp tên
    // đầy đủ hoặc chữ ký (không phân biệt hoa/thường).
    let terms: Vec<String> = q
        .to_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    for n in nhom.iter_mut() {
        n.items.retain(|(name, sig)| {
            let ten = name.to_lowercase();
            let ck = sig.to_lowercase();
            terms.iter().all(|t| ten.contains(t) || ck.contains(t))
        });
    }
    nhom.retain(|n| !n.items.is_empty());
}

/// Nhãn tiêu đề theo ngôn ngữ — giữ nguyên văn bản Vi mặc định (tương thích ngược).
struct Nhan {
    tieu_de: &'static str,
    mo_ta_md: &'static str,
    mo_ta_html: &'static str,
    nav: &'static str,
    /// Định dạng `({} ...)` cho số hàm từng module trong HTML.
    dem: fn(usize) -> String,
}

fn nhan(lang: Lang) -> Nhan {
    match lang {
        Lang::Vi => Nhan {
            tieu_de: "API std ViScript",
            mo_ta_md: "Tổng: {} hàm / {} module (sinh từ bảng `FUNCS`, không cần mã nguồn).",
            mo_ta_html: "Tổng: {} hàm / {} module (sinh từ bảng <code>FUNCS</code>).",
            nav: "Module",
            dem: |n| format!("{n} hàm"),
        },
        Lang::En => Nhan {
            tieu_de: "ViScript std API",
            mo_ta_md:
                "Total: {} functions / {} modules (generated from the `FUNCS` table, no source code required).",
            mo_ta_html: "Total: {} functions / {} modules (generated from the <code>FUNCS</code> table).",
            nav: "Modules",
            dem: |n| format!("{n} functions"),
        },
        Lang::Ja => Nhan {
            tieu_de: "ViScript 標準ライブラリ API",
            mo_ta_md: "合計: {} 関数 / {} モジュール（`FUNCS` テーブルから生成、ソースコード不要）。",
            mo_ta_html: "合計: {} 関数 / {} モジュール（<code>FUNCS</code> テーブルから生成）。",
            nav: "モジュール",
            dem: |n| format!("{n} 関数"),
        },
        Lang::Zh => Nhan {
            tieu_de: "ViScript 标准库 API",
            mo_ta_md: "共 {} 个函数 / {} 个模块（由 `FUNCS` 表生成，无需源码）。",
            mo_ta_html: "共 {} 个函数 / {} 个模块（由 <code>FUNCS</code> 表生成）。",
            nav: "模块",
            dem: |n| format!("{n} 个函数"),
        },
        Lang::Ko => Nhan {
            tieu_de: "ViScript 표준 라이브러리 API",
            mo_ta_md: "총 {}개 함수 / {}개 모듈 (`FUNCS` 표에서 생성, 소스 코드 불필요).",
            mo_ta_html: "총 {}개 함수 / {}개 모듈 (<code>FUNCS</code> 표에서 생성).",
            nav: "모듈",
            dem: |n| format!("{n}개 함수"),
        },
    }
}

/// **ST-1321 (VD-961)** — bảng phương thức lõi từ `builtin_method::METHODS` + `SHOW_UNIVERSAL`.
pub(super) fn gom_methods() -> Vec<NhomStd> {
    use std::collections::BTreeMap;
    use vis_hir::builtin_method::{METHODS, SHOW_UNIVERSAL};
    let mut map: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for m in METHODS.iter().chain(std::iter::once(&SHOW_UNIVERSAL)) {
        let recv = m.recv_ten.to_string();
        let name = if recv == "*" {
            format!("*.{}", m.ten)
        } else {
            format!("{recv}.{}", m.ten)
        };
        map.entry(recv)
            .or_default()
            .push((name, m.hien_thi.to_string()));
    }
    let mut out = Vec::new();
    for (module, mut items) in map {
        items.sort_by(|a, b| a.0.cmp(&b.0));
        out.push(NhomStd { module, items });
    }
    out
}

fn nhan_phuong(lang: Lang) -> Nhan {
    match lang {
        Lang::Vi => Nhan {
            tieu_de: "Phương thức lõi ViScript",
            mo_ta_md: "Tổng: {} phương thức / {} nhóm receiver (sinh từ bảng `builtin_method::METHODS`).",
            mo_ta_html: "Tổng: {} phương thức / {} nhóm receiver (sinh từ bảng <code>METHODS</code>).",
            nav: "Receiver",
            dem: |n| format!("{n} phương thức"),
        },
        Lang::En => Nhan {
            tieu_de: "ViScript core methods",
            mo_ta_md: "Total: {} methods / {} receiver groups (generated from `builtin_method::METHODS`).",
            mo_ta_html: "Total: {} methods / {} receiver groups (generated from the <code>METHODS</code> table).",
            nav: "Receivers",
            dem: |n| format!("{n} methods"),
        },
        Lang::Ja => Nhan {
            tieu_de: "ViScript 組み込みメソッド",
            mo_ta_md: "合計: {} メソッド / {} レシーバーグループ（`builtin_method::METHODS` テーブルから生成）。",
            mo_ta_html: "合計: {} メソッド / {} レシーバーグループ（<code>METHODS</code> テーブルから生成）。",
            nav: "レシーバー",
            dem: |n| format!("{n} メソッド"),
        },
        Lang::Zh => Nhan {
            tieu_de: "ViScript 核心方法",
            mo_ta_md: "共 {} 个方法 / {} 个接收者分组（由 `builtin_method::METHODS` 表生成）。",
            mo_ta_html: "共 {} 个方法 / {} 个接收者分组（由 <code>METHODS</code> 表生成）。",
            nav: "接收者",
            dem: |n| format!("{n} 个方法"),
        },
        Lang::Ko => Nhan {
            tieu_de: "ViScript 핵심 메서드",
            mo_ta_md: "총 {}개 메서드 / {}개 리시버 그룹 (`builtin_method::METHODS` 표에서 생성).",
            mo_ta_html: "총 {}개 메서드 / {}개 리시버 그룹 (<code>METHODS</code> 표에서 생성).",
            nav: "리시버",
            dem: |n| format!("{n}개 메서드"),
        },
    }
}

pub(super) fn in_md_phuong(nhom: &[NhomStd], lang: Lang) -> String {
    let n = nhan_phuong(lang);
    let mut s = format!(
        "# {}\n\n{}\n",
        n.tieu_de,
        n.mo_ta_md
            .replacen("{}", &tong_std(nhom).to_string(), 1)
            .replacen("{}", &nhom.len().to_string(), 1)
    );
    for g in nhom {
        s.push_str(&format!("\n## {}\n", g.module));
        for (_, sig) in &g.items {
            s.push_str(&format!("\n### {sig}\n"));
        }
    }
    s
}

pub(super) fn in_json_phuong(nhom: &[NhomStd]) -> String {
    let mut s = format!(
        "{{\"total\":{},\"group_count\":{},\"groups\":[",
        tong_std(nhom),
        nhom.len()
    );
    for (i, n) in nhom.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("{{\"group\":\"{}\",\"items\":[", esc(&n.module)));
        for (j, (name, sig)) in n.items.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"signature\":\"{}\"}}",
                esc(name),
                esc(sig)
            ));
        }
        s.push_str("]}");
    }
    s.push_str("]}\n");
    s
}

pub(super) fn in_html_phuong(nhom: &[NhomStd], lang: Lang) -> String {
    let n = nhan_phuong(lang);
    let mut b = format!(
        "<h1>{}</h1>\n<p>{}</p>\n",
        esc_html(n.tieu_de),
        n.mo_ta_html
            .replacen("{}", &tong_std(nhom).to_string(), 1)
            .replacen("{}", &nhom.len().to_string(), 1)
    );
    b.push_str(&format!("<nav>\n<h2>{}</h2>\n<ul>\n", esc_html(n.nav)));
    for g in nhom {
        b.push_str(&format!(
            "<li><a href=\"#method-{}\">{}</a> ({})</li>\n",
            esc_html(&g.module),
            esc_html(&g.module),
            (n.dem)(g.items.len())
        ));
    }
    b.push_str("</ul>\n</nav>\n");
    for g in nhom {
        b.push_str(&format!(
            "<section id=\"method-{}\">\n<h2>{}</h2>\n",
            esc_html(&g.module),
            esc_html(&g.module)
        ));
        for (_, sig) in &g.items {
            b.push_str(&format!("<h3><code>{}</code></h3>\n", esc_html(sig)));
        }
        b.push_str("</section>\n");
    }
    html_trang_ngon(n.tieu_de, &b, lang.as_str())
}

pub(super) fn in_md_std(nhom: &[NhomStd], lang: Lang) -> String {
    let n = nhan(lang);
    let mut s = format!(
        "# {}\n\n{}\n",
        n.tieu_de,
        n.mo_ta_md
            .replacen("{}", &tong_std(nhom).to_string(), 1)
            .replacen("{}", &nhom.len().to_string(), 1)
    );
    for g in nhom {
        s.push_str(&format!("\n## std/{}\n", g.module));
        for (_, sig) in &g.items {
            s.push_str(&format!("\n### {sig}\n"));
        }
    }
    s
}

pub(super) fn in_json_std(nhom: &[NhomStd]) -> String {
    let mut s = format!(
        "{{\"total\":{},\"module_count\":{},\"modules\":[",
        tong_std(nhom),
        nhom.len()
    );
    for (i, n) in nhom.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("{{\"module\":\"{}\",\"items\":[", esc(&n.module)));
        for (j, (name, sig)) in n.items.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"signature\":\"{}\"}}",
                esc(name),
                esc(sig)
            ));
        }
        s.push_str("]}");
    }
    s.push_str("]}\n");
    s
}

pub(super) fn in_html_std(nhom: &[NhomStd], lang: Lang) -> String {
    let n = nhan(lang);
    let mut b = format!(
        "<h1>{}</h1>\n<p>{}</p>\n",
        esc_html(n.tieu_de),
        n.mo_ta_html
            .replacen("{}", &tong_std(nhom).to_string(), 1)
            .replacen("{}", &nhom.len().to_string(), 1)
    );
    b.push_str(&format!("<nav>\n<h2>{}</h2>\n<ul>\n", esc_html(n.nav)));
    for g in nhom {
        b.push_str(&format!(
            "<li><a href=\"#std-{}\">std/{}</a> ({})</li>\n",
            esc_html(&g.module),
            esc_html(&g.module),
            (n.dem)(g.items.len())
        ));
    }
    b.push_str("</ul>\n</nav>\n");
    for g in nhom {
        b.push_str(&format!(
            "<section id=\"std-{}\">\n<h2>std/{}</h2>\n",
            esc_html(&g.module),
            esc_html(&g.module)
        ));
        for (_, sig) in &g.items {
            b.push_str(&format!("<h3><code>{}</code></h3>\n", esc_html(sig)));
        }
        b.push_str("</section>\n");
    }
    html_trang_ngon(n.tieu_de, &b, lang.as_str())
}
