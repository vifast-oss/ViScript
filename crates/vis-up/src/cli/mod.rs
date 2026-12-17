// SPDX-License-Identifier: MIT OR Apache-2.0
//! CLI `visup` — điều phối proxy và lệnh quản lý toolchain.
mod lenh;
use lenh::*;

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
        let home = match home::vis_home() {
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
            let feat = if cfg!(feature = "net-sig") {
                " (+net-sig)"
            } else {
                ""
            };
            let nhung = if crate::sig::co_khoa_nhung() {
                crate::sig::khoa_nhung_dau()
                    .map(|d| format!(" (+embedded-key {d}…)"))
                    .unwrap_or_default()
            } else {
                String::new()
            };
            println!("visup {}{feat}{nhung}", env!("CARGO_PKG_VERSION"));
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
        "check" => cmd_check(&args[2..]),
        "doctor" => cmd_doctor(&args[2..]),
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
        "  visup install <ver|channel> [--dist-server <url>] [--key <64-hex>]... [--allow-unsigned] | --from-dir <dir> | --from-archive <file> [--force]"
    );
    eprintln!("  visup check [<ver|channel>] [--dist-server <url>] [--key <64-hex>]... [--allow-unsigned]");
    eprintln!("  visup doctor [--json]");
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
    eprintln!(
        "  visup update [<spec>] [--dist-server <url>] [--key <64-hex>]... [--allow-unsigned]"
    );
    eprintln!("  visup self update [--dist-server <url>] [--from-file <path> | --url <url>] [--sha256 <64-hex>] [--sig <path>] [--key <64-hex>]... [--allow-unsigned] [--allow-downgrade]");
    eprintln!("  visup self uninstall --yes");
    eprintln!("  visup cache clean");
    eprintln!("  visup component list [--toolchain <spec>]");
    eprintln!("  visup component add <name> --from-file <path> [--sha256 <64-hex>] [--toolchain <spec>] [--force]");
    eprintln!("  visup component remove <name> [--toolchain <spec>]");
    eprintln!("  visup shim sync");
    eprintln!("  visup --version | --help");
}

fn lay_home() -> Result<PathBuf, ExitCode> {
    home::vis_home().map_err(|e| {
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
    let mut dist_server: Option<String> = None;
    let mut keys: Vec<String> = Vec::new();
    let mut allow_unsigned = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--allow-unsigned" => allow_unsigned = true,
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
            "--dist-server" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --dist-server thiếu URL");
                    return ExitCode::from(2);
                }
                dist_server = Some(args[i].clone());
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
    if from_archive.is_some() && from_dir.is_some() {
        eprintln!("visup: chỉ dùng một trong --from-dir hoặc --from-archive");
        return ExitCode::from(2);
    }
    let ket_qua = if let Some(archive) = from_archive {
        store::install_from_archive(&home, &spec, &archive, force).map(|info| {
            format!(
                "visup: đã cài {} ({}) tại {}",
                info.spec,
                info.target,
                info.path.display()
            )
        })
    } else if let Some(from_dir) = from_dir {
        store::install_from_dir(&home, &spec, &from_dir, force).map(|info| {
            format!(
                "visup: đã cài {} ({}) tại {}",
                info.spec,
                info.target,
                info.path.display()
            )
        })
    } else {
        let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
        let dist = dist_server.unwrap_or_else(|| crate::net::dist_server(&st));
        let keys = crate::sig::thu_thap_khoa(&keys);
        self_cmd::cai_online(&home, &spec, &dist, &keys, allow_unsigned)
            .map(|v| format!("visup: đã cài (online) {v}"))
    };
    match ket_qua {
        Ok(msg) => {
            println!("{msg}");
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
        resolve::NguonChon::VisToml(p) => format!("vis.toml [toolchain] {}", p.display()),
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

fn cmd_doctor(args: &[String]) -> ExitCode {
    let mut json = false;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                eprintln!("visup: tham số thừa `{s}`");
                return ExitCode::from(2);
            }
        }
    }
    let home = match lay_home() {
        Ok(h) => h,
        Err(c) => return c,
    };
    let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let active = resolve::giai_quyet_khong_plus(&home, &cwd);
    let shim = home.join("bin").join(home::vis_bin_name());
    let so_goi = store::list(&home).map(|d| d.len()).unwrap_or(0);
    let feat = if cfg!(feature = "net-sig") {
        " (+net-sig)"
    } else {
        ""
    };
    if json {
        let active_json = match &active {
            Ok(k) => format!(
                "{{\"spec\":{},\"source\":{},\"installed\":{}}}",
                json_escape(&k.spec),
                json_escape(&mo_ta_nguon(&k.nguon)),
                k.vis_bin.is_file()
            ),
            Err(e) => format!("{{\"error\":{}}}", json_escape(e)),
        };
        println!(
            "{{\"vis_home\":{},\"visup_version\":{},\"net_sig\":{},\"default_toolchain\":{},\"active\":{},\"shim\":{},\"shim_ok\":{},\"packages\":{},\"settings\":{}}}",
            json_escape(&home.display().to_string()),
            json_escape(env!("CARGO_PKG_VERSION")),
            cfg!(feature = "net-sig"),
            json_escape(st.default_toolchain.as_deref().unwrap_or("")),
            active_json,
            json_escape(&shim.display().to_string()),
            shim.is_file(),
            so_goi,
            json_escape(&settings::settings_path(&home).display().to_string()),
        );
        return ExitCode::SUCCESS;
    }
    println!("VIS_HOME={}", home.display());
    println!("visup {}{feat}", env!("CARGO_PKG_VERSION"));
    match &active {
        Ok(k) => println!(
            "toolchain: {} ({}){}",
            k.spec,
            mo_ta_nguon(&k.nguon),
            if k.vis_bin.is_file() {
                ""
            } else {
                " [CHƯA CÀI]"
            }
        ),
        Err(e) => println!("toolchain: {e}"),
    }
    println!(
        "shim: {} ({})",
        shim.display(),
        if shim.is_file() { "OK" } else { "THIẾU" }
    );
    println!(
        "vis.toml: {}",
        st.default_toolchain
            .as_deref()
            .unwrap_or("(chưa có default)")
    );
    println!("store/pkg: {so_goi} gói");
    ExitCode::SUCCESS
}
