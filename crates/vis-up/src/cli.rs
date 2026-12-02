// SPDX-License-Identifier: MIT OR Apache-2.0
//! CLI `visup` — điều phối proxy và lệnh quản lý toolchain.

use crate::{components, home, proxy, resolve, self_cmd, settings, store};
use std::path::PathBuf;
use std::process::ExitCode;

/// Điểm vào chính của binary `visup`.
pub fn main_entry() -> ExitCode {
    let mut args: Vec<String> = std::env::args().collect();
    let arg0 = std::env::args_os().next();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    // Chế độ proxy: argv[0] là vis / vis.exe
    if proxy::la_che_do_proxy(arg0.as_deref()) {
        let home = match home::visup_home() {
            Ok(h) => h,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        let raw: Vec<String> = args.drain(1..).collect();
        return proxy::chay_proxy(&home, &cwd, &raw);
    }

    // Chế độ visup
    if args.len() <= 1 {
        in_tro_giup();
        return ExitCode::from(2);
    }
    let cmd = args[1].as_str();
    match cmd {
        "--version" | "-V" => {
            println!("visup {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            in_tro_giup();
            ExitCode::SUCCESS
        }
        "install" => cmd_toolchain_install(&args[2..]),
        "uninstall" => cmd_toolchain_uninstall(&args[2..]),
        "list" => cmd_toolchain_list(&args[2..]),
        "toolchain" => cmd_toolchain(&args[2..]),
        "default" => cmd_default(&args[2..]),
        "override" => cmd_override(&args[2..]),
        "show" => cmd_show(&args[2..]),
        "which" => cmd_which(&args[2..]),
        "run" => cmd_run(&args[2..]),
        "verify" => cmd_verify(&args[2..]),
        "shim" => cmd_shim(&args[2..]),
        "update" => self_cmd::cmd_update(&args[2..]),
        "self" => self_cmd::cmd_self(&args[2..]),
        "cache" => self_cmd::cmd_cache(&args[2..]),
        "component" => components::cmd_component(&args[2..]),
        _ => {
            eprintln!("visup: lệnh không hỗ trợ `{cmd}`");
            in_tro_giup();
            ExitCode::from(2)
        }
    }
}

fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if c < '\u{20}' => {
                use std::fmt::Write;
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
fn in_tro_giup() {
    eprintln!(
        "visup {} — trình quản lý đa phiên bản ViScript (ADR-011)",
        env!("CARGO_PKG_VERSION")
    );
    eprintln!();
    eprintln!("Cách dùng:");
    eprintln!(
        "  visup toolchain install <spec> (--from-dir <dir> | --from-archive <file>) [--force]"
    );
    eprintln!("  visup toolchain uninstall <spec> [--force]");
    eprintln!("  visup toolchain list [--json]");
    eprintln!("  visup default [<spec>]");
    eprintln!("  visup override set <spec> [--path <dir>]");
    eprintln!("  visup override unset [--path <dir>]");
    eprintln!("  visup override list");
    eprintln!("  visup show [--json]");
    eprintln!("  visup which vis");
    eprintln!("  visup run <spec> [--] <args...>");
    eprintln!("  visup verify [<spec>]");
    eprintln!("  visup update [<spec>] [--dist-server <url>] [--key <64-hex>]...");
    eprintln!("  visup self update [--from-file <path> | --url <url>] [--sha256 <64-hex>] [--sig <path>] [--key <64-hex>]...");
    eprintln!("  visup self uninstall --yes");
    eprintln!("  visup cache clean");
    eprintln!("  visup component list [--toolchain <spec>]");
    eprintln!("  visup component add <name> --from-file <path> [--sha256 <64-hex>] [--toolchain <spec>] [--force]");
    eprintln!("  visup component remove <name> [--toolchain <spec>]");
    eprintln!("  visup shim sync");
    eprintln!("  visup --version | --help");
}

fn lay_home() -> Result<PathBuf, ExitCode> {
    home::visup_home().map_err(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })
}

fn cmd_toolchain(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("visup: thiếu lệnh con cho `toolchain`");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "install" => cmd_toolchain_install(&args[1..]),
        "uninstall" => cmd_toolchain_uninstall(&args[1..]),
        "list" => cmd_toolchain_list(&args[1..]),
        "help" | "--help" | "-h" => {
            in_tro_giup();
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("visup: lệnh toolchain không hỗ trợ `{other}`");
            ExitCode::from(2)
        }
    }
}

fn cmd_toolchain_install(args: &[String]) -> ExitCode {
    let mut spec: Option<String> = None;
    let mut from_dir: Option<PathBuf> = None;
    let mut from_archive: Option<PathBuf> = None;
    let mut force = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--from-dir" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --from-dir thiếu đường dẫn");
                    return ExitCode::from(2);
                }
                from_dir = Some(PathBuf::from(&args[i]));
            }
            "--from-archive" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --from-archive thiếu đường dẫn");
                    return ExitCode::from(2);
                }
                from_archive = Some(PathBuf::from(&args[i]));
            }
            "--force" => force = true,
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
        eprintln!("visup: thiếu <spec> cho toolchain install");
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
    let ket_qua = if let Some(archive) = from_archive {
        if from_dir.is_some() {
            eprintln!("visup: chỉ dùng một trong --from-dir hoặc --from-archive");
            return ExitCode::from(2);
        }
        store::install_from_archive(&home, &spec, &archive, force)
    } else if let Some(from_dir) = from_dir {
        store::install_from_dir(&home, &spec, &from_dir, force)
    } else {
        eprintln!("visup: cần `--from-dir <dir>` hoặc `--from-archive <file>`");
        return ExitCode::from(2);
    };
    match ket_qua {
        Ok(info) => {
            println!(
                "visup: đã cài {} ({}) tại {}",
                info.spec,
                info.target,
                info.path.display()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_toolchain_uninstall(args: &[String]) -> ExitCode {
    let mut spec: Option<String> = None;
    let mut force = false;
    for a in args {
        match a.as_str() {
            "--force" => force = true,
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
    }
    let Some(spec) = spec else {
        eprintln!("visup: thiếu <spec> cho toolchain uninstall");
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
    match store::uninstall(&home, &spec, force) {
        Ok(()) => {
            println!("visup: đã gỡ {spec}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_toolchain_list(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        in_tro_giup();
        return ExitCode::SUCCESS;
    }
    let mut json = false;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            s => {
                eprintln!("visup: toolchain list không nhận tham số `{s}`");
                return ExitCode::from(2);
            }
        }
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let entries = match store::list(&home) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let active = resolve::giai_quyet_khong_plus(&home, &cwd).ok();
    if json {
        let default_s = st
            .default_toolchain
            .as_deref()
            .map(json_escape)
            .unwrap_or_else(|| "null".to_string());
        let active_s = active
            .as_ref()
            .map(|a| json_escape(&a.spec))
            .unwrap_or_else(|| "null".to_string());
        let mut items = Vec::new();
        for e in &entries {
            let is_default = st.default_toolchain.as_deref() == Some(e.spec.as_str());
            let is_active = active.as_ref().map(|a| a.spec.as_str()) == Some(e.spec.as_str());
            items.push(format!(
                "{{\"dir_name\":{},\"spec\":{},\"target\":{},\"default\":{},\"active\":{}}}",
                json_escape(&e.dir_name),
                json_escape(&e.spec),
                json_escape(&e.target),
                if is_default { "true" } else { "false" },
                if is_active { "true" } else { "false" },
            ));
        }
        println!(
            "{{\"default\":{},\"active\":{},\"toolchains\":[{}]}}",
            default_s,
            active_s,
            items.join(",")
        );
        return ExitCode::SUCCESS;
    }
    if entries.is_empty() {
        println!("(không có toolchain nào được cài)");
        return ExitCode::SUCCESS;
    }
    for e in entries {
        let mut marks: Vec<String> = Vec::new();
        if st.default_toolchain.as_deref() == Some(e.spec.as_str()) {
            marks.push("default".to_string());
        }
        if let Some(a) = &active {
            if a.spec == e.spec {
                let nguon = mo_ta_nguon(&a.nguon);
                marks.push(format!("active, {nguon}"));
            }
        }
        if marks.is_empty() {
            println!("{}", e.dir_name);
        } else {
            println!("{} ({})", e.dir_name, marks.join(", "));
        }
    }
    ExitCode::SUCCESS
}

fn mo_ta_nguon(n: &resolve::NguonChon) -> String {
    match n {
        resolve::NguonChon::PlusArg => "+spec".to_string(),
        resolve::NguonChon::Env => "VIS_TOOLCHAIN".to_string(),
        resolve::NguonChon::Override(p) => format!("override {}", p.display()),
        resolve::NguonChon::ToolchainFile(p) => format!("vis-toolchain.toml {}", p.display()),
        resolve::NguonChon::VersionFile(p) => format!(".vis-version {}", p.display()),
        resolve::NguonChon::Default => "default".to_string(),
    }
}

fn cmd_default(args: &[String]) -> ExitCode {
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    if args.is_empty() {
        let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
        match st.default_toolchain {
            Some(s) => {
                println!("{s}");
                ExitCode::SUCCESS
            }
            None => {
                println!("(chưa có default toolchain)");
                ExitCode::SUCCESS
            }
        }
    } else if args.len() == 1 {
        let spec_raw = &args[0];
        let spec = match resolve::giai_kenh(&home, spec_raw) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        let target = home::host_target();
        let dir = match home::duong_dan_toolchain(&home, &spec, target) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        if !dir.exists() {
            eprintln!("visup: toolchain `{spec}` ({target}) chưa được cài");
            return ExitCode::from(1);
        }
        let sp = settings::settings_path(&home);
        let mut st = match settings::Settings::load(&sp) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
        };
        st.default_toolchain = Some(spec.clone());
        if let Err(e) = st.save(&sp) {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
        println!("visup: default toolchain = {spec}");
        ExitCode::SUCCESS
    } else {
        eprintln!("visup: default nhận tối đa 1 tham số");
        ExitCode::from(2)
    }
}

fn cmd_override(args: &[String]) -> ExitCode {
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

fn cmd_override_set(args: &[String]) -> ExitCode {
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

fn cmd_override_unset(args: &[String]) -> ExitCode {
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

fn cmd_override_list(args: &[String]) -> ExitCode {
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

fn cmd_show(args: &[String]) -> ExitCode {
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
            "{{\"visup_home\":{},\"default_toolchain\":{},\"installed_toolchains\":[{}],\"active\":{}}}",
            json_escape(&home.display().to_string()),
            default_s,
            installed.join(","),
            active_s
        );
        return ExitCode::SUCCESS;
    }
    println!("VISUP_HOME={}", home.display());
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
                if let Ok(out) = std::process::Command::new(&a.vis_bin)
                    .arg("--version")
                    .output()
                {
                    let s = String::from_utf8_lossy(&out.stdout);
                    let s = s.trim();
                    if !s.is_empty() {
                        println!("active_vis_version={s}");
                    }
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

fn cmd_which(args: &[String]) -> ExitCode {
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

fn cmd_run(args: &[String]) -> ExitCode {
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

fn cmd_verify(args: &[String]) -> ExitCode {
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

fn cmd_shim(args: &[String]) -> ExitCode {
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
