// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1183 (VD-927 0.8-C)** — `vis completion <bash|zsh|fish>`: sinh script hoàn thành shell
//! tĩnh từ bảng lệnh/cờ (không thêm dependency). Chỉ gợi ý tên lệnh + cờ; giá trị/tệp để shell
//! tự xử lý. Khi thêm lệnh/cờ mới, cập nhật bảng dưới đây cùng `usage_*` tương ứng.

use std::process::ExitCode;

/// Lệnh cấp 1 theo dispatch `main.rs` (thứ tự chữ cái để ổn định test).
pub(crate) const LENH_CAP1: &[&str] = &[
    "add",
    "bench",
    "bundle",
    "cache",
    "check",
    "completion",
    "doc",
    "doctor",
    "explain",
    "fmt",
    "init",
    "install",
    "lsp",
    "new",
    "pkg",
    "plugin",
    "remove",
    "repl",
    "run",
    "sync",
    "test",
    "update",
    "version",
    "watch",
];

/// Lệnh con `vis pkg`.
pub(crate) const LENH_PKG: &[&str] = &[
    "add", "gc", "install", "keygen", "list", "lock", "outdated", "pack", "publish", "sync",
    "tree", "vendor", "verify",
];

/// Cờ dài theo lệnh cấp 1 (đồng bộ `usage_*`/parser; chỉ là gợi ý completion).
pub(crate) const CO_THEO_LENH: &[(&str, &[&str])] = &[
    (
        "add",
        &[
            "--dev",
            "--help",
            "--path",
            "--registry",
            "--registry-key",
            "--url",
            "--as",
            "--allow-unsigned-local",
            "--require-sig",
            "--offline",
        ],
    ),
    (
        "bench",
        &[
            "--help",
            "--interp",
            "--lang",
            "--filter",
            "--list",
            "--json",
            "--warmup",
            "--iters",
            "--samples",
        ],
    ),
    (
        "bundle",
        &["--help", "--verify", "--list", "--force", "--out", "-o"],
    ),
    ("cache", &["--help", "--clear", "--path"]),
    (
        "check",
        &[
            "--help",
            "--syntax",
            "--no-extern",
            "--json",
            "--with-help",
            "--lang",
            "--fix",
            "--dry-run",
            "--stdin",
        ],
    ),
    ("completion", &["--help"]),
    (
        "doc",
        &[
            "--help",
            "--std",
            "--format",
            "--out",
            "--public-only",
            "--module",
        ],
    ),
    ("doctor", &["--help", "--json"]),
    (
        "explain",
        &["--help", "--json", "--long", "--lang", "--list", "--search"],
    ),
    (
        "fmt",
        &[
            "--help",
            "--write",
            "--check",
            "--json",
            "--list",
            "--diff",
            "--stat",
            "--indent-report",
            "--stdin",
            "--mode",
        ],
    ),
    ("init", &["--help"]),
    ("install", &["--help"]),
    ("lsp", &["--help", "--stdio"]),
    ("new", &["--help", "--template"]),
    (
        "pkg",
        &[
            "--help",
            "--json",
            "--dry-run",
            "--root",
            "--registry",
            "--registry-key",
            "--require-sig",
            "--allow-unsigned-local",
            "--offline",
            "--locked",
            "--frozen",
            "-o",
            "--out",
            "--sign-key",
        ],
    ),
    ("plugin", &["--help", "check", "run", "--cap-dir"]),
    (
        "remove",
        &[
            "--help",
            "--registry",
            "--registry-key",
            "--allow-unsigned-local",
            "--require-sig",
            "--offline",
        ],
    ),
    ("repl", &["--help", "--format"]),
    (
        "run",
        &[
            "--help",
            "--tap",
            "--interp",
            "--workers",
            "--stdin",
            "-e",
            "--no-extern",
            "--time",
            "--max-budget",
            "--unlimited-budget",
            "--dump-bytecode",
            "--dump-deps",
            "--dry",
            "--sandbox",
            "--sandbox-check",
            "--strict-caps",
            "--no-strict-caps",
            "--audit-caps",
            "--grant",
            "--no-cache",
            "--sqlite-debug",
            "--lang",
        ],
    ),
    (
        "sync",
        &[
            "--help",
            "--locked",
            "--frozen",
            "--offline",
            "--verify-store",
            "--dry-run",
            "--registry",
            "--registry-key",
            "--require-sig",
            "--allow-unsigned-local",
        ],
    ),
    (
        "test",
        &[
            "--help",
            "--interp",
            "--strict-caps",
            "--no-strict-caps",
            "--cap",
            "--timeout",
            "--json",
            "--json-out",
            "--filter",
            "--fail-fast",
            "--list",
            "--repeat",
            "--shuffle",
            "--seed",
            "--shard",
            "--jobs",
            "--slowest",
            "--lang",
        ],
    ),
    (
        "update",
        &[
            "--help",
            "--dry-run",
            "--registry",
            "--registry-key",
            "--require-sig",
            "--allow-unsigned-local",
            "--offline",
        ],
    ),
    ("version", &["--help", "--json"]),
    ("watch", &["--help", "--poll", "--once"]),
];

pub(crate) fn bash() -> String {
    let lenh = LENH_CAP1.join(" ");
    let pkg = LENH_PKG.join(" ");
    let mut out = String::new();
    out.push_str(
        "# bash completion cho vis (vis completion bash)\n\
         _vis_completion() {\n\
         \x20 local cur prev\n\
         \x20 cur=\"${COMP_WORDS[COMP_CWORD]}\"; prev=\"${COMP_WORDS[COMP_CWORD-1]}\"\n\
         \x20 [[ ${COMP_CWORD} -gt 0 ]] || return\n\
         \x20 local words=\"${COMP_WORDS[*]}\"\n\
         \x20 case \" $words \" in *\" -- \"*) return;; esac\n\
         \x20 if [[ $COMP_CWORD -eq 1 ]]; then\n\
         \x20   COMPREPLY=( $(compgen -W \"",
    );
    out.push_str(&lenh);
    out.push_str(" help --help --version -h -V\" -- \"$cur\") ); return\n  fi\n  case \"${COMP_WORDS[1]}\" in\n");
    for (l, co) in CO_THEO_LENH {
        if *l == "pkg" {
            out.push_str(&format!(
                "    pkg)\n      if [[ $COMP_CWORD -eq 2 ]]; then COMPREPLY=( $(compgen -W \"{pkg}\" -- \"$cur\") ); else COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") ); fi;;\n",
                co.join(" ")
            ));
        } else {
            out.push_str(&format!(
                "    {l}) COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") );;\n",
                co.join(" ")
            ));
        }
    }
    out.push_str("    *) COMPREPLY=();;\n  esac\n}\ncomplete -F _vis_completion vis\n");
    out
}

pub(crate) fn zsh() -> String {
    let lenh = LENH_CAP1.join(" ");
    let pkg = LENH_PKG.join(" ");
    let mut out = String::new();
    out.push_str(
        "#compdef vis\n\
         _vis() {\n\
         \x20 local -a commands=(WORDS_LENH)\n\
         \x20 _arguments '1: :->cmds' '*:: :->args'\n\
         \x20 case $state in\n\
         \x20   cmds) _describe 'command' commands ;;\n\
         \x20   args) case $words[1] in\n",
    );
    out = out.replace("WORDS_LENH", &lenh);
    for (l, co) in CO_THEO_LENH {
        if *l == "pkg" {
            out.push_str(&format!(
                "      pkg) if [[ $CURRENT -eq 2 ]]; then _values 'pkg' {pkg}; else _values 'flag' {}; fi ;;\n",
                co.join(" ")
            ));
        } else {
            out.push_str(&format!("      {l}) _values 'flag' {} ;;\n", co.join(" ")));
        }
    }
    out.push_str("    esac ;;\n  esac\n}\n_vis \"$@\"\n");
    out
}

pub(crate) fn fish() -> String {
    let mut out = String::from("# fish completion cho vis (vis completion fish)\n");
    out.push_str("complete -c vis -n '__fish_use_subcommand' -a '");
    out.push_str(&LENH_CAP1.join(" "));
    out.push_str("'\n");
    out.push_str(
        "complete -c vis -n '__fish_seen_subcommand_from pkg; and not __fish_seen_subcommand_from ",
    );
    out.push_str(&LENH_PKG.join(" "));
    out.push_str("' -a '");
    out.push_str(&LENH_PKG.join(" "));
    out.push_str("'\n");
    for (l, co) in CO_THEO_LENH {
        if *l == "pkg" {
            continue;
        }
        let lflags: Vec<String> = co
            .iter()
            .filter(|c| c.starts_with("--"))
            .map(|c| format!("-l {}", &c[2..]))
            .collect();
        let sflags: Vec<String> = co
            .iter()
            .filter(|c| c.starts_with('-') && !c.starts_with("--"))
            .map(|c| format!("-s {}", &c[1..]))
            .collect();
        let mut flags = lflags;
        flags.extend(sflags);
        out.push_str(&format!(
            "complete -c vis -n '__fish_seen_subcommand_from {l}' {}\n",
            flags.join(" ")
        ));
    }
    for sub in LENH_PKG {
        out.push_str(&format!(
            "complete -c vis -n '__fish_seen_subcommand_from pkg; and not __fish_seen_subcommand_from {sub}' -a '{sub}'\n"
        ));
    }
    out
}

fn usage_text() -> &'static str {
    "dùng: vis completion <bash|zsh|fish>\n  bash|zsh|fish: in script hoàn thành shell ra stdout (exit 0); \
     cài ví dụ: source <(vis completion bash) hoặc vis completion zsh > \"${fpath[1]}/_vis\""
}

pub(crate) fn usage_ok() -> ExitCode {
    println!("{}", usage_text());
    ExitCode::SUCCESS
}

fn usage() -> ExitCode {
    eprintln!("{}", usage_text());
    ExitCode::from(2)
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    match args {
        [shell] => match shell.as_str() {
            "bash" => {
                print!("{}", bash());
                ExitCode::SUCCESS
            }
            "zsh" => {
                print!("{}", zsh());
                ExitCode::SUCCESS
            }
            "fish" => {
                print!("{}", fish());
                ExitCode::SUCCESS
            }
            khac => {
                eprintln!("vis completion: shell không hỗ trợ `{khac}` (bash|zsh|fish)");
                usage()
            }
        },
        [] => usage(),
        _ => {
            eprintln!("vis completion: chỉ nhận đúng một shell (bash|zsh|fish)");
            usage()
        }
    }
}
