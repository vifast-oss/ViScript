// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::TamDir;
use std::path::PathBuf;
use std::process::Command;

/// **ST-1562 (0.43-1/VD-1110/ADR-074)** — E2E `bytes.chunks_exact`/`bytes.rchunks`: đúng
/// `slice::chunks_exact`/`slice::rchunks`, bỏ dư cuối, thứ tự phải→trái, nhị phân thật, parity interp ≡ VM.
#[test]
fn st1562_bytes_chunks_exact_rchunks_parity() {
    let d = TamDir::moi("vis-st1562-bytes-chunks-exact-rchunks");
    let p: PathBuf = d.0.join("chunks_exact_rchunks.vis");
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
    in_hex(bytes.chunks_exact(b"abcde", 2))
    in_hex(bytes.chunks_exact(b"abc", 5))
    in_hex(bytes.chunks_exact(b"", 1))
    in_hex(bytes.chunks_exact(b"\x00\xff\x80\x7f\x00", 2))
    in_hex(bytes.rchunks(b"abcde", 2))
    in_hex(bytes.rchunks(b"abc", 5))
    in_hex(bytes.rchunks(b"", 1))
    in_hex(bytes.rchunks(b"\x00\xff\x80\x7f\x00", 2))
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
        "6162|6364\n\n\n00ff|807f\n6465|6263|61\n616263\n\n7f00|ff80|00\n"
    );
}

/// **ST-1562** — `size <= 0` là trap `VS0501` nêu tên hàm, exit 101 ở cả hai engine.
#[test]
fn st1562_bytes_chunks_exact_rchunks_trap() {
    let d = TamDir::moi("vis-st1562-bytes-chunks-exact-trap");
    for name in ["bytes.chunks_exact", "bytes.rchunks"] {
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
