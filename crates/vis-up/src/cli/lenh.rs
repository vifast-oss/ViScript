// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — lệnh override/show/which/run/verify/shim/check tách cơ cấu từ `cli.rs`.
use super::*;

pub(super) fn cmd_override(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("visup: thiếu lệnh con cho `override` (set|unset|list)");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "set" => cmd_override_set(&args[1..]),
        "unset" => cmd_override_unset(&args[1..]),
        "list" => cmd_override_list(&args[1..]),
        other => {
            eprintln!("visup: override lệnh không hỗ trợ `{other}`");
            ExitCode::from(2)
        }
    }
}

pub(super) fn cmd_override_set(args: &[String]) -> ExitCode {
    let mut spec: Option<String> = None;
    let mut path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--path" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --path thiếu đường dẫn");
                    return ExitCode::from(2);
                }
                path = Some(PathBuf::from(&args[i]));
            }
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                if spec.is_none() {
                    spec = Some(s.to_string());
                } else {
                    eprintln!("visup: tham số thừa `{s}`");
                    return ExitCode::from(2);
                }
            }
        }
        i += 1;
    }
    let Some(spec) = spec else {
        eprintln!("visup: thiếu <spec> cho override set");
        return ExitCode::from(2);
    };
    if let Err(e) = home::kiem_spec(&spec) {
        eprintln!("{e}");
        return ExitCode::from(2);
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let dir =
        path.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
    let sp = settings::settings_path(&home);
    let mut st = match settings::Settings::load(&sp) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    st.overrides.insert(dir.display().to_string(), spec.clone());
    if let Err(e) = st.save(&sp) {
        eprintln!("{e}");
        return ExitCode::from(1);
    }
    println!("visup: override {} -> {spec}", dir.display());
    ExitCode::SUCCESS
}

pub(super) fn cmd_override_unset(args: &[String]) -> ExitCode {
    let mut path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--path" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --path thiếu đường dẫn");
                    return ExitCode::from(2);
                }
                path = Some(PathBuf::from(&args[i]));
            }
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                eprintln!("visup: tham số thừa `{s}`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let dir =
        path.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
    let sp = settings::settings_path(&home);
    let mut st = match settings::Settings::load(&sp) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let key = dir.display().to_string();
    if st.overrides.remove(&key).is_none() {
        eprintln!("visup: không có override cho `{key}`");
        return ExitCode::from(1);
    }
    if let Err(e) = st.save(&sp) {
        eprintln!("{e}");
        return ExitCode::from(1);
    }
    println!("visup: đã xoá override {key}");
    ExitCode::SUCCESS
}

pub(super) fn cmd_override_list(args: &[String]) -> ExitCode {
    if !args.is_empty() {
        eprintln!("visup: override list không nhận tham số");
        return ExitCode::from(2);
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
    if st.overrides.is_empty() {
        println!("(không có override)");
        return ExitCode::SUCCESS;
    }
    for (k, v) in &st.overrides {
        println!("{k}\t{v}");
    }
    ExitCode::SUCCESS
}

pub(super) fn cmd_show(args: &[String]) -> ExitCode {
    let mut json = false;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            s => {
                eprintln!("visup: show không nhận tham số `{s}`");
                return ExitCode::from(2);
            }
        }
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
    let entries = store::list(&home).unwrap_or_default();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let active = resolve::giai_quyet_khong_plus(&home, &cwd);
    if json {
        let default_s = st
            .default_toolchain
            .as_deref()
            .map(json_escape)
            .unwrap_or_else(|| "null".to_string());
        let installed: Vec<String> = entries.iter().map(|e| json_escape(&e.dir_name)).collect();
        let active_s = match &active {
            Ok(a) => format!(
                "{{\"spec\":{},\"source\":{},\"vis_bin\":{},\"installed\":{}}}",
                json_escape(&a.spec),
                json_escape(&mo_ta_nguon(&a.nguon)),
                json_escape(&a.vis_bin.display().to_string()),
                if a.vis_bin.is_file() { "true" } else { "false" }
            ),
            Err(_) => "null".to_string(),
        };
        println!(
            "{{\"vis_home\":{},\"default_toolchain\":{},\"installed_toolchains\":[{}],\"active\":{}}}",
            json_escape(&home.display().to_string()),
            default_s,
            installed.join(","),
            active_s
        );
        return ExitCode::SUCCESS;
    }
    println!("VIS_HOME={}", home.display());
    println!(
        "default_toolchain={}",
        st.default_toolchain.as_deref().unwrap_or("(chưa đặt)")
    );
    println!("installed_toolchains={}", entries.len());
    for e in &entries {
        println!("  - {}", e.dir_name);
    }
    match active {
        Ok(a) => {
            println!("active_spec={}", a.spec);
            println!("active_source={}", mo_ta_nguon(&a.nguon));
            println!("active_vis={}", a.vis_bin.display());
            if a.vis_bin.is_file() {
                if let Some(s) = components::doc_phien_ban(&a.vis_bin) {
                    println!("active_vis_version={s}");
                }
            } else {
                println!("active_vis_version=(chưa cài)");
            }
        }
        Err(e) => {
            println!("active_spec=(không xác định)");
            println!("active_error={e}");
        }
    }
    ExitCode::SUCCESS
}

pub(super) fn cmd_which(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0] != "vis" {
        eprintln!("visup: dùng `visup which vis`");
        return ExitCode::from(2);
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    match resolve::giai_quyet_khong_plus(&home, &cwd) {
        Ok(a) => {
            println!("{}", a.vis_bin.display());
            if a.vis_bin.is_file() {
                ExitCode::SUCCESS
            } else {
                eprintln!("visup: binary không tồn tại: {}", a.vis_bin.display());
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

pub(super) fn cmd_run(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("visup: dùng `visup run <spec> [--] <args...>`");
        return ExitCode::from(2);
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let spec = match resolve::giai_kenh(&home, &args[0]) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let mut fwd: Vec<String> = args[1..].to_vec();
    if fwd.first().map(|s| s.as_str()) == Some("--") {
        fwd.remove(0);
    }
    let target = home::host_target();
    let vis_bin = match home::vis_trong_toolchain(&home, &spec, target) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !vis_bin.is_file() {
        eprintln!("visup: toolchain `{spec}` ({target}) chưa được cài");
        return ExitCode::from(2);
    }
    proxy::chay_vis(&vis_bin, &fwd, true)
}

pub(super) fn cmd_verify(args: &[String]) -> ExitCode {
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    if args.is_empty() {
        match store::verify_all(&home) {
            Ok(results) => {
                if results.is_empty() {
                    println!("(không có toolchain nào để xác thực)");
                    return ExitCode::SUCCESS;
                }
                let mut ok = true;
                for r in results {
                    match r.ket_qua {
                        Ok(files) => println!("ok - {} ({} tệp)", r.spec, files.len()),
                        Err(e) => {
                            eprintln!("not ok - {}: {e}", r.spec);
                            ok = false;
                        }
                    }
                }
                if ok {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(1)
            }
        }
    } else if args.len() == 1 {
        let spec = match resolve::giai_kenh(&home, &args[0]) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        match store::verify_installed(&home, &spec) {
            Ok(files) => {
                println!("ok - {spec} ({} tệp)", files.len());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(1)
            }
        }
    } else {
        eprintln!("visup: verify nhận tối đa 1 tham số");
        ExitCode::from(2)
    }
}

pub(super) fn cmd_shim(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0] != "sync" {
        eprintln!("visup: dùng `visup shim sync`");
        return ExitCode::from(2);
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    match store::sync_shim(&home) {
        Ok(p) => {
            println!("visup: đã đồng bộ shim {}", p.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

pub(super) fn cmd_check(args: &[String]) -> ExitCode {
    let mut spec: Option<String> = None;
    let mut dist: Option<String> = None;
    let mut keys: Vec<String> = Vec::new();
    let mut allow_unsigned = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--allow-unsigned" => allow_unsigned = true,
            "--dist-server" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --dist-server thiếu URL");
                    return ExitCode::from(2);
                }
                dist = Some(args[i].clone());
            }
            "--key" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --key thiếu giá trị");
                    return ExitCode::from(2);
                }
                keys.push(args[i].clone());
            }
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                if spec.is_none() {
                    spec = Some(s.to_string());
                } else {
                    eprintln!("visup: tham số thừa `{s}`");
                    return ExitCode::from(2);
                }
            }
        }
        i += 1;
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
    let spec = spec
        .or_else(|| st.default_toolchain.clone())
        .unwrap_or_else(|| "stable".to_string());
    let dist = dist.unwrap_or_else(|| crate::net::dist_server(&st));
    let keys = crate::sig::thu_thap_khoa(&keys);
    match self_cmd::tai_manifest(&spec, &dist, &keys, allow_unsigned) {
        Ok(m) => {
            let da_cai = store::list(&home)
                .map(|ds| ds.iter().any(|e| e.spec == m.version))
                .unwrap_or(false);
            if da_cai {
                println!("visup: {} — {} đã cài (mới nhất)", spec, m.version);
            } else {
                println!(
                    "visup: {} — có bản mới {} (chưa cài); chạy `visup update {}`",
                    spec, m.version, spec
                );
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}
