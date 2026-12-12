// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-303 (VD-283)** / **ST-733 (VD-767)** — `vis new <dir> [--template bin|lib|cli|http|etl]`: khung dự án chạy được
//! `vis check` / `vis test` / `vis run`. Không đọc mạng, không ghi đè thư mục đã có.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const MAIN: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

fn main():
    print("hello from ViScript")
"#;

const LIB: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

pub fn greeting() -> str:
    "hello from ViScript"
"#;

const LIB_MAIN: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

use ./lib

fn main():
    print(greeting())
"#;

const CLI_MAIN: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
# CLI mẫu: tham số có mặc định, mã thoát.
# Chạy: vis run main.vis -- --ten Minh --lan 2
use std.args
use std.json
use std.log
use std.proc

fn main(argv: list[str]) -> int:
    let spec = ["ten|t:str=ban", "lan|l:int=1"]
    let v = match args.parse(argv, spec):
        Ok(v): v
        Err(e):
            log.error("tham số: " + e.message)
            proc.exit(2)
    let ten = match json.get_path_str(v, "values.ten"):
        Some(s): s
        None: "ban"
    let lan = match json.get_path_int(v, "values.lan"):
        Some(n): n
        None: 1
    for i in 0..lan:
        print("Chào " + ten + "!")
    0
"#;

const HTTP_MAIN: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
# Server HTTP mẫu: http.serve_once + http.resp (ADR-018).
# Chạy: vis run main.vis -- 8080   rồi: curl -i http://127.0.0.1:8080/health
use std.http
use std.log
use std.map
use std.proc
use std.str

fn main(argv: list[str]) -> int:
    let cong = if argv.len() > 0: str.parse_int_or(argv[0], 8080) else: 8080
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "/")
        if p == "/health":
            http.resp(200, {"Content-Type": "application/json"}, r"""{"ok": true}""")
        else:
            http.resp(404, {}, "không thấy: " + p)
    match http.serve_once("127.0.0.1:" + str(cong), xu_ly):
        Ok(_):
            print("đã phục vụ 1 yêu cầu")
            0
        Err(e):
            log.error("lỗi: " + e.message)
            proc.exit(2)
"#;

const ETL_MAIN: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
# ETL mẫu: đọc stdin (mỗi dòng một số), tổng và trung bình.
# Chạy: printf '1\n2\n3\n' | vis run main.vis
use std.io
use std.list
use std.str

fn main():
    match io.read_stdin():
        Ok(du):
            let dong = str.lines(str.trim_end(du))
            let so = dong.map(d => str.parse_int_or(str.trim(d), 0))
            print("dòng: {dong.len()}")
            print("tổng: {list.sum(so)}")
            print("trung bình: {list.sum(so) / dong.len()}")
        Err(e):
            print("lỗi đọc stdin: " + e.message)
"#;

const SMOKE: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

print("ok")
"#;

const SMOKE_OUT: &str = "ok\n";

fn usage() -> ExitCode {
    eprintln!("dùng: vis new <dir> [--template bin|lib|cli|http|etl]");
    ExitCode::from(2)
}

fn ghi(p: &Path, noi_dung: &str) -> Result<(), String> {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    fs::write(p, noi_dung).map_err(|e| format!("không ghi được `{}`: {e}", p.display()))
}

fn tao(dir: &Path, template: &str) -> Result<(), String> {
    if dir.exists() {
        return Err(format!("thư mục `{}` đã tồn tại", dir.display()));
    }
    fs::create_dir_all(dir).map_err(|e| format!("không tạo được `{}`: {e}", dir.display()))?;
    let lib = template == "lib";
    let main_src = match template {
        "lib" => LIB_MAIN,
        "cli" => CLI_MAIN,
        "http" => HTTP_MAIN,
        "etl" => ETL_MAIN,
        _ => MAIN,
    };
    ghi(&dir.join("main.vis"), main_src)?;
    if lib {
        ghi(&dir.join("lib.vis"), LIB)?;
    }
    ghi(&dir.join("test/sem/smoke.vis"), SMOKE)?;
    ghi(&dir.join("test/sem/smoke.out"), SMOKE_OUT)?;
    ghi(
        &dir.join("README.md"),
        &format!(
            "# {}\n\nDự án ViScript mẫu ({}).\n\n```bash\nvis check main.vis\nvis test\nvis run main.vis\n```\n",
            dir.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("vis-project"),
            template
        ),
    )?;
    Ok(())
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let mut dir: Option<PathBuf> = None;
    let mut template = "bin".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--template" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                template = v.clone();
                i += 2;
            }
            a if a.starts_with('-') => {
                eprintln!("vis new: không hỗ trợ cờ `{a}`");
                return usage();
            }
            a => {
                if dir.is_some() {
                    eprintln!("vis new: chỉ nhận một thư mục");
                    return usage();
                }
                dir = Some(PathBuf::from(a));
                i += 1;
            }
        }
    }
    let Some(dir) = dir else {
        return usage();
    };
    if !matches!(template.as_str(), "bin" | "lib" | "cli" | "http" | "etl") {
        eprintln!("vis new: `--template` phải là `bin`, `lib`, `cli`, `http` hoặc `etl`");
        return usage();
    }
    match tao(&dir, &template) {
        Ok(()) => {
            println!("đã tạo dự án `{}` (template {template})", dir.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("vis new: {e}");
            ExitCode::from(2)
        }
    }
}
