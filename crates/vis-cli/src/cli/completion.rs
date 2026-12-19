// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1183 (VD-927 0.8-C)** — `vis completion <bash|zsh|fish|powershell>`: sinh script hoàn thành shell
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
    "fix",
    "fmt",
    "init",
    "lint",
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
    "gc", "keygen", "list", "lock", "outdated", "pack", "publish", "tree", "vendor", "verify",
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
            "--dry-run",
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
            "--strict-caps",
            "--no-strict-caps",
            "--cap",
            "--json-out",
            "--compare",
            "-p",
            "--package",
            "--offline",
            "--locked",
            "--frozen",
        ],
    ),
    (
        "bundle",
        &[
            "--help",
            "--verify",
            "--list",
            "--force",
            "--out",
            "-o",
            "--lang",
            "-p",
            "--package",
            "--offline",
            "--locked",
            "--frozen",
        ],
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
            "-p",
            "--package",
            "--offline",
            "--locked",
            "--frozen",
        ],
    ),
    (
        "completion",
        &["--help", "bash", "zsh", "fish", "powershell"],
    ),
    (
        "doc",
        &[
            "--help",
            "--std",
            "--methods",
            "--format",
            "--out",
            "--public-only",
            "--module",
            "--search",
            "--lang",
            "-p",
            "--package",
            "--offline",
            "--locked",
            "--frozen",
        ],
    ),
    ("doctor", &["--help", "--json"]),
    (
        "explain",
        &["--help", "--json", "--long", "--lang", "--list", "--search"],
    ),
    (
        "fix",
        &["--help", "--dry-run", "--lang", "--no-extern", "--syntax"],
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
            "--normalize-space",
            "--normalize-use",
            "--lang",
            "-p",
            "--package",
            "--offline",
            "--locked",
            "--frozen",
        ],
    ),
    ("init", &["--help", "--lib", "--bin"]),
    (
        "lint",
        &[
            "--help", "--json", "--format", "--allow", "--deny", "--fix", "--lang",
        ],
    ),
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
    (
        "plugin",
        &[
            "--help",
            "--lang",
            "--cap-dir",
            "--strict-caps",
            "--sandbox",
            "check",
            "run",
        ],
    ),
    (
        "remove",
        &[
            "--help",
            "--registry",
            "--registry-key",
            "--allow-unsigned-local",
            "--require-sig",
            "--dry-run",
            "--offline",
        ],
    ),
    ("repl", &["--help", "--lang", "--format"]),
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
            "--profile",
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
            "--explain-perms",
            "-p",
            "--package",
            "--offline",
            "--locked",
            "--frozen",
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
            "--reporter",
            "--filter",
            "--fail-fast",
            "--list",
            "--repeat",
            "--shuffle",
            "--seed",
            "--shard",
            "--jobs",
            "--slowest",
            "--update-snapshots",
            "--snapshot-update",
            "--lang",
            "-p",
            "--package",
            "--offline",
            "--locked",
            "--frozen",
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
    (
        "watch",
        &["--help", "--poll", "--once", "check", "run", "test"],
    ),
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
         \x20 case \" $words \" in *\" -- \"*) COMPREPLY=(); return;; esac\n\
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
         \x20 local -a commands=(help --help --version -h -V WORDS_LENH)\n\
         \x20 _arguments -C '1: :->cmds' '*:: :->args'\n\
         \x20 case $state in\n\
         \x20   cmds) _describe 'command' commands ;;\n\
         \x20   args) case $words[2] in\n",
    );
    out = out.replace("WORDS_LENH", &lenh);
    for (l, co) in CO_THEO_LENH {
        if *l == "pkg" {
            out.push_str(&format!(
                "      pkg) if [[ $CURRENT -eq 3 ]]; then _values 'pkg' {pkg}; else _values 'flag' {}; fi ;;\n",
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
    out.push_str("complete -c vis -n '__fish_use_subcommand' -a 'help --help --version -h -V ");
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
        let mut fl = Vec::new();
        let mut pos = Vec::new();
        for c in co.iter() {
            if let Some(rest) = c.strip_prefix("--") {
                fl.push(format!("-l {rest}"));
            } else if let Some(rest) = c.strip_prefix('-') {
                if rest.len() == 1 {
                    fl.push(format!("-s {rest}"));
                } else {
                    pos.push(*c);
                }
            } else {
                pos.push(*c);
            }
        }
        if !fl.is_empty() {
            out.push_str(&format!(
                "complete -c vis -n '__fish_seen_subcommand_from {l}' {}\n",
                fl.join(" ")
            ));
        }
        if !pos.is_empty() {
            out.push_str(&format!(
                "complete -c vis -n '__fish_seen_subcommand_from {l}; and not __fish_seen_subcommand_from {}' -a '{}'\n",
                pos.join(" "),
                pos.join(" ")
            ));
        }
    }
    out
}

/// **ST-1244** — script hoàn thành PowerShell (Windows PowerShell 5.1+/pwsh 7+), sinh từ cùng
/// bảng lệnh/cờ như bash/zsh/fish (không thêm dependency, không chạy shell ngoài).
pub(crate) fn powershell() -> String {
    let mut out = String::from("# powershell completion cho vis (vis completion powershell)\n");
    out.push_str("Register-ArgumentCompleter -Native -CommandName vis -ScriptBlock {\n");
    out.push_str("    param($wordToComplete, $commandAst, $cursorPosition)\n");
    out.push_str(
        "    $words = @($commandAst.CommandElements | ForEach-Object { $_.Extent.Text })\n",
    );
    out.push_str("    $commands = @('help', '--help', '--version', '-h', '-V'");
    for l in LENH_CAP1 {
        out.push_str(&format!(", '{}'", l));
    }
    out.push_str(")\n");
    out.push_str("    $pkg = @(");
    for (i, p) in LENH_PKG.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&format!("'{p}'"));
    }
    out.push_str(")\n");
    out.push_str("    $flags = @{\n");
    for (l, co) in CO_THEO_LENH {
        out.push_str(&format!("        '{l}' = @("));
        for (i, c) in co.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&format!("'{c}'"));
        }
        out.push_str(")\n");
    }
    out.push_str("    }\n");
    out.push_str("    $wordToComplete = [string]$wordToComplete\n");
    out.push_str("    $cmd = if ($words.Count -ge 2) { $words[1] } else { '' }\n");
    out.push_str(
        "    $first = $words.Count -le 1 -or ($words.Count -eq 2 -and $wordToComplete -ne '')\n",
    );
    out.push_str("    $afterDashDash = @($words | Select-Object -Skip 2 | Where-Object { $_ -eq '--' }).Count -gt 0\n");
    out.push_str(
        "    $candidates = if ($afterDashDash) { @() } elseif ($first) {\n\
         \x20       if ($wordToComplete -like '-*') { @('--help', '--version', '-h', '-V') } else { $commands }\n\
         \x20   } elseif ($cmd -eq 'pkg') {\n\
         \x20       if ($words.Count -le 2 -or ($words.Count -eq 3 -and $wordToComplete -ne '')) { $pkg + $flags['pkg'] } else { $flags['pkg'] }\n\
         \x20   } elseif ($flags.ContainsKey($cmd)) {\n\
         \x20       $flags[$cmd]\n\
         \x20   } else {\n\
         \x20       @()\n\
         \x20   }\n",
    );
    out.push_str(
        "    $candidates | Where-Object { $_.StartsWith($wordToComplete, [System.StringComparison]::OrdinalIgnoreCase) } | ForEach-Object {\n\
         \x20       [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)\n\
         \x20   }\n",
    );
    out.push_str("}\n");
    out
}

fn usage_text() -> &'static str {
    "dùng: vis completion <bash|zsh|fish|powershell>\n  bash|zsh|fish|powershell: in script hoàn thành shell ra stdout (exit 0); \
     cài ví dụ: source <(vis completion bash), vis completion zsh > \"${fpath[1]}/_vis\", hoặc vis completion powershell | Out-String | Invoke-Expression"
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
            "powershell" => {
                print!("{}", powershell());
                ExitCode::SUCCESS
            }
            khac => {
                eprintln!("vis completion: shell không hỗ trợ `{khac}` (bash|zsh|fish|powershell)");
                usage()
            }
        },
        [] => usage(),
        _ => {
            eprintln!("vis completion: chỉ nhận đúng một shell (bash|zsh|fish|powershell)");
            usage()
        }
    }
}
