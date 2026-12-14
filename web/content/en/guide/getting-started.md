<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Getting started on the web

This page is the web version of "Getting started with ViScript": the only difference is that **you don't need to install anything**. Write code right in the editor on the playground page and press **Run** - it executes in your own browser and is never sent to a server.

## 1. Your first program (30 seconds)

Read the code in the frame below, then press the **▶** button inside it:

```vis embed title="Try it right here"
let name = "ViScript"
print("Hello, {name}!")
```

Expected output in the **stdout** pane:

```
Hello, ViScript!
```

Two things to notice right away:

- `{name}` inside a string is **interpolation**: the value of `name` is spliced in directly inside the quotes - no `f` prefix like Python.
- `print(...)` prints one line; pass several space-separated arguments to print several values, e.g. `print("n=", 42)`.

Try it: change `ViScript` in `let name = ...` to your own name and run again.

> This page only has short examples. To type line by line and keep state between turns, open the [REPL at the bottom of the playground](../playground.html#repl) - the web counterpart of `vis repl`. To edit a whole program and run it, use the editor in the [playground](../playground.html).

## 2. Add a small function

The last expression in a function body is the return value - no `return` needed:

```vis embed title="Your first function"
fn square(x: int) -> int:
    x * x

print(square(7))
```

Result:

```
49
```

To continue in order, open the **tour**: 20 lessons that run instantly, from your first `print` to traits and impl in the last lesson.

## 3. Reading run output

The playground page splits results into three panes:

| Pane | Meaning |
|---|---|
| **stdout** | What the program prints with `print` |
| **stderr / diagnostics** | Syntax errors, type errors, or runtime errors, usually shaped `line X, column Y: error VSxxxx: …` |
| **exit** | The program's exit code, with run time |

Common exit codes:

| Code | Meaning |
|---|---|
| `0` | Ran cleanly |
| `1` | `main` returned `Result.Err` (an expected error reported by the program itself) |
| `2` | Syntax/type error before running, or a feature the web build does not have (`VS0604`) |
| `101` | Runtime trap: failed `assert`, division by zero, out-of-range index, `i64` overflow, budget exceeded |

The full table and fixes for common errors are on the **Common errors** page.

## 4. Web limitations - no surprises

Here you are learning with a reduced ViScript that runs in a browser tab:

- **No files, network, external processes, or databases**: `std.fs`, `std.net`, `std.proc`, `std.sqlite` are refused (usually `VS0604`). Every tour lesson's data lives in memory.
- **Embedded widgets take no command-line args**: the source body sent to the VM is your program; the tour/guide widgets have no `args` field. The full playground (`playground.html`) has a `stdin` box for input data.
- **Each run has a time cap** (10 seconds by default): an infinite loop is stopped and the Worker is recreated - fix the loop condition and run again.
- **Very long output is truncated**: each stream (stdout/stderr) shows at most the first 256 KiB and the page marks it "truncated" when exceeded.
- **Many independent errors are reported at once**: the parser recovers per statement; fix the reported errors and re-run to see what remains (if anything).

When you want to run real files, use the full standard library, or create a project, install `visup` on a real machine per the original docs. Machine setup is deliberately omitted on this web page.

## 5. Keep learning

- **Tour**: 20 ordered lessons, each runs with one click.
- **Reference**: condensed syntax for quick lookup while writing.
- **Common errors**: exit-code table and fixes for the most frequent errors.

---
