// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::TamDir;
use std::path::PathBuf;
use std::process::Command;

/// **ST-1559 (0.42-1/VD-1108/ADR-073)** — E2E `bytes.chunks`/`bytes.windows`: đúng
/// `slice::chunks`/`slice::windows`, rỗng/size>len/khối cuối ngắn/cửa sổ chồng nhau, nhị phân thật,
/// parity interp ≡ VM.
#[test]
fn st1559_bytes_chunks_windows_parity() {
    let d = TamDir::moi("vis-st1559-bytes-chunks-windows");
    let p: PathBuf = d.0.join("chunks_windows.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn in_hex(parts: list[bytes]):
    var out = ""
    var i = 0
    for x in parts:
        if i > 0:
            out = out + "|"
        out = out + bytes.hex(x)
        i = i + 1
    print(out)

fn main():
    in_hex(bytes.chunks(b"abcdef", 2))
    in_hex(bytes.chunks(b"abcde", 2))
    in_hex(bytes.chunks(b"abc", 5))
    in_hex(bytes.chunks(b"", 1))
    in_hex(bytes.chunks(b"\x00\xff\x80", 2))
    in_hex(bytes.windows(b"abcde", 3))
    in_hex(bytes.windows(b"abc", 5))
    in_hex(bytes.windows(b"abc", 3))
    in_hex(bytes.windows(b"", 1))
    in_hex(bytes.windows(b"\x00\xff\x80\x7f", 2))
"#,
    )
    .expect("ghi tệp");
    let chay = |engine: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("run")
            .arg("--no-cache")
            .args(if engine == "--vm" { None } else { Some(engine) })
            .arg(&p)
            .output()
            .expect("chạy vis");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "6162|6364|6566\n6162|6364|65\n616263\n\n00ff|80\n616263|626364|636465\n\n616263\n\n00ff|ff80|807f\n"
    );
}

/// **ST-1559** — `size <= 0` là trap `VS0501` nêu tên hàm, exit 101 ở cả hai engine.
#[test]
fn st1559_bytes_chunks_windows_trap() {
    let d = TamDir::moi("vis-st1559-bytes-chunks-trap");
    for name in ["bytes.chunks", "bytes.windows"] {
        for n in [0, -1] {
            let p: PathBuf = d.0.join(format!("{}-{n}.vis", name.replace('.', "_")));
            std::fs::write(
                &p,
                format!("use std/bytes\nfn main():\n    print({name}(b\"abc\", {n}).len())\n"),
            )
            .expect("ghi tệp");
            for engine in ["--interp", "--vm"] {
                let o = Command::new(env!("CARGO_BIN_EXE_vis"))
                    .arg("run")
                    .arg("--no-cache")
                    .args(if engine == "--vm" { None } else { Some(engine) })
                    .arg(&p)
                    .output()
                    .expect("chạy vis");
                assert_eq!(o.status.code(), Some(101), "{name} {n} {engine}");
                let err = String::from_utf8_lossy(&o.stderr);
                assert!(err.contains("VS0501"), "{name} {n} {engine}: {err}");
                assert!(err.contains(name), "{name} {n} {engine}: {err}");
            }
        }
    }
}
