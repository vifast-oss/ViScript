<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Common errors & exit codes

When a program won’t run, look at the **stderr / diagnostics** pane first: errors look like `line X, column Y: error VSxxxx: message` (the raw form may show `-:2:5: error VS…:`). The `VSxxxx` code tells you the error kind; on a real machine you can look it up with `vis explain VSxxxx`.

One important note: the parser **recovers per statement** and reports independent errors together. Fix the reported errors one at a time and re-run - don’t rewrite the whole file at once.

## Exit codes

| Code | Meaning | Usually caused by |
|---|---|---|
| `0` | Ran cleanly | - |
| `1` | `main` returned `Err`, or a check command (`check`/`fmt --check`/`test`) failed | The program reported an expected error via `Result` |
| `2` | Syntax/type error before running; wrong command use; permission violation (`VS0604`) | Most common while learning |
| `101` | Runtime trap (`VS05xx`) | Failed `assert`, division by zero, out-of-range index, `i64` overflow, `panic(...)`, budget exceeded |

Easy trap: `fn main() -> int` returning `3` still exits **0** - the returned `int` is not an exit code. Only `Result::Err` from `main` yields **1**.

## Quick fixes

### 1. Reassigning a `let` - `VS0413`

`let` bindings are immutable. Declare `var` when you need to change a value:

```
var x = 1
x = 2
```

<!-- vis:embed title="Try the VS0413 error live" -->
```vis
let x = 1
x = 2        # VS0413: let is immutable
```

### 2. Redeclaring a `var` name - `VS0302`

<!-- vis:embed title="Try the VS0302 error live" -->
```vis
var x = 1
var x = 2    # VS0302: duplicate declaration in the same scope
```

Unlike `let` (which may shadow a name in the same scope), `var` cannot be redeclared. Assign a new value instead, or rename the variable.

### 3. `const` without a type - `VS0204`

<!-- vis:embed title="Try the VS0204 error live" -->
```vis
const N = 10            # VS0204: const needs a type
const N: int = 10       # correct
```

### 4. Adding a string to a number - type errors `VS0412`/`VS0414`

<!-- vis:embed title="Try adding a string to a number" -->
```vis
print("a" + 1)          # type error: str and int cannot be added
```

Only `str + str` concatenates. To print text and numbers together, use interpolation or multiple arguments:

<!-- vis:embed title="Try the correct printing" -->
```vis
print("a {1}")          # interpolation
print("a", 1)           # two arguments, one space apart
```

Same family: adding different unit kinds (e.g. `1kb + 1h`) is a type error - only same-kind units add, like `1kb + 1kib` or `2h + 30m`.

### 5. Non-exhaustive `match` - `VS0402`

<!-- vis:embed title="Try the missing match arm" -->
```vis
enum Shape:
    Circle(float), Empty

let s = Circle(2.0)
match s:
    Circle(r): "circle {r}"    # VS0402: missing Empty arm
```

`match` must cover every case. A guarded branch (`Circle(r) if r > 100`) does **not** count as covering - add a catch-all `_` branch if needed:

```
_ : "other"
```

### 6. Lowercase `some`/`none` - `VS0301`; removed `alias`/`newtype` - `VS0203`

<!-- vis:embed title="Try lowercase some" -->
```vis
let x = some(5)     # wrong: Some/None/Ok/Err are capitalized
let x = Some(5)     # correct, both when constructing and when matching
```

Lowercase `some(5)` reports “not found” (`VS0301`): use capitalized `Some`/`None`/`Ok`/`Err`. `alias` and `newtype` are removed keywords (`VS0203`): use `type Id = int` instead of `alias`, and `type Email(str)` instead of `newtype`.

### 7. Index out of range - `VS0503`, exit 101

<!-- vis:embed title="Try the out-of-range index" -->
```vis
let items = [1, 2, 3]
print(items[9])        # trap VS0503 because 9 is out of range
```

Use the safe index (returns `T?`, never traps) with a default:

<!-- vis:embed title="Try safe indexing" -->
```vis
let items = [1, 2, 3]
print(items[9]? ?? -1)     # -1
print(items.get(9))        # None
```

### 8. Division by zero and failed `assert` - exit 101

Integer division/modulo by zero traps `VS0502`; `assert false` and `panic("…")` trap `VS0501`. Both exit **101**, stopping at that line; earlier stdout remains in the pane. Check the divisor before dividing instead of trapping.

### 9. Familiar-looking syntax that differs in ViScript

```
1 < x < 10     # no chained comparison: write 1 < x and x < 10
1.             # no such float: write 1.0
s[1]           # no direct string indexing:
               # use s.chars(), s.char_at(i), s.byte_len(), s.char_count()
```

Also: `/` always yields `float` (`7 / 2` is `3.5`); use `//` for integer division (`7 // 2` is `3`). Increment with `x += 1` (there is no `++`/`--`).

### 10. Record `{…}` mixing key kinds - `VS0207`, and missing fields

Inside `{…}`, either every key is a bare identifier (a record) or every key is a string/parenthesized expression (a map). Mixing them is `VS0207`. A `type` record literal must also list every field in `{name: …}`; field defaults apply only when constructing by type name: `User(name: "Alex")`.

### 11. Indentation and tabs - `VS0107` / `VS0109`

The indent unit is set by the first level in the file; mixing 2 and 4 spaces is an error. Tabs report `VS0107` (on a real machine `vis fmt` can auto-fix); on the web, replace tabs with spaces.

### 12. `%` is not percent - `VS0202`

`%` is the remainder operator. Write percent attached to its unit: `50pct` (addable to `10pct`; `50pct + 1kb` is a type error).

### 13. `let … else` block that doesn’t exit - `VS0206`

The snippet below needs `f` returning `Result[T, E]` and `e` in scope; without that context you’ll get an undeclared-name error masking `VS0206`:

```
fn get() -> int:
    let v = f() else:
        print(e)        # VS0206: falls through the end of the else block
    return v
```

On `Err`/`None` the `else` block must exit on every path (`return`, `break`, `continue`, or `panic(...)`); printing and falling through is wrong.

## Web-only: refused features and run caps

- **`std/fs` / `std/net` / `std/proc` / `std/sqlite` on the web** → usually `VS0604`, exit **2**. The web build grants no directories, network, external processes, or SQLite: data must live in memory, as in the tour lessons. On a real machine a permission error also yields `VS0604` + exit 2 but for another reason (missing `cap[...]`); there is no `--no-strict-caps` escape on the web because the limit sits in the browser host layer.

- **Infinite loop** → stopped by the semantic execution budget (`VS0510`, exit 101); if the budget hasn’t tripped yet, the page time cap (10 seconds by default) stops the run and recreates the Worker. Fix the loop condition and run again.

- **Very long output** → each stream keeps at most the first 256 KiB; with an infinite print loop, the page marks it “truncated” instead of hanging.

---
