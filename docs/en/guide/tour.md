<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Learn with the tour - 23 lessons that run instantly

[Tiếng Việt](../../vi/guide/tour.md) · **English** · [日本語](../../ja/guide/tour.md) · [简体中文](../../zh/guide/tour.md) · [한국어](../../ko/guide/tour.md)

The tour has 23 lessons in learning order: each adds one or two new concepts and reuses earlier ones. Press **Run this lesson in the playground** to load the lesson’s exact source into the editor and run it right there - no install needed. If you hit an error, see **Common errors**.

The expected output under each lesson lists the strings that lesson must print; seeing them in the stdout pane means the lesson ran correctly.

## Lesson 1 - Hello (level 1/5)

Print your first line of text with print.

<!-- vis:example id="xin-chao" -->

You’ll see: `Hello, ViScript!`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=xin-chao)

## Lesson 2 - Mutable variables: var, const and range loops (level 1/5)

`var` can be reassigned while `let` cannot, `const` is a typed constant, and `for i in 0..4` runs from 0 to 3 (excluding 4) while `0..=3` includes 3.

<!-- vis:example id="var-vong-lap" -->

You’ll see: `sum 0..4: 6`, `sum 0..=3: 6`, `countdown: 3`, `shipping fee: 30000`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=var-vong-lap)

## Lesson 3 - Numbers with units (level 1/5)

Explore numbers with units: adding sizes and durations across units still gives the right answer.

<!-- vis:example id="don-vi" -->

You’ll see: `2.02kb`, `2h30m`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=don-vi)


## Lesson 4 - Unicode text (level 2/5)

Strings are Unicode: print accented or non-Latin text safely. Identifiers stay in English.

<!-- vis:example id="ten-tieng-viet" -->

You’ll see: `Hello, Alex!`, `City: Montréal`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=ten-tieng-viet)

## Lesson 5 - Reading keyboard input (level 2/5)

Read user input with io.eprint for prompts and io.read_line for one line of input.

<!-- vis:example id="nhap-ban-phim" -->

You’ll see: With an empty input box you get `Hello, there!`; type `Alex` and `30` into the playground input box and the result is `Hello, Alex!` and `Age: 30`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=nhap-ban-phim)

## Lesson 6 - Your first function (level 2/5)

Define a clearly typed function and use it to greet someone and square a number.

<!-- vis:example id="ham" -->

You’ll see: `Hello Alex, see you again!`, `49`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=ham)

## Lesson 7 - Lists and transforms (level 2/5)

Use map, filter, and sum to transform and reduce a list of numbers.

<!-- vis:example id="danh-sach" -->

You’ll see: `[2, 4, 6, 8]`, `10`, `Some(1)`, `None`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=danh-sach)

## Lesson 8 - Unicode strings (level 2/5)

Split a string into Unicode characters, reverse it, and test for a palindrome.

<!-- vis:example id="chuoi-unicode" -->

You’ll see: `tpircSiV`, `madam palindrome=true`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=chuoi-unicode)

## Lesson 9 - Aggregating lists and maps (level 3/5)

Total with reduce, sort descending, and reverse a region-code map.

<!-- vis:example id="tong-hop" -->

You’ll see: `total: 305`, `inverted: {1: North, 2: South, 3: Central}`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=tong-hop)

## Lesson 10 - Version checks (level 3/5)

Compare versions against a minimum and classify pass, older, or invalid.

<!-- vis:example id="version-gate" -->

You’ll see: `1.10.0-rc.1 passes`, `01.0.0 is invalid`, `build metadata ignored: 0`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=version-gate)

## Lesson 11 - Sales report (level 3/5)

Group sales by region, count frequencies, and use gcd, lcm, and primality checks.

<!-- vis:example id="bao-cao-so" -->

You’ll see: `North: 240`, `total: 520`, `is 97 prime? true`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=bao-cao-so)

## Lesson 12 - In-memory TSV reports (level 4/5)

Read TSV data from a string, sum revenue by region, and write it back as TSV.

<!-- vis:example id="tsv-report" -->

You’ll see: `North	150`, `South	95`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=tsv-report)

## Lesson 13 - Log analysis (level 4/5)

Parse log lines with regex, count log levels, and total durations and errors.

<!-- vis:example id="log-analyzer" -->

You’ll see: `lines=5 errors=2 total_ms=145`, `INFO=3`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=log-analyzer)

## Lesson 14 - TOML and JSON config (level 4/5)

Read a base TOML config, overlay a JSON merge patch, and print the merged config.

<!-- vis:example id="toml-config" -->

You’ll see: `port=9090`, `tls=true`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=toml-config)

## Lesson 15 - Class report (capstone) (level 5/5)

Combine the Student record, optional scores, and error results into a graded report.

<!-- vis:example id="bao-cao-lop" -->

You’ll see: `Alice: 9 points (excellent)`, `Emma: 8 points (good)`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=bao-cao-lop)

## Lesson 16 - Records and with-updates (level 3/5)

Define a three-field record, build values with {...}, total prices with a function, and update with with.

<!-- vis:example id="ban-ghi-with" -->

You’ll see: `T-shirt: 120 x 3 = 360`, `T-shirt: 120 x 5 = 600`, `the original still has 3 items`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=ban-ghi-with)

## Lesson 17 - Controlled errors with Result (level 3/5)

Use Result[T, E] to return Ok or Err instead of crashing. This lesson shows match-driven handling.

<!-- vis:example id="ket-qua-result" -->

You’ll see: `10 / 2: Ok = 5`, `7 / 0: Err = cannot divide by 0 (numerator = 7)`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=ket-qua-result)

## Lesson 18 - Enums and conditional match (level 4/5)

Define a shape enum with data-carrying variants (one variant, two fields) and compute area with match.

<!-- vis:example id="enum-match" -->

You’ll see: `12.56`, `large circle (r=20)`, `square 4 x 4`, `empty`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=enum-match)

## Lesson 19 - Closures and higher-order functions (level 4/5)

Lambdas capture outer variables and pass into map/filter/reduce as function values. This example totals a list and deduplicates with a set.

<!-- vis:example id="closure-ham-bac-cao" -->

You’ll see: `multiplied by factor=3: [3, 6, 9, 12, 15, 18]`, `sum (reduce + lambda): 21`, `frequency Alice=3, Ben=2, Chloe=1`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=closure-ham-bac-cao)

## Lesson 20 - Async with spawn/await (level 4/5)

Create tasks with spawn and wait with await to see values flow through tasks. The example file itself explains each step.

<!-- vis:example id="bat-dong-bo-async" -->

You’ll see: `created 2 tasks`, `result t1 = 10`, `total = 30`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=bat-dong-bo-async)

## Lesson 21 - Traits and impl (level 5/5)

Declare a one-method trait; two different types implement it via impl Trait for Type and both derive Show.

<!-- vis:example id="trait-impl" -->

You’ll see: `Alice scored 9 points`, `Sarah teaches Math`, `Student: Alice scored 9 points`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=trait-impl)

## Lesson 22 - Dynamic dispatch with dyn Trait (level 5/5)

A `list[dyn Showable]` holds both a student and a teacher: the loop calls `render()` without caring about the concrete type, and one function taking `dyn Showable` replaces two per-type functions.

<!-- vis:example id="dyn-trait" -->

You’ll see: `Alice scored 9 points`, `Sarah teaches Math`, `Intro: Alice scored 9 points`, `group size: 2`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=dyn-trait)

## Lesson 23 - Channels with chan (level 5/5)

The `produce` task sends three values through a `chan[int](4)` channel then calls `close()`; main receives them FIFO with `recv()`, accumulating until it gets `None`.

<!-- vis:example id="kenh-chan" -->

You’ll see: `received 10`, `received 3 values, total = 60`.

[Run this lesson in the playground](https://viscript.vifast.org/en/playground?lesson=kenh-chan)

---

## Notes for `v0.13.0` (released 2026-12-19)

Beyond the lessons above, `v0.13.0` adds (see [`../../SPEC.md`](../../SPEC.md) and
[`../../vi/nang-cap-0.12-len-0.13.md`](../../vi/nang-cap-0.12-len-0.13.md)):

- `std/time`: `time.zone_offset(ms, tz)` / `time.format_rfc3339_zone(ms, tz)` for IANA/DST via TZif
  (missing tzdb/Windows/WASI ⇒ `Err`; no first-class `datetime`/`instant`/`timezone` types yet).
- `stream[T]`: 22 core methods (adds `flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip`,
  `fold`, `any`, `all`, `find`, `last`, `nth`; `ST-1415` adds `try_collect`/`try_for_each` on
  `stream[Result[T,E]]` short-circuiting on `Err`; since `ST-1423` `flat_map` also accepts a callback returning `stream[U]`, flattened lazily).
- `derives Default, Ord, Hash` on `type`/`enum`: `T.default()`/`T.default[int]()`, `x.cmp(y)`, `x.hash()`,
  bounds `[T: Ord]`/`[T: Hash]`; no `#[default]` attribute; `float`/`fn` rejected for `Ord`/`Hash`.
- `vis run --profile <file>` writes a one-line JSON profile after runtime (minimal subset; no DAP/coverage).
