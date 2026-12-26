<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# `vis` CLI 利用手引

[Tiếng Việt](../vi/cli.md) · [English](../en/cli.md) · **日本語** · [简体中文](../zh/cli.md) · [한국어](../ko/cli.md)

本書は、日常的に用いる `vis` コマンドの**実務的な手引き**である。プロジェクト構成（モジュール、`test/sem`、パッケージ、CI）の説明は [`xu-ly-du-an.md`](../vi/xu-ly-du-an.md) を参照されたい。規範的かつ完全な仕様は [`SPEC.md`](../SPEC.md) §9 に定められており、本書はその使用例と CI 上の要点を示すにとどまる。

## 0. 1分で把握する

```sh
vis --version            # vis 0.52.0
vis run chao.vis         # 実行（既定は VM + キャッシュ）
vis check chao.vis       # 構文検査と型検査のみ
vis fmt --check chao.vis # CI: 整形済みかを検証
vis test                 # 最も近いテスト群を実行（既定は test/sem）。--reporter tap|json|junit で形式選択
vis lint app.vis         # 静的 lint L001..L005（--json/--format sarif、--allow/--deny、--fix）
vis completion bash      # シェル補完スクリプトを出力（bash|zsh|fish|powershell）
```

混同しやすい規約は次の3点である。

- `vis <ファイル.vis|.vish|.visb>` は `vis run <ファイル…>` と等価である。
- `--` 以降の引数はすべて**プログラムへの引数**であり、`vis` 自体のフラグではない。
- 例は `sh` を前提とする。PowerShell では `< file` を `Get-Content file |` に、`VAR=…` を `$env:VAR=…` に、`jq`/`sort` を対応する PowerShell コマンドに読み替えること。
- 終了コード: `0` は正常終了。`1` は診断あり（`check`/コンパイラ）、`main` が `Result.Err` を返した場合、テスト失敗、または `fmt --check` が修正を要する場合。`2` は CLI の誤用（`run` における構文/型エラーを含む。ケーパビリティ拒否 `VS0604` も `2`）。`3` はカーネルサンドボックスを強制できない場合。`4` は `--sandbox-check` が LSM 状態を読めない場合。`101` は実行時トラップ。`130` は REPL における Ctrl-C である。ネイティブ `vis run`（feature `http2`）では `SIGINT`/`SIGTERM` は `130`/`143` で終了し、`http.serve` 実行中は最初のシグナルでグレースフルドレイン後に `0`、2 回目のシグナルで即座に `130`/`143` で終了する。

## 1. プログラムの実行

```sh
vis run app.vis
vis run app.vis -- --ten Minh --lan 3   # main(args) は ["--ten","Minh","--lan","3"] を受け取る
vis run --interp app.vis                # HIR インタプリタ（照合・デバッグ用）
vis run --no-cache app.vis              # VM（既定）でキャッシュを読み書きしない
vis run -e 'print("hi")'                # インラインコード（キャッシュしない）
vis run --stdin < app.vis               # 標準入力からプログラムを読む
vis run --time app.vis                  # "# time: …" を stderr に追加出力
vis run --profile ho-so.json app.vis    # 実行後に 1 行の JSON プロファイルを書き出す
```

- `--strict-caps` は既定で有効である。`--no-strict-caps` は明示的に無効化する（プログラムが `use pkg/...` を用いる場合にのみ警告）。
- `--dry` はケーパビリティ一覧を出力して終了する。`--sandbox-check` はサンドボックス診断を出力する。
- `--explain-perms` は実行時に付与・拒否された権限の説明を出力する。
- `--sqlite-debug` は SQLite のバージョンバナーと SQLite からの生メッセージを出力する（`--explain-perms` とは機能が異なる）。
- `--tap` は単一実行に対して TAP 13 を出力する。
- `VIS_WORKERS`/`--workers` でワーカ数を選択する。`--max-budget` で実行ステップ予算を設定する（既定は **40,000,000**。超過時は `VS0510`、終了コード 101）。`--unlimited-budget` は意味論上の上限を解除する。
- `VIS_SSRF_GUARD=1` で SSRF/DNS ピニングガードを有効化する：loopback/private/link-local/unspecified/multicast/CGNAT/文書用アドレス（IPv4-mapped IPv6 `::ffff:127.0.0.1` を含む）を拒否し、DNS 解決後に承認済みアドレスへ正確に接続する。既定は無効。
- `--dump-bytecode` はバイトコードを出力する。`--dump-deps` は依存グラフを出力する。
- `--sandbox` はサンドボックス内で実行する。`--audit-caps` は不足ケーパビリティへのアクセス（`cap[Env]`/`cap[Term]` を含む）を遮断せず記録する。
- `--grant <名前>=<値>` は宣言済みケーパビリティ（`cap[Dir]`/`cap[Net]`/`cap[Proc]`/`cap[Env]`、例: `--grant e=HOME`）の root/許可リストを置き換える。新しい権限は追加せず、未宣言の名前は使用法エラー（終了コード 2）となる。
- `v0.14.0` では `cap[Env]`/`cap[Term]` が強制される（`ST-1387`）: `env.get/has/get_or/require` は一致する `cap[Env]` を必要とし（裸または `@ "*"` は全変数、複数の `@ "NAME"` は許可リスト）、`env.vars` は許可リストで絞り込まれ、`std/term.*` と `io.is_tty`/`io.read_line`/`io.read_stdin` は `cap[Term]` を必要とする。不足時は `VS0604` でトラップし（変数名のみ表示）、`env.parse`、`io.eprint`/`eprintln`、`print`/stdout、`std/log` は `cap[Term]` を必要としない。
- `--profile <ファイル>` / `--profile=<ファイル>`（`v0.14.0`、`ST-1390`）: 実行後に**1 行**の JSON プロファイルを書き出す。キー順は固定で `schema_version`（= 1）、`engine`（`vm`/`interp`）、`steps`、`elapsed_us`、`exit_code`、`stdout_bytes`、`stderr_bytes`、`functions`（`{name, calls}` の配列。実際のユーザー関数呼び出しを数え、名前のバイト順に整列。モジュール/型の接頭辞と `$async` 接尾辞を除去し、closure/lambda は `<lambda>`）。`--interp`/`--stdin`/`-e`/`--tap`/`--time`/`--sandbox` と併用可能。`--dry`/`--dump-bytecode`/`--dump-deps` とは併用不可（終了コード 2）。フラグ重複・パス空・値欠落 ⇒ 終了コード 2。実行前のエラー（ロード/解析/型検査/codegen）ではファイルを書かない。書き込み失敗 ⇒ stderr + 終了コード 2。成功時はプログラムの stdout/stderr/終了コードを変えない。`ST-1398` 以降：worker（`--workers > 1`）と async エントリ（`async fn main`）の呼び出しを `functions` に加算する。デバッガ DAP/カバレッジ lcov は未対応。

## 2. 実行前の検査

```sh
vis check app.vis
vis check --syntax app.vis              # 字句解析/構文解析のみ（型検査を省略）
vis check --no-extern app.vis           # 外部プログラム呼び出しを無効化
vis check --json app.vis                # CI 向けの単一行 JSON オブジェクト
vis check --json --with-help app.vis    # 全59コードに cause/fix を付加
vis check --json --with-help --lang en app.vis  # cause/fix を英語で出力
vis check --lang en app.vis                     # 診断文を英語で出力
vis run --lang ja app.vis                       # 静的診断文を日本語で出力
vis check --fix app.vis                 # 機械可読な修正提案を適用
vis fix app.vis                         # `check --fix` の短縮別名
vis check --fix --dry-run app.vis       # 一覧のみ表示。提案が残る場合は終了コード 1
vis check --stdin < app.vis
vis check --format sarif app.vis           # SARIF 2.1.0 の単一行 JSON（--stdin も可）
vis check --format json app.vis            # --json と同等（スキーマ v2）
```

既定では `vis check` は TAP（`ok 1 - <ファイル>` / `not ok 1 - <ファイル>` + 診断）を出力する。`--format text|json|sarif` は出力形式を選択する：`text` は TAP 13、`json` は `--json` と同等（スキーマ v2）、`sarif` は CI/IDE 向けに **SARIF 2.1.0 を1行の JSON** で出力する（`runs[0].tool.driver.name = "vis"`、`shortDescription` 付きの `rules`、`ruleId`/`level`/`message`/`locations` と `suggestion` があれば `fixes` を持つ `results`）。ファイル入力と `--stdin`（仮想ファイル `-`）の双方に対応し、終了コードと `--lang` の扱いは TAP/`--json` と同じ。`--format=<値>` も可；不明な値または `--format` の重複、`--json` と `--format text|sarif` の併用、JSON 以外での `--with-help`、`--fix` と `--json`/`--format sarif` の併用は終了コード 2（stdout は空）。

`vis check --json`（スキーマ v2）の形式は次のとおりである。

```json
{"schema_version":2,"ok":false,"files":[{"file":"app.vis","diagnostics":[
  {"code":"VS0412","line":3,"col":11,"severity":"error","message":"…",
   "suggestion":{"title":"Thay `contains` bằng `has`","replacement":"has",
                 "line":3,"col":13,"end_line":3,"end_col":21}}
]}]}
```

`diagnostics[]` には任意で `suggestion`（機械可読な修正提案）が付与される。`title` は表示用、`replacement` は `[line:col, end_line:end_col)`（1-based、終端は LSP と同様に **exclusive**）の範囲へ置換する内容である。提案のない診断ではこのキーは**存在しない**（既存出力のバイト列は保持される）。

`--json --with-help` は `cause`/`fix`（原因/対処）を**全59コード**に対して付加する（`vis explain --long` と同一内容）。`--lang vi|en|ja|zh|ko` は、**診断文**（`MsgId` の構造テンプレート45種 + ST-1242 の Tier-1 カタログ631種。テンプレート未対応の非ベトナム語変種は当該コードの短文にフォールバックし詳細は失われるが、`vi` は元の文を保持する）および `cause`/`fix`（5言語すべてで59コードを網羅）の言語を選択する。優先順位は **`--lang` > `VIS_LANG` > `vis.toml` の `[diagnostics] lang` > `vi`** である。既定の `vi` は**バイト列同一**を保持し、`VSxxxx` コードは変化しない。`vis run` もスクリプト近傍の `[diagnostics] lang` を参照する。該当コードに長文説明がない場合、このキーは存在しない。フラグを指定しない場合、出力は従来どおりバイト列同一である。

```json
{"code":"VS0204","line":1,"col":9,"severity":"error","message":"…",
 "cause":"`const A = 1` thiếu kiểu; `const` không suy kiểu từ giá trị.",
 "fix":"Ghi kiểu tường minh: `const A: int = 1` (tương tự `str`, `bool`, `float`)."}
```

`vis check --fix` は、これらの提案を**プログラムを構成するすべてのファイル**（主ファイルおよび `use` されたモジュール）に適用する。各ファイルについてオフセット順に整列し、重複する提案を除外して書き戻した後、再検査して残存する TAP を出力する。型検査器の置換提案に加え、`--fix` は `VS0301` が未 `use` モジュールを報告した場合に `use std/<module>` を挿入する（ファイル先頭の `#`/`use` ブロックの後）。対象ファイルは **NFC/LF** 形式でなければならない（スパンは正規化済みテキスト上のバイト位置を指す。CRLF または非 NFC の場合は終了コード 2 で修正を行わない）。`--dry-run` は書き込みを行わず、提案が残る場合は終了コード 1 で終了する。`--fix` は `--json`/`--stdin`/`--format json|sarif` と併用できない。

`jq` でコードを抽出する例:

```sh
vis check --json app.vis | jq -r '.files[].diagnostics[].code' | sort -u
# 修正提案があれば表示する
vis check --json app.vis | jq -r '.files[].diagnostics[] | select(.suggestion)
  | "\(.suggestion.line):\(.suggestion.col) \(.suggestion.title) → \(.suggestion.replacement)"'
```

## 2a. 静的 lint: `vis lint`

```sh
vis lint app.vis                     # text: ファイル:行:列、レベル、ルールコード + メッセージ
vis lint --json src/                 # 単一の圧縮 JSON オブジェクト（schema_version 1）
vis lint --format sarif src/         # CI 向け SARIF 2.1.0
vis lint --allow L004 app.vis        # ルールを無効化（L00x コード/ルール名、または `all`）
vis lint --deny unused-var app.vis   # ルールを error に昇格
vis lint --fix app.vis               # 安全な修正を適用（L001 unused-var → _名前、L003 単一行 unused-import、L004 trailing-whitespace）
vis lint --lang en app.vis           # ルールメッセージを英語で出力
```

安定ルール: `L001 unused-var`（`let`/`var` で導入され未使用の束縛 — **`let`/`var` のみ**、`let` の分割代入を含む。関数/ラムダ引数、`for` のループ変数、`match`/`if let` のパターンは検査しない。`_` で始まる名前は無視）、`L002 unreachable-code`（`return`/`break`/`continue`/`panic` の後、または常に脱出する `if`/`match` の分岐の後の文）、`L003 unused-import`（未使用の `use`/`from ... use` 項目。`pub use`/`pub(pkg) use` は対象外）、`L004 trailing-whitespace`（行末の空白/タブ — `L001` は `_名前` への改名、`L004` は削除を提案し、`--fix` は両方を修正する）、`L005 must-use`（純粋な呼び出し/メソッドの戻り値を無視 — 型検査器の `VS0417` 診断をそのまま使う）。構文/型エラーのあるファイルは `VSxxxx` 診断（ルール `compile`、レベル `error`）として報告され、HIR ルールは実行されない。

形式: text は `ファイル:行:列: レベル[コード ルール名]: メッセージ`（既定は `warning`、`--deny` で `error`）；`--json`（= `--format json`）は `schema_version: 1`、`ok`、`files[].diagnostics[]`（`code`、`rule`、`severity`、`line`、`col`、`message`、存在すれば `fix`）を持つ単一の圧縮 JSON オブジェクト；`--format sarif` は1行の SARIF 2.1.0（`vis-lint`）。`--allow <ルール>`/`--deny <ルール>` は `L001`..`L005`、ルール名、`all` を受け付け（カンマ区切りも可）、繰り返した場合は後勝ち。`--fix` は安全な修正を適用して再 lint し、修正数を stderr に出力する（`--json`/`--format json|sarif` と併用不可）。

ディレクトリは `.vis`/`.vish` ファイルを再帰的に走査する（隠しディレクトリ、`vendor`、`target`、`node_modules` は除外し、シンボリックリンクはたどらない）。最初の入力パス近傍の `vis.toml` での最小設定:

```toml
[lint]
allow = ["L004"]
deny = ["unused-var"]
```

ルール優先順位: CLI のフラグが `[lint]` より優先；`--allow`/`--deny` の繰り返しは後勝ち。`--lang` はメッセージ言語を選択する（`--lang` > `VIS_LANG` > `[diagnostics] lang` > `vi`）；ルールメッセージはベトナム語/英語のみ（他の言語はベトナム語にフォールバック）、コンパイラ診断は5言語対応。終了コード: `0` クリーン、`1` 診断あり（警告またはエラー、ファイルの構文/型エラーを含む）、`2` CLI の誤用、不明なルール、ファイル/`vis.toml` が読めない、または `.vis`/`.vish` が1つもないディレクトリ。

## 2b. 変更時の自動再実行: `vis watch`

```sh
vis watch check app.vis              # ファイル変更時に vis check を再実行
vis watch test test/sem              # ディレクトリも監視し、vis test を再実行
vis watch run app.vis -- --ten Minh # -- 以降の引数はプログラムへ渡される
vis watch --poll 100 check app.vis   # 走査周期 100 ms（最小 50）
vis watch --once run app.vis         # CI: 1回だけ実行し、vis run の終了コードを返す
```

ウォッチャはメタデータを走査し（追加の依存関係は不要）、連続する変更をデバウンスしてから再実行する。ウォッチャ自身の通知は **stderr** へ出力され、stdout は子プログラムの出力である。`--once` はループせず、CI やテストに適する。停止は Ctrl-C による。`test` は**ディレクトリ**を受け付けるが、`check`/`run` は**ファイル**を必要とする（ディレクトリ指定は終了コード 2 で明示的にエラーとなる）。

## 2c. 単一ファイルへの束ね: `vis bundle`

複数ファイルから成るプログラムを、配布・コピー用の単一 `.visb` ファイルに束ねることができる。

```sh
vis bundle app.vis                      # → app.visb（既定は同名）
vis bundle                              # vis.toml を持つプロジェクト内: entry を用い <name>.visb を生成
vis bundle app.vis -o dist/app.visb     # 出力先を指定
vis bundle app.vis --force              # 既存バンドルを上書き
vis run dist/app.visb -- --ten Minh     # ソース版と同様に実行
vis bundle --verify dist/app.visb       # CI: sha256/形式を検証（実行しない）
vis bundle --list dist/app.visb         # 各ファイルを `<rel>\t<バイト数>` で列挙
vis bundle app.vis --lang en            # ロード/型検査の診断言語を指定
```

バンドルにはモジュールグラフ全体の**ソース**が格納される（`use pkg/...` を含む場合は `vis.toml` + `vis.lock` + `vendor/<name>@<ver>/…` も同梱される。ヘッダ `VISB` v1、`PHIEN_BAN=1`、`kind=1` の bundle v2）。展開時にはブロック全体の `sha256` が検証される。プログラムにエラーが残る場合、`-o` が入力ファイルと同一の場合、またはパスが安全でない場合（絶対パス、`..`、重複名、Windows デバイス名など）は束ね処理を**拒否**する。`.visb` の実行は `vis run` の各フラグ（`--interp`、`--workers`、`--dry`、`--tap`、`--max-budget` など）、`--` 以降の引数、作業ディレクトリ、stdio をそのまま保持する。診断は一時パスではなく `<バンドル>!<rel>` を表示する。拡張子 `.visb` は `VISB` v1 コンテナであり、現時点では `kind = 1`（ソース）を用い、`kind = 2` は将来のバイトコード用に予約されている。束ね時の診断は `--lang vi|en|ja|zh|ko` > `VIS_LANG` > `vis.toml` の `[diagnostics] lang` > `vi` の順で言語が決定される。

## 3. テストの実行

```sh
vis test                         # 最も近い test/sem
vis test test/std                # 特定ディレクトリ
vis test --filter cong           # 名前に "cong" を含むケースのみ
vis test --fail-fast             # 最初の失敗で停止
vis test --list                  # 一覧表示のみ（実行しない）
vis test --json                  # CI 向け TAP/JSON
vis test --repeat 3 --shuffle --seed 7
vis test --shard 1/4             # 4台のマシンへ均等分割
vis test --jobs 4                # 並列実行
vis test --slowest 5             # 最も遅い5ケースを stderr へ出力
vis test --json-out kq.json      # JSON 診断をファイルへ書き出す（stdout は TAP のまま）
vis test --timeout 2000          # 各ケース 2000 ms 以内
vis test --reporter junit        # stdout は JUnit XML（testsuite 1つ）
vis test --junit                 # --reporter junit の別名
vis test --junit-out kq.xml      # JUnit XML をファイルへ書き出す（stdout は reporter/TAP のまま）
vis test --update-snapshots      # .snap を更新/作成（別名 --snapshot-update。--list/--jobs > 1 は不可）
```

- `vis test` は `--` やプログラム引数を受け付けない。これはテスト実行であり、`main` の実行ではない。
- フィクスチャは `<名前>.vis` + `.out` の組で stdout バイト列を比較する（`.out` 先頭の SPDX 行は除外）。`<名前>.snap` があれば stdout を生バイト列で完全一致比較し（SPDX を除外せず末尾改行も含む）、`.snap` が `.out` より優先される。`.err`/`.trap`/`.out_prefix` は従来の動作のままで `.snap` を使わない。`.err` は正しいコードでの失敗を要求する（`VS05xx` ⇒ 終了コード 101、それ以外は 2）。
- `--update-snapshots`（別名 `--snapshot-update`）：既存 `.snap` は終了コードが一致したときのみ生 stdout で上書きし、`.out/.snap/.err/.trap/.out_prefix` を持たないフィクスチャには新規 `.snap` を作成する。シンボリックリンク/テストルート外は拒否し、原子的に書き込み、`# snapshots: đã ghi N tệp .snap` を stderr に出す。`--list` と `--jobs > 1` では使用不可（終了コード 2）。**制限：** stdout は UTF-8 lossy で読み取るため不正な UTF-8 バイトは置換され得る。バイナリ出力のロックに `.snap` を使わないこと。
- **フィクスチャフック（`ST-1402`）**：`test fn` を含むファイルでは、通常のトップレベル関数 `fn before_each()`/`fn after_each()`（非 `async`・引数 0）が各テストの前後に `before_each` → テスト → `after_each` の順で実行される。フック失敗はケース失敗。`--filter`/`--list` はフックを実行しない。`test fn` のないフィクスチャには適用されない。`after_each` は `defer` として生成されるためテスト本体の trap/`panic` でも実行される。`before_each` 内の trap では引き続き `after_each` をスキップする。
- `--timeout <ms>` は `test fn` とフィクスチャの双方に適用される。
- `--filter <キーワード>` は `test fn` 名または表示パスで絞り込み（大文字小文字不問、空白区切りの複数語は AND：各語が名前またはパスのいずれかに一致）。
- `--interp` は HIR インタプリタを選択する（VM が既定。`--vm` は廃止済み）。`--strict-caps`/`--no-strict-caps` は `vis run` と同様である。
- `--json-out <ファイル>` は **JSON** を書き出す（TAP ではない）。`--json` を併用すると stdout も JSON になる。
- `--reporter tap|json|junit` は stdout の形式を選ぶ（既定 `tap`）。`--reporter junit`（または別名 `--junit`）は **JUnit XML** を出力し、`<testsuite name="viscript" tests="N" failures="F" errors="0" skipped="0" time="…">` の下に各ケースを `<testcase name="…" time="…">`（秒、小数3桁）として並べ、失敗ケースには `<failure message="…">…</failure>` を付ける。終了コードは通常どおり 0/1/2。`--junit-out <ファイル>`/`--junit-out=<ファイル>` は同じ XML を stdout の reporter とは独立にファイルへ書き出す（既定の stdout は TAP のまま；`--reporter` や `--json-out` と併用可）。`--reporter` の重複/不明値、`--junit` と `--json`、`--reporter junit` と `--json`、空/重複の `--junit-out`、`--junit`/`--junit-out` と `--list` の併用は使用法エラー（終了コード 2）。

## 3b. 性能計測: `vis bench`

```sh
vis bench                              # プロジェクト/カレントディレクトリ内の全 bench fn
vis bench bench/so_sanh.vis            # 特定のファイル/ディレクトリ
vis bench --filter map_build --json    # bench 名/パスで絞り込み、機械可読出力
vis bench --warmup 2 --iters 1000 --samples 7
vis bench --json-out base.json && vis bench --compare base.json  # median_ns を比較（差分は stderr）
vis bench --compare base.json --threshold 10%  # CI ゲート：10% 超の悪化やベースライン欠落で exit 1
```

各 `bench fn` は、元のソースファイルに対して子プロセス `vis run --no-cache` として実行される（`use ./`、`../`、`vis.lock`、同一パッケージ内の `pub(pkg)`、`[dev-dependencies]` を保持）。計測は `W` 回のウォームアップ後、`N` 回のループを `time.monotonic_ns()` で囲んで行う。フラグ: `--interp`、`--strict-caps`/`--no-strict-caps`、`--cap <spec>`、`--filter <キーワード>`（大文字小文字不問、空白区切りの複数語は bench 名/ファイルパスに対して AND）、`--list`、`--json`、`--json-out <path>`、`--compare <baseline.json>`（median_ns の差分を stderr に表示、stdout/exit は不変）、`--threshold <pct>`（`--compare` 必須、`10`/`10%` 形式。median_ns がしきい値を超えて悪化・ベースライン欠落・bench 失敗時は総括を stderr に出して exit 1、stdout は不変）、`--warmup <N>`（既定 2）、`--iters <N>`（省略時はサンプルあたり約 50 ms となるよう自動調整）、`--samples <N>`（既定 5、1..=10000）。stdout の表形式は `bench <名前> (<ファイル>): iters=<n> samples=<s> min=… median=… p95=… max=… mean=…` である。終了コードは `0` が成功、`1` が bench のトラップ/エラー、`2` が使用法エラーまたはパス未検出である。

## 4. コード整形

```sh
vis fmt app.vis                  # 整形結果を出力
vis fmt --write app.vis          # 上書き
vis fmt --check app.vis          # CI: 0 は整形済み、1 は修正要、2 は構文エラー
vis fmt --check --stat src/      # ファイル数の要約
vis fmt --check --diff app.vis   # 差分を表示（--diff は --check と併用のみ）
vis fmt --check --json src/      # 機械可読: {ok, files:[…]}
vis fmt --check --list src/      # 修正が必要なファイルのみ列挙
vis fmt --indent-report src/     # ファイルごとのインデント報告
vis fmt --stdin --mode command < app.vish
vis fmt --check --normalize-use src/    # use/from/pub use の正規化・統合（オプトイン）
vis fmt --line-width 80 --write src/    # カンマ/パイプで長い行を折り返し（オプトイン・冪等）
vis fmt --lang en app.vis               # 構文エラー文を英語にする
```

既定の整形規則: NFC 正規化、CRLF→LF、タブ→4スペース、行末空白の除去、末尾改行はちょうど1つ。`--lang vi|en|ja|zh|ko`（または `VIS_LANG`、`vis.toml` の `[diagnostics] lang`）は、`fmt` エラー内の構文診断文を `MsgId`/カタログのテンプレート（引数付き）で翻訳する（テキスト、`--json`、`--stdin` のすべて、ST-1294）。カタログテンプレートがない字句解析の診断は、選択言語のコード短文を使う。優先順位は `--lang` > `VIS_LANG` > `vis.toml` > `vi` であり、既定の `vi` はバイト列同一を保持する。`--normalize-space`（オプトイン）は式内の空白も追加で正規化する。未指定の場合は保持される。`--normalize-use`（オプトイン）は `use`/`from`/`pub use`/`pub from`/`pub(pkg) use`/`pub(pkg) from` の並べ替え・重複除去・統合を行う（可視性の境界を保持し、内部にコメントを持つノードは保持し、コメント/空行をまたいで統合しない）。`pub ( pkg )` は既定で `pub(pkg)` に正規化される。`pub(test)` は `v0.7.0` で廃止済みであり（パーサは `VS0201` を報告する）。`--line-width <N>`（オプトイン、`ST-1405`、`N` は `20..=1000`）は括弧内のカンマまたは `|>`/`.`/`?.` の前で長い行を折り返し、ブロック＋括弧の深さに応じて字下げする（トークン/コメントを分割せず、ロスレスかつ冪等）。スクリプト限定で `.vish` は変更されず、`--stdin --mode command` との併用は終了コード 2。

## 5. `##` 注釈からの API 文書生成

```sh
vis doc src/                    # ディレクトリ全体の Markdown
vis doc src/ --format json      # 機械可読
vis doc src/ --format html      # 自己完結 HTML ページ（ブラウザで閲覧）
vis doc src/ --format html --out site/   # 静的ページ一式を書き出し: index.html + 各ファイル
vis doc --std                   # 502 個の std/<module> 関数を参照（モジュール別）
vis doc --std --module http     # 単一モジュール（http, str, time, …）
vis doc --std --methods         # 99 個の組み込みメソッドを一覧（レシーバー別）
vis doc --std --methods --module list # 単一レシーバーグループのみ（list, map, str, Error, *…）
vis doc --std --search path.join  # 名前またはシグネチャで絞り込み（大文字小文字不問）
vis doc --std --lang en         # md/html の見出しを5言語で出力（vi|en|ja|zh|ko）
vis doc --std --format html --out api/   # ソース不要の静的 HTML API リファレンス
vis doc src/ --public-only      # 公開項目のみ
vis doc src/ --lang en          # 構文解析診断の言語を指定
```

`##` 注釈はファイルレベル項目に付随する。`vis doc` は単一ファイルおよびディレクトリの再帰走査をサポートする。`--format html` は HTML をエスケープし（`&lt;`、`&amp;` など）、目次アンカーと内部 `use ./` リンクを備え、CSS はインラインで自己完結する（**JS/外部アセットなし**）。`--public-only` は3形式すべてに適用される。`md`/`json` 出力は従来どおりバイト列同一である。`--out <ディレクトリ>`（`html` のみ）は `index.html` と各ファイルごとのページ（`<slug>.html`）を書き出し、相対リンクを用い、再実行時に上書きする。単一ファイルの場合は `index.html` を書き出す。`<path>` 付きの `--search <キーワード>` はソース項目を絞り込み（大文字小文字不問、空白区切りの複数語はパス・シグネチャ・`##` 注釈に対して AND）、ディレクトリでは一致項目のないファイルを除く。`--std --methods`（`--std` とのみ使用可）は `builtin_method::METHODS` + `SHOW_UNIVERSAL` から 99 個の組み込みメソッドを出力する（md/json/html、JSON は `groups`/`group_count`、`--search` の AND も有効）。`--module <receiver>` は単一レシーバーグループに絞り込む（大文字小文字不問、`*` は汎用 `show` グループ、未知のレシーバーは終了コード 2）。`--std` は **単一の `FUNCS` テーブル**から参照ページを生成し（名前 + シグネチャ、35モジュールに分類。呼び出しは `use std/<module>` + `<module>.<fn>`）、`<path>` を必要としない。`--module <名前>` は単一モジュールに絞り込む（未知の名前は終了コード 2）。`--search <キーワード>` は完全名またはシグネチャでさらに絞り込み（大文字小文字不問、空白区切りの複数語は AND）、`--module` と併用可能。一致なしは `0` 関数 / `0` モジュール（md/json/html として有効）、`--std` も `<path>` もない場合、または空キーワードは終了コード 2。`md`/`json`/`html` および `--out` の挙動は同様であり、`--out` は `index.html` を書き出す。`--std` の `md`/`html` 見出し・ラベルは `--lang` > `VIS_LANG` > `vi` に従う（5言語対応）。JSON は言語中立で5言語とも同一である。`vis doc` の構文解析診断は `--lang` > `VIS_LANG` > `vis.toml` の `[diagnostics] lang` > `vi` に従って翻訳される。ソース文書の枠組みおよび HTML UI 文言（例: `Mục lục`）はベトナム語のまま維持される。

## 6. REPL

```sh
vis repl                    # テキストインタフェース
vis repl --lang en          # VSxxxx 診断を英語へ翻訳
vis repl --format viterm    # Viterm インタフェース
:type 1 + 2
:doc str.split             # シグネチャを表示: str.split(str, str) -> list[str]
:doc map.entries           # メソッドも可: map.entries(map[K, V]) -> list[tuple[K, V]]
:doc list.                 # レシーバー `list` の全メンバーを一覧（std/メソッド/セッション）
:doc Diem.x                # セッション内のレコードフィールド / enum バリアント（例: :doc Mau.Do）
:env                       # セッションの名前と静的型を列挙
:load vd.vis               # ファイル全体を原子的なブロックとして投入
:help        # 別名 :h
:reset
:quit        # 別名 :q
```

隠し別名: `:q`/`:h`/`:d`/`:t`（それぞれ `:quit`/`:help`/`:doc`/`:type` に対応）。各行は `=> <値> : <型>` を出力する。複数行ブロックは空行で確定される。`:load <ファイル>` でファイルが存在しない場合は stderr に報告するのみでセッション状態は保持される（終了時の終了コードは 0）。`--format viterm` は `hello`/`text`/`diag`/`bye` フレームを stdout に出力する。`vis repl:` のエラーは引き続きプレーンテキストで stderr に出力される。`--lang vi|en|ja|zh|ko`（または `VIS_LANG`、`vis.toml` の `[diagnostics] lang`）は、`MsgId` を持つ `VSxxxx` 診断文を翻訳する（テキストおよび `diag` フレームの双方）。優先順位は `--lang` > `VIS_LANG` > `vis.toml` > `vi` である。セッションコマンド（`:help` など）および usage はベトナム語のままである。 TTY ではコマンド履歴を `$VIS_HOME/repl-history`（既定 `$HOME/.vis/repl-history`、新規ファイルは `0600`）へ追記し次回セッションで読み込みます（`ST-1412`）。`--history <ファイル>` で別ファイルを指定、`--no-history` で無効化、パイプ/非 TTY では履歴を書きません。

REPL は、ロード・型検査・実行がすべて成功した場合にのみ状態をコミットする。エラーが発生しても既存の変数は失われない。ファイルレベルの状態はターンをまたいで保持され、`if`/`for`/式/関数呼び出し内の変更も含まれる。`let`/`var` の初期化子は再実行されない。`:load <ファイル>` はファイル全体を同一セッション内の1つの原子的なブロックとして読み込み（型/実行時エラーがあっても既存の束縛は失われず、失敗したターンの変更はコミットされない）。`fn main` は通常の関数にすぎず、毎回自動実行されない（必要なら `main()` を手動で呼ぶ）。トップレベル `await` は REPL でも動作し、前のターンで作成したタスクも await できる（ST-1372）。`:doc <名前>` はセッション内の宣言（関数、レコード、列挙、alias/newtype、定数、trait、`Type.method` の impl/trait メソッド、`Type.field` フィールド、`Enum.Variant` バリアント、`--名前`/`...rest: T` を保持する `extern cmd` 宣言）を先に照会し、続いて std/メソッド/現時点の builtin（`panic` のみ）のシグネチャをセッションを離れずに表示する。`:doc std.<module>` / `:doc std.<module>.<fn>` は `:doc <module>[.]` / `:doc <module>.<fn>` の別名です（例: `:doc std.str` は `str.*` を一覧、`:doc std.str.split` はシグネチャを表示）。`:doc <レシーバー>.`（例 `:doc list.`、`:doc Diem.`）は一致する全メンバー（7 つの時間型では `:doc Instant.`/`:doc PlainDate.`/`:doc timezone.` などで対応する `std/time` シグネチャ付きの method sugar も一覧 — `ST-1406`、`:doc Instant.epoch_ms`/`:doc PlainDate.add_days` も別名を解決 — `ST-1413`）（`std/<receiver>.*` 関数、コア `METHODS`（汎用 `show` の `*.` を含む）、レコードフィールド、enum バリアント（フィールド無し/有り）、セッションの impl/trait メソッド）を一覧し、`:doc std.` は全 34 標準モジュールを `std.<module>  std/<module> (N hàm)` 形式で表示しますをラベル単位で重複排除しバイト順に一覧表示する。未知のレシーバーは従来どおりエラー。**Tab**（TTY）により、`:` コマンド（`:type`、`:doc`、`:env`、`:load`、`:reset`、`:help`、`:quit`）、`:load` のパス、`:doc` の引数（std/builtin/method 名とセッション内の宣言/メソッド/フィールド/バリアント。`str.upp`/`Diem.to`/`Diem.x`/`Mau.Do` のようなドット後も含む）、型コンテキストおよびセッション名から導かれるレコード/列挙/変数フィールドを補完できる。候補が複数ある場合は短い一覧を stderr に表示し（stdout と混在しない）、インデント位置での Tab は引き続き4つの空白を挿入する。`ST-1399` 以降、`use`/`from … use` 文は他の宣言と同様にセッションのプレフィックスへ保持され、次のターンでもモジュールを利用できる。構文・型・実行時の診断はテキスト出力と `viterm` の `diag` フレームの双方で実際の `file:line:column` 位置（仮想ファイル `-`）を持つ。`:doc <module>`（例 `:doc time`）は `std.` なしでも標準モジュールのメンバーを一覧表示する。

> **状態持続に関する注記:** 次の入力ではセッションの**ファイルレベル環境**が復元される。そのため、関数やループ内部での変更（`inc()`、`for …: c = c + 1`、`xs.push(v)` など）は次の入力後も保持される。`let`/`var` の初期化子は再実行されないため、副作用が重複することはない。`:reset` はプレフィックスとセッション環境の双方を消去する。

## 7. パッケージと依存関係

```sh
vis add mypkg@^1.0.0
vis add github:user/repo@v0.2.0
vis add mylib --path ../mylib
vis remove mypkg
vis sync [--locked|--frozen|--offline] [--dry-run] [--verify-store]
vis update [mypkg] [--dry-run]
vis pkg vendor
vis pkg list --json
vis pkg tree --json
vis pkg outdated
vis pkg verify
vis pkg pack -o mypkg.tar.gz
vis pkg pack --dry-run         # ハッシュ計算と表示のみ。ファイルは書き出さない
vis pkg publish --registry ./registry
vis pkg keygen -o keys
vis pkg gc --dry-run --root .
```

- `vis.toml` が唯一の真実の源である（`visup` 用の `[toolchain].vis` を含む）。`vis.lock` v4（TOML）は MVS による複数メジャー固定と `archive_sha256`/`tree_sha256` を保持する。グローバルストアは `$VIS_HOME/store/pkg/` である。
- `vis add`/`remove`/`update` は `vis.toml` + `vis.lock` を原子的に更新する。`--registry <dir|url>` と `--registry-key` で取得元を選択する。`vis sync --locked/--frozen` はロックを厳密に検証する。`add`/`remove`/`update` は `--dry-run` をサポートする（メモリ上で解決し計画を出力するが、`vis.toml`/`vis.lock`/store には書き込まない。ただし `sync`/`lock` と同様にネットワーク読み取りや `$VIS_HOME/cache/` へのキャッシュ書き込みが発生しうる）。`--verify-store` は `vis sync`（同期後に全パッケージを深く検証し、store 改変時は `VS0707`）または `vis pkg verify` でのみ使用する。`sync --dry-run --verify-store` は明示的に拒否される。
- パッケージ関連エラーはすべて `vis pkg: …`/`vis add: …` を出力して終了コード 2 で終了する（ロード時の `VS07xx` を除く）。
- HTTPS レジストリには Ed25519 鍵（`--registry-key`、`VIS_PKG_KEYS`、`VIS_REGISTRY_KEY`、または `[trust].keys`）が必要である。`--allow-unsigned-local` はローカルディレクトリ/ループバックのレジストリに限り署名不要を許容する。

## 8. WASI プラグイン

```sh
vis plugin check plugin.wasm --cap-dir ./data=rw
vis plugin run plugin.wasm add int:2 int:3 --cap-dir ./data=ro
```

- ABI **v1/v2/v3** をサポートする（`VIS_PLUGIN_ABI_V3 = 3`、V1/V2 と後方互換）: プラグインは `vis_plugin_abi_v1`/`v2`/`v3` のいずれか 1 つの marker を export し、`abi` モードで対応する handshake `VIS_PLUGIN_ABI_V1=1`/`V2=2`/`V3=3` を返し、manifest で `abi=1|2|3` を宣言する。3 層すべてが一致しなければならず、不一致・marker の欠落/重複・未知の ABI は `VS0501` となる。
- `vis plugin check` は `plugin:`、`abi: <1|2|3>`、`runtime:`、関数一覧、`cap yêu cầu:` を出力し、v3 manifest では `timeout_ms:`、`memory_max:`、`fuel:` が宣言されていればそれらも出力する。
- Manifest ABI v3 の追加キー（`abi=3` のみ有効。v1/v2 manifest で v3 キーを使うと `VS0501`）: `timeout_ms` は `1..=120000`（既定 20000、runner が各 `call` の期限を実際に強制し、期限超過で子プロセスを kill して `VS0501`）、`memory_max` は `1..=4294967296` バイト（wasm section 5 の memory 最小/最大ページを静的に検査し、さらに実行時に動的強制: wasmtime `-W max-memory-size`、Python `Store.set_limits`、Node `--wasm-max-mem-pages`）、`fuel` は `1..=1000000000000`（wasmtime CLI/Python wasmtime では動的に強制し、Node など強制できないランタイムは制限を無視せず **fail-closed** `VS0501` — `ST-1401`）。未知/重複/範囲外のキーや `ok`/`module=`/`abi=` の欠落は `VS0501`。
- Manifest の `cap=<Kind>;ro|rw`（または `read`/`write`）は `Kind` ∈ `Dir|File|Net|Proc|Env|Term` のみ受け付け、未知/重複の種類や未知の権限は `VS0501`。**制限/非目標:** bytes streaming は未実装、WASI sandbox は引き続き `cap[Dir]` のみを付与し net/proc/env/term/sqlite は渡さない。
- 値の表記: `int:5`、`str:abc`、`bool:true`、`float:1.5`、`bytes:<hex>`、`unit`。接頭辞がない場合は `str` とみなされる。
- `--cap-dir` は `cap[Dir]` を `/cap0`、`/cap1`… に付与する。既定は `ro` である。
- `--strict-caps`/`--sandbox` はファイルを読む前に動的プラグインを強制的に無効化する（`VS0604`）。
- `--lang vi|en|ja|zh|ko`（または `VIS_LANG`/wasm 近傍の `[diagnostics] lang`）は、対応する `VSxxxx` コードの短文カタログを用いてプラグインのロード/呼び出しエラー文を翻訳する。

## 9. キャッシュ、診断、バージョン、雛形生成

```sh
vis cache --path
vis cache --clear
vis doctor            # vis/os/arch/sqlite/features
vis doctor --json
vis version --json
vis new ung-dung --template bin   # bin|lib|cli|http|etl
vis init [--lib|--bin]            # カレントディレクトリに vis.toml + .gitignore を初期化
vis lsp --stdio                   # エディタ向け Language Server
vis completion bash               # シェル補完（bash|zsh|fish|powershell）
```

`vis doctor` は環境変数/ファイル/ネットワークを読み取らず、CI 向けに決定的な出力を行う。

`vis new --template` は、直ちに実行可能な5種類の雛形を提供する（いずれも `vis check`/`vis test` が通り、`vis.toml`、`.gitignore`、`README.md`、`tests/smoke.vis` を含む）。`bin`（`src/main.vis` の hello）、`lib`（`src/lib.vis` のファサード `pub use ./greet` + `src/greet.vis`）、`cli`（`std/args` + `proc.exit` による実終了コード）、`http`（`http.serve_once` + `http.resp`。ポートは argv から取得: `vis run -- 8080` の後に `curl -i http://127.0.0.1:8080/health`）、`etl`（stdin を読み取り合計/平均を算出）である。`vis init [--lib|--bin]` はカレントディレクトリに `vis.toml` + `.gitignore` を初期化する（既存ソースは上書きしない）。

`vis lsp --stdio` は stdio 上で JSON-RPC 2.0 Language Server を実行する（`Content-Length` フレーム、`initialize`/`shutdown`/`exit` のライフサイクル、文書/ワークスペースのメソッド、ローカルモジュールの `textDocument/documentLink`、`publishDiagnostics`）。補完/クイックフィックスは `additionalTextEdits` で `use std/<module>` を自動挿入する（重複なし、共通ヘルパー `goi_y` — `ST-1374`）。詳細な仕様は [`lsp-jsonrpc.md`](../vi/lsp-jsonrpc.md)（ベトナム語正本）を参照。

## 10. エラーコードと解説

```sh
vis explain VS0412
vis explain --long VS0301         # 原因 + 対処を追加（頻出コード）
vis explain --search chia         # キーワードでコードを検索（5言語横断）
vis explain VS0412 --lang en
vis explain VS0412 --lang all     # vi + en + ja + zh + ko を同時表示
vis explain --list --json
```

- 59コードは vi/en/ja/zh/ko の文を持つ。`--lang vi|en|ja|zh|ko` は `explain` **および** `check`/`run` の診断に適用される。`--lang all` は `vis explain` 専用である。
- `VIS_LANG=vi|en|ja|zh|ko` は `vis explain`、`check`/`run` の診断文、および `vis check --json --with-help` の `cause`/`fix` の**既定言語**を設定する。`--lang` が環境変数より優先し、不正な値は無視される。環境変数/フラグがない場合は、カレントディレクトリまたは先頭ファイル近傍の `vis.toml` にある `[diagnostics] lang` が用いられる。`MsgId` の構造テンプレート45種 + ST-1242 の Tier-1 カタログ631種を持つ診断では `check`/`run`/`repl`/`bundle`/`doc` の `message` が翻訳される（`vis fmt` は ST-1294 で `FmtError` に `msg_id`/`args` を引き継ぎ、カタログ5言語で詳細文を翻訳する。カタログテンプレートがない字句解析の診断は選択言語のコード短文を使う；提案タイトル `suggestion.title`/`--fix --dry-run` も `--lang` に従う (ST-1254)）。テンプレート未対応または引数欠落の非ベトナム語変種はコードカタログの短文にフォールバックし（詳細は失われる）、`vi` は元の文を保持する。
- 単一コードに対する `--lang all` は5行を出力する。`--list` と併用すると `# vi`/`# en`/`# ja`/`# zh`/`# ko` の5ブロックに分割される。`--json` は `all` をサポートしない（1行の機械可読契約を維持するため）。
- `--long`（単一コード、`--list` と併用不可）は `--lang` に従って**原因**/**対処**を追記する。`--json` では `cause`/`fix` が追加される。現時点でカタログ内の**全59コード**が長文説明を持つ（件数は `vis explain --list` で動的に確認できる）。カタログ外のコードは使用法エラー（終了コード 2）である。これは**コードカタログ**であり、プログラム本体の診断を置き換えるものではない。
- `--search <キーワード>` は、コード、短い説明、または `--long` の原因/修正文に対して5言語で59コードを（大文字小文字を区別せず、空白区切りの複数語は AND で）絞り込む。一致がない場合は何も出力せず終了コード **0**（`--json` の場合は `{"codes":[]}` を返す）。`--lang all` と併用すると5ブロックに分割される。コード/`--list`/`--long` との併用は不可（終了コード 2）。
- プログラム診断（`vis check`/`vis run`/`vis repl`/`vis bundle`/`vis doc`）は `MsgId` 構造テンプレート45種 + Tier-1 カタログ631種について `--lang`/`VIS_LANG`/`[diagnostics] lang` を参照済みであり、未対応または引数欠落時は非ベトナム語ではコード短文へフォールバックする（`vi` は元の文を保持）。`vis fmt` も `FmtError` の `msg_id`/`args` 経由でカタログ5言語の詳細文を使う（ST-1294；字句解析の診断はカタログテンプレートがないためコード短文）。適用範囲の詳細は [`chan-doan-da-ngu.md`](../vi/chan-doan-da-ngu.md) を参照されたい。

## 11. 最小 CI 例

```sh
set -eu
vis fmt --check src/
vis check --json app.vis > check.json || { cat check.json; exit 1; }
vis test --json --fail-fast --jobs 4
```

上記は `sh`（Linux/macOS/Git Bash）向けの例である。PowerShell では `$ErrorActionPreference = "Stop"` を設定したうえで、同等の3つの `vis` コマンドを実行する。

GitHub Actions では `install.sh`/`install.ps1`（[`getting-started.md`](guide/getting-started.md) 参照）でインストールした後、上記と同じ3コマンドを実行すればよい。CI マシンに `cargo` は不要である。

## 12. クイックリファレンス

- 完全な CLI 仕様: [`SPEC.md`](../SPEC.md) §9（単一ファイル束ね: §9.2b）。
- 複数ファイルの `.visb` への束ね: [`xu-ly-du-an.md`](../vi/xu-ly-du-an.md) §8。
- インストール/visup: [`VISUP.md`](../VISUP.md)。
- 終了コード/ABI 契約: [`COMPATIBILITY.md`](../COMPATIBILITY.md)。
