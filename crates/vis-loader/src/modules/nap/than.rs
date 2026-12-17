// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — load_full* tách cơ cấu từ `modules/nap.rs`.
use super::*;

pub(crate) fn load_full_voi(
    main: &str,
    text_chinh: Option<&str>,
    cho_ngoai: bool,
    kiem_kieu: bool,
    main_ao: bool,
    trang_thai: &mut LoadState,
) -> Result<Loaded, LoadError> {
    load_full_voi_tuy_chon(
        main, text_chinh, cho_ngoai, kiem_kieu, main_ao, false, trang_thai,
    )
}

pub(crate) fn load_full_voi_tuy_chon(
    main: &str,
    text_chinh: Option<&str>,
    cho_ngoai: bool,
    kiem_kieu: bool,
    main_ao: bool,
    cho_dev_deps: bool,
    trang_thai: &mut LoadState,
) -> Result<Loaded, LoadError> {
    let main_path = PathBuf::from(main);
    if !main_ao && !main_path.is_file() {
        return Err(LoadError::NotFile(main.to_string()));
    }
    let mode = if main.ends_with(".vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    let main_dir = main_path
        .parent()
        .map(|p| p.to_path_buf())
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from("."));
    // **ST-391b (VD-447 §2 / ADR-001)**: đi ngược cha tìm `vis.lock` (có biên).
    let goc_khoa = tim_goc_khoa(&main_dir);
    let goc_du_an = tim_goc_du_an(&main_dir);
    let khoa = doc_khoa_v4(&goc_khoa);
    let mut n = Nap {
        mode,
        main: chuan_hoa(&main_path),
        main_dir: main_dir.clone(),
        goc_khoa: goc_khoa.clone(),
        goc_du_an,
        symbols: Symbols::default(),
        types: TypeTable::new(),
        files: Vec::new(),
        items: Vec::new(),
        item_rel: Vec::new(),
        stmts: Vec::new(),
        span: Span::new(0, 0),
        mod_cua_rel: BTreeMap::new(),
        diags: Vec::new(),
        deps: Vec::new(),
        mau: BTreeMap::new(),
        pub_types: BTreeMap::new(),
        pub_newtypes: BTreeMap::new(),
        pub_traits: BTreeMap::new(),
        pub_items: BTreeMap::new(),
        pub_ns: BTreeMap::new(),
        mod_owner: BTreeMap::new(),
        cho_ngoai,
        main_text: text_chinh.map(str::to_string),
        file_id: 0,
        file_rel: Vec::new(),
        trang_thai,
        cho_dev_deps,
        khoa,
        goi_goc: BTreeMap::new(),
        goi_da_kiem: BTreeSet::new(),
    };
    n.tham(&main_path, 0);
    let rel_chinh = n.rel_cho(&n.main);
    let hir = Hir {
        items: std::mem::take(&mut n.items),
        stmts: std::mem::take(&mut n.stmts),
        span: n.span,
    };
    // `check` **một** lần trên HIR hợp nhất; quy chẩn đoán về tệp có item chứa span.
    let kq = if kiem_kieu {
        check(&hir, &n.symbols, &n.types)
    } else {
        vis_types::tyck::CheckOutput {
            diags: Vec::new(),
            types_of_expr: Vec::new(),
            file_expr_types: Vec::new(),
            item_types: Vec::new(),
            rec_ghi: std::collections::HashMap::new(),
        }
    };
    let item_rel = n.item_rel.clone();
    for d in &kq.diags {
        // **ST-114b**: file-id do lex/parse gắn (ST-114a) quyết định tệp; chỉ fallback heuristic
        // span khi `file_id` ngoài bảng (không bao giờ xảy ra với mã hiện tại — có log cảnh báo).
        let rel = match n.file_rel.get(d.span.file as usize).cloned() {
            Some(r) => r,
            None => {
                eprintln!(
                    "vis: cảnh báo — chẩn đoán {} có file={} ngoài bảng {} tệp; dùng fallback span",
                    d.code.short,
                    d.span.file,
                    n.file_rel.len()
                );
                hir.items
                    .iter()
                    .enumerate()
                    .find(|(_, it)| {
                        let s = span_cua(it);
                        d.span.start >= s.start && d.span.start <= s.end
                    })
                    .map(|(i, _)| {
                        item_rel
                            .get(i)
                            .cloned()
                            .unwrap_or_else(|| rel_chinh.clone())
                    })
                    .unwrap_or_else(|| rel_chinh.clone())
            }
        };
        // **ST-409e (`ADR-014` #143)**: dưới `NamePolicy::Strict`, tầng **hạ** đã báo `VS0301` cho
        // đúng tên chưa phân giải; `tyck` (VD-260) báo lại cùng mã ở cùng `span` ⇒ bỏ bản trùng để
        // người dùng chỉ thấy **một** chẩn đoán cho một lỗi (không đổi mã/`span`/exit code).
        if n.diags
            .iter()
            .any(|(_, x)| x.code.short == d.code.short && x.span == d.span)
        {
            continue;
        }
        // Tyck không có văn bản ⇒ tự tính `dòng:cột` theo **tệp được gán** (ST-25 mục 3).
        let mut d2 = d.clone();
        if let Some(f) = n.files.iter().find(|f| f.rel == rel) {
            // **ST-240 / VD-242 §4 (nợ #178)**: `span` trỏ vào văn bản đã chuẩn hoá CRLF→LF
            // (`parse_file`/`lex_file`), nhưng `f.text` là nội dung thô trên đĩa ⇒ lệch dòng/cột
            // với tệp CRLF. Dùng cùng bản chuẩn hoá để tính vị trí (`check`, `--json`, `run`).
            let norm = vis_syntax::lex::normalize_source(&f.text);
            let (line, col) = vi_tri(&norm, d2.span);
            d2.line = line;
            d2.col = col;
        }
        n.diags.push((rel, d2));
    }
    Ok(Loaded {
        main: n.main,
        goc_khoa: n.goc_khoa,
        file_rel: n.file_rel,
        files: n.files,
        hir,
        symbols: n.symbols,
        types: n.types,
        diags: n.diags,
        deps: n.deps,
        item_rel,
        rec_ghi: kq.rec_ghi,
    })
}
