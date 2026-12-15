// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-303 / ST-733 / ST-880 (ADR-026 §2.5)** — `vis new <dir> [--template bin|lib|cli|http|etl]`:
//! tạo dự án chuẩn có `vis.toml`, mã nguồn Module v2.1 (`/` + `pub use` ở lib), `test fn` thật
//! và `.gitignore`. Không đọc mạng, không ghi đè thư mục đã có.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::init::{ghi_gitignore, noi_dung_vis_toml, ten_goi_tu_dir};

const MAIN: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

fn main():
    print("hello from ViScript")
"#;

const LIB: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

pub use ./greet
pub from ./greet use greeting
"#;

const GREET: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

pub fn greeting() -> str:
    "hello from ViScript"
"#;

const CLI_MAIN: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
# CLI mẫu: tham số có mặc định, mã thoát.
# Chạy: vis run -- --ten Minh --lan 2
use std/args
use std/json
use std/log
use std/proc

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
# Chạy: vis run -- 8080   rồi: curl -i http://127.0.0.1:8080/health
use std/http
use std/log
use std/map
use std/proc
use std/str

fn main(argv: list[str]) -> int:
    let cong = if argv.len() > 0: str.parse_int_or(argv[0], 8080) else: 8080
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "/")
        if p == "/health":
            http.json(200, {"ok": true})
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
# Chạy: printf '1\n2\n3\n' | vis run
use std/io
use std/list
use std/str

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

const TEST_BIN: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

test fn chao():
    assert 1 + 1 == 2
"#;

const TEST_LIB: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0

use ../src/lib as lib

test fn chao():
    assert lib.greeting() == "hello from ViScript"
"#;

fn usage_text() -> &'static str {
    "dùng: vis new <dir> [--template bin|lib|cli|http|etl]"
}

fn usage() -> ExitCode {
    eprintln!("{}", usage_text());
    ExitCode::from(2)
}

pub(crate) fn usage_ok() -> ExitCode {
    println!("{}", usage_text());
    ExitCode::SUCCESS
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
        "lib" => LIB,
        "cli" => CLI_MAIN,
        "http" => HTTP_MAIN,
        "etl" => ETL_MAIN,
        _ => MAIN,
    };
    let entry = if lib { "src/lib.vis" } else { "src/main.vis" };
    ghi(&dir.join(entry), main_src)?;
    if lib {
        ghi(&dir.join("src/greet.vis"), GREET)?;
    }
    ghi(
        &dir.join("tests/smoke.vis"),
        if lib { TEST_LIB } else { TEST_BIN },
    )?;
    let name = ten_goi_tu_dir(dir);
    ghi(
        &dir.join("vis.toml"),
        &noi_dung_vis_toml(&name, Some(entry), Some(template)),
    )?;
    ghi_gitignore(dir)?;
    ghi(
        &dir.join("README.md"),
        &format!(
            "# {}\n\nDự án ViScript mẫu ({}).\n\n```bash\nvis check\nvis test\nvis run\nvis fmt --check\n```\n",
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
