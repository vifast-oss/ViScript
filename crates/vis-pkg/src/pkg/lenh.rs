// SPDX-License-Identifier: MIT OR Apache-2.0
//! Các lệnh `vis pkg` (`run`/`add`/`install`/`update`/`list`/`remove`/`migrate`) — tách khỏi
//! `pkg.rs` ở `ST-317b`.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use super::semver::{Version, VersionReq};

use super::goi::{ghi_cay, GoiCai, TepCai};
use super::khoa::{ghi_lock, lock_con_thoa, rang_buoc_hieu_luc, roots_tu_lock, tao_khoa};
use super::nguon::{cwd, nap_goi, registry_tu_chon, req_moi_phien_ban, tach_ten, tuy_chon};
use super::{bam, doc_lock, gc, nang_cap_lock, GoiKhoa, LOCK_PHIEN_BAN};

/// Chạy `vis pkg …`; lỗi ⇒ `vis pkg: …` + exit **2** (mẫu `vis cache`, không mã mới).
pub fn run(args: &[String], net: &mut dyn vis_core::host::NetHost) -> ExitCode {
    match chay(args, net) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vis pkg: {e}");
            ExitCode::from(2)
        }
    }
}

pub(crate) fn dung() -> &'static str {
    "dùng: vis pkg add <tên>[@<ver>] [--entry <path>] [--registry <dir|http://host:port|https://host[:port][/path]>] [--registry-key <64-hex>]... | vis pkg install [--locked] | vis pkg update [<tên>] [--registry <dir|http://host:port|https://host[:port][/path]>] [--registry-key <64-hex>]... | vis pkg list [--json] | vis pkg remove <tên> | vis pkg gc [--dry-run] [--lock <path>]... [--root <dir>]... | vis pkg migrate | vis pkg lock [--registry <dir|http://host:port|https://host[:port][/path]>] [--registry-key <64-hex>]... | vis pkg tree [--json] | vis pkg verify"
}

pub(crate) fn chay(args: &[String], net: &mut dyn vis_core::host::NetHost) -> Result<(), String> {
    let Some(lenh) = args.first() else {
        return Err(dung().to_string());
    };
    match lenh.as_str() {
        "add" => lenh_add(&args[1..], net),
        "install" => lenh_install(&args[1..]),
        "update" => lenh_update(&args[1..], net),
        "list" => lenh_list(&args[1..]),
        "remove" => lenh_remove(&args[1..]),
        "gc" => gc::lenh(&args[1..]),
        "migrate" => lenh_migrate(&args[1..]),
        "lock" => lenh_lock(&args[1..], net),
        "tree" => lenh_tree(&args[1..]),
        "verify" => lenh_verify(&args[1..]),
        khac => Err(format!("lệnh lạ `{khac}` — {}", dung())),
    }
}

fn doc_trust_keys(cwd: &std::path::Path) -> Vec<String> {
    let p = cwd.join("vis.toml");
    let Ok(src) = std::fs::read_to_string(&p) else {
        return Vec::new();
    };
    super::vis_toml::parse_vis_toml(&src)
        .map(|t| t.trust_keys)
        .unwrap_or_default()
}

fn http_opts(tc: &super::nguon::TuyChon) -> super::registry_http::HttpOpts {
    super::registry_http::HttpOpts {
        require_sig: tc.require_sig,
        allow_unsigned_local: tc.allow_unsigned_local,
        offline: tc.offline,
    }
}
/// `vis pkg add <tên>[@<ràng buộc>] [--registry <dir>]`.
///
/// **ST-128 (VD-125)**: giải đồ thị bằng [`resolver::Resolver`] — mỗi gói **đúng một** phiên bản,
/// chọn **cao nhất thoả mọi ràng buộc**, quay lui khi xung đột; không giải được ⇒ `VS0704`.
///
/// **ST-129**: ghi `vis.lock` **định dạng 2** — `roots` (ràng buộc **gốc**) + `version_req` của
/// từng gói (ràng buộc **hiệu lực** = AND của mọi ràng buộc trỏ tới nó). Không ghi `@` ⇒ root là
/// `^<phiên bản đã chọn>` (giống "lấy bản mới nhất, ở lại major đó").
pub(crate) fn lenh_add(
    args: &[String],
    net: &mut dyn vis_core::host::NetHost,
) -> Result<(), String> {
    let tc = tuy_chon(args, true)?;
    let Some(spec) = tc.ten.clone() else {
        return Err(format!("thiếu tên gói — {}", dung()));
    };
    let (ten, req_nguoi_dung) = tach_ten(&spec)?;
    let reg = registry_tu_chon(tc.reg.clone())?;
    let cwd = cwd()?;
    let trust = doc_trust_keys(&cwd);
    let khoa_cong = super::nguon::gop_khoa_cong(&tc.khoa, &reg, &trust)?;
    let opts = http_opts(&tc);
    // Đọc lock cũ **trước** khi ghi gì (lock hỏng ⇒ dừng, không nửa vời).
    let khoa_cu = doc_lock(&cwd.join("vis.lock"), false)?;
    let mut roots = roots_tu_lock(&khoa_cu)?;
    // Ràng buộc **tạm** để giải: không ghi `@` ⇒ "mọi phiên bản" rồi sẽ thu về `^<đã chọn>`.
    let req_tam = req_nguoi_dung.clone().unwrap_or_else(req_moi_phien_ban);
    roots.insert(ten.clone(), req_tam);
    // Giải **trước** khi ghi bất cứ thứ gì: xung đột ⇒ không tạo `.vis/`, không sửa `vis.lock`.
    let (giai, ds, checksum_db) = nap_goi(
        &reg,
        &roots,
        tc.entry.as_deref().map(|e| (ten.as_str(), e)),
        &khoa_cong,
        &BTreeMap::new(),
        net,
        &opts,
    )?;
    // Root **ghi vào lock**: `@req` ⇒ đúng req đó; không `@` ⇒ `^<phiên bản đã chọn>`.
    if req_nguoi_dung.is_none() {
        let v = giai
            .get(&ten)
            .ok_or_else(|| format!("lời giải thiếu gói gốc `{ten}`"))?;
        let r = VersionReq::parse(&format!("^{v}"))
            .map_err(|e| format!("không tạo được ràng buộc `^{v}`: {e}"))?;
        roots.insert(ten.clone(), r);
    }
    // 1) blob nội dung + 2) cây cài đặt (sau khi **mọi** manifest hợp lệ).
    ghi_cay(&cwd, &ds)?;
    // 3) lock định dạng 2: `roots` + `version_req` hiệu lực của từng gói.
    let hieu_luc = rang_buoc_hieu_luc(&roots, &ds);
    let mut khoa = tao_khoa(&roots, &ds, &hieu_luc);
    if let Some(db) = checksum_db {
        khoa.checksum_db = Some(db);
    } else if opts.offline {
        khoa.checksum_db = Some("offline".to_string());
    }
    ghi_lock(&cwd.join("vis.lock"), &khoa)
}

/// `vis pkg install` — **chỉ** đọc `vis.lock` + `.vis/store`; không mở registry.
///
/// **ST-129 (VD-125)**: lock hiện có **còn thoả** ⇒ **giữ nguyên byte** (không ghi lại). Lock **định
/// dạng cũ** ⇒ đọc được, **ghi lại định dạng mới** (migration, `version_req` = `=<version>` từng gói).
/// Lock định dạng mới nhưng **không** còn thoả ⇒ lỗi rõ, chỉ đường `vis pkg update` (install không
/// có registry nên **không** tự giải lại).
pub(crate) fn lenh_install(args: &[String]) -> Result<(), String> {
    let mut locked = false;
    let mut loc: Vec<String> = Vec::new();
    for a in args {
        if a == "--locked" {
            locked = true;
        } else {
            loc.push(a.clone());
        }
    }
    let tc = tuy_chon(&loc, false)?;
    if tc.ten.is_some() || tc.entry.is_some() || !tc.khoa.is_empty() {
        return Err(format!("`install` không nhận đối số — {}", dung()));
    }
    if tc.reg.is_some() {
        return Err("`install` không nhận `--registry`".to_string());
    }
    let cwd = cwd()?;
    let lock_path = cwd.join("vis.lock");
    let mut khoa = doc_lock(&lock_path, true)?;
    // ST-410a (ADR-013 §2.2): đối chiếu manifest_hash khi có vis.toml + lock v3 mang hash.
    if locked || khoa.manifest_hash.is_some() {
        kiem_manifest_hash(&cwd, &khoa)?;
    }
    // Migration: lock định dạng cũ ⇒ sinh `version_req` = `=<version>` cho từng gói rồi ghi lại
    // **một lần**; lock định dạng 2 còn thoả ⇒ **không** chạm tệp (byte y hệt).
    let can_ghi = nang_cap_lock(&mut khoa);
    lock_con_thoa(&khoa)?;
    // Kiểm **toàn bộ** blob trước khi chạm `.vis/pkg` (lock hỏng/thiếu blob ⇒ cây giữ nguyên).
    struct GoiLai {
        name: String,
        version: String,
        files: Vec<(String, String)>,
    }
    let mut noi_dung: Vec<GoiLai> = Vec::new();
    for g in &khoa.goi {
        let mut fs = Vec::new();
        for f in &g.files {
            let blob = cwd.join(".vis/store").join(&f.sha256);
            let bytes = std::fs::read(&blob).map_err(|_| {
                format!(
                    "thiếu blob `{}` cho `{}@{}` — chạy `vis pkg add`",
                    f.sha256, g.name, g.version
                )
            })?;
            let text = std::str::from_utf8(&bytes)
                .map_err(|e| format!("blob `{}` không phải UTF-8: {e}", f.sha256))?;
            if bam(text) != f.sha256 {
                return Err(format!("blob `{}` hỏng (băm lệch)", f.sha256));
            }
            fs.push((f.path.clone(), text.to_string()));
        }
        noi_dung.push(GoiLai {
            name: g.name.clone(),
            version: g.version.clone(),
            files: fs,
        });
    }
    for g in noi_dung {
        let dich = cwd.join(".vis/pkg").join(&g.name).join(&g.version);
        let _ = std::fs::remove_dir_all(&dich);
        for (path, text) in g.files {
            let p = dich.join(&path);
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)
                    .map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
            }
            std::fs::write(&p, text.as_bytes())
                .map_err(|e| format!("lỗi ghi `{}`: {e}", p.display()))?;
        }
    }
    if can_ghi {
        ghi_lock(&lock_path, &khoa)?;
    }
    Ok(())
}

/// `vis pkg update [<tên>] [--registry <dir>]`.
///
/// **ST-129 (VD-125)**: **giải lại** từ `roots` của lock (lock cũ ⇒ mỗi gói thành root `=<version>`);
/// gói được chọn lại theo ràng buộc, nội dung đổi ⇒ cài lại + cập nhật sha; ghi lại lock **định dạng
/// mới**.
///
/// **ST-288 (#142)**: có `<tên>` ⇒ **soft pin** các gói khác ở phiên bản đang có — resolver *thử
/// trước* bản đó để gói không liên quan giữ nguyên, nhưng **không** ghim cứng `=<version>`: nếu
/// manifest của gói được update đòi nâng một dep chung thì dep đó được nâng trong phạm vi ràng buộc
/// (thay vì báo `VS0704`/bỏ qua bản mới). Gói không liên quan vẫn giữ phiên bản.
pub(crate) fn lenh_update(
    args: &[String],
    net: &mut dyn vis_core::host::NetHost,
) -> Result<(), String> {
    let tc = tuy_chon(args, true)?;
    if tc.entry.is_some() {
        return Err("`update` không nhận `--entry`".to_string());
    }
    let cwd = cwd()?;
    let lock_path = cwd.join("vis.lock");
    let khoa_cu = doc_lock(&lock_path, true)?;
    if let Some(t) = &tc.ten {
        if !khoa_cu.goi.iter().any(|g| &g.name == t) {
            return Err(format!("chưa cài gói `{t}` — không có trong `vis.lock`"));
        }
    }
    let reg = registry_tu_chon(tc.reg.clone())?;
    let trust = doc_trust_keys(&cwd);
    let khoa_cong = super::nguon::gop_khoa_cong(&tc.khoa, &reg, &trust)?;
    let opts = http_opts(&tc);
    let roots = roots_tu_lock(&khoa_cu)?;
    // **ST-288 (#142)**: soft pin (không hard pin) — xem doc hàm. Gói được update **không** ưu tiên.
    let mut uu_tien: BTreeMap<String, Version> = BTreeMap::new();
    if let Some(t) = &tc.ten {
        for g in &khoa_cu.goi {
            if &g.name != t {
                if let Ok(v) = Version::parse(&g.version) {
                    uu_tien.insert(g.name.clone(), v);
                }
            }
        }
    }
    // Giải **lại** toàn bộ (tất định) rồi so với lock cũ để biết gói nào đổi.
    let (giai, ds, checksum_db) = nap_goi(&reg, &roots, None, &khoa_cong, &uu_tien, net, &opts)?;
    let cu: BTreeMap<&str, &GoiKhoa> = khoa_cu.goi.iter().map(|g| (g.name.as_str(), g)).collect();
    let mut doi = khoa_cu.can_migrate() || khoa_cu.roots.is_empty();
    let mut can_cai: Vec<GoiCai> = Vec::new();
    for g in &ds {
        let v = giai.get(&g.name).map(|v| v.to_string()).unwrap_or_default();
        match cu.get(g.name.as_str()) {
            Some(c) if c.version == g.version && c.sha256 == g.sha256 => {
                println!("không đổi {} {}", g.name, g.version);
            }
            _ => {
                println!("đã cập nhật {} {}", g.name, g.version);
                can_cai.push(GoiCai {
                    name: g.name.clone(),
                    version: g.version.clone(),
                    entry: g.entry.clone(),
                    sha256: g.sha256.clone(),
                    files: g
                        .files
                        .iter()
                        .map(|f| TepCai {
                            path: f.path.clone(),
                            sha256: f.sha256.clone(),
                            noi_dung: f.noi_dung.clone(),
                        })
                        .collect(),
                    deps: g.deps.clone(),
                    sig: g.sig.clone(),
                });
                let _ = v;
                doi = true;
            }
        }
    }
    if !can_cai.is_empty() {
        ghi_cay(&cwd, &can_cai)?;
    }
    let hieu_luc = rang_buoc_hieu_luc(&roots, &ds);
    let mut khoa = tao_khoa(&roots, &ds, &hieu_luc);
    if let Some(db) = checksum_db {
        khoa.checksum_db = Some(db);
    } else if opts.offline {
        khoa.checksum_db = Some("offline".to_string());
    }
    if doi {
        ghi_lock(&lock_path, &khoa)?;
    }
    Ok(())
}

/// `vis pkg list [--json]` — không cờ: `tên ver sha256[:12]` (giữ nguyên); `--json`:
/// `{"packages":[{name,version,entry,sha256}]}` sắp theo **tên byte-order**.
pub(crate) fn lenh_list(args: &[String]) -> Result<(), String> {
    let json_ra = args.iter().any(|a| a == "--json");
    let args: Vec<String> = args
        .iter()
        .filter(|a| a.as_str() != "--json")
        .cloned()
        .collect();
    let tc = tuy_chon(&args, false)?;
    if tc.ten.is_some() || tc.reg.is_some() || tc.entry.is_some() || !tc.khoa.is_empty() {
        return Err(format!("`list` không nhận đối số — {}", dung()));
    }
    let cwd = cwd()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?.goi;
    if json_ra {
        let mut out = String::from("{\"packages\":[");
        for (i, p) in khoa.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            // **ST-129 (VD-125)**: thêm `version_req`; lock cũ chưa có ⇒ in `=<version>` (giá trị
            // hiệu lực khi migrate) để đầu ra **không phụ thuộc** việc lock đã migrate hay chưa.
            let req = p
                .version_req
                .clone()
                .unwrap_or_else(|| format!("={}", p.version));
            out.push_str(&format!(
                "{{\"name\":\"{}\",\"version\":\"{}\",\"version_req\":\"{}\",\"entry\":\"{}\",\"sha256\":\"{}\"}}",
                crate::json_esc::esc(&p.name),
                crate::json_esc::esc(&p.version),
                crate::json_esc::esc(&req),
                crate::json_esc::esc(p.entry.as_deref().unwrap_or("")),
                crate::json_esc::esc(&p.sha256)
            ));
        }
        out.push_str("]}");
        println!("{out}");
        return Ok(());
    }
    for p in &khoa {
        println!(
            "{} {} {}",
            p.name,
            p.version,
            &p.sha256[..12.min(p.sha256.len())]
        );
    }
    Ok(())
}

/// `vis pkg remove <tên>` — xoá mục trong `vis.lock` + cây `.vis/pkg/<tên>/<ver>`; blob trong
/// `.vis/store` chỉ xoá khi **không** gói còn lại nào dùng. **Không** sửa `vis.toml`, không mạng.
pub(crate) fn lenh_remove(args: &[String]) -> Result<(), String> {
    if args.len() != 1 {
        return Err(format!("`remove` cần đúng **một** tên gói — {}", dung()));
    }
    let ten = &args[0];
    if ten.starts_with('-') {
        return Err(format!("cờ lạ `{ten}` — {}", dung()));
    }
    let cwd = cwd()?;
    let khoa_path = cwd.join("vis.lock");
    let mut khoa = doc_lock(&khoa_path, true)?;
    let Some(pos) = khoa.goi.iter().position(|g| g.name == *ten) else {
        return Err(format!("chưa cài gói `{ten}` — không có trong `vis.lock`"));
    };
    let goi = khoa.goi.remove(pos);
    // **ST-129**: bỏ cả ràng buộc gốc (nếu là gói người dùng đòi) — lock vẫn nhất quán.
    khoa.roots.remove(ten);
    // Blob còn dùng bởi gói khác (so **sha**, không theo tên).
    let con_dung: BTreeSet<String> = khoa
        .goi
        .iter()
        .flat_map(|g| g.files.iter().map(|f| f.sha256.clone()))
        .collect();
    for f in &goi.files {
        if !con_dung.contains(&f.sha256) {
            let _ = std::fs::remove_file(cwd.join(".vis/store").join(&f.sha256));
        }
    }
    let thu_muc = cwd.join(".vis/pkg").join(&goi.name);
    let _ = std::fs::remove_dir_all(thu_muc.join(&goi.version));
    let _ = std::fs::remove_dir(thu_muc);
    ghi_lock(&khoa_path, &khoa)
}

/// `vis pkg migrate` — nâng `vis.lock` cũ lên định dạng hiện tại **một cách tường minh** (cùng logic
/// `install`/`update`: ghim đúng phiên bản đang có, không nới ràng buộc).
///
/// **VS3-5b (VD-271)**: không mạng, không đụng `.vis/pkg`/store; lock đã hiện tại ⇒ **không ghi lại**
/// (byte y hệt); thiếu lock ⇒ lỗi rõ.
pub(crate) fn lenh_migrate(args: &[String]) -> Result<(), String> {
    if !args.is_empty() {
        return Err(format!("`migrate` không nhận đối số — {}", dung()));
    }
    let cwd = cwd()?;
    let lock_path = cwd.join("vis.lock");
    if !lock_path.is_file() {
        return Err("chưa có `vis.lock` — không có gì để migrate".to_string());
    }
    let mut khoa = super::doc_lock_cho_migrate(&lock_path)?;
    let can_ghi = nang_cap_lock(&mut khoa);
    // Kể cả lock đã mới: vẫn kiểm nhất quán trước khi báo “không đổi”.
    lock_con_thoa(&khoa)?;
    if !can_ghi {
        println!("vis.lock đã ở định dạng {LOCK_PHIEN_BAN} — không đổi");
        return Ok(());
    }
    ghi_lock(&lock_path, &khoa)?;
    println!("đã nâng cấp vis.lock lên định dạng {LOCK_PHIEN_BAN}");
    Ok(())
}

/// `vis pkg tree [--json]`.
pub(crate) fn lenh_tree(args: &[String]) -> Result<(), String> {
    let mut json = false;
    for a in args {
        if a == "--json" {
            json = true;
        } else {
            return Err(format!("`tree` chỉ nhận `--json` — {}", dung()));
        }
    }
    let cwd = cwd()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    // map name -> GoiKhoa
    let mut map: BTreeMap<&str, &GoiKhoa> = BTreeMap::new();
    for g in &khoa.goi {
        map.insert(g.name.as_str(), g);
    }
    // roots list
    let roots: Vec<String> = if khoa.roots.is_empty() {
        khoa.goi.iter().map(|g| g.name.clone()).collect()
    } else {
        khoa.roots.keys().cloned().collect()
    };
    if json {
        // roots array
        let roots_json: Vec<String> = roots
            .iter()
            .map(|r| format!("\"{}\"", crate::json_esc::esc(r)))
            .collect();
        let mut pkgs: Vec<String> = Vec::new();
        for g in &khoa.goi {
            // sort deps by name
            let mut sorted_deps: Vec<(&String, &String)> = g.deps.iter().collect();
            sorted_deps.sort_by(|a, b| a.0.cmp(b.0));
            let deps: Vec<String> = sorted_deps
                .iter()
                .map(|(k, v)| {
                    format!(
                        "[\"{}\",\"{}\"]",
                        crate::json_esc::esc(k),
                        crate::json_esc::esc(v)
                    )
                })
                .collect();
            pkgs.push(format!(
                "{{\"name\":\"{}\",\"version\":\"{}\",\"deps\":[{}]}}",
                crate::json_esc::esc(&g.name),
                crate::json_esc::esc(&g.version),
                deps.join(",")
            ));
        }
        println!(
            "{{\"roots\":[{}],\"packages\":[{}]}}",
            roots_json.join(","),
            pkgs.join(",")
        );
        return Ok(());
    }
    // text mode
    for r in &roots {
        if let Some(g) = map.get(r.as_str()) {
            println!("{} {}", g.name, g.version);
            // recursive
            fn in_deps(
                g: &GoiKhoa,
                map: &BTreeMap<&str, &GoiKhoa>,
                prefix: &str,
                da_tham: &mut BTreeSet<String>,
            ) {
                let mut deps: Vec<(&String, &String)> = g.deps.iter().collect();
                deps.sort_by(|a, b| a.0.cmp(b.0));
                let n = deps.len();
                for (i, (dep_name, _req)) in deps.iter().enumerate() {
                    let last = i + 1 == n;
                    let connector = if last { "└── " } else { "├── " };
                    let child_prefix = if last { "    " } else { "│   " };
                    if let Some(cg) = map.get(dep_name.as_str()) {
                        let key = format!("{}@{}", cg.name, cg.version);
                        if da_tham.contains(&key) {
                            println!("{}{}{} {} (*)", prefix, connector, cg.name, cg.version);
                        } else {
                            println!("{}{}{} {}", prefix, connector, cg.name, cg.version);
                            da_tham.insert(key);
                            in_deps(cg, map, &format!("{}{}", prefix, child_prefix), da_tham);
                            // remove? keep cycle detection per branch; spec says per ancestor branch
                        }
                    } else {
                        println!("{}{}{}", prefix, connector, dep_name);
                    }
                }
            }
            let mut branch_set: BTreeSet<String> = BTreeSet::new();
            branch_set.insert(format!("{}@{}", g.name, g.version));
            in_deps(g, &map, "", &mut branch_set);
        }
    }
    Ok(())
}

/// ST-410a (ADR-013 §2.2): kiểm tra `vis.toml` khớp `manifest_hash` trong lock.
fn kiem_manifest_hash(cwd: &std::path::Path, khoa: &super::Khoa) -> Result<(), String> {
    let Some(khoa_hash) = &khoa.manifest_hash else {
        return Ok(());
    };
    let toml_path = cwd.join("vis.toml");
    if !toml_path.is_file() {
        return Ok(());
    }
    let src = std::fs::read_to_string(&toml_path)
        .map_err(|e| format!("không đọc được `vis.toml`: {e}"))?;
    let thuc = super::vis_toml::bam_vis_toml(&src);
    if &thuc != khoa_hash {
        return Err(
            "vis.toml đã thay đổi so với vis.lock (manifest_hash lệch) — chạy `vis pkg lock` để cập nhật"
                .to_string(),
        );
    }
    Ok(())
}

/// `vis pkg lock` — đọc `vis.toml`, giải MVS, ghi `vis.lock` v3 kèm `manifest_hash` (ADR-013 §2.2).
pub(crate) fn lenh_lock(
    args: &[String],
    net: &mut dyn vis_core::host::NetHost,
) -> Result<(), String> {
    let tc = tuy_chon(args, true)?;
    if tc.ten.is_some() || tc.entry.is_some() {
        return Err(format!("`lock` không nhận tên gói/--entry — {}", dung()));
    }
    let cwd = cwd()?;
    let toml_path = cwd.join("vis.toml");
    if !toml_path.is_file() {
        return Err("chưa có `vis.toml` — không có gì để khoá".to_string());
    }
    let src = std::fs::read_to_string(&toml_path)
        .map_err(|e| format!("không đọc được `vis.toml`: {e}"))?;
    let toml = super::vis_toml::parse_vis_toml(&src)?;
    let manifest_hash = super::vis_toml::bam_vis_toml(&src);
    let reg = registry_tu_chon(tc.reg.clone())?;
    let khoa_cong = super::nguon::gop_khoa_cong(&tc.khoa, &reg, &toml.trust_keys)?;
    let opts = http_opts(&tc);
    let mut roots: BTreeMap<String, VersionReq> = BTreeMap::new();
    for (ten_dep, req_s) in &toml.deps {
        let r = VersionReq::parse(req_s)
            .map_err(|e| format!("ràng buộc `{ten_dep}` trong vis.toml: {e}"))?;
        roots.insert(ten_dep.clone(), r);
    }
    let (_giai, ds, checksum_db) =
        nap_goi(&reg, &roots, None, &khoa_cong, &BTreeMap::new(), net, &opts)?;
    let hieu_luc = rang_buoc_hieu_luc(&roots, &ds);
    let mut khoa = tao_khoa(&roots, &ds, &hieu_luc);
    khoa.manifest_hash = Some(manifest_hash);
    if let Some(db) = checksum_db {
        khoa.checksum_db = Some(db);
    } else if opts.offline {
        khoa.checksum_db = Some("offline".to_string());
    }
    ghi_lock(&cwd.join("vis.lock"), &khoa)?;
    println!(
        "đã ghi vis.lock (định dạng {}, {} gói)",
        khoa.phien_ban,
        khoa.goi.len()
    );
    Ok(())
}

/// `vis pkg verify`.
pub(crate) fn lenh_verify(args: &[String]) -> Result<(), String> {
    if !args.is_empty() {
        return Err(format!("`verify` không nhận đối số — {}", dung()));
    }
    let cwd = cwd()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    // ST-410a (ADR-013 §2.2): lệch manifest_hash => báo rõ.
    kiem_manifest_hash(&cwd, &khoa)?;
    lock_con_thoa(&khoa)?;
    let mut so_tep = 0usize;
    for g in &khoa.goi {
        let mut cap: Vec<(String, String)> = Vec::new();
        for f in &g.files {
            // 1. blob .vis/store/<sha256>
            let blob = cwd.join(".vis").join("store").join(&f.sha256);
            let bytes = std::fs::read(&blob).map_err(|e| {
                format!(
                    "thiếu blob `{}` của `{}`@{}: {e}",
                    f.sha256, g.name, g.version
                )
            })?;
            let text = std::str::from_utf8(&bytes).map_err(|e| {
                format!(
                    "blob `{}` của `{}`@{} không phải UTF-8: {e}",
                    f.sha256, g.name, g.version
                )
            })?;
            if bam(text) != f.sha256 {
                return Err(format!(
                    "băm lệch blob `{}` của `{}`@{}",
                    f.sha256, g.name, g.version
                ));
            }
            // 2. tệp cài .vis/pkg/<name>/<version>/<path>
            let cai = cwd
                .join(".vis")
                .join("pkg")
                .join(&g.name)
                .join(&g.version)
                .join(&f.path);
            let meta = std::fs::symlink_metadata(&cai).map_err(|e| {
                format!("thiếu tệp `{}` của `{}`@{}: {e}", f.path, g.name, g.version)
            })?;
            if meta.file_type().is_symlink() {
                return Err(format!(
                    "tệp `{}` của `{}`@{} là symlink",
                    f.path, g.name, g.version
                ));
            }
            if !meta.is_file() {
                return Err(format!(
                    "`{}` của `{}`@{} không phải tệp",
                    f.path, g.name, g.version
                ));
            }
            let bytes2 = std::fs::read(&cai).map_err(|e| {
                format!(
                    "không đọc được `{}` của `{}`@{}: {e}",
                    f.path, g.name, g.version
                )
            })?;
            let text2 = std::str::from_utf8(&bytes2).map_err(|e| {
                format!(
                    "`{}` của `{}`@{} không phải UTF-8: {e}",
                    f.path, g.name, g.version
                )
            })?;
            if bam(text2) != f.sha256 {
                return Err(format!(
                    "băm lệch tệp `{}` của `{}`@{}",
                    f.path, g.name, g.version
                ));
            }
            cap.push((f.path.clone(), f.sha256.clone()));
            so_tep += 1;
        }
        if super::manifest::bam_cay(&cap) != g.sha256 {
            return Err(format!("tree_sha lệch của gói `{}`@{}", g.name, g.version));
        }
    }
    println!(
        "vis pkg verify: OK ({} gói, {} tệp)",
        khoa.goi.len(),
        so_tep
    );
    Ok(())
}
