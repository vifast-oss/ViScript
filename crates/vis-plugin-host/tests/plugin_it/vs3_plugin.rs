// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-307 (VD-278/VD-281/VD-283)** — plugin động WASI/WASM: ABI, sandbox `cap[...]`,
//! tắt cứng khi `--strict-caps`/`--sandbox`, parity interp↔VM qua runtime thật.
//!
//! Plugin mẫu `test/plugin-wasi/mau.rs` được dựng bằng `rustc --target wasm32-wasip1` (không
//! thêm crate, không tải gì). Runtime dò `wasmtime` → Python `wasmtime` → Node `node:wasi`;
//! thiếu cả ba ⇒ in `BLOCKED-ENV` (cùng quy ước ST-299a/b), không giả vờ đã chạy.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use vis_plugin_abi::{Cap, PluginValue};
use vis_plugin_host::{ChinhSach, PluginWasi};

fn goc_repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn thu_muc_tam(ten: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-plugin-wasi-{ten}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

/// Tệp chạy được: nhận đúng đường dẫn, hoặc thêm `.exe` trên Windows (`rustc` → `rustc.exe`).
fn tep_rustc(p: &Path) -> Option<PathBuf> {
    if p.is_file() {
        return Some(p.to_path_buf());
    }
    #[cfg(windows)]
    {
        let exe = p.with_extension("exe");
        if exe.is_file() {
            return Some(exe);
        }
    }
    None
}

/// Dò `rustc`: **ưu tiên `VIS_RUSTC`**, rồi `CARGO_HOME/bin`, `$HOME/.cargo/bin`,
/// `%USERPROFILE%\.cargo\bin`, cuối cùng `PATH` — chấp nhận cả `rustc` lẫn `rustc.exe`
/// (Windows quick ST-307 chỉ có `rustc.exe` nên bản cũ trả `None`).
fn tim_rustc() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("VIS_RUSTC") {
        let p = PathBuf::from(p);
        if let Some(t) = tep_rustc(&p) {
            return Some(t);
        }
        eprintln!(
            "BLOCKED-ENV: VIS_RUSTC=`{}` không phải tệp chạy được — dò tiếp",
            p.display()
        );
    }
    for bien in ["CARGO_HOME", "HOME", "USERPROFILE"] {
        if let Some(goc) = std::env::var_os(bien) {
            let goc = PathBuf::from(goc);
            let bin = if bien == "CARGO_HOME" {
                goc.join("bin")
            } else {
                goc.join(".cargo").join("bin")
            };
            for ten in ["rustc", "rustc.exe"] {
                if let Some(t) = tep_rustc(&bin.join(ten)) {
                    return Some(t);
                }
            }
        }
    }
    let path = std::env::var_os("PATH")?;
    for d in std::env::split_paths(&path) {
        for ten in ["rustc", "rustc.exe"] {
            if let Some(t) = tep_rustc(&d.join(ten)) {
                return Some(t);
            }
        }
    }
    None
}

/// `true` nếu `rustc` gọi được qua `PATH` (nguồn thứ hai, độc lập với [`tim_rustc`]).
fn goi_duoc_rustc() -> bool {
    Command::new("rustc")
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Windows/macOS có `rustc` ⇒ máy đủ toolchain, **phải chạy WASI thật**; không được "xanh giả"
/// bằng cách bỏ qua. Linux vẫn cho phép `BLOCKED-ENV` khi container thiếu runtime/target.
fn bat_buoc_chay_that() -> bool {
    cfg!(any(windows, target_os = "macos")) && goi_duoc_rustc()
}

/// Thiếu môi trường: in `BLOCKED-ENV`; trên Windows/macOS có `rustc` thì **panic** thay vì
/// trả về âm thầm (bài học Windows quick ST-307: 4 ca bị bỏ qua mà vẫn báo pass).
fn thieu_moi_truong(ly_do: &str) {
    if bat_buoc_chay_that() {
        panic!(
            "BLOCKED-ENV: {ly_do} — {} có rustc nên test phải chạy WASI thật, không được bỏ qua",
            std::env::consts::OS
        );
    }
    eprintln!("BLOCKED-ENV: {ly_do}");
}

/// Dựng một plugin WASI mẫu bằng `rustc --target wasm32-wasip1`; `None` ⇒ thiếu toolchain wasm.
fn dung_plugin_wasm_mot_lan(src_rel: &str, out_rel: &str, nhan: &str) -> Option<PathBuf> {
    let goc = goc_repo();
    let src = goc.join(src_rel);
    let out = goc.join(out_rel);
    let moi_hon = || -> bool {
        let (Ok(a), Ok(b)) = (std::fs::metadata(&out), std::fs::metadata(&src)) else {
            return false;
        };
        match (a.modified(), b.modified()) {
            (Ok(a), Ok(b)) => a >= b,
            _ => false,
        }
    };
    if !moi_hon() {
        std::fs::create_dir_all(out.parent()?).ok()?;
        let rustc = match tim_rustc() {
            Some(r) => r,
            None => {
                thieu_moi_truong(
                    "không tìm thấy rustc (đã dò VIS_RUSTC, CARGO_HOME/bin, \
                     ~/.cargo/bin, USERPROFILE/.cargo/bin, PATH kể cả rustc.exe)",
                );
                return None;
            }
        };
        // VD-489 D4: biên dịch ra tệp tạm duy nhất rồi rename để tránh race trên Windows.
        let tid = format!("{:?}", std::thread::current().id());
        let tid: String = tid.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let tmp = out.with_file_name(format!("{nhan}.{}.{}.tmp.wasm", std::process::id(), tid));
        let st = match Command::new(rustc)
            .args(["--target", "wasm32-wasip1", "-O", "--edition", "2021"])
            .arg(&src)
            .arg("-o")
            .arg(&tmp)
            .current_dir(&goc)
            .status()
        {
            Ok(st) => st,
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                thieu_moi_truong(&format!("không chạy được rustc: {e}"));
                return None;
            }
        };
        if !st.success() {
            let _ = std::fs::remove_file(&tmp);
            thieu_moi_truong(
                "rustc không dựng được wasm32-wasip1 cho plugin mẫu \
                 (cài `rustup target add wasm32-wasip1`)",
            );
            return None;
        }
        if let Err(_e) = std::fs::rename(&tmp, &out) {
            // Binary test khác có thể vừa ghi xong: dùng bản đã có.
            let _ = std::fs::remove_file(&tmp);
            if !out.is_file() {
                thieu_moi_truong(&format!(
                    "không thể đặt {nhan}.wasm vào đích và không có bản hợp lệ sẵn có"
                ));
                return None;
            }
        }
        if !out.is_file() {
            thieu_moi_truong(
                "rustc không dựng được wasm32-wasip1 cho plugin mẫu \
                 (cài `rustup target add wasm32-wasip1`)",
            );
            return None;
        }
    }
    Some(out)
}

/// Dựng (một lần) plugin mẫu ABI v1; `None` ⇒ môi trường thiếu toolchain wasm ⇒ `BLOCKED-ENV`.
fn plugin_mau() -> Option<&'static Path> {
    static MOT_LAN: OnceLock<Option<PathBuf>> = OnceLock::new();
    MOT_LAN
        .get_or_init(|| {
            dung_plugin_wasm_mot_lan(
                "test/plugin-wasi/mau.rs",
                "target/plugin-wasi/mau.wasm",
                "mau",
            )
        })
        .as_deref()
}

/// Dựng (một lần) plugin mẫu ABI v3.
fn plugin_mau_v3() -> Option<&'static Path> {
    static MOT_LAN: OnceLock<Option<PathBuf>> = OnceLock::new();
    MOT_LAN
        .get_or_init(|| {
            dung_plugin_wasm_mot_lan(
                "test/plugin-wasi/mau_v3.rs",
                "target/plugin-wasi/mau_v3.wasm",
                "mau_v3",
            )
        })
        .as_deref()
}

/// Dựng (một lần) plugin mẫu ABI v3 có `timeout_ms=150` và hàm lặp vô hạn.
fn plugin_mau_v3_cham() -> Option<&'static Path> {
    static MOT_LAN: OnceLock<Option<PathBuf>> = OnceLock::new();
    MOT_LAN
        .get_or_init(|| {
            dung_plugin_wasm_mot_lan(
                "test/plugin-wasi/mau_v3_cham.rs",
                "target/plugin-wasi/mau_v3_cham.wasm",
                "mau_v3_cham",
            )
        })
        .as_deref()
}

fn co_runtime() -> bool {
    vis_plugin_host::wasi::tim_runtime().is_ok()
}

fn nap_mau(caps: Vec<Cap>) -> PluginWasi {
    let wasm = plugin_mau().expect("có plugin mẫu");
    PluginWasi::nap(wasm, caps, ChinhSach::moi()).expect("nạp plugin WASI")
}

#[test]
fn nap_plugin_va_goi_cong() {
    if !co_runtime() {
        thieu_moi_truong("không có runtime WASI (wasmtime/python-wasmtime/node)");
        return;
    }
    let Some(_) = plugin_mau() else {
        thieu_moi_truong("không dựng được wasm32-wasip1 cho plugin mẫu");
        return;
    };
    let p = nap_mau(Vec::new());
    assert_eq!(p.manifest().module, "mau");
    assert_eq!(p.manifest().abi, 1);
    assert_eq!(p.manifest().tim("cong").map(|h| h.params.len()), Some(2));
    assert!(
        matches!(
            p.runtime(),
            vis_plugin_host::Runtime::Wasmtime(_)
                | vis_plugin_host::Runtime::Python(_)
                | vis_plugin_host::Runtime::Node(_)
        ),
        "runtime: {:?}",
        p.runtime()
    );
    let kq = p
        .goi("cong", &[PluginValue::Int(2), PluginValue::Int(3)])
        .expect("gọi cong");
    assert_eq!(kq, PluginValue::Int(5));
}

#[test]
fn parity_interp_vm_qua_wasi() {
    if !co_runtime() || plugin_mau().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let src = "fn cong(a: int, b: int) -> int:\n    a + b\n\nfn main() -> int:\n    cong(2, 3)\n";
    let p = vis_syntax::parse(src, vis_syntax::Mode::Script);
    assert!(p.diagnostics.is_empty(), "parse: {:?}", p.diagnostics);
    let l = vis_syntax::lex(src, vis_syntax::Mode::Script);
    let h = vis_types::lower_with(
        &p.cst,
        &l,
        vis_types::LowerOptions {
            std_mods: vec!["fs".into(), "str".into()],
            ..Default::default()
        },
    );
    assert!(h.is_clean(), "lower: {:?}", h.diagnostics);
    let t = vis_types::check(&h.hir, &h.symbols, &h.types);
    assert!(t.is_clean(), "tyck: {:?}", t.diags);
    let i = vis_interp::run(src, &h.hir, &h.symbols, &h.types, &[]);
    let m = vis_bytecode::compile(&h.hir, &h.symbols, src).expect("compile");
    let v = vis_vm::run(&m, src, &[]);
    assert!(i.is_clean(), "interp: {:?}", i.diagnostics);
    assert!(v.is_clean(), "vm: {:?}", v.diagnostics);
    let iv = vis_plugin_host::convert::tu_value(i.value.clone().expect("interp value"))
        .expect("interp ABI");
    let vv =
        vis_plugin_host::convert::tu_value(v.value.clone().expect("vm value")).expect("vm ABI");
    assert_eq!(iv, vv, "interp và VM phải cùng giá trị");

    let plugin = nap_mau(Vec::new());
    let kq = plugin
        .goi("cong", &[PluginValue::Int(2), PluginValue::Int(3)])
        .expect("gọi cong");
    assert_eq!(kq, iv);
    assert_eq!(kq, vv);
    assert_eq!(kq, PluginValue::Int(5));
}

#[test]
fn cap_dir_la_sandbox_tu_nhien() {
    if !co_runtime() || plugin_mau().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let d = thu_muc_tam("cap");
    let f = d.join("in.txt");
    std::fs::write(&f, "xin chào wasi").expect("fixture");
    let guest = "/cap0/in.txt".to_string();

    // Không cap ⇒ plugin không thấy preopen nào.
    let khong = nap_mau(Vec::new());
    let e = khong
        .goi("doc", &[PluginValue::Str(guest.clone())])
        .expect_err("thiếu cap phải bị từ chối");
    assert_eq!(e.code, "VS0604", "{e}");

    // cap chỉ đọc ⇒ đọc được, ghi bị từ chối.
    let doc = nap_mau(vec![Cap::dir(&d, false)]);
    let kq = doc
        .goi("doc", &[PluginValue::Str(guest.clone())])
        .expect("đọc trong cap");
    assert_eq!(kq, PluginValue::Str("xin chào wasi".into()));
    let e = doc
        .goi(
            "ghi",
            &[
                PluginValue::Str(guest.clone()),
                PluginValue::Str("mới".into()),
            ],
        )
        .expect_err("cap chỉ đọc không được ghi");
    assert_eq!(e.code, "VS0604", "{e}");
    assert_eq!(
        std::fs::read_to_string(&f).expect("fixture còn"),
        "xin chào wasi"
    );

    // cap ghi ⇒ ghi được.
    let ghi = nap_mau(vec![Cap::dir(&d, true)]);
    let kq = ghi
        .goi(
            "ghi",
            &[
                PluginValue::Str(guest.clone()),
                PluginValue::Str("đã ghi".into()),
            ],
        )
        .expect("ghi trong cap");
    assert_eq!(kq, PluginValue::Unit);
    assert_eq!(std::fs::read_to_string(&f).expect("đọc lại"), "đã ghi");

    // Ngoài preopen: dùng tệp **THẬT** nằm ngoài cap. Không lấy `/etc/passwd` làm fixture
    // chính vì Windows không có tệp đó ⇒ ENOENT không chứng minh được sandbox.
    let f_ngoai =
        std::env::temp_dir().join(format!("vis-plugin-wasi-ngoai-{}.txt", std::process::id()));
    std::fs::write(&f_ngoai, "ngoài cap").expect("fixture ngoài cap");
    let e = ghi
        .goi(
            "doc",
            &[PluginValue::Str(f_ngoai.to_string_lossy().into_owned())],
        )
        .expect_err("tệp thật ngoài cap phải bị từ chối");
    assert_eq!(e.code, "VS0604", "{e}");
    assert!(e.message.contains("không đọc được"), "{e}");
    assert!(e.message.contains("os error"), "{e}");
    assert_eq!(
        std::fs::read_to_string(&f_ngoai).expect("host vẫn đọc được tệp ngoài cap"),
        "ngoài cap",
        "tệp ngoài cap phải tồn tại — bị từ chối là do sandbox, không phải ENOENT"
    );

    // Thoát cap bằng `..` tới đúng tệp thật đó cũng phải bị WASI từ chối.
    let ten_ngoai = f_ngoai
        .file_name()
        .expect("tên tệp ngoài cap")
        .to_string_lossy()
        .into_owned();
    let e = ghi
        .goi("doc", &[PluginValue::Str(format!("/cap0/../{ten_ngoai}"))])
        .expect_err("`..` ra ngoài cap phải bị từ chối");
    assert_eq!(e.code, "VS0604", "{e}");
    assert!(e.message.contains("os error"), "{e}");

    // Linux/macOS: `/etc/passwd` tồn tại thật nhưng ngoài preopen ⇒ vẫn bị từ chối.
    #[cfg(unix)]
    {
        assert!(Path::new("/etc/passwd").is_file());
        let e = ghi
            .goi("doc", &[PluginValue::Str("/etc/passwd".into())])
            .expect_err("/etc/passwd ngoài cap phải bị từ chối");
        assert_eq!(e.code, "VS0604", "{e}");
    }
}

/// **ST-309** — symlink **bên trong preopen** trỏ ra ngoài `cap[Dir]` vẫn bị WASI từ chối
/// (`VS0604`), không rò nội dung ngoài. Chỉ Unix có symlink; cùng đường `cap_dir_la_sandbox_tu_nhien`.
#[cfg(unix)]
#[test]
fn preopen_khong_di_theo_symlink_ra_ngoai() {
    if !co_runtime() || plugin_mau().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let d = thu_muc_tam("cap-link");
    let ngoai = std::env::temp_dir().join(format!(
        "vis-plugin-wasi-ngoai-link-{}.txt",
        std::process::id()
    ));
    std::fs::write(&ngoai, "NGOAI").expect("tệp ngoài");
    std::os::unix::fs::symlink(&ngoai, d.join("link.txt")).expect("symlink");
    let p = nap_mau(vec![Cap::dir(&d, false)]);
    let e = p
        .goi("doc", &[PluginValue::Str("/cap0/link.txt".into())])
        .expect_err("symlink ra ngoài preopen phải bị từ chối");
    assert_eq!(e.code, "VS0604", "{e}");
    assert!(
        !e.message.contains("NGOAI"),
        "không được rò nội dung ngoài: {e}"
    );
    let _ = std::fs::remove_file(&ngoai);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn tat_cung_khi_strict_caps_hoac_sandbox() {
    let khong_ton_tai = std::env::temp_dir().join("vis-plugin-khong-ton-tai-307.wasm");
    for (cs, tu) in [
        (ChinhSach::tu_co(true, false), "strict-caps"),
        (ChinhSach::tu_co(false, true), "sandbox"),
        (ChinhSach::tu_co(true, true), "strict-caps"),
    ] {
        let e = PluginWasi::nap(&khong_ton_tai, Vec::new(), cs)
            .expect_err("chế độ hạn chế phải tắt plugin động");
        assert_eq!(e.code, "VS0604", "{e}");
        assert!(e.message.contains(tu), "thông điệp phải nêu `{tu}`: {e}");
        assert!(
            !e.message.contains("không đọc được"),
            "phải chặn TRƯỚC khi đọc tệp: {e}"
        );
    }
    assert!(!ChinhSach::moi().tat_plugin_dong());
    assert!(ChinhSach::tu_co(true, false).tat_plugin_dong());
    assert!(ChinhSach::tu_co(false, true).tat_plugin_dong());
}

#[test]
fn tu_choi_abi_lech_va_plugin_la() {
    if !co_runtime() || plugin_mau().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let d = thu_muc_tam("abi");
    let goc = std::fs::read(plugin_mau().expect("plugin mẫu")).expect("đọc wasm");

    // Đổi marker `vis_plugin_abi_v1` → `v4` (cùng độ dài, section không hỏng).
    // ST-1384: v1/v2/v3 được hỗ trợ; v4/v99 phải bị từ chối và nêu VIS_PLUGIN_ABI_V3.
    let mut sai = goc.clone();
    let marker = b"vis_plugin_abi_v1";
    let pos = sai
        .windows(marker.len())
        .position(|w| w == marker)
        .expect("wasm mẫu có marker");
    let cuoi = pos + marker.len() - 1;
    assert_eq!(sai[cuoi], b'1');
    sai[cuoi] = b'4';
    let p_sai = d.join("abi4.wasm");
    std::fs::write(&p_sai, &sai).expect("ghi wasm lệch ABI");
    let e = PluginWasi::nap(&p_sai, Vec::new(), ChinhSach::moi())
        .expect_err("ABI lệch phải bị từ chối");
    assert_eq!(e.code, "VS0501", "{e}");
    assert!(
        e.message.contains("ABI") && e.message.contains("VIS_PLUGIN_ABI_V3"),
        "{e}"
    );

    // Tệp không phải wasm.
    let p_la = d.join("la.bin");
    std::fs::write(&p_la, b"khong-phai-wasm").expect("ghi tệp lạ");
    let e =
        PluginWasi::nap(&p_la, Vec::new(), ChinhSach::moi()).expect_err("tệp lạ phải bị từ chối");
    assert_eq!(e.code, "VS0501", "{e}");
    assert!(e.message.contains("wasm"), "{e}");

    // Wasm hợp lệ nhưng không phải WASI command (mất `_start`).
    let mut khong_start = goc.clone();
    let start = b"_start";
    let pos = khong_start
        .windows(start.len())
        .position(|w| w == start)
        .expect("wasm mẫu có _start");
    khong_start[pos + start.len() - 1] = b'x';
    let p_start = d.join("khong-start.wasm");
    std::fs::write(&p_start, &khong_start).expect("ghi wasm thiếu _start");
    let e = PluginWasi::nap(&p_start, Vec::new(), ChinhSach::moi())
        .expect_err("thiếu _start phải bị từ chối");
    assert_eq!(e.code, "VS0501", "{e}");
    assert!(e.message.contains("_start"), "{e}");
}

/// **ST-1384 (ADR-040)** — plugin ABI v3 thật: export `vis_plugin_abi_v3`, handshake
/// `VIS_PLUGIN_ABI_V3=3`, manifest `abi=3` kèm giới hạn `timeout_ms`/`memory_max` (và `fuel`
/// trong biến thể patched) cùng capability manifest nhiều kind hợp lệ; gọi hàm qua codec v2/v3
/// vẫn hoạt động. Từ ST-1401 `fuel` bị fail-closed khi runtime không cưỡng chế được (Node).
#[test]
fn nap_plugin_v3_handshake_manifest_va_gioi_han() {
    if !co_runtime() || plugin_mau_v3().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let wasm = plugin_mau_v3().expect("plugin v3");
    let p = PluginWasi::nap(wasm, Vec::new(), ChinhSach::moi()).expect("nạp plugin ABI v3");
    assert_eq!(p.manifest().module, "mau_v3");
    assert_eq!(p.manifest().abi, 3);
    assert_eq!(p.manifest().timeout_ms, Some(5000));
    assert_eq!(p.manifest().memory_max, Some(33_554_432));
    assert_eq!(p.manifest().fuel, None);
    assert_eq!(
        p.manifest().caps,
        vec![("Dir".to_string(), false), ("File".to_string(), false)]
    );
    let kq = p
        .goi("cong", &[PluginValue::Int(4), PluginValue::Int(6)])
        .expect("gọi cong trên plugin v3");
    assert_eq!(kq, PluginValue::Int(10));
}

fn thay_cung_do_dai(goc: &[u8], cu: &[u8], moi: &[u8]) -> Vec<u8> {
    assert_eq!(cu.len(), moi.len(), "thay phải cùng độ dài");
    let mut b = goc.to_vec();
    let pos = b
        .windows(cu.len())
        .position(|w| w == cu)
        .unwrap_or_else(|| {
            panic!(
                "không thấy chuỗi `{}` trong wasm mẫu",
                String::from_utf8_lossy(cu)
            )
        });
    b[pos..pos + cu.len()].copy_from_slice(moi);
    b
}

/// **ST-1384 (ADR-040)** — lỗi cấu trúc/thương lượng v3 đều `VS0501` rõ ràng: lệch
/// export↔handshake, lệch manifest↔export, marker lạ, handshake lệch marker, `memory_max`
/// tĩnh nhỏ hơn memory wasm, cap kind lạ.
#[test]
fn v3_tu_choi_abi_lech_va_manifest_gioi_han_sai() {
    if !co_runtime() || plugin_mau_v3().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let goc = std::fs::read(plugin_mau_v3().expect("plugin v3")).expect("đọc wasm v3");
    let goc_v1 = std::fs::read(plugin_mau().expect("plugin v1")).expect("đọc wasm v1");
    let d = thu_muc_tam("abi-v3-sai");
    let ca = [
        (
            "export v3 -> v2 (lệch handshake)",
            thay_cung_do_dai(&goc, b"vis_plugin_abi_v3", b"vis_plugin_abi_v2"),
            "không nhất quán",
        ),
        (
            "export v3 -> v9 (ABI lạ)",
            thay_cung_do_dai(&goc, b"vis_plugin_abi_v3", b"vis_plugin_abi_v9"),
            "VIS_PLUGIN_ABI_V3",
        ),
        (
            "handshake V3=3 -> V2=3 (marker lệch giá trị)",
            thay_cung_do_dai(&goc, b"VIS_PLUGIN_ABI_V3=3", b"VIS_PLUGIN_ABI_V2=3"),
            "không nhất quán",
        ),
        (
            "manifest v3 dùng abi=2 (khoá v3 cần abi=3)",
            thay_cung_do_dai(&goc, b"module=mau_v3\nabi=3\n", b"module=mau_v3\nabi=2\n"),
            "cần `abi=3`",
        ),
        (
            "manifest v1 abi=1 -> abi=2 (lệch export v1)",
            thay_cung_do_dai(&goc_v1, b"module=mau\nabi=1\n", b"module=mau\nabi=2\n"),
            "manifest v2",
        ),
        (
            "memory_max=33554432 -> 01000000 (thiếu memory tĩnh)",
            thay_cung_do_dai(&goc, b"memory_max=33554432", b"memory_max=01000000"),
            "memory_max",
        ),
        (
            "cap=Dir;ro -> cap=Bad;ro (kind lạ)",
            thay_cung_do_dai(&goc, b"cap=Dir;ro", b"cap=Bad;ro"),
            "kind cap lạ",
        ),
    ];
    for (i, (nhan, bytes, mong)) in ca.iter().enumerate() {
        let p = d.join(format!("sai-{i}.wasm"));
        std::fs::write(&p, bytes).expect("ghi wasm sai");
        let e = PluginWasi::nap(&p, Vec::new(), ChinhSach::moi())
            .expect_err(&format!("{nhan}: phải bị từ chối"));
        assert_eq!(e.code, "VS0501", "{nhan}: {e}");
        assert!(
            e.message.contains(mong),
            "{nhan}: thiếu `{mong}` trong `{e}`"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1384 (ADR-040)** — `timeout_ms` trong manifest v3 có hiệu lực thật end-to-end: plugin
/// có hàm lặp vô hạn bị kill đúng hạn 150 ms và trả `VS0501`.
#[test]
fn plugin_v3_timeout_manifest_kill_hieu_luc() {
    if !co_runtime() || plugin_mau_v3_cham().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let wasm = plugin_mau_v3_cham().expect("plugin v3 chậm");
    let p = PluginWasi::nap(wasm, Vec::new(), ChinhSach::moi()).expect("nạp plugin v3 chậm");
    assert_eq!(p.manifest().timeout_ms, Some(150));
    let bat_dau = std::time::Instant::now();
    let e = p
        .goi("quay", &[])
        .expect_err("vòng lặp vô hạn phải quá hạn");
    assert_eq!(e.code, "VS0501", "{e}");
    assert!(e.message.contains("quá hạn 150 ms"), "{e}");
    assert!(
        bat_dau.elapsed() < std::time::Duration::from_secs(5),
        "phải kill nhanh theo timeout_ms của manifest"
    );
}

#[test]
fn codec_gia_tri_tron_vong_va_sai_thi_loi() {
    let ds = vec![
        PluginValue::Unit,
        PluginValue::Bool(true),
        PluginValue::Int(-7),
        PluginValue::Float(1.5),
        PluginValue::Str("xin chào\nwasi".into()),
        PluginValue::Bytes(vec![0, 255, 16]),
        PluginValue::List(vec![
            PluginValue::Int(1),
            PluginValue::Str("a".into()),
            PluginValue::Bool(false),
        ]),
        PluginValue::Map(vec![(PluginValue::Str("k".into()), PluginValue::Int(9))]),
        PluginValue::Option(Some(Box::new(PluginValue::Int(3)))),
        PluginValue::Option(None),
        PluginValue::Result(Ok(Box::new(PluginValue::Str("ok".into())))),
        PluginValue::Cap {
            kind: "Dir".into(),
            root: "/tmp/x".into(),
            write: true,
        },
    ];
    for v in ds {
        let s = vis_plugin_host::wasi::ma_hoa(&v);
        let lai = vis_plugin_host::wasi::giai_ma(&s).expect("giải mã");
        assert_eq!(lai, v, "codec: {s}");
    }
    for sai in ["", "x:", "i:abc:", "s:2:61", "l:2:i:1:", "c:1:44"] {
        assert!(
            vis_plugin_host::wasi::giai_ma(sai).is_err(),
            "phải lỗi: `{sai}`"
        );
    }
}

#[cfg(unix)]
#[test]
fn st1075_nap_tu_choi_fifo_va_tep_qua_tran() {
    let d = thu_muc_tam("st1075");
    let fifo = d.join("fifo.wasm");
    assert!(Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    let e = PluginWasi::nap(&fifo, Vec::new(), ChinhSach::moi())
        .expect_err("FIFO phải bị từ chối không treo");
    assert!(e.message.contains("tệp thường"), "{e}");
    let lon = d.join("lon.wasm");
    let f = std::fs::File::create(&lon).unwrap();
    f.set_len(vis_plugin_host::wasi::MAX_WASM_BYTES as u64 + 1)
        .unwrap();
    drop(f);
    let e2 = PluginWasi::nap(&lon, Vec::new(), ChinhSach::moi())
        .expect_err("tệp quá trần phải bị từ chối");
    assert!(e2.message.contains("quá lớn"), "{e2}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1401** — `memory_max` trong manifest có hiệu lực **động** theo runtime: hàm `phinh`
/// xin 128 MiB vượt trần 32 MiB bị chặn (Node `--wasm-max-mem-pages`, wasmtime
/// `-W max-memory-size`, Python `Store.set_limits`), host trả `VS0501`; hàm bình thường vẫn chạy.
#[test]
fn plugin_v3_memory_max_cuong_che_dong() {
    if !co_runtime() || plugin_mau_v3().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let wasm = plugin_mau_v3().expect("plugin v3");
    let p = PluginWasi::nap(wasm, Vec::new(), ChinhSach::moi()).expect("nạp plugin v3");
    let kq = p
        .goi("cong", &[PluginValue::Int(4), PluginValue::Int(6)])
        .expect("gọi cong trong trần bộ nhớ");
    assert_eq!(kq, PluginValue::Int(10));
    let e = p
        .goi("phinh", &[])
        .expect_err("xin 128 MiB vượt memory_max=32 MiB phải bị chặn");
    assert_eq!(e.code, "VS0501", "{e}");
    assert!(
        e.message.contains("plugin thoát") || e.message.contains("memory"),
        "phải do runtime chặn bộ nhớ: {}",
        e.message
    );
}

/// **ST-1401** — `fuel` fail-closed: với runtime không cưỡng chế được fuel (Node), plugin khai
/// `fuel=1000000` bị `PluginWasi::nap` từ chối `VS0501` nêu rõ fail-closed; runtime hỗ trợ
/// (wasmtime CLI/Python) nạp được và vẫn gọi hàm bình thường.
#[test]
fn plugin_v3_fuel_fail_closed_khi_runtime_khong_cuong_che() {
    if !co_runtime() || plugin_mau_v3().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let goc = std::fs::read(plugin_mau_v3().expect("plugin v3")).expect("đọc wasm v3");
    // `timeout_ms=5000` (15 byte) → `fuel=1000000   ` (15 byte): manifest vẫn hợp lệ.
    let patched = thay_cung_do_dai(&goc, b"timeout_ms=5000", b"fuel=1000000   ");
    let d = thu_muc_tam("v3-fuel");
    let wasm = d.join("fuel.wasm");
    std::fs::write(&wasm, patched).expect("ghi wasm fuel");
    match PluginWasi::nap(&wasm, Vec::new(), ChinhSach::moi()) {
        Err(e) => {
            assert_eq!(e.code, "VS0501", "{e}");
            assert!(e.message.contains("fuel"), "{e}");
            assert!(e.message.contains("fail-closed"), "{e}");
            assert!(
                e.message.contains("node"),
                "chỉ Node không cưỡng chế được fuel: {e}"
            );
        }
        Ok(p) => {
            assert!(
                !matches!(p.runtime(), vis_plugin_host::Runtime::Node(_)),
                "Node phải fail-closed"
            );
            assert_eq!(p.manifest().fuel, Some(1_000_000));
            let kq = p
                .goi("cong", &[PluginValue::Int(2), PluginValue::Int(3)])
                .expect("gọi cong khi runtime hỗ trợ fuel");
            assert_eq!(kq, PluginValue::Int(5));
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1439 (0.15-1E/VD-1035)** — stress 100 plugin ác ý (80 vòng lặp vô hạn bị kill theo
/// `timeout_ms=25`, 20 xin 128 MiB vượt `memory_max=32 MiB`): mọi lượt phải trả `VS0501` gọn,
/// không treo, không rò fd (Linux: `/proc/self/fd`), driver tạm tự dọn; plugin lành vẫn chạy.
#[cfg(target_os = "linux")]
fn dem_fd() -> usize {
    std::fs::read_dir("/proc/self/fd")
        .map(|d| d.filter_map(|e| e.ok()).count())
        .unwrap_or(0)
}

#[test]
fn st1439_stress_100_plugin_ac_y() {
    if !co_runtime() || plugin_mau_v3_cham().is_none() || plugin_mau_v3().is_none() {
        thieu_moi_truong("thiếu runtime WASI hoặc toolchain wasm32-wasip1");
        return;
    }
    let d = thu_muc_tam("stress100");
    let goc_loop = std::fs::read(plugin_mau_v3_cham().expect("plugin loop")).expect("đọc wasm");
    let loop_wasm = thay_cung_do_dai(&goc_loop, b"timeout_ms=150", b"timeout_ms=025");
    let goc_mem = std::fs::read(plugin_mau_v3().expect("plugin mem")).expect("đọc wasm");
    // **ST-1471**: nới timeout plugin phình 500 ms → 9000 ms — dưới tải macOS, khởi động runtime
    // + xin 128 MiB có thể vượt 500 ms và bị kill quá hạn trước khi chạm trần memory_max 32 MiB.
    let mem_wasm = thay_cung_do_dai(&goc_mem, b"timeout_ms=5000", b"timeout_ms=9000");
    let p_loop = d.join("quay.wasm");
    let p_mem = d.join("phinh.wasm");
    std::fs::write(&p_loop, loop_wasm).expect("ghi wasm loop");
    std::fs::write(&p_mem, mem_wasm).expect("ghi wasm mem");
    let loop_plugin =
        PluginWasi::nap(&p_loop, Vec::new(), ChinhSach::moi()).expect("nạp plugin loop");
    let mem_plugin = PluginWasi::nap(&p_mem, Vec::new(), ChinhSach::moi()).expect("nạp plugin mem");
    assert_eq!(loop_plugin.manifest().timeout_ms, Some(25));
    assert_eq!(mem_plugin.manifest().timeout_ms, Some(9000));

    #[cfg(target_os = "linux")]
    let fd_truoc = dem_fd();
    let bat_dau = std::time::Instant::now();
    for i in 0..80 {
        let e = loop_plugin
            .goi("quay", &[])
            .expect_err(&format!("lượt loop {i}: phải bị kill quá hạn"));
        assert_eq!(e.code, "VS0501", "lượt loop {i}: {e}");
        assert!(
            e.message.contains("quá hạn 25 ms") || e.message.contains("quá hạn"),
            "lượt loop {i}: {e}"
        );
    }
    for i in 0..20 {
        let e = mem_plugin
            .goi("phinh", &[])
            .expect_err(&format!("lượt mem {i}: phải bị chặn bộ nhớ"));
        assert_eq!(e.code, "VS0501", "lượt mem {i}: {e}");
        assert!(
            e.message.contains("plugin thoát") || e.message.contains("memory"),
            "lượt mem {i}: {e}"
        );
    }
    // Plugin lành vẫn chạy bình thường sau 100 lượt ác ý (host chưa bị hỏng trạng thái).
    let kq = mem_plugin
        .goi("cong", &[PluginValue::Int(7), PluginValue::Int(8)])
        .expect("gọi cong sau stress");
    assert_eq!(kq, PluginValue::Int(15));
    let giay = bat_dau.elapsed();
    assert!(
        giay < std::time::Duration::from_secs(30),
        "100 plugin ác ý mất quá lâu: {giay:?}"
    );
    #[cfg(target_os = "linux")]
    {
        let fd_sau = dem_fd();
        eprintln!(
            "ST-1439 stress 100 plugin OK trong {:.2}s, fd {} -> {}",
            giay.as_secs_f64(),
            fd_truoc,
            fd_sau
        );
        assert!(
            fd_sau <= fd_truoc + 8,
            "rò fd sau 100 plugin ác ý: {fd_truoc} -> {fd_sau}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
