// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-307/ST-310c (VD-285)** — dò runtime WASI và chạy plugin trong tiến trình con.
//!
//! Thứ tự dò giữ nguyên VD-283: `wasmtime` CLI → Python `wasmtime` → Node `node:wasi`;
//! `VIS_WASI_RUNTIME` ghim lựa chọn. Mỗi lượt chạy dùng thư mục driver **riêng** (pid + số thứ
//! tự) để hai test song song không đọc driver đang bị truncate; **ST-315c (W3 M2)**: stdout/stderr
//! qua **ống có trần** [`MAX_PLUGIN_OUT`] mỗi luồng (vượt ⇒ kill + `VS0501`), thư mục driver tự
//! dọn bằng RAII — không còn tệp `.out`/`.err` tạm.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use vis_plugin_abi::{Error, Result};

use super::manifest::MAX_TIMEOUT_MS;
use super::GUEST_CAP_PREFIX;

/// Hạn chờ mặc định cho một lượt chạy plugin (ms).
pub const HAN_MAC_DINH_MS: u64 = 20_000;

/// Trần cứng hạn chờ một lượt chạy plugin (ms) — khớp `MAX_TIMEOUT_MS` của manifest ABI v3.
pub const HAN_TOI_DA_MS: u64 = MAX_TIMEOUT_MS;

/// **ST-315c (W3 M2)** — trần output **mỗi luồng** (stdout/stderr) của plugin: 8 MiB.
/// Vượt trần ⇒ kill tiến trình con và trả `VS0501` (không để plugin bơm bộ nhớ vô hạn).
pub const MAX_PLUGIN_OUT: usize = 8 * 1024 * 1024;

const DRIVER_MJS: &str = r#"import { WASI } from 'node:wasi';
import { readFile } from 'node:fs/promises';

const av = process.argv.slice(2);
const pre = {};
const args = [];
let wasmPath = '';
for (let i = 0; i < av.length; i++) {
  if (av[i] === '--') { args.push(...av.slice(i + 1)); break; }
  if (av[i] === '--preopen') {
    const spec = av[++i] || '';
    const k = spec.indexOf('::');
    if (k > 0) pre[spec.slice(0, k)] = spec.slice(k + 2);
    continue;
  }
  if (!wasmPath) { wasmPath = av[i]; continue; }
  args.push(av[i]);
}
const wasi = new WASI({
  version: 'preview1',
  args: ['vis-plugin', ...args],
  env: {},
  preopens: pre,
  returnOnExit: true,
});
const wasm = await WebAssembly.compile(await readFile(wasmPath));
const instance = await WebAssembly.instantiate(wasm, wasi.getImportObject());
process.exit(wasi.start(instance));
"#;

const DRIVER_PY: &str = r#"import sys
from wasmtime import Config, Engine, Store, Module, Linker, WasiConfig

av = sys.argv[1:]
pre = []
args = []
wasm = ''
fuel = None
mem_max = None
i = 0
while i < len(av):
    if av[i] == '--':
        args.extend(av[i + 1:])
        break
    if av[i] == '--preopen':
        i += 1
        spec = av[i] if i < len(av) else ''
        k = spec.find('::')
        if k > 0:
            pre.append((spec[:k], spec[k + 2:]))
    elif av[i] == '--fuel':
        i += 1
        fuel = int(av[i]) if i < len(av) else 0
    elif av[i] == '--memory-max':
        i += 1
        mem_max = int(av[i]) if i < len(av) else 0
    elif not wasm:
        wasm = av[i]
    else:
        args.append(av[i])
    i += 1

cfg = Config()
if fuel is not None:
    cfg.consume_fuel = True
engine = Engine(cfg)
store = Store(engine)
if fuel is not None:
    store.set_fuel(fuel)
if mem_max is not None:
    store.set_limits(memory_size=mem_max)
wasi = WasiConfig()
wasi.argv = ['vis-plugin'] + args
wasi.env = []
for guest, host in pre:
    wasi.preopen_dir(host, guest)
wasi.inherit_stdout()
wasi.inherit_stderr()
store.set_wasi(wasi)
linker = Linker(engine)
linker.define_wasi()
instance = linker.instantiate(store, Module.from_file(engine, wasm))
try:
    instance.exports(store)['_start'](store)
except Exception as e:  # pragma: no cover - đường lỗi của runtime
    code = getattr(e, 'code', None)
    sys.exit(code if isinstance(code, int) else 1)
"#;

/// Runtime WASI đã dò được.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Runtime {
    /// CLI `wasmtime`.
    Wasmtime(PathBuf),
    /// Python package `wasmtime`.
    Python(PathBuf),
    /// Node built-in `node:wasi`.
    Node(PathBuf),
}

impl Runtime {
    /// Tên ngắn để in/ghi log.
    pub fn ten(&self) -> &'static str {
        match self {
            Self::Wasmtime(_) => "wasmtime",
            Self::Python(_) => "python-wasmtime",
            Self::Node(_) => "node",
        }
    }

    /// **ST-1401 (ABI v3 fail-closed)**: runtime có cưỡng chế `fuel` thật không.
    /// Wasmtime CLI dùng `-W fuel=N`; Python `wasmtime` dùng `Config.consume_fuel` +
    /// `Store.set_fuel`; Node `node:wasi` không có API fuel ⇒ trả `false` để `PluginWasi::nap`
    /// từ chối thay vì âm thầm bỏ qua giới hạn.
    pub fn ho_tro_fuel(&self) -> bool {
        !matches!(self, Self::Node(_))
    }

    /// **ST-1401**: runtime có cưỡng chế trần bộ nhớ tuyến tính `memory_max` thật không.
    /// Wasmtime CLI `-W max-memory-size=N`, Python `Store.set_limits(memory_size=N)`,
    /// Node V8 `--wasm-max-mem-pages=<trang>`; cả ba đều cưỡng chế động.
    pub fn ho_tro_memory_max(&self) -> bool {
        true
    }
}

/// **ST-1401** — giới hạn tài nguyên ABI v3 truyền vào một lượt chạy WASI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GioiHan {
    pub timeout_ms: Option<u64>,
    pub fuel: Option<u64>,
    pub memory_max: Option<u64>,
}

/// Dò runtime theo thứ tự `wasmtime` → Python `wasmtime` → Node.
pub fn tim_runtime() -> Result<Runtime> {
    if let Ok(chon) = std::env::var("VIS_WASI_RUNTIME") {
        let chon = chon.trim();
        if !chon.is_empty() {
            return chon_runtime(chon);
        }
    }
    if let Some(p) = tim_tren_path("wasmtime") {
        return Ok(Runtime::Wasmtime(p));
    }
    if let Some(py) = tim_python_wasmtime() {
        return Ok(Runtime::Python(py));
    }
    if let Some(p) = tim_tren_path("node") {
        return Ok(Runtime::Node(p));
    }
    Err(Error::new(
        "VS0604",
        "không có runtime WASI (cần `wasmtime`, Python `wasmtime` hoặc Node ≥ 20)",
    ))
}

fn chon_runtime(chon: &str) -> Result<Runtime> {
    let lower = chon.to_ascii_lowercase();
    if lower == "node" {
        return tim_tren_path("node")
            .map(Runtime::Node)
            .ok_or_else(|| Error::new("VS0604", "không thấy `node` trên PATH"));
    }
    if lower == "python" || lower == "python-wasmtime" {
        return tim_python_wasmtime()
            .map(Runtime::Python)
            .ok_or_else(|| Error::new("VS0604", "không thấy Python package `wasmtime`"));
    }
    if lower == "wasmtime" {
        return tim_tren_path("wasmtime")
            .map(Runtime::Wasmtime)
            .ok_or_else(|| Error::new("VS0604", "không thấy `wasmtime` trên PATH"));
    }
    let p = PathBuf::from(chon);
    if !p.is_file() {
        return Err(Error::new(
            "VS0604",
            format!("VIS_WASI_RUNTIME không phải tệp chạy được: `{chon}`"),
        ));
    }
    let ten = p
        .file_name()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if ten.contains("node") {
        Ok(Runtime::Node(p))
    } else if ten.contains("python") {
        Ok(Runtime::Python(p))
    } else {
        Ok(Runtime::Wasmtime(p))
    }
}

fn tim_tren_path(ten: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for d in std::env::split_paths(&path) {
        let p = d.join(ten);
        if p.is_file() {
            return Some(p);
        }
        #[cfg(windows)]
        {
            let exe = d.join(format!("{ten}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

fn tim_python_wasmtime() -> Option<PathBuf> {
    for ten in ["python3", "python"] {
        if let Some(py) = tim_tren_path(ten) {
            let ok = Command::new(&py)
                .args(["-c", "import wasmtime"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok {
                return Some(py);
            }
        }
    }
    None
}

/// **ST-315c (W3 M2)** — thư mục driver WASI tự dọn khi ra khỏi phạm vi (RAII), hết rò
/// `vis-plugin-wasi-driver-*` trong thư mục tạm kể cả khi lỗi/return sớm.
struct ThuMucDriver(PathBuf);

impl ThuMucDriver {
    fn duong(&self) -> &Path {
        &self.0
    }
}

impl Drop for ThuMucDriver {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn thu_muc_driver() -> Result<ThuMucDriver> {
    // **Sóng 183 (VD-580)**: thư mục tạo độc quyền với tên không đoán được (helper chung).
    // Tên cũ `{pid}-{đếm}` đoán được + `create_dir_all` cho phép kẻ tấn công cục bộ trồng
    // sẵn thư mục/symlink để tráo `driver.mjs`/`driver.py` chạy dưới quyền nạn nhân.
    let d = super::tao_thu_muc_tam_rieng("vis-plugin-wasi-driver")
        .map_err(|e| Error::io(format!("không tạo được thư mục driver: {e}")))?;
    // Guard dựng ngay sau khi tạo thư mục — lỗi ghi driver cũng dọn thư mục (ST-315c F2).
    let guard = ThuMucDriver(d);
    for (ten, noi_dung) in [("driver.mjs", DRIVER_MJS), ("driver.py", DRIVER_PY)] {
        let p = guard.duong().join(ten);
        vis_core::host::fsio::ghi_tep_moi_voi_quyen(&p, noi_dung.as_bytes(), Some(0o600))
            .map_err(|e| Error::io(format!("không ghi được driver `{}`: {e}", p.display())))?;
    }
    Ok(guard)
}

/// Đọc một ống tới trần [`MAX_PLUGIN_OUT`] + 1 byte; vượt trần ⇒ cắt còn trần và bật cờ
/// `tran` để caller kill tiến trình con. **0 `unsafe`**.
fn doc_co_tran<R: Read>(r: R, tran: Arc<AtomicBool>) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    r.take(MAX_PLUGIN_OUT as u64 + 1).read_to_end(&mut buf)?;
    if buf.len() > MAX_PLUGIN_OUT {
        buf.truncate(MAX_PLUGIN_OUT);
        tran.store(true, Ordering::Relaxed);
    }
    Ok(buf)
}

fn join_doc<T>(t: std::thread::JoinHandle<std::io::Result<T>>, ten: &str) -> Result<T> {
    t.join()
        .map_err(|_| Error::io(format!("luồng đọc {ten} của plugin panic")))?
        .map_err(|e| Error::io(format!("đọc {ten} của plugin: {e}")))
}

/// **ST-315c review F1** — cắt thông điệp lỗi tối đa **800 byte** nhưng luôn ở **biên UTF-8**
/// (stderr plugin là dữ liệu không tin cậy; `String::truncate` giữa ký tự nhiều byte sẽ panic).
fn cat_thong_diep(s: &str) -> String {
    let mut t = s.trim().to_string();
    if t.len() > 800 {
        let mut cat = 800;
        while cat > 0 && !t.is_char_boundary(cat) {
            cat -= 1;
        }
        t.truncate(cat);
        t.push('…');
    }
    t
}

/// Chạy một lượt `abi`/`manifest`/`call` với hạn mặc định (env `VIS_PLUGIN_TIMEOUT_MS` hoặc
/// [`HAN_MAC_DINH_MS`]); trả stdout, lỗi thoát/hạn chờ là `VS0501`.
pub(crate) fn chay_mot(
    runtime: &Runtime,
    wasm: &Path,
    preopens: &[PathBuf],
    mode: &str,
    args: &[String],
) -> Result<String> {
    chay_mot_voi_han(runtime, wasm, preopens, mode, args, None)
}

/// Chạy một lượt `abi`/`manifest`/`call` với hạn chờ tuỳ chọn từ manifest ABI v3 (`timeout_ms`).
/// Có `timeout_ms` ⇒ thay mặc định (kẹp an toàn `1..=HAN_TOI_DA_MS`); không có ⇒ env/mặc định.
/// Giữ API nội bộ cho test cũ; `PluginWasi` dùng [`chay_mot_voi_gioi_han`] để truyền đủ fuel/memory.
pub(crate) fn chay_mot_voi_han(
    runtime: &Runtime,
    wasm: &Path,
    preopens: &[PathBuf],
    mode: &str,
    args: &[String],
    timeout_ms: Option<u64>,
) -> Result<String> {
    chay_mot_voi_gioi_han(
        runtime,
        wasm,
        preopens,
        mode,
        args,
        GioiHan {
            timeout_ms,
            ..GioiHan::default()
        },
    )
}

/// **ST-1401** — chạy một lượt với đủ giới hạn manifest ABI v3 và fail-closed nếu runtime không
/// cưỡng chế được `fuel`.
pub(crate) fn chay_mot_voi_gioi_han(
    runtime: &Runtime,
    wasm: &Path,
    preopens: &[PathBuf],
    mode: &str,
    args: &[String],
    gioi_han: GioiHan,
) -> Result<String> {
    if gioi_han.fuel.is_some() && !runtime.ho_tro_fuel() {
        return Err(Error::new(
            "VS0501",
            format!(
                "manifest plugin: runtime `{}` không cưỡng chế được `fuel` (fail-closed)",
                runtime.ten()
            ),
        ));
    }
    if gioi_han.memory_max.is_some() && !runtime.ho_tro_memory_max() {
        return Err(Error::new(
            "VS0501",
            format!(
                "manifest plugin: runtime `{}` không cưỡng chế được `memory_max` (fail-closed)",
                runtime.ten()
            ),
        ));
    }
    let timeout_ms = gioi_han.timeout_ms;
    let preopens: Vec<(String, String)> = preopens
        .iter()
        .enumerate()
        .map(|(i, p)| {
            (
                format!("{GUEST_CAP_PREFIX}{i}"),
                p.to_string_lossy().into_owned(),
            )
        })
        .collect();

    let mut _driver: Option<ThuMucDriver> = None;
    let mut cmd = match runtime {
        Runtime::Wasmtime(p) => {
            let mut c = Command::new(p);
            c.arg("run");
            let mut opts: Vec<String> = Vec::new();
            if let Some(f) = gioi_han.fuel {
                opts.push(format!("fuel={f}"));
            }
            if let Some(m) = gioi_han.memory_max {
                opts.push(format!("max-memory-size={m}"));
            }
            if !opts.is_empty() {
                c.arg("-W").arg(opts.join(","));
            }
            for (guest, host) in &preopens {
                c.arg("--dir").arg(format!("{guest}::{host}"));
            }
            c.arg(wasm).arg(mode);
            c
        }
        Runtime::Node(p) => {
            let d = thu_muc_driver()?;
            let mut c = Command::new(p);
            // V8: giới hạn số trang 64 KiB của mỗi bộ nhớ wasm (cưỡng chế memory_max động).
            if let Some(m) = gioi_han.memory_max {
                let pages = m.div_ceil(65_536).clamp(1, 65_536);
                c.arg(format!("--wasm-max-mem-pages={pages}"));
            }
            c.arg(d.duong().join("driver.mjs")).arg(wasm);
            for (guest, host) in &preopens {
                c.arg("--preopen").arg(format!("{guest}::{host}"));
            }
            c.arg("--").arg(mode);
            _driver = Some(d);
            c
        }
        Runtime::Python(p) => {
            let d = thu_muc_driver()?;
            let mut c = Command::new(p);
            c.arg(d.duong().join("driver.py")).arg(wasm);
            if let Some(f) = gioi_han.fuel {
                c.arg("--fuel").arg(f.to_string());
            }
            if let Some(m) = gioi_han.memory_max {
                c.arg("--memory-max").arg(m.to_string());
            }
            for (guest, host) in &preopens {
                c.arg("--preopen").arg(format!("{guest}::{host}"));
            }
            c.arg("--").arg(mode);
            _driver = Some(d);
            c
        }
    };
    for a in args {
        cmd.arg(a);
    }

    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // **ST-1384/0.13.0**: nhiều ca test chạy song song vừa ghi script/runtime giả vừa exec;
    // trên Linux/macOS có thể gặp ETXTBSY (Text file busy) trong cửa sổ rất ngắn khi tiến trình
    // khác fork giữ fd ghi. Thử lại vài lần (tối đa ~0,5s) thay vì đỏ oan; lỗi khác vẫn trả ngay.
    let mut child = {
        let mut lan = 0u32;
        loop {
            match cmd.spawn() {
                Ok(c) => break c,
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && lan < 50 => {
                    lan += 1;
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => {
                    return Err(Error::io(format!(
                        "không chạy được runtime {}: {e}",
                        runtime.ten()
                    )))
                }
            }
        }
    };
    let stdout_pipe = match child.stdout.take() {
        Some(p) => p,
        None => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::io("không lấy được ống stdout của plugin"));
        }
    };
    let stderr_pipe = match child.stderr.take() {
        Some(p) => p,
        None => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::io("không lấy được ống stderr của plugin"));
        }
    };
    let tran = Arc::new(AtomicBool::new(false));
    let t_out = std::thread::spawn({
        let tran = Arc::clone(&tran);
        move || doc_co_tran(stdout_pipe, tran)
    });
    let t_err = std::thread::spawn({
        let tran = Arc::clone(&tran);
        move || doc_co_tran(stderr_pipe, tran)
    });
    let han = Duration::from_millis(han_cho_manifest(timeout_ms));
    let bat_dau = Instant::now();
    let trang_thai = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if tran.load(Ordering::Relaxed) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = t_out.join();
                let _ = t_err.join();
                return Err(Error::new(
                    "VS0501",
                    format!(
                        "plugin vượt trần output {MAX_PLUGIN_OUT} byte trên một luồng (đã kill)"
                    ),
                ));
            }
            Ok(None) if bat_dau.elapsed() >= han => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = t_out.join();
                let _ = t_err.join();
                return Err(Error::new(
                    "VS0501",
                    format!("plugin quá hạn {} ms (đã kill)", han.as_millis()),
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = t_out.join();
                let _ = t_err.join();
                return Err(Error::io(format!("lỗi chờ plugin: {e}")));
            }
        }
    };

    let stdout_b = join_doc(t_out, "stdout")?;
    let stderr_b = join_doc(t_err, "stderr")?;
    // Cờ có thể bật đúng lúc tiến trình vừa thoát (byte thứ trần+1) ⇒ vẫn phải `VS0501`.
    if tran.load(Ordering::Relaxed) {
        return Err(Error::new(
            "VS0501",
            format!("plugin vượt trần output {MAX_PLUGIN_OUT} byte trên một luồng (đã kill)"),
        ));
    }
    let stdout = String::from_utf8_lossy(&stdout_b).into_owned();
    let stderr = String::from_utf8_lossy(&stderr_b).into_owned();
    if !trang_thai.success() {
        let thong_diep = cat_thong_diep(&stderr);
        return Err(Error::new(
            "VS0501",
            format!(
                "plugin thoát {} khi chạy `{mode}`{}",
                trang_thai.code().unwrap_or(-1),
                if thong_diep.is_empty() {
                    String::new()
                } else {
                    format!(": {thong_diep}")
                }
            ),
        ));
    }
    Ok(stdout)
}

fn han_tu_moi_truong() -> u64 {
    std::env::var("VIS_PLUGIN_TIMEOUT_MS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(HAN_MAC_DINH_MS)
}

/// Hạn chờ hiệu lực cho một lượt gọi: `timeout_ms` từ manifest ABI v3 (nếu khai) thay mặc định,
/// được kẹp an toàn trong `1..=HAN_TOI_DA_MS`; không khai ⇒ env `VIS_PLUGIN_TIMEOUT_MS` hoặc
/// [`HAN_MAC_DINH_MS`]. Manifest đã từ chối 0/âm/vượt trần bằng `VS0501` trước khi tới đây.
pub fn han_cho_manifest(timeout_ms: Option<u64>) -> u64 {
    han_cho_manifest_voi(timeout_ms, han_tu_moi_truong())
}

fn han_cho_manifest_voi(timeout_ms: Option<u64>, mac_dinh: u64) -> u64 {
    match timeout_ms {
        Some(t) => t.clamp(1, HAN_TOI_DA_MS),
        None => mac_dinh,
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    #[test]
    fn moi_lan_goi_thu_muc_driver_rieng_va_tu_don() {
        let a = super::thu_muc_driver().expect("driver a");
        let b = super::thu_muc_driver().expect("driver b");
        assert_ne!(a.duong(), b.duong(), "driver phải riêng mỗi lần gọi");
        assert!(a.duong().join("driver.mjs").is_file());
        assert!(b.duong().join("driver.py").is_file());
        let pa = a.duong().to_path_buf();
        drop(a);
        assert!(!pa.exists(), "RAII phải dọn thư mục driver");
    }

    /// **Sóng 183 (VD-580)** — trồng sẵn thư mục mang tên cũ đoán được: driver phải
    /// đi tên riêng và nội dung sentinel không bị đụng.
    #[test]
    fn driver_khong_dung_ten_cu_da_trom() {
        let pid = std::process::id();
        let mut planted = Vec::new();
        for n in 0..64u64 {
            let d = std::env::temp_dir().join(format!("vis-plugin-wasi-driver-{pid}-{n}"));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).expect("trồng thư mục cũ");
            std::fs::write(d.join("driver.mjs"), "MA_doc").expect("ghi sentinel");
            planted.push(d);
        }
        let g = super::thu_muc_driver().expect("driver vẫn tạo được");
        assert!(
            !planted.iter().any(|d| d.as_path() == g.duong()),
            "driver không được dùng tên cũ bị trồng: {}",
            g.duong().display()
        );
        assert_eq!(
            std::fs::read_to_string(g.duong().join("driver.mjs")).unwrap(),
            super::DRIVER_MJS
        );
        for d in &planted {
            assert_eq!(
                std::fs::read_to_string(d.join("driver.mjs")).unwrap(),
                "MA_doc",
                "sentinel nguyên vẹn"
            );
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// **Sóng 183 (VD-580)** — trồng symlink tại mọi tên cũ: driver không theo symlink,
    /// thư mục driver có quyền 0700 (Unix).
    #[cfg(unix)]
    #[test]
    fn driver_symlink_trong_san_khong_bi_theo() {
        use std::os::unix::fs::PermissionsExt;
        let pid = std::process::id();
        let sentinel = crate::wasi::tao_thu_muc_tam_rieng("vis-plugin-sentinel").expect("sentinel");
        std::fs::write(sentinel.join("driver.mjs"), "MA_doc").expect("ghi sentinel");
        let mut links = Vec::new();
        // Dải tên riêng (1000+) để hai test trồng sẵn không giẫm nhau khi chạy song song.
        for n in 1000..1064u64 {
            let l = std::env::temp_dir().join(format!("vis-plugin-wasi-driver-{pid}-{n}"));
            let _ = std::fs::remove_file(&l);
            std::os::unix::fs::symlink(&sentinel, &l).expect("trồng symlink");
            links.push(l);
        }
        let g = super::thu_muc_driver().expect("driver vẫn tạo được");
        assert!(!links.iter().any(|d| d.as_path() == g.duong()));
        assert_eq!(
            std::fs::read_to_string(g.duong().join("driver.mjs")).unwrap(),
            super::DRIVER_MJS
        );
        assert_eq!(
            std::fs::read_to_string(sentinel.join("driver.mjs")).unwrap(),
            "MA_doc"
        );
        let mode = std::fs::metadata(g.duong())
            .expect("metadata driver")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o700, "thư mục driver phải 0700");
        for l in links {
            let _ = std::fs::remove_file(l);
        }
        drop(g);
        let _ = std::fs::remove_dir_all(&sentinel);
    }

    #[test]
    fn doc_co_tran_duoi_nguong_khong_bat_co() {
        let du = vec![b'x'; 1024];
        let tran = Arc::new(AtomicBool::new(false));
        let got = super::doc_co_tran(Cursor::new(du), Arc::clone(&tran)).expect("đọc");
        assert_eq!(got.len(), 1024);
        assert!(!tran.load(Ordering::Relaxed));
    }

    #[test]
    fn doc_co_tran_vuot_nguong_cat_dung_tran_va_bat_co() {
        let du = vec![b'x'; super::MAX_PLUGIN_OUT + 1];
        let tran = Arc::new(AtomicBool::new(false));
        let got = super::doc_co_tran(Cursor::new(du), Arc::clone(&tran)).expect("đọc");
        assert_eq!(got.len(), super::MAX_PLUGIN_OUT);
        assert!(tran.load(Ordering::Relaxed));
    }

    #[test]
    fn doc_co_tran_dung_bang_tran_khong_bat_co() {
        // Đúng 8 MiB là hợp lệ; chỉ byte thứ 8 MiB + 1 mới vượt trần.
        let du = vec![b'x'; super::MAX_PLUGIN_OUT];
        let tran = Arc::new(AtomicBool::new(false));
        let got = super::doc_co_tran(Cursor::new(du), Arc::clone(&tran)).expect("đọc");
        assert_eq!(got.len(), super::MAX_PLUGIN_OUT);
        assert!(!tran.load(Ordering::Relaxed));
    }

    /// **ST-316d (ST-315c F5)** — e2e biên **`MAX+1`**: "runtime" giả bơm stdout vượt trần đúng
    /// 1 byte ⇒ `chay_mot` phải kill tiến trình con và trả `VS0501`. Ca unit ở trên chỉ khoá hàm
    /// đọc; ca này khoá cả đường `chay_mot` (nhánh cờ bật lúc tiến trình vừa thoát).
    #[cfg(unix)]
    #[test]
    fn chay_mot_vuot_tran_max_cong_1_byte_tra_vs0501() {
        use std::os::unix::fs::PermissionsExt;

        let d = crate::wasi::tao_thu_muc_tam_rieng("vis-plugin-tran").expect("tạo thư mục tạm");
        let stub = d.join("runtime-gia.sh");
        std::fs::write(
            &stub,
            format!(
                "#!/bin/sh\nhead -c {} /dev/zero\n",
                super::MAX_PLUGIN_OUT + 1
            ),
        )
        .expect("ghi runtime giả");
        let mut quyen = std::fs::metadata(&stub).expect("metadata").permissions();
        quyen.set_mode(0o700);
        std::fs::set_permissions(&stub, quyen).expect("chmod runtime giả");
        let wasm = d.join("gia.wasm");
        std::fs::write(&wasm, b"\0asm").expect("wasm giả");
        let e = super::chay_mot(&super::Runtime::Wasmtime(stub), &wasm, &[], "call", &[])
            .expect_err("vượt trần MAX+1 phải là VS0501");
        assert_eq!(e.code, "VS0501", "mã sai: {}", e.message);
        assert!(
            e.message.contains("vượt trần output"),
            "thông điệp phải nêu vượt trần: {}",
            e.message
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn han_cho_manifest_uu_tien_manifest_va_kep_tran() {
        assert_eq!(super::han_cho_manifest_voi(None, 20_000), 20_000);
        assert_eq!(super::han_cho_manifest_voi(Some(500), 20_000), 500);
        assert_eq!(
            super::han_cho_manifest_voi(Some(super::HAN_TOI_DA_MS), 20_000),
            super::HAN_TOI_DA_MS
        );
        assert_eq!(
            super::han_cho_manifest_voi(Some(999_999), 20_000),
            super::HAN_TOI_DA_MS,
            "kẹp trần phòng thủ"
        );
        assert_eq!(super::han_cho_manifest_voi(Some(0), 20_000), 1);
        assert_eq!(super::han_cho_manifest(Some(500)), 500);
        assert_eq!(super::han_cho_manifest(None), super::han_tu_moi_truong());
    }

    /// **ST-1384 (ADR-040)** — `timeout_ms` từ manifest ABI v3 có hiệu lực thật: runtime giả treo
    /// bị kill đúng hạn và trả `VS0501` nêu rõ số ms.
    #[cfg(unix)]
    #[test]
    fn chay_mot_voi_han_manifest_kill_dung_han() {
        use std::os::unix::fs::PermissionsExt;
        use std::time::{Duration, Instant};

        let d = crate::wasi::tao_thu_muc_tam_rieng("vis-plugin-han").expect("tạo thư mục tạm");
        let stub = d.join("runtime-ngu.sh");
        std::fs::write(&stub, "#!/bin/sh\nexec sleep 5\n").expect("ghi runtime giả");
        let mut quyen = std::fs::metadata(&stub).expect("metadata").permissions();
        quyen.set_mode(0o700);
        std::fs::set_permissions(&stub, quyen).expect("chmod runtime giả");
        let wasm = d.join("gia.wasm");
        std::fs::write(&wasm, b"\0asm").expect("wasm giả");
        let bat_dau = Instant::now();
        let e = super::chay_mot_voi_han(
            &super::Runtime::Wasmtime(stub),
            &wasm,
            &[],
            "call",
            &[],
            Some(50),
        )
        .expect_err("quá hạn manifest phải là VS0501");
        assert_eq!(e.code, "VS0501", "mã sai: {}", e.message);
        assert!(
            e.message.contains("quá hạn 50 ms"),
            "thông điệp phải nêu hạn manifest: {}",
            e.message
        );
        assert!(
            bat_dau.elapsed() < Duration::from_secs(3),
            "phải kill nhanh theo hạn manifest"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **ST-1401** — giới hạn manifest được truyền đúng cờ cho runtime: wasmtime CLI nhận
    /// `-W fuel=…,max-memory-size=…`; Python nhận `--fuel`/`--memory-max`; Node + `fuel` bị
    /// fail-closed `VS0501` trước khi spawn.
    #[cfg(unix)]
    #[test]
    fn chay_mot_truyen_gioi_han_va_node_fuel_fail_closed() {
        use std::os::unix::fs::PermissionsExt;

        let d = crate::wasi::tao_thu_muc_tam_rieng("vis-plugin-gioihan").expect("tạm");
        let stub = d.join("runtime-in.sh");
        std::fs::write(&stub, "#!/bin/sh\nprintf '%s\\n' \"$@\"\n").expect("ghi stub");
        let mut quyen = std::fs::metadata(&stub).expect("metadata").permissions();
        quyen.set_mode(0o700);
        std::fs::set_permissions(&stub, quyen).expect("chmod stub");
        let wasm = d.join("gia.wasm");
        std::fs::write(&wasm, b"\0asm").expect("wasm giả");

        let gh = super::GioiHan {
            timeout_ms: None,
            fuel: Some(123_456),
            memory_max: Some(1_048_576),
        };
        let out = super::chay_mot_voi_gioi_han(
            &super::Runtime::Wasmtime(stub.clone()),
            &wasm,
            &[],
            "call",
            &[],
            gh,
        )
        .expect("stub wasmtime");
        assert!(
            out.lines()
                .any(|l| l == "fuel=123456,max-memory-size=1048576"),
            "wasmtime thiếu -W fuel/max-memory-size: {out:?}"
        );

        let out = super::chay_mot_voi_gioi_han(
            &super::Runtime::Python(stub),
            &wasm,
            &[],
            "call",
            &[],
            gh,
        )
        .expect("stub python");
        let ds: Vec<&str> = out.lines().collect();
        let vi_tri = |khoa: &str| ds.iter().position(|x| *x == khoa);
        let i_fuel = vi_tri("--fuel").expect("thiếu --fuel");
        assert_eq!(ds.get(i_fuel + 1).copied(), Some("123456"), "{ds:?}");
        let i_mem = vi_tri("--memory-max").expect("thiếu --memory-max");
        assert_eq!(ds.get(i_mem + 1).copied(), Some("1048576"), "{ds:?}");

        let e = super::chay_mot_voi_gioi_han(
            &super::Runtime::Node(std::path::PathBuf::from("node")),
            &wasm,
            &[],
            "call",
            &[],
            super::GioiHan {
                timeout_ms: None,
                fuel: Some(10),
                memory_max: None,
            },
        )
        .expect_err("Node + fuel phải fail-closed");
        assert_eq!(e.code, "VS0501", "{e}");
        assert!(
            e.message.contains("fuel") && e.message.contains("fail-closed"),
            "{e}"
        );

        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn cat_thong_diep_khong_panic_giua_utf8() {
        // 799 byte ASCII + 'ệ' (3 byte) + 50 byte ⇒ mốc 800 rơi **giữa** 'ệ'.
        let s = format!("{}{}{}", "a".repeat(799), "ệ", "b".repeat(50));
        let out = super::cat_thong_diep(&s);
        assert!(out.starts_with(&"a".repeat(799)), "phần đầu: {out:?}");
        assert!(out.ends_with('…'), "phải có dấu cắt: {out:?}");
        assert_eq!(out.len(), 799 + '…'.len_utf8());
        assert_eq!(super::cat_thong_diep("ngắn"), "ngắn");
    }
}
