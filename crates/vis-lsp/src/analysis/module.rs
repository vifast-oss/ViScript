// SPDX-License-Identifier: Apache-2.0
//! **ST-84 (VD-109)** — completion/hover **module-aware**: tệp chính có trên đĩa ⇒ nạp module (dùng
//! [`modules::load_full_voi_text`]) và đưa item `pub` của module + hàm `std/<module>` đã `use` vào gợi ý.
//!
//! Chỉ **item** (label/kind/detail); `span` không dùng cho completion/hover module. `detail` ghi rõ
//! **nguồn** (`util: fn tinh(x: int) -> int`) để người dùng biết ký hiệu đến từ đâu.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use vis_syntax::Mode;

use vis_hir::symbols::Visibility;

use super::phan_tich::{self, DinhNghiaNgoai, GoiY, KetQua};

#[path = "module/cay.rs"]
mod cay;

use cay::{
    cay_facade_tep, cung_goi_chinh, duong_dich_tu, flatten_ns, la_vis, loc_muc, vis_duoc_thay,
};

/// **ST-100**: cache **item do module phụ sinh ra** (không cache tệp chính — tệp chính luôn phân tích
/// lại từ buffer LSP). Khoá theo `(đường dẫn main, danh sách use địa phương)` + `(mtime,size)` từng tệp
/// phụ; `mtime` đổi ⇒ nạp lại. `didClose` ⇒ `AnalysisHost::dong` xoá cache.
struct MucPhu {
    path: PathBuf,
    mtime: Option<SystemTime>,
    size: u64,
}

pub(super) struct MucModule {
    pub(super) use_dp: Vec<PathBuf>,
    binds: Vec<vis_syntax::use_spec::UseBinding>,
    phu: Vec<MucPhu>,
    pub(super) items: Vec<GoiY>,
    ns_goi_y: Vec<(String, Vec<GoiY>)>,
    /// **ST-826**: khai báo cấp tệp của module phụ cho goto xuyên gói.
    pub(super) ngoai: Vec<DinhNghiaNgoai>,
}

/// **ST-868 (VD-894)**: đọc toàn bộ ràng buộc `use`/`from ... use` trong buffer theo mode
/// (`.vish` chỉ đọc vùng khai báo đầu tệp như loader, `.vis` đọc CST đầy đủ).
pub(super) fn use_trong_tep(text: &str, mode: Mode) -> Vec<vis_syntax::use_spec::UseBinding> {
    let parsed = vis_syntax::parse(text, mode);
    if mode == Mode::Command {
        let norm = vis_syntax::lex::normalize_source(text);
        let mut end = 0usize;
        let mut da_gap = false;
        for n in parsed.cst.root.children() {
            match n.kind {
                vis_syntax::NodeKind::CmdKhai => {
                    end = end.max(n.span.end);
                    da_gap = true;
                }
                _ if !da_gap => {}
                _ => break,
            }
        }
        let prefix = norm.get(..end.min(norm.len())).unwrap_or("");
        let po = vis_syntax::parse(prefix, Mode::Script);
        vis_syntax::use_spec::doc_use(&po.cst.root, &po.cst.tokens, &po.text)
    } else {
        vis_syntax::use_spec::doc_use(&parsed.cst.root, &parsed.cst.tokens, &parsed.text)
    }
}

/// Các module **địa phương** được nhập trong buffer (`./`, `../`, tên tương đối trần) — đủ để
/// phát hiện đổi cấu trúc module mà không nạp lại.
///
/// **VS3-7**: `pub(super)` để `chan_doan` dùng làm đường dự phòng khi không nạp được cả cây module
/// (vẫn nhận ra tài liệu phụ trực tiếp đang mở).
pub(super) fn use_dia_phuong(text: &str, dir: &Path, mode: Mode) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for b in use_trong_tep(text, mode) {
        let first = b.path.first().map(String::as_str).unwrap_or("");
        if first == "std" || first == "pkg" || first.is_empty() {
            continue;
        }
        let mut path = dir.to_path_buf();
        for seg in &b.path {
            match seg.as_str() {
                "." => {}
                s => path.push(s),
            }
        }
        let p_vis = path.with_extension("vis");
        let p_vish = path.with_extension("vish");
        let chon = if mode == Mode::Command {
            if p_vish.is_file() || !p_vis.is_file() {
                p_vish
            } else {
                p_vis
            }
        } else if p_vis.is_file() || !p_vish.is_file() {
            p_vis
        } else {
            p_vish
        };
        if !out.contains(&chon) {
            out.push(chon);
        }
    }
    out.sort();
    out.dedup();
    out
}

fn phu_con_nguyen(phu: &[MucPhu]) -> bool {
    phu.iter().all(|m| {
        std::fs::metadata(&m.path)
            .map(|x| x.modified().ok() == m.mtime && x.len() == m.size)
            .unwrap_or(false)
    })
}

/// Tên hiển thị gọn cho `Ty` (`list[str]`, `Result[(), str]`, …) — dùng cho detail hàm `std/<module>`.
fn ten_ty(t: vis_hir::stdlib::Ty) -> &'static str {
    t.ten()
}

fn goi_y_std(m: &str, f: &vis_hir::stdlib::StdFn) -> Option<GoiY> {
    let label = f.name.strip_prefix(&format!("{m}."))?;
    let ps: Vec<String> = f
        .params
        .iter()
        .enumerate()
        .map(|(i, t)| format!("{}: {}", (b'a' + i as u8) as char, ten_ty(*t)))
        .collect();
    Some(GoiY {
        label: label.to_string(),
        kind: 3,
        detail: Some(format!(
            "std/{m}: fn {}({}) -> {}",
            label,
            ps.join(", "),
            ten_ty(f.ret)
        )),
    })
}

/// Phân tích tệp **có trên đĩa** kèm item module + hàm `std/<module>` đã `use`; `None` nếu nạp lỗi.
///
/// **ST-100**: tệp chính luôn phân tích lại từ `text`; chỉ **item do module phụ** được cache khi danh
/// sách `use ./…` và `(mtime,size)` của mọi tệp phụ không đổi.
pub(crate) fn phan_tich_module(
    path: &Path,
    text: &str,
    mode: Mode,
    cache: &mut HashMap<PathBuf, MucModule>,
    load: &mut vis_loader::modules::LoadState,
) -> Option<KetQua> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let use_now = use_dia_phuong(text, dir, mode);
    let binds = use_trong_tep(text, mode);
    let khoa = path.to_path_buf();
    if let Some((items, ngoai, ns_goi_y)) = cache.get(&khoa).and_then(|m| {
        (m.use_dp == use_now && m.binds == binds && phu_con_nguyen(&m.phu))
            .then(|| (m.items.clone(), m.ngoai.clone(), m.ns_goi_y.clone()))
    }) {
        let mut kq = phan_tich::phan_tich(text, mode);
        let mut da: HashSet<String> = kq.items.iter().map(|g| g.label.clone()).collect();
        for g in items {
            if da.insert(g.label.clone()) {
                kq.items.push(g);
            }
        }
        kq.dinh_nghia_ngoai = ngoai;
        kq.ns_goi_y = ns_goi_y;
        return Some(kq);
    }
    let l =
        vis_loader::modules::load_full_voi_text_trang_thai(path.to_str()?, text, true, true, load)
            .ok()?;
    let mut kq = phan_tich::phan_tich(text, mode);
    let ten_chinh = path.file_name()?.to_string_lossy().to_string();
    let main_can = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let main_owner = l
        .files
        .iter()
        .find(|f| f.path == main_can)
        .map(|f| f.owner.clone())
        .unwrap_or_default();
    let mut da: HashSet<String> = kq.items.iter().map(|g| g.label.clone()).collect();
    let mut phu_items: Vec<GoiY> = Vec::new();
    let mut ns_goi_y: Vec<(String, Vec<GoiY>)> = Vec::new();
    // 1) **ST-868 (VD-894)**: chỉ `from <module> use ...` mới đưa tên trần vào completion; `use`
    //    thường ràng namespace (`alias.` — thành viên lưu ở `ns_goi_y`), không rò item module phụ.
    //    **ST-880d (ADR-033)**: `pub(pkg)` chỉ lộ khi cùng gói `ChuSoHuu` (`main_owner`).
    for b in &binds {
        let root = b.path.first().map(String::as_str).unwrap_or("");
        let alias = b.local_name();
        match b.mode {
            vis_syntax::use_spec::UseMode::Namespace => {
                let (members, detail) = if root == "std" {
                    let m = b.path.get(1).cloned().unwrap_or_default();
                    let mut ds = Vec::new();
                    for f in vis_hir::stdlib::FUNCS.iter() {
                        if f.name.starts_with(&format!("{m}.")) {
                            if let Some(g) = goi_y_std(&m, f) {
                                ds.push(g);
                            }
                        }
                    }
                    (ds, format!("std/{m}"))
                } else {
                    let Some(f) = duong_dich_tu(path, &b.path, &l) else {
                        continue;
                    };
                    let cho_pkg = root != "pkg" && cung_goi_chinh(&l, &f, &main_owner);
                    let cay = cay_facade_tep(&f, &l, 0, &main_owner, cho_pkg);
                    let nguon = f
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let detail = if root == "pkg" {
                        format!("pkg/{nguon}")
                    } else {
                        format!("./{nguon}")
                    };
                    flatten_ns(&alias, &cay, &mut ns_goi_y, cho_pkg);
                    (loc_muc(&cay.items, cho_pkg), detail)
                };
                if da.insert(alias.clone()) {
                    phu_items.push(GoiY {
                        label: alias.clone(),
                        kind: 9,
                        detail: Some(detail),
                    });
                }
                if !ns_goi_y.iter().any(|(a, _)| a == &alias) {
                    ns_goi_y.push((alias, members));
                }
            }
            vis_syntax::use_spec::UseMode::From => {
                let item = b.item.clone().unwrap_or_default();
                let muc = if root == "std" {
                    let m = b.path.get(1).cloned().unwrap_or_default();
                    let full = format!("{m}.{item}");
                    vis_hir::stdlib::FUNCS
                        .iter()
                        .find(|f| f.name == full)
                        .and_then(|f| goi_y_std(&m, f))
                } else {
                    let Some(f) = duong_dich_tu(path, &b.path, &l) else {
                        continue;
                    };
                    let cho_pkg = root != "pkg" && cung_goi_chinh(&l, &f, &main_owner);
                    let cay = cay_facade_tep(&f, &l, 0, &main_owner, cho_pkg);
                    cay.items
                        .into_iter()
                        .find(|m| m.goi.label == item && vis_duoc_thay(m.vis, cho_pkg))
                        .map(|m| m.goi)
                };
                if let Some(mut g) = muc {
                    g.label = alias;
                    if da.insert(g.label.clone()) {
                        phu_items.push(g);
                    }
                }
            }
        }
    }
    for g in &phu_items {
        kq.items.push(g.clone());
    }
    kq.ns_goi_y = ns_goi_y.clone();
    // 3) **ST-826**: khai báo cấp tệp của module phụ (goto xuyên gói) — kèm URI + khoảng
    //    trên văn bản **tệp đích** (không dùng span của tệp chính).
    let mut ngoai: Vec<DinhNghiaNgoai> = Vec::new();
    for (i, it) in l.hir.items.iter().enumerate() {
        let rel = l.item_rel.get(i).cloned().unwrap_or_default();
        if rel == ten_chinh {
            continue;
        }
        let Some(vis) = la_vis(it, &l.symbols) else {
            continue;
        };
        let Some(ten) = it.name() else {
            continue;
        };
        let Some(f) = l.files.iter().find(|f| f.rel == rel) else {
            continue;
        };
        if vis == Visibility::Package && f.owner != main_owner {
            continue;
        }
        let goc = it.span();
        if goc.start >= goc.end || goc.end > f.text.len() {
            continue;
        }
        let span = super::dinh_nghia::thu_hep_ten(&f.text, ten, goc);
        if span.start >= span.end || span.end > f.text.len() {
            continue;
        }
        let ((l0, c0), (l1, c1)) = super::vi_tri::khoang(&f.text, span);
        ngoai.push(DinhNghiaNgoai {
            ten: ten.to_string(),
            uri: crate::duong_thanh_uri(&f.path, cfg!(windows)),
            range: (l0, c0, l1, c1),
        });
    }
    kq.dinh_nghia_ngoai = ngoai.clone();
    // Chỉ giữ tệp phụ (tệp chính lấy từ buffer) + mtime/size hiện tại.
    let mut phu = Vec::new();
    for f in &l.files {
        if f.rel == ten_chinh {
            continue;
        }
        if let Ok(meta) = std::fs::metadata(&f.path) {
            phu.push(MucPhu {
                path: f.path.clone(),
                mtime: meta.modified().ok(),
                size: meta.len(),
            });
        }
    }
    // Gộp chẩn đoán module-aware (l.diags) vào kq.ds nếu thiếu (ST-399c).
    let ten_chinh = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    for (rel, d) in &l.diags {
        if rel != &ten_chinh {
            continue;
        }
        let da_co = kq.ds.iter().any(|x| {
            x.ma == d.code.short && x.span.start == d.span.start && x.span.end == d.span.end
        });
        if da_co {
            continue;
        }
        kq.ds.push(phan_tich::ChanDoan {
            span: d.span,
            ma: d.code.short,
            severity: match d.code.severity {
                vis_diag::Severity::Error => 1,
                vis_diag::Severity::Warning => 2,
            },
            message: d
                .message
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t"),
            msg_id: d.msg_id,
            msg_args: d.args.clone(),
            suggestion: d.suggestion.clone(),
        });
    }
    kq.ds
        .sort_by(|a, b| a.span.start.cmp(&b.span.start).then(a.ma.cmp(b.ma)));

    cache.insert(
        khoa,
        MucModule {
            use_dp: use_now,
            binds,
            phu,
            items: phu_items,
            ns_goi_y,
            ngoai,
        },
    );
    Some(kq)
}

/// Phân tích theo URI: tệp có trên đĩa ⇒ module-aware; ngược lại đường **một tệp** như trước.
pub(crate) fn phan_tich_uri(
    uri: &str,
    text: &str,
    mode: Mode,
    cache: &mut HashMap<PathBuf, MucModule>,
    load: &mut vis_loader::modules::LoadState,
) -> KetQua {
    if let Some(p) = super::uri_thanh_duong(uri).filter(|p| Path::new(p).is_file()) {
        if let Some(mut kq) = phan_tich_module(Path::new(&p), text, mode, cache, load) {
            // **ST-835** — EOL thật của buffer cho quick-fix (text đã chuẩn hoá CRLF→LF).
            kq.eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
            return kq;
        }
    }
    let mut kq = phan_tich::phan_tich(text, mode);
    kq.eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    kq
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **ST-84**: nạp module cho 5 tệp nhỏ **< 100 ms** (đo **trong tiến trình**, không tính spawn);
    /// mỗi tệp có `use ./util` và `util.vis` `pub fn` — kiểm luôn item module xuất hiện.
    /// **ST-164 (VD-159)**: đo **min của 5 vòng** (mỗi vòng nạp nguội thật); ngưỡng 100 ms giữ nguyên.
    #[test]
    fn hieu_nang_nap_module_5_tep() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DEM: AtomicUsize = AtomicUsize::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vis-mod-perf-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("tmp");
        std::fs::write(
            d.join("util.vis"),
            "pub fn tinh(x: int) -> int:\n    return x + 1\n",
        )
        .expect("ghi util");
        let src = "from ./util use tinh\n\nfn main():\n    print(tinh(1))\n";
        let tep: Vec<std::path::PathBuf> = (0..5)
            .map(|i| {
                let p = d.join(format!("t{i}.vis"));
                std::fs::write(&p, src).expect("ghi");
                p
            })
            .collect();
        // **ST-164**: 5 vòng, lấy **min**; mỗi vòng dọn cache ⇒ cả 5 vòng đều nạp **nguội** thật
        // (không dọn thì vòng 2..5 ăn cache ST-100, min ≈ 0 và phép đo vô nghĩa).
        let mut min_ms: u128 = u128::MAX;
        let mut cache = HashMap::new();
        let mut load = vis_loader::modules::LoadState::default();
        for vong in 1..=5 {
            cache.clear();
            let t = std::time::Instant::now();
            for p in &tep {
                let kq = phan_tich_module(p, src, Mode::Script, &mut cache, &mut load)
                    .expect("nạp module");
                assert!(
                    kq.items.iter().any(|g| g.label == "tinh"),
                    "thiếu item module: {}",
                    p.display()
                );
            }
            let ms = t.elapsed().as_millis();
            eprintln!("ST-164 nạp module 5 tệp: vòng {vong} = {ms} ms");
            min_ms = min_ms.min(ms);
        }
        eprintln!("ST-164 nạp module 5 tệp: min 5 vòng = {min_ms} ms");
        assert!(min_ms < 100, "nạp module 5 tệp mất {min_ms} ms (≥ 100 ms)");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **ST-100**: sau lần đầu, một lần phân tích **5 tệp phụ nhỏ** phải **< 2 ms** (đo **trong tiến
    /// trình**, min **3 vòng** — không wall-clock dưới tải //; bài học ST-84). Cache `(mtime,size)`.
    ///
    /// **ST-296 (test/harness)**: dưới tải ≥20, min-3 từng đo **2,134 ms** (đỏ oan) do scheduler
    /// chen giữa các vòng. Đo **median 9 vòng** sau 2 lượt warmup, ngưỡng **10 ms** (4,7× biên so
    /// với số đo tải cao; vẫn bắt hồi quy cache lớn hơn 10 ms). Không `#[ignore]`.
    #[test]
    fn hieu_nang_cache_5_tep_duoi_2ms() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DEM: AtomicUsize = AtomicUsize::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vis-mod-cache-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("tmp");
        for i in 0..5 {
            std::fs::write(
                d.join(format!("u{i}.vis")),
                format!("pub fn f{i}(x: int) -> int:\n    return x + {i}\n"),
            )
            .expect("ghi phụ");
        }
        let src =
            "use ./u0\nuse ./u1\nuse ./u2\nuse ./u3\nuse ./u4\n\nfn main():\n    print(u0.f0(1))\n";
        let p = d.join("m.vis");
        std::fs::write(&p, src).expect("ghi chính");
        // 2 lượt warmup: nạp module + cache `(mtime,size)` ổn định trước khi đo.
        let mut cache = HashMap::new();
        let mut load = vis_loader::modules::LoadState::default();
        for _ in 0..2 {
            assert!(phan_tich_module(&p, src, Mode::Script, &mut cache, &mut load).is_some());
        }
        let mut ds: Vec<f64> = Vec::with_capacity(9);
        for _ in 0..9 {
            let t = std::time::Instant::now();
            let kq =
                phan_tich_module(&p, src, Mode::Script, &mut cache, &mut load).expect("nạp module");
            assert!(kq.items.iter().any(|g| g.label == "u0"));
            ds.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        ds.sort_by(|a, b| a.partial_cmp(b).expect("không NaN"));
        let trung_vi = ds[ds.len() / 2];
        let nho_nhat = ds[0];
        eprintln!(
            "ST-100 cache: 5 tệp phụ — median 9 vòng = {trung_vi:.3} ms (min {nho_nhat:.3} ms)"
        );
        assert!(
            trung_vi < 10.0,
            "cache 5 tệp median {trung_vi:.3} ms ≥ 10 ms (min {nho_nhat:.3} ms)"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
