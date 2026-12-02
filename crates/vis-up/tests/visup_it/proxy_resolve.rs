// SPDX-License-Identifier: MIT OR Apache-2.0
//! E2E phân giải 5 bậc + proxy `vis` cho `visup` (Pha 1).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn visup_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_visup"))
}

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("visup-it-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmpdir");
    d
}

fn host_target() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("windows", "aarch64") => "aarch64-pc-windows-msvc",
        _ => "unknown-unknown-unknown",
    }
}

fn vis_name() -> &'static str {
    if cfg!(windows) {
        "vis.exe"
    } else {
        "vis"
    }
}

/// Biên dịch một stub `vis` nhỏ bằng rustc, in phiên bản và args.
/// Stub in: dòng 1 `VIS-STUB <tag>`, dòng 2 `ARGS:<...>` nối bằng \x1f.
fn compile_vis_stub(dir: &Path, tag: &str) -> PathBuf {
    let src = dir.join("stub_main.rs");
    let bin = dir.join(vis_name());
    let code = format!(
        r#"fn main() {{
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {{
        println!("vis-stub {tag}");
        return;
    }}
    println!("VIS-STUB {tag}");
    print!("ARGS:");
    for (i, a) in args.iter().enumerate() {{
        if i > 0 {{ print!("\x1f"); }}
        print!("{{}}", a);
    }}
    println!();
}}"#
    );
    std::fs::write(&src, code).expect("write stub src");
    let mut rustc = Command::new("rustc");
    rustc.arg("-O").arg("-o").arg(&bin).arg(&src);
    let out = crate::run_cmd(&mut rustc).expect("chạy rustc");
    assert!(
        out.status.success(),
        "rustc biên dịch stub thất bại: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    bin
}

fn sha256_hex(p: &Path) -> String {
    use sha2::{Digest, Sha256};
    let b = std::fs::read(p).expect("read");
    let mut h = Sha256::new();
    h.update(&b);
    let d = h.finalize();
    let mut s = String::new();
    for x in d {
        use std::fmt::Write;
        let _ = write!(s, "{x:02x}");
    }
    s
}

fn install_stub_toolchain(home: &Path, spec: &str, stub_bin: &Path) {
    let target = host_target();
    let tc = home.join("toolchains").join(format!("{spec}-{target}"));
    let bin_dir = tc.join("bin");
    std::fs::create_dir_all(&bin_dir).expect("mkdir bin");
    let dst = bin_dir.join(vis_name());
    crate::copy_exec(stub_bin, &dst).expect("copy stub");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p = std::fs::metadata(&dst).unwrap().permissions();
        p.set_mode(0o755);
        std::fs::set_permissions(&dst, p).unwrap();
    }
    // SHA256SUMS + manifest
    let h = sha256_hex(&dst);
    let sums = format!("{h}  bin/{}\n", vis_name());
    std::fs::write(tc.join("SHA256SUMS"), sums).expect("sums");
    let manifest = format!("{{\"spec\":\"{spec}\",\"target\":\"{target}\"}}\n");
    std::fs::write(tc.join("manifest.json"), manifest).expect("manifest");
}

fn run_visup(
    home: &Path,
    cwd: &Path,
    args: &[&str],
    envs: &[(&str, &str)],
) -> (i32, String, String) {
    let mut cmd = Command::new(visup_bin());
    cmd.env("VISUP_HOME", home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .current_dir(cwd)
        .args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = crate::run_cmd(&mut cmd).expect("chạy visup");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn make_proxy_shim(dir: &Path) -> PathBuf {
    let shim = dir.join(vis_name());
    let src = visup_bin();
    // hardlink rồi fallback copy
    if std::fs::hard_link(&src, &shim).is_err() {
        crate::copy_exec(&src, &shim).expect("copy visup->vis shim");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p = std::fs::metadata(&shim).unwrap().permissions();
        p.set_mode(0o755);
        std::fs::set_permissions(&shim, p).unwrap();
    }
    shim
}

fn run_proxy(
    shim: &Path,
    home: &Path,
    cwd: &Path,
    args: &[&str],
    envs: &[(&str, &str)],
) -> (i32, String, String) {
    let mut cmd = Command::new(shim);
    cmd.env("VISUP_HOME", home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .current_dir(cwd)
        .args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = crate::run_cmd(&mut cmd).expect("chạy proxy");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn write_settings(home: &Path, default: Option<&str>, overrides: &[(&Path, &str)]) {
    let mut s = String::new();
    if let Some(d) = default {
        s.push_str(&format!("default_toolchain = \"{d}\"\n"));
    }
    if !overrides.is_empty() {
        s.push_str("\n[overrides]\n");
        for (p, spec) in overrides {
            let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            let ps = p.display().to_string().replace('\\', "\\\\");
            s.push_str(&format!("\"{ps}\" = \"{spec}\"\n"));
        }
    }
    std::fs::create_dir_all(home).unwrap();
    std::fs::write(home.join("settings.toml"), s).unwrap();
}

#[test]
fn uu_tien_5_bac_plus_env_override_toolchain_version_default() {
    let root = tmp("prio5");
    let home = root.join("home");
    std::fs::create_dir_all(&home).unwrap();
    // build stub binaries
    let b130 = root.join("build-130");
    let b140 = root.join("build-140");
    std::fs::create_dir_all(&b130).unwrap();
    std::fs::create_dir_all(&b140).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    let stub140 = compile_vis_stub(&b140, "1.4.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    install_stub_toolchain(&home, "1.4.0", &stub140);

    let proj = root.join("proj");
    let sub = proj.join("a/b/c");
    std::fs::create_dir_all(&sub).unwrap();
    write_settings(&home, Some("1.4.0"), &[]);

    let shim_dir = root.join("bin");
    std::fs::create_dir_all(&shim_dir).unwrap();
    let shim = make_proxy_shim(&shim_dir);

    // Bậc 5: default
    let (c, o, e) = run_proxy(&shim, &home, &sub, &["--version"], &[]);
    assert_eq!(c, 0, "default: {e}\n{o}");
    assert!(o.contains("vis-stub 1.4.0"), "default phải chọn 1.4.0: {o}");

    // Bậc 4b: .vis-version
    std::fs::write(proj.join(".vis-version"), "1.3.0\n").unwrap();
    let (c, o, e) = run_proxy(&shim, &home, &sub, &["--version"], &[]);
    assert_eq!(c, 0, ".vis-version: {e}\n{o}");
    assert!(
        o.contains("vis-stub 1.3.0"),
        ".vis-version phải chọn 1.3.0: {o}"
    );

    // Bậc 4a: vis-toolchain.toml thắng .vis-version
    std::fs::write(
        proj.join("vis-toolchain.toml"),
        "[toolchain]\nchannel = \"1.4.0\"\n",
    )
    .unwrap();
    let (c, o, e) = run_proxy(&shim, &home, &sub, &["--version"], &[]);
    assert_eq!(c, 0, "toolchain.toml: {e}\n{o}");
    assert!(
        o.contains("vis-stub 1.4.0"),
        "toolchain.toml phải thắng .vis-version: {o}"
    );

    // Bậc 3: override thắng toolchain.toml
    write_settings(&home, Some("1.4.0"), &[(&proj, "1.3.0")]);
    let (c, o, e) = run_proxy(&shim, &home, &sub, &["--version"], &[]);
    assert_eq!(c, 0, "override: {e}\n{o}");
    assert!(o.contains("vis-stub 1.3.0"), "override phải thắng: {o}");

    // Bậc 2: VIS_TOOLCHAIN thắng override
    let (c, o, e) = run_proxy(
        &shim,
        &home,
        &sub,
        &["--version"],
        &[("VIS_TOOLCHAIN", "1.4.0")],
    );
    assert_eq!(c, 0, "env: {e}\n{o}");
    assert!(
        o.contains("vis-stub 1.4.0"),
        "VIS_TOOLCHAIN phải thắng: {o}"
    );

    // Bậc 1: +spec thắng tất cả
    let (c, o, e) = run_proxy(
        &shim,
        &home,
        &sub,
        &["+1.3.0", "--version"],
        &[("VIS_TOOLCHAIN", "1.4.0")],
    );
    assert_eq!(c, 0, "+spec: {e}\n{o}");
    assert!(o.contains("vis-stub 1.3.0"), "+spec phải thắng tất cả: {o}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn proxy_tuoc_plus_spec_va_chuyen_tiep_nguyen_ven_args() {
    let root = tmp("proxy-args");
    let home = root.join("home");
    let b130 = root.join("build-130");
    std::fs::create_dir_all(&b130).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    write_settings(&home, Some("1.3.0"), &[]);

    let shim_dir = root.join("bin");
    std::fs::create_dir_all(&shim_dir).unwrap();
    let shim = make_proxy_shim(&shim_dir);
    let cwd = root.join("cwd");
    std::fs::create_dir_all(&cwd).unwrap();

    let (c, o, e) = run_proxy(
        &shim,
        &home,
        &cwd,
        &["+1.3.0", "run", "hello.vis", "--flag", "a b"],
        &[],
    );
    assert_eq!(c, 0, "proxy: {e}\n{o}");
    assert!(o.contains("VIS-STUB 1.3.0"), "phải chạy stub 1.3.0: {o}");
    // +1.3.0 phải bị tước; các arg còn lại giữ nguyên thứ tự
    assert!(
        o.contains("ARGS:run\x1fhello.vis\x1f--flag\x1fa b"),
        "args không nguyên vẹn: {o}"
    );
    assert!(!o.contains("+1.3.0"), "không được chuyển +spec: {o}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn parent_walk_tim_vis_toolchain_toml_tu_thu_muc_con() {
    let root = tmp("walk");
    let home = root.join("home");
    let b130 = root.join("build-130");
    let b140 = root.join("build-140");
    std::fs::create_dir_all(&b130).unwrap();
    std::fs::create_dir_all(&b140).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    let stub140 = compile_vis_stub(&b140, "1.4.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    install_stub_toolchain(&home, "1.4.0", &stub140);
    write_settings(&home, Some("1.4.0"), &[]);

    let proj = root.join("proj");
    let deep = proj.join("a/b/c");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(
        proj.join("vis-toolchain.toml"),
        "[toolchain]\nchannel = \"1.3.0\"\n",
    )
    .unwrap();

    let shim_dir = root.join("bin");
    std::fs::create_dir_all(&shim_dir).unwrap();
    let shim = make_proxy_shim(&shim_dir);

    let (c, o, e) = run_proxy(&shim, &home, &deep, &["--version"], &[]);
    assert_eq!(c, 0, "walk: {e}\n{o}");
    assert!(
        o.contains("vis-stub 1.3.0"),
        "phải tìm thấy toolchain.toml ở cha: {o}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn parent_walk_dung_tai_bien_home() {
    let root = tmp("walk-home");
    let fake_home = root.join("fakehome");
    let home = root.join("visuphome");
    let b130 = root.join("build-130");
    let b140 = root.join("build-140");
    std::fs::create_dir_all(&b130).unwrap();
    std::fs::create_dir_all(&b140).unwrap();
    std::fs::create_dir_all(&fake_home).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    let stub140 = compile_vis_stub(&b140, "1.4.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    install_stub_toolchain(&home, "1.4.0", &stub140);
    write_settings(&home, Some("1.4.0"), &[]);

    // .vis-version nằm trên fake_home (ngoài biên) - không được chọn
    let above = root.join("above");
    let work = above.join("work");
    std::fs::create_dir_all(&work).unwrap();
    // Đặt fake_home = work để walk dừng tại work, còn .vis-version ở above
    std::fs::write(above.join(".vis-version"), "1.3.0\n").unwrap();

    let shim_dir = root.join("bin");
    std::fs::create_dir_all(&shim_dir).unwrap();
    let shim = make_proxy_shim(&shim_dir);

    // chạy với HOME=fake_home=work, cwd=work -> không thấy .vis-version ở above
    let mut cmd = Command::new(&shim);
    cmd.env("VISUP_HOME", &home)
        .env("HOME", &work)
        .env("USERPROFILE", &work)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .current_dir(&work)
        .arg("--version");
    let out = crate::run_cmd(&mut cmd).expect("run");
    let c = out.status.code().unwrap_or(-1);
    let o = String::from_utf8_lossy(&out.stdout).to_string();
    let e = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(c, 0, "home boundary: {e}\n{o}");
    // phải rơi về default 1.4.0, không leo lên above lấy 1.3.0
    assert!(o.contains("vis-stub 1.4.0"), "phải dừng tại biên HOME: {o}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn chong_de_quy_vo_tan_recursion_depth() {
    let root = tmp("recur");
    let home = root.join("home");
    let b130 = root.join("build-130");
    std::fs::create_dir_all(&b130).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    write_settings(&home, Some("1.3.0"), &[]);

    let shim_dir = root.join("bin");
    std::fs::create_dir_all(&shim_dir).unwrap();
    let shim = make_proxy_shim(&shim_dir);
    let cwd = root.join("cwd");
    std::fs::create_dir_all(&cwd).unwrap();

    let (c, _o, e) = run_proxy(
        &shim,
        &home,
        &cwd,
        &["--version"],
        &[("VISUP_RECURSION_DEPTH", "8")],
    );
    assert_eq!(c, 2, "depth 8 phải thoát 2: {e}");
    assert!(
        e.contains("đệ quy") || e.contains("recursion") || e.contains("VISUP_RECURSION_DEPTH"),
        "thông báo rõ: {e}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn visup_which_va_show_bao_nguon_dung() {
    let root = tmp("which-show");
    let home = root.join("home");
    let b130 = root.join("build-130");
    std::fs::create_dir_all(&b130).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    write_settings(&home, Some("1.3.0"), &[]);

    let cwd = root.join("proj");
    std::fs::create_dir_all(&cwd).unwrap();

    let (c, o, e) = run_visup(&home, &cwd, &["which", "vis"], &[]);
    assert_eq!(c, 0, "which: {e}\n{o}");
    assert!(o.contains("1.3.0"), "which phải trỏ 1.3.0: {o}");
    assert!(o.contains("bin"), "which phải có bin: {o}");

    let (c, o, e) = run_visup(&home, &cwd, &["show"], &[]);
    assert_eq!(c, 0, "show: {e}\n{o}");
    assert!(o.contains("active_spec=1.3.0"), "show spec: {o}");
    assert!(o.contains("active_source="), "show source: {o}");
    assert!(
        o.contains("active_vis_version=vis-stub 1.3.0"),
        "show version: {o}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn visup_run_ephemeral_khong_doi_default() {
    let root = tmp("run-ephemeral");
    let home = root.join("home");
    let b130 = root.join("build-130");
    let b140 = root.join("build-140");
    std::fs::create_dir_all(&b130).unwrap();
    std::fs::create_dir_all(&b140).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    let stub140 = compile_vis_stub(&b140, "1.4.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    install_stub_toolchain(&home, "1.4.0", &stub140);
    write_settings(&home, Some("1.4.0"), &[]);
    let cwd = root.join("cwd");
    std::fs::create_dir_all(&cwd).unwrap();

    let (c, o, e) = run_visup(&home, &cwd, &["run", "1.3.0", "--", "--version"], &[]);
    assert_eq!(c, 0, "run: {e}\n{o}");
    assert!(o.contains("vis-stub 1.3.0"), "run phải dùng 1.3.0: {o}");

    let (c, o, e) = run_visup(&home, &cwd, &["default"], &[]);
    assert_eq!(c, 0, "default: {e}");
    assert_eq!(o.trim(), "1.4.0", "default không được đổi sau run: {o}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a4_inline_comment_trong_toolchain_toml_va_version_file() {
    let root = tmp("a4-comment");
    let home = root.join("home");
    let b130 = root.join("build-130");
    let b140 = root.join("build-140");
    std::fs::create_dir_all(&b130).unwrap();
    std::fs::create_dir_all(&b140).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    let stub140 = compile_vis_stub(&b140, "1.4.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    install_stub_toolchain(&home, "1.4.0", &stub140);
    write_settings(&home, Some("1.4.0"), &[]);

    let proj = root.join("proj");
    let sub = proj.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(
        proj.join("vis-toolchain.toml"),
        "[toolchain]\nchannel = \"1.3.0\" # ghi chú\n",
    )
    .unwrap();

    let shim_dir = root.join("bin");
    std::fs::create_dir_all(&shim_dir).unwrap();
    let shim = make_proxy_shim(&shim_dir);
    let (c, o, e) = run_proxy(&shim, &home, &sub, &["--version"], &[]);
    assert_eq!(c, 0, "toml comment: {e}\n{o}");
    assert!(o.contains("vis-stub 1.3.0"), "phải bỏ comment toml: {o}");

    std::fs::remove_file(proj.join("vis-toolchain.toml")).unwrap();
    std::fs::write(proj.join(".vis-version"), "1.3.0 # ghi chú\n").unwrap();
    let (c, o, e) = run_proxy(&shim, &home, &sub, &["--version"], &[]);
    assert_eq!(c, 0, "version comment: {e}\n{o}");
    assert!(
        o.contains("vis-stub 1.3.0"),
        "phải bỏ comment .vis-version: {o}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a5_visup_run_chong_de_quy() {
    let root = tmp("a5-run-recur");
    let home = root.join("home");
    let b130 = root.join("build-130");
    std::fs::create_dir_all(&b130).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    write_settings(&home, Some("1.3.0"), &[]);
    let cwd = root.join("cwd");
    std::fs::create_dir_all(&cwd).unwrap();

    let (c, _o, e) = run_visup(
        &home,
        &cwd,
        &["run", "1.3.0", "--", "--version"],
        &[("VISUP_RECURSION_DEPTH", "8")],
    );
    assert_eq!(c, 2, "run depth 8 phải thoát 2: {e}");
    assert!(
        e.contains("đệ quy") || e.contains("VISUP_RECURSION_DEPTH"),
        "thông báo rõ: {e}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a6_giai_kenh_thong_nhat_cho_default_run_verify() {
    let root = tmp("a6-channel");
    let home = root.join("home");
    let b130 = root.join("build-130");
    std::fs::create_dir_all(&b130).unwrap();
    let stub130 = compile_vis_stub(&b130, "1.3.0");
    install_stub_toolchain(&home, "1.3.0", &stub130);
    std::fs::create_dir_all(home.join("channels")).unwrap();
    std::fs::write(home.join("channels").join("stable"), "1.3.0\n").unwrap();
    let cwd = root.join("cwd");
    std::fs::create_dir_all(&cwd).unwrap();

    let (c, _o, e) = run_visup(&home, &cwd, &["default", "stable"], &[]);
    assert_eq!(c, 0, "default stable: {e}");
    let (c, o, _e) = run_visup(&home, &cwd, &["default"], &[]);
    assert_eq!(c, 0);
    assert_eq!(o.trim(), "1.3.0", "default phải giải kênh: {o}");

    let (c, o, e) = run_visup(&home, &cwd, &["run", "stable", "--", "--version"], &[]);
    assert_eq!(c, 0, "run stable: {e}\n{o}");
    assert!(o.contains("vis-stub 1.3.0"), "run qua kênh: {o}");

    let (c, o, e) = run_visup(&home, &cwd, &["verify", "stable"], &[]);
    assert_eq!(c, 0, "verify stable: {e}\n{o}");
    assert!(o.contains("ok - 1.3.0"), "verify qua kênh: {o}");

    let _ = std::fs::remove_dir_all(&root);
}
