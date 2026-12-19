// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-878 (VD-904)** — `bench fn` + `vis bench`: đo micro-benchmark tất định.
//!
//! `bench fn <tên>():` là từ khoá mềm cấp tệp (giống `test fn`), chỉ chạy qua `vis bench`.
//! Mỗi mẫu là một tiến trình con `vis run` trên **chính đường dẫn tệp gốc** (giữ `use ./`,
//! `vis.lock`, `pub(pkg)`), với một `fn main` sinh tự động:
//!
//! ```text
//! use std/time                      # chỉ thêm khi tệp chưa import
//! fn main():
//!     for __vis_bw in 0..<warmup>:  <bench>()
//!     let __vis_t0 = time.monotonic_ns()
//!     for __vis_bi in 0..<iters>:   <bench>()
//!     print("__VIS_BENCH_NS__=" + str(time.monotonic_ns() - __vis_t0))
//! ```
//!
//! Đo **bên trong** tiến trình nên không tính thời gian nạp/khởi động; `--iters` cố định ⇒
//! cùng số vòng trên mọi mẫu; không `--iters` ⇒ hiệu chỉnh một lần tới ~50 ms/mẫu rồi lấy
//! `samples` mẫu, báo `min`/`median`/`mean` (ns/vòng). Thứ tự bench = thứ tự tệp (sắp xếp) rồi
//! thứ tự khai báo — ổn định giữa các lần chạy.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use vis_core::json;
use vis_core::value::Value;

use vis_syntax::{Kind, Mode, NodeKind, Span};

/// Thời lượng mục tiêu cho một mẫu khi tự hiệu chỉnh số vòng (50 ms).
const MUC_TIEU_NS: u64 = 50_000_000;
/// Trần số vòng tự hiệu chỉnh (chống treo với bench rỗng).
const TRAN_ITERS: u64 = 50_000_000;
/// Trần an toàn cho mỗi mẫu.
const TRAN_SAMPLES: u64 = 10_000;

fn usage_text() -> String {
    let mut s = String::new();
    s.push_str("dùng: vis bench [--interp] [--strict-caps|--no-strict-caps] [--cap <spec>] [--lang vi|en|ja|zh|ko] [--filter <substr>] [--list] [--json] [--json-out <path>] [--compare <baseline.json>] [--threshold <pct>] [--warmup <N>] [--iters <N>] [--samples <N>] [thư mục|tệp]\n");
    s.push_str("  --warmup <N>: số vòng khởi động trước mỗi mẫu (mặc định 2)\n");
    s.push_str("  --iters <N>: số vòng cố định mỗi mẫu; bỏ trống ⇒ tự hiệu chỉnh tới ~50 ms/mẫu\n");
    s.push_str("  --samples <N>: số mẫu mỗi bench (mặc định 5, tối đa 10000)\n");
    s.push_str("  --list: chỉ in tên bench đã chọn, không chạy\n");
    s.push_str(
        "  --json/--json-out: đầu ra máy đọc; --json-out ghi thêm ra tệp (stdout vẫn bảng)\n",
    );
    s.push_str("  --compare <baseline.json>: đọc baseline (shape --json-out), in delta median_ns ra stderr (không đổi stdout/exit); không đi với --list, không lặp cờ\n");
    s.push_str("  --threshold <pct>: (cần --compare) thoát 1 nếu median_ns tăng quá <pct>% (nhận hậu tố %, vd 10 hoặc 10%); thiếu baseline cũng tính là lỗi; in thêm tổng kết ra stderr\n");
    s
}

fn usage() -> ExitCode {
    eprint!("{}", usage_text());
    ExitCode::from(2)
}

pub(crate) fn usage_ok() -> ExitCode {
    print!("{}", usage_text());
    ExitCode::SUCCESS
}

#[derive(Clone)]
struct Bai {
    tep: PathBuf,
    ten: String,
}

/// **ST-1332 (VD-971)** — lọc bench: không phân biệt hoa/thường; nhiều từ khoảng trắng là AND,
/// mỗi từ khớp tên bench hoặc đường dẫn tệp (giữ tương thích chuỗi rỗng/rỗng-khoảng-trắng cũ).
fn loc_bench(ds: &mut Vec<Bai>, q: &str) {
    let ql = q.to_lowercase();
    let terms: Vec<String> = ql.split_whitespace().map(str::to_string).collect();
    ds.retain(|b| {
        let ten = b.ten.to_lowercase();
        let duong = b.tep.display().to_string().to_lowercase();
        if terms.is_empty() {
            ten.contains(&ql) || duong.contains(&ql)
        } else {
            terms.iter().all(|t| ten.contains(t) || duong.contains(t))
        }
    });
}

/// **ST-878** — biến nguồn thành runner benchmark trong **bộ đệm**; `None` nếu không có
/// `bench fn <ten>` ở cấp tệp. Đổi tên `fn main` sẵn có (nếu có) để không trùng `VS0302`.
pub(crate) fn bien_doi_bench_thanh_runner(
    text: &str,
    ten: &str,
    warmup: u64,
    iters: u64,
) -> Option<String> {
    let norm = vis_syntax::lex::normalize_source(text);
    let parsed = vis_syntax::parse(&norm, Mode::Script);
    let cst = &parsed.cst;
    let mut chon: Option<Span> = None;
    let mut main_span: Option<Span> = None;
    for n in cst.root.children() {
        if n.kind == NodeKind::BenchDecl && chon.is_none() {
            let toks: Vec<&vis_syntax::Token> = n.tokens(&cst.tokens).collect();
            let mut idents = toks.iter().filter(|t| t.kind == Kind::Ident);
            if let (Some(_bench_tok), Some(name_tok)) = (idents.next(), idents.next()) {
                if name_tok.text == ten {
                    chon = Some(name_tok.span);
                }
            }
        } else if n.kind == NodeKind::FnDecl && main_span.is_none() {
            let mut sau_fn = false;
            for t in n.tokens(&cst.tokens) {
                if t.kind == Kind::Kw && t.text == "fn" {
                    sau_fn = true;
                } else if sau_fn && t.kind == Kind::Ident && t.text == "main" {
                    main_span = Some(t.span);
                    break;
                }
            }
        }
    }
    let name_span = chon?;
    let ns = namespace_time(&norm).unwrap_or_else(|| "time".to_string());
    let them_import = namespace_time(&norm).is_none();
    let ten_goi = "__vis_bench_than";
    let mut edits: Vec<(usize, usize, String)> =
        vec![(name_span.start, name_span.end, ten_goi.to_string())];
    if let Some(sp) = main_span {
        edits.push((sp.start, sp.end, "__vis_bench_main_goc".to_string()));
    }
    edits.sort_by_key(|e| e.0);
    let mut s = String::with_capacity(norm.len() + 320);
    if them_import {
        s.push_str("use std/time\n");
    }
    let mut pos = 0usize;
    for (start, end, rep) in edits {
        if start < pos || end > norm.len() {
            continue;
        }
        s.push_str(&norm[pos..start]);
        s.push_str(&rep);
        pos = end;
    }
    s.push_str(&norm[pos..]);
    if !s.ends_with('\n') {
        s.push('\n');
    }
    s.push_str(&format!(
        "fn main():\n    for __vis_bw in 0..{warmup}:\n        {ten_goi}()\n    let __vis_t0 = {ns}.monotonic_ns()\n    for __vis_bi in 0..{iters}:\n        {ten_goi}()\n    let __vis_t1 = {ns}.monotonic_ns()\n    print(\"__VIS_BENCH_NS__=\" + str(__vis_t1 - __vis_t0))\n"
    ));
    Some(s)
}

/// Tên namespace của `std/time` nếu tệp đã import (dạng `use std/time [as X]`), nếu không `None`.
fn namespace_time(src: &str) -> Option<String> {
    for line in src.lines() {
        let l = line.trim();
        let Some(rest) = l.strip_prefix("use ") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(sau) = rest.strip_prefix("std/time") else {
            continue;
        };
        let sau = sau.trim_start();
        if sau.is_empty() || sau.starts_with('#') {
            return Some("time".to_string());
        }
        if let Some(alias) = sau.strip_prefix("as ") {
            if let Some(t) = alias.split_whitespace().next() {
                if t.chars()
                    .next()
                    .is_some_and(|c| c.is_alphabetic() || c == '_')
                {
                    return Some(t.to_string());
                }
            }
        }
    }
    None
}

/// Tên bench cấp tệp theo thứ tự khai báo (CST).
fn ds_bench(text: &str) -> Vec<String> {
    let norm = vis_syntax::lex::normalize_source(text);
    let out = vis_syntax::parse(&norm, Mode::Script);
    let cst = &out.cst;
    let mut ds = Vec::new();
    for n in cst.root.children() {
        if n.kind != NodeKind::BenchDecl {
            continue;
        }
        let toks: Vec<&vis_syntax::Token> = n.tokens(&cst.tokens).collect();
        let mut idents = toks.iter().filter(|t| t.kind == Kind::Ident);
        if let (Some(_bench), Some(name)) = (idents.next(), idents.next()) {
            ds.push(name.text.clone());
        }
    }
    ds
}

fn gom(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut ds: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    ds.sort();
    for p in ds {
        // **ST-1102**: bỏ qua symlink dưới gốc (tránh vòng/ra ngoài cây); FIFO vẫn vào để báo
        // lỗi tường minh ở bước đọc (ST-1078).
        let Ok(ft) = std::fs::symlink_metadata(&p).map(|m| m.file_type()) else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            let ten = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
            if matches!(ten, ".git" | "target" | "node_modules" | ".vis" | "vendor") {
                continue;
            }
            gom(&p, out);
        } else if p.extension().and_then(|x| x.to_str()) == Some("vis") {
            out.push(p);
        }
    }
}

fn thu_thap(duong: &Path) -> Result<Vec<Bai>, String> {
    let mut tep = Vec::new();
    if duong.is_dir() {
        gom(duong, &mut tep);
    } else if duong.is_file() {
        tep.push(duong.to_path_buf());
    } else {
        return Err(format!("không tìm thấy `{}`", duong.display()));
    }
    let mut bai = Vec::new();
    for p in tep {
        let text = crate::cli::fmt::doc_tep_chuoi(&p, crate::cli::fmt::TRAN_STDIN_BYTES)
            .map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
        for ten in ds_bench(&text) {
            bai.push(Bai {
                tep: p.clone(),
                ten,
            });
        }
    }
    Ok(bai)
}

/// **ST-1084** — giữ tối đa `max` byte đầu (`duoi=false`) hoặc đuôi (`duoi=true`) của ống
/// con; luôn đọc tới EOF để con không bị chặn ghi.
fn doc_ong<R: std::io::Read>(mut r: R, duoi: bool, max: usize) -> Vec<u8> {
    let mut keep = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match r.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if duoi {
                    keep.extend_from_slice(&buf[..n]);
                    if keep.len() > max.saturating_mul(2) {
                        let cat = keep.len() - max;
                        keep.drain(..cat);
                    }
                } else if keep.len() < max {
                    let lay = (max - keep.len()).min(n);
                    keep.extend_from_slice(&buf[..lay]);
                }
            }
        }
    }
    if duoi && keep.len() > max {
        let cat = keep.len() - max;
        keep.drain(..cat);
    }
    keep
}

fn chay_mau(
    bai: &Bai,
    vm: bool,
    strict: bool,
    caps: &[String],
    warmup: u64,
    iters: u64,
    lang: Option<vis_diag::Lang>,
) -> Result<u64, String> {
    let mut c = Command::new(std::env::current_exe().unwrap_or_else(|_| PathBuf::from("vis")));
    c.arg("run").arg("--no-cache");
    if !vm {
        c.arg("--interp");
    }
    if strict {
        c.arg("--strict-caps");
    } else {
        c.arg("--no-strict-caps");
    }
    for cap in caps {
        c.arg("--cap").arg(cap);
    }
    if let Some(l) = lang {
        c.arg("--lang").arg(l.as_str());
    }
    c.arg("--bench-entry")
        .arg(&bai.ten)
        .arg("--bench-warmup")
        .arg(warmup.to_string())
        .arg("--bench-iters")
        .arg(iters.to_string())
        .arg(&bai.tep);
    const MAX_ONG: usize = 1024 * 1024;
    let mut con = c
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("không chạy được tiến trình con: {e}"))?;
    let out_p = con.stdout.take();
    let err_p = con.stderr.take();
    let t_out =
        std::thread::spawn(move || out_p.map_or_else(Vec::new, |p| doc_ong(p, true, MAX_ONG)));
    let t_err =
        std::thread::spawn(move || err_p.map_or_else(Vec::new, |p| doc_ong(p, false, MAX_ONG)));
    let status = con
        .wait()
        .map_err(|e| format!("không chờ được tiến trình con: {e}"))?;
    let out_bytes = t_out.join().unwrap_or_default();
    let err_bytes = t_err.join().unwrap_or_default();
    if !status.success() {
        let err = String::from_utf8_lossy(&err_bytes);
        let dong = err
            .lines()
            .find(|l| l.contains("error VS") || l.contains("lỗi"))
            .or_else(|| err.lines().next())
            .unwrap_or("tiến trình con thất bại");
        return Err(dong.trim().to_string());
    }
    let out = String::from_utf8_lossy(&out_bytes);
    for l in out.lines().rev() {
        if let Some(v) = l.trim().strip_prefix("__VIS_BENCH_NS__=") {
            if let Ok(n) = v.trim().parse::<u64>() {
                return Ok(n);
            }
        }
    }
    Err("tiến trình con không in mốc `__VIS_BENCH_NS__`".to_string())
}

fn median(xs: &[u64]) -> u64 {
    let n = xs.len();
    if n == 0 {
        return 0;
    }
    if n % 2 == 1 {
        xs[n / 2]
    } else {
        xs[n / 2 - 1] / 2 + xs[n / 2] / 2 + (xs[n / 2 - 1] % 2 + xs[n / 2] % 2) / 2
    }
}

/// **ST-878**: p95 theo thứ hạng gần nhất (nearest-rank) trên mảng đã sắp — tất định theo mẫu.
fn p95(xs: &[u64]) -> u64 {
    let n = xs.len();
    if n == 0 {
        return 0;
    }
    let idx = (95usize * n).div_ceil(100).saturating_sub(1);
    xs[idx.min(n - 1)]
}

fn esc(s: &str) -> String {
    crate::json_esc::esc(s)
}

/// Một dòng kết quả JSON (object `benchmarks`).
fn json_body(ds: &[KetQua]) -> String {
    let mut cases = String::new();
    for (i, k) in ds.iter().enumerate() {
        if i > 0 {
            cases.push(',');
        }
        let (ok, msg, iters, samples, min, med, p95, max, mean) = match &k.kq {
            Ok(m) => (
                true,
                String::new(),
                m.iters,
                m.samples,
                m.min,
                m.median,
                m.p95,
                m.max,
                m.mean,
            ),
            Err(e) => (false, e.clone(), 0, 0, 0, 0, 0, 0, 0),
        };
        cases.push_str(&format!(
            "{{\"name\":\"{}\",\"file\":\"{}\",\"ok\":{},\"iters\":{},\"samples\":{},\"min_ns\":{},\"median_ns\":{},\"p95_ns\":{},\"max_ns\":{},\"mean_ns\":{},\"message\":\"{}\"}}",
            esc(&k.ten),
            esc(&k.tep.display().to_string()),
            ok,
            iters,
            samples,
            min,
            med,
            p95,
            max,
            mean,
            esc(&msg)
        ));
    }
    let ok = ds.iter().filter(|k| k.kq.is_ok()).count();
    format!(
        "{{\"total\":{},\"ok\":{},\"failed\":{},\"benchmarks\":[{cases}]}}\n",
        ds.len(),
        ok,
        ds.len() - ok
    )
}

struct So {
    iters: u64,
    samples: u64,
    min: u64,
    median: u64,
    p95: u64,
    max: u64,
    mean: u64,
}

struct KetQua {
    ten: String,
    tep: PathBuf,
    kq: Result<So, String>,
}

/// **ST-1187 (VD-927 0.8-C)** — đọc baseline từ `--json-out` (shape `benchmarks[]`
/// `{name,file,ok,median_ns,...}`) qua decoder JSON sẵn có (không thêm dep). Field lạ bỏ qua;
/// entry hỏng cấu trúc/thiếu `median_ns`/trùng `(file,name)` ⇒ lỗi (exit 2).
fn doc_baseline(path: &str) -> Result<BTreeMap<(String, String), u64>, String> {
    let text =
        vis_core::host::fsio::doc_chuoi_thuong_co_tran(Path::new(path), 16 * 1024 * 1024, true)
            .map_err(|e| format!("không đọc được baseline `{path}`: {e}"))?;
    let v = json::decode(&text)
        .map_err(|e| format!("baseline `{path}` không phải JSON hợp lệ: {e}"))?;
    let Value::Map(root) = v else {
        return Err(format!("baseline `{path}`: gốc phải là object JSON"));
    };
    let bench_v = root.iter().find_map(|(k, v)| match k {
        Value::Str(s) if s == "benchmarks" => Some(v),
        _ => None,
    });
    let Some(Value::List(items)) = bench_v else {
        return Err(format!("baseline `{path}`: thiếu `benchmarks` (mảng)"));
    };
    let mut out = BTreeMap::new();
    for (idx, it) in items.iter().enumerate() {
        let Value::Map(m) = it else {
            return Err(format!(
                "baseline `{path}`: `benchmarks[{idx}]` không phải object"
            ));
        };
        let (mut name, mut file, mut median, mut ok) =
            (None::<String>, None::<String>, None::<u64>, None::<bool>);
        for (k, v) in m.iter() {
            let Value::Str(ks) = k else { continue };
            match ks.as_str() {
                "name" => {
                    if let Value::Str(s) = v {
                        name = Some(s.clone());
                    }
                }
                "file" => {
                    if let Value::Str(s) = v {
                        file = Some(s.clone());
                    }
                }
                "median_ns" => {
                    if let Value::Int(n) = v {
                        if *n >= 0 {
                            median = Some(*n as u64);
                        }
                    }
                }
                "ok" => {
                    if let Value::Bool(b) = v {
                        ok = Some(*b);
                    }
                }
                _ => {}
            }
        }
        let (Some(name), Some(file)) = (name, file) else {
            return Err(format!(
                "baseline `{path}`: `benchmarks[{idx}]` thiếu `name`/`file` hợp lệ"
            ));
        };
        if ok == Some(false) {
            continue;
        }
        let Some(median) = median else {
            return Err(format!(
                "baseline `{path}`: `benchmarks[{idx}]` thiếu `median_ns` hợp lệ"
            ));
        };
        if median == 0 {
            continue;
        }
        if out.insert((file, name.clone()), median).is_some() {
            return Err(format!("baseline `{path}`: trùng `{name}` (file trùng)"));
        }
    }
    Ok(out)
}

/// In delta median_ns ra **stderr** cho từng bench đo được; stdout/exit giữ nguyên.
/// Kết quả so sánh baseline cho `--threshold` (ST-1400).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct SoSanh {
    /// Số benchmark hiện tại không có mục tương ứng trong baseline.
    thieu: usize,
    /// Số benchmark vượt ngưỡng hồi quy (khi có `--threshold`).
    vuot: usize,
    /// Tổng số benchmark đã so (bỏ qua benchmark lỗi chạy — lỗi đó đã làm exit 1).
    da_so: usize,
}

/// So sánh kết quả với baseline; trả số liệu cho ngưỡng và in delta ra stderr.
///
/// **ST-1400**: `nguong: Some(pct)` bật chế độ CI — benchmark không có baseline hoặc có
/// `median_ns` tăng quá `pct`% (so với baseline; `old == 0` thì mọi `new > 0` bị coi là vượt)
/// được đếm vào [`SoSanh`] để caller thoát 1. Không có `--threshold` ⇒ giữ nguyên hành vi cũ
/// (chỉ in delta, exit 0 nếu mọi benchmark chạy thành công).
fn in_compare(
    kq: &[KetQua],
    base: &BTreeMap<(String, String), u64>,
    nguong: Option<f64>,
) -> SoSanh {
    // **ST-1187** fallback theo tên chỉ khi duy nhất ở cả hai phía (đổi cwd/đường dẫn).
    let mut ten_kq: BTreeMap<&str, usize> = BTreeMap::new();
    for k in kq {
        *ten_kq.entry(k.ten.as_str()).or_default() += 1;
    }
    let mut ten_base: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, ten) in base.keys() {
        *ten_base.entry(ten.as_str()).or_default() += 1;
    }
    let mut kq_ss = SoSanh::default();
    for k in kq {
        let Ok(m) = &k.kq else { continue };
        kq_ss.da_so += 1;
        let key = (k.tep.display().to_string(), k.ten.clone());
        let hit = base.get(&key).copied().or_else(|| {
            if ten_kq.get(k.ten.as_str()) == Some(&1) && ten_base.get(k.ten.as_str()) == Some(&1) {
                base.iter()
                    .find_map(|((_, ten), old)| (ten == &k.ten).then_some(*old))
            } else {
                None
            }
        });
        match hit {
            Some(old) => {
                let delta = m.median as i128 - old as i128;
                let pct_val = if old == 0 {
                    if m.median == 0 {
                        0.0
                    } else {
                        f64::INFINITY
                    }
                } else {
                    delta as f64 * 100.0 / old as f64
                };
                let pct = if pct_val.is_infinite() {
                    "+inf%".to_string()
                } else {
                    format!("{pct_val:+.2}%")
                };
                let vuot =
                    nguong.is_some_and(|t| if old == 0 { m.median > 0 } else { pct_val > t });
                if vuot {
                    kq_ss.vuot += 1;
                    eprintln!(
                        "so với baseline {} ({}): median_ns {} -> {} ({:+}, {pct}) [VƯỢT NGƯỠNG {}%]",
                        k.ten,
                        k.tep.display(),
                        old,
                        m.median,
                        delta,
                        nguong.unwrap_or(0.0)
                    );
                } else {
                    eprintln!(
                        "so với baseline {} ({}): median_ns {} -> {} ({:+}, {pct})",
                        k.ten,
                        k.tep.display(),
                        old,
                        m.median,
                        delta
                    );
                }
            }
            None => {
                kq_ss.thieu += 1;
                eprintln!(
                    "so với baseline {} ({}): không có baseline",
                    k.ten,
                    k.tep.display()
                );
            }
        }
    }
    kq_ss
}

/// Phân tích `--threshold <pct>`: số thực hữu hạn >= 0, nhận thêm hậu tố `%` (vd `10`, `10.5%`).
fn doc_nguong(gia: &str) -> Result<f64, String> {
    let goc = gia.trim();
    let so = goc.strip_suffix('%').unwrap_or(goc).trim();
    let n = so
        .parse::<f64>()
        .map_err(|_| format!("`--threshold` cần số phần trăm >= 0, được `{gia}`"))?;
    if !n.is_finite() || n < 0.0 {
        return Err(format!(
            "`--threshold` cần số phần trăm hữu hạn >= 0, được `{gia}`"
        ));
    }
    Ok(n)
}

pub fn run(args: &[String]) -> ExitCode {
    let args_vec;
    let args = match crate::cli::du_an::chuan_bi_bench(args) {
        Ok(r) => {
            args_vec = r;
            &args_vec[..]
        }
        Err(e) => {
            eprintln!("vis bench: {e}");
            return ExitCode::from(2);
        }
    };
    let mut vm = true;
    let mut strict = true;
    let mut caps: Vec<String> = Vec::new();
    let mut loc: Option<String> = None;
    let mut list = false;
    let mut json = false;
    let mut json_out: Option<String> = None;
    let mut compare: Option<String> = None;
    let mut nguong: Option<f64> = None;
    let mut warmup: u64 = 2;
    let mut iters: Option<u64> = None;
    let mut samples: u64 = 5;
    let mut lang: Option<vis_diag::Lang> = None;
    let mut duong: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--interp" => vm = false,
            "--strict-caps" => strict = true,
            "--no-strict-caps" => strict = false,
            "--cap" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--cap` cần một đối số");
                    return usage();
                };
                caps.push(v.clone());
                i += 1;
            }
            "--lang" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--lang` cần một đối số");
                    return usage();
                };
                let Some(l) = vis_diag::Lang::parse(v) else {
                    eprintln!("vis bench: `--lang` không hợp lệ: `{v}` (vi|en|ja|zh|ko)");
                    return usage();
                };
                lang = Some(l);
                i += 1;
            }
            a if a.starts_with("--lang=") => {
                let v = &a["--lang=".len()..];
                let Some(l) = vis_diag::Lang::parse(v) else {
                    eprintln!("vis bench: `--lang` không hợp lệ: `{v}` (vi|en|ja|zh|ko)");
                    return usage();
                };
                lang = Some(l);
            }
            "--filter" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--filter` cần chuỗi con");
                    return usage();
                };
                loc = Some(v.clone());
                i += 1;
            }
            "--list" => list = true,
            "--json" => json = true,
            "--json-out" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--json-out` cần đường dẫn tệp");
                    return usage();
                };
                json_out = Some(v.clone());
                i += 1;
            }
            "--compare" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--compare` cần đường dẫn baseline");
                    return usage();
                };
                if v.is_empty() {
                    eprintln!("vis bench: `--compare` cần đường dẫn baseline (rỗng)");
                    return usage();
                }
                if compare.is_some() {
                    eprintln!("vis bench: `--compare` lặp lại");
                    return usage();
                }
                compare = Some(v.clone());
                i += 1;
            }
            "--threshold" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--threshold` cần số phần trăm >= 0");
                    return usage();
                };
                match doc_nguong(v) {
                    Ok(n) => {
                        if nguong.is_some() {
                            eprintln!("vis bench: `--threshold` lặp lại");
                            return usage();
                        }
                        nguong = Some(n);
                    }
                    Err(e) => {
                        eprintln!("vis bench: {e}");
                        return usage();
                    }
                }
                i += 1;
            }
            "--warmup" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--warmup` cần số nguyên >= 0");
                    return usage();
                };
                match v.parse::<u64>() {
                    Ok(n) => warmup = n,
                    Err(_) => {
                        eprintln!("vis bench: `--warmup` cần số nguyên >= 0, được `{v}`");
                        return usage();
                    }
                }
                i += 1;
            }
            "--iters" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--iters` cần số nguyên >= 1");
                    return usage();
                };
                match v.parse::<u64>() {
                    Ok(n) if n >= 1 => iters = Some(n),
                    _ => {
                        eprintln!("vis bench: `--iters` cần số nguyên >= 1, được `{v}`");
                        return usage();
                    }
                }
                i += 1;
            }
            "--samples" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis bench: `--samples` cần số nguyên >= 1");
                    return usage();
                };
                match v.parse::<u64>() {
                    Ok(n) if (1..=TRAN_SAMPLES).contains(&n) => samples = n,
                    _ => {
                        eprintln!(
                            "vis bench: `--samples` cần số nguyên 1..={TRAN_SAMPLES}, được `{v}`"
                        );
                        return usage();
                    }
                }
                i += 1;
            }
            s if s.starts_with("--compare=") => {
                let v = &s["--compare=".len()..];
                if v.is_empty() {
                    eprintln!("vis bench: `--compare` cần đường dẫn baseline (rỗng)");
                    return usage();
                }
                if compare.is_some() {
                    eprintln!("vis bench: `--compare` lặp lại");
                    return usage();
                }
                compare = Some(v.to_string());
            }
            s if s.starts_with("--threshold=") => {
                let v = &s["--threshold=".len()..];
                match doc_nguong(v) {
                    Ok(n) => {
                        if nguong.is_some() {
                            eprintln!("vis bench: `--threshold` lặp lại");
                            return usage();
                        }
                        nguong = Some(n);
                    }
                    Err(e) => {
                        eprintln!("vis bench: {e}");
                        return usage();
                    }
                }
            }
            s if s.starts_with("--") => {
                eprintln!("vis bench: cờ không hỗ trợ `{s}`");
                return usage();
            }
            s => {
                if duong.is_some() {
                    eprintln!("vis bench: chỉ nhận một thư mục/tệp, thừa `{s}`");
                    return usage();
                }
                duong = Some(PathBuf::from(s));
            }
        }
        i += 1;
    }
    if compare.is_some() && list {
        eprintln!("vis bench: `--compare` không đi với `--list`");
        return usage();
    }
    if nguong.is_some() && compare.is_none() {
        eprintln!("vis bench: `--threshold` chỉ dùng cùng `--compare`");
        return usage();
    }
    let baseline = match &compare {
        Some(p) => match doc_baseline(p) {
            Ok(b) => Some(b),
            Err(e) => {
                eprintln!("vis bench: {e}");
                return ExitCode::from(2);
            }
        },
        None => None,
    };
    let duong = duong.unwrap_or_else(|| PathBuf::from("."));
    let mut ds = match thu_thap(&duong) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("vis bench: {e}");
            return ExitCode::from(2);
        }
    };
    if let Some(loc) = &loc {
        loc_bench(&mut ds, loc);
    }
    if list {
        if json {
            let mut s = String::from("{\"benchmarks\":[");
            for (i, b) in ds.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&format!("\"{}\"", esc(&b.ten)));
            }
            s.push_str("]}\n");
            print!("{s}");
        } else {
            for b in &ds {
                println!("{}", b.ten);
            }
        }
        return ExitCode::SUCCESS;
    }
    let mut kq: Vec<KetQua> = Vec::with_capacity(ds.len());
    for b in &ds {
        let r = (|| -> Result<So, String> {
            let n_iters = match iters {
                Some(n) => n,
                None => {
                    let mot = chay_mau(b, vm, strict, &caps, warmup, 1, lang)?;
                    (MUC_TIEU_NS / mot.max(1)).clamp(1, TRAN_ITERS)
                }
            };
            let mut per: Vec<u64> = Vec::with_capacity(samples as usize);
            for _ in 0..samples {
                let ns = chay_mau(b, vm, strict, &caps, warmup, n_iters, lang)?;
                per.push(ns / n_iters);
            }
            per.sort_unstable();
            let min = *per.first().unwrap_or(&0);
            let med = median(&per);
            let p95 = p95(&per);
            let max = *per.last().unwrap_or(&0);
            let mean = per.iter().sum::<u64>() / samples.max(1);
            Ok(So {
                iters: n_iters,
                samples,
                min,
                median: med,
                p95,
                max,
                mean,
            })
        })();
        if let Err(e) = &r {
            eprintln!("vis bench: `{}` lỗi: {e}", b.ten);
        }
        kq.push(KetQua {
            ten: b.ten.clone(),
            tep: b.tep.clone(),
            kq: r,
        });
    }
    let failed = kq.iter().filter(|k| k.kq.is_err()).count();
    let mut body = String::new();
    for k in &kq {
        match &k.kq {
            Ok(m) => body.push_str(&format!(
                "bench {} ({}): iters={} samples={} min={}ns median={}ns p95={}ns max={}ns mean={}ns\n",
                k.ten,
                k.tep.display(),
                m.iters,
                m.samples,
                m.min,
                m.median,
                m.p95,
                m.max,
                m.mean
            )),
            Err(_) => body.push_str(&format!("bench {} ({}): FAILED\n", k.ten, k.tep.display())),
        }
    }
    let j = json_body(&kq);
    if json {
        print!("{j}");
    } else {
        print!("{body}");
    }
    if let Some(p) = &json_out {
        if let Err(e) = std::fs::write(p, &j) {
            eprintln!("vis bench: không ghi được `{p}`: {e}");
            return ExitCode::from(2);
        }
    }
    let mut so_sanh = SoSanh::default();
    if let Some(base) = &baseline {
        so_sanh = in_compare(&kq, base, nguong);
    }
    if let Some(pct) = nguong {
        if so_sanh.vuot > 0 || so_sanh.thieu > 0 || failed > 0 {
            eprintln!(
                "vis bench: ngưỡng hồi quy {pct}%: FAIL ({} vượt ngưỡng, {} thiếu baseline, {} benchmark lỗi, {} đã so)",
                so_sanh.vuot, so_sanh.thieu, failed, so_sanh.da_so
            );
            return ExitCode::from(1);
        }
        eprintln!(
            "vis bench: ngưỡng hồi quy {pct}%: PASS ({} benchmark)",
            so_sanh.da_so
        );
    }
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
