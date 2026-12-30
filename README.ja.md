<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <a href="README.md">Tiếng Việt</a> · 🇬🇧 <a href="README.en.md">English</a> · 🇯🇵 <strong>日本語</strong> · 🇨🇳 <a href="README.zh.md">简体中文</a> · 🇰🇷 <a href="README.ko.md">한국어</a>
</p>

# ViScript

**現代的で安全、すぐに使い始められるプログラミング言語です。Pythonのように簡潔な構文、Rustのように厳格な静的型検査を備え、ベトナム語での名前付けとエラー診断にも対応します。**

バージョン：**`0.91.0`**（現在の公開リリース、2026-12-30） · 前版 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.90.0" target="_blank" rel="noopener noreferrer"><code>v0.90.0</code></a> · ポインタなし、`unsafe`なし、クラス継承なし · `vis run` の 1 コマンドで実行できます。

Web上ですぐに試す（プレイグラウンド、REPL、ミニゲーム、23課の学習コース）：<a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · 最新リリースは <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a> から取得できます。

---

## 1. インストール

最も簡便な方法は、バージョン管理ツール **`visup`** を導入することです。`visup` は公式リリースを自動的に取得し、SHA-256 による必須検証を行ったうえで `vis` コマンドを配置します（Rust の導入や手動ビルドは不要です）。

### Linux および macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

インストーラは `visup` を導入し、stable チャンネルの最新ツールチェーンを取得して既定値に設定します。
新しい `PATH` を有効にするため、ターミナルを再起動してください（インストーラは `$SHELL` に応じてプロファイルを自動選択します。zsh では `~/.zshrc`、bash では `~/.bashrc`/`~/.profile` を用い、読み込みコマンドも表示します）。または、現在のターミナルで次を実行してください。

```sh
export PATH="$HOME/.vis/bin:$PATH"
```

同じ 1 行を再実行すれば、いつでも `visup` とツールチェーンの両方を更新できます（`visup self update` + `visup update stable`）。

### Windows（PowerShell）

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*（`install.ps1` の実行後は、新しい `PATH` を反映するため PowerShell を再起動するか、`$env:USERPROFILE\.vis\bin` を `PATH` に追加してください。更新する場合は上記 2 行を再実行してください。）*

> **ViScript を初めて利用される場合**は、[クイックスタート](docs/ja/guide/getting-started.md) を参照してください。インストールから最初のプログラム実行までを 5 分で案内し、終了コード表および把握しておくべき実際の制限も記載しています。

### インストール後の確認

```sh
vis --version     # vis 0.91.0
visup --version   # visup 0.91.0 (+net-sig) (+embedded-key 6b8cd006…)
```

### VS Code 拡張機能（任意）

<a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub リリース <code>v0.91.0</code></a> から `viscript-0.91.0.vsix` を取得してインストールすると、構文ハイライト、`.` 入力後を含む自動補完、定義ジャンプ、`vis lsp` による即時エラー報告を利用できます。

```sh
code --install-extension viscript-0.91.0.vsix
```

> **オフラインで導入する場合、またはバイナリを直接取得する場合：** <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub リリース <code>v0.91.0</code></a> の配布物、[`docs/VISUP.md`](docs/VISUP.md)、または[ソースからのコンパイル](#ソースからのコンパイル)を参照してください。macOS 向けバイナリは Apple による正式なコード署名済みではありません。ブラウザ経由で取得した際に Gatekeeper によりブロックされた場合は、`xattr -d com.apple.quarantine <vis へのパス>` で隔離属性を解除してください。

---
## 2. 60秒で使い始める

### 方法1 ― `.vis` ファイルをすぐに実行する

`hello.vis` を作成します。

```python title="ViScript"
let name = "ViScript"
print("こんにちは、{name}！")
```

実行します。

```sh
vis run hello.vis
```

```text
こんにちは、ViScript！
```

### 方法2 ― REPL で直接試す

```sh
vis repl
```

式を入力すると直ちに評価されます。型を確認するには `:type <式>`、利用可能なコマンドを確認するには `:help`、終了するには `:quit` を用います。

**インストール不要でブラウザ上でも試せます。** `bin/vis-web-build --apply` でプレイグラウンドをビルドし、ブラウザで `web/dist/` を開いてください（プレイグラウンドはタブ内で WASM を実行し、[`web/server/static/examples.json`](web/server/static/examples.json) に収録された教材を利用できます）。

### 方法3 ― 完全なプロジェクトを作成する

```sh
vis new my-app
cd my-app
vis run               # プログラムを実行（vis.toml の entry `src/main.vis`）
vis check             # 実行せずに構文と型を検査
vis test              # テストスイートを実行（tests/smoke.vis）
vis bench             # bench fn を計測
vis fmt --write .     # ソースコードの書式を正規化
```

---

## 3. 日常的な利用ガイド

### コマンドライン引数を渡す

プログラムへの引数は `--` の後に記述し、`main(args: list[str])` で受け取ります。

```python title="ViScript"
fn main(args: list[str]):
    let name = args.get(0) ?? "あなた"
    print("こんにちは、{name}！")
```

```sh
vis run hello.vis -- あおい
vis hello.vis -- あおい            # 自動ルーティング: `vis run hello.vis -- あおい` と同等
```

### コード断片を素早く実行する

`vis run -e '<コード>'` は、ファイルを作成せず、バイトコードキャッシュも用いずに、インラインのソースコードを実行します。

```sh
vis run -e 'print("こんにちは、ViScript！")'
vis run --interp -e 'print(1 + 2)'   # HIR インタプリタエンジン（参照・デバッグ用）
```

スクリプトファイル先頭の `#!...` 行は `#` コメントと同様に無視されるため、shebang を利用できます。

```python title="ViScript"
#!/usr/bin/env vis
fn main():
    print("直接実行します")
```

```sh
chmod +x hello.vis
./hello.vis
```

### バイトコードVM（既定）と `--interp`

既定では `vis run` / `vis test` / `vis bench` は**バイトコードVM**上で実行されます（インタプリタより 4〜19 倍高速で、次回実行のためにバイトコードキャッシュを自動保存します）。HIR インタプリタ（参照・デバッグ用エンジン）で実行する場合は `--interp` を指定してください。旧来の `--vm` フラグは削除済みであり、未知のフラグとして拒否されます（終了コード 2）。

```sh
vis run hello.vis
vis run --interp hello.vis   # 参照エンジン（より低速）
```

### `cap[...]` 権限による安全なファイル読み書き

`v0.1.0` 以降、ViScript は**既定で権限保護を有効化**します（`--strict-caps`）。プログラムは、`main` に `cap[...]` 権限を宣言しない限り、ファイルの読み書きやネットワーク呼び出しを任意に行うことはできません。

```python title="ViScript"
use std/fs

fn main(du_lieu: cap[Dir] @ p"./data") -> Result[(), Error]:
    let noi_dung = fs.read("./data/ghi-chu.txt")?
    print(noi_dung)
    Ok(())
```

`./data/ghi-chu.txt` が存在する状態で実行するか、`--grant` で権限の基点 `du_lieu` を拡張してください（この例では `.` を指定し、コード内の `./data/...` パスが cap の範囲内に収まるようにします）。

```sh
vis run doc.vis
vis run doc.vis --grant du_lieu=.
```

- 実行前にプログラムが要求する権限を確認したい場合：`vis run --dry doc.vis`。
- 試作用スクリプトで権限検査を一時的に無効化したい場合：`--no-strict-caps` を付与します（警告のみを出力する場合は `--audit-caps`）。
- `v0.13.0` では `cap[Env]`/`cap[Term]` が強制されます：`env.get/has/get_or/require` には `cap[Env] @ "NAME"`（または裸/`@ "*"`）が必要で、`env.vars` は許可リストで絞り込まれ、`std/term.*` と `io.is_tty`/`read_line`/`read_stdin` には `cap[Term]` が必要です。不足時は `VS0604` で trap します（変数名のみ表示）。
- Linux では `--sandbox` を追加すると、Linux カーネルの Landlock によるファイルシステム隔離層を有効化できます。

### エラーを即時に理解し修正する

コンパイル時・実行時のすべてのエラーには、明確なコード `VSxxxx` が付与されます。

```text
prog.vis:3:7: error VS0414: 演算子`+`：`str`と`int`の型/単位が一致しません
```

詳細な説明を参照します（Tiếng Việt、English、日本語、中文、한국어 の 5 言語に対応）。

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

### パッケージ管理（`vis add`、`vis pkg`）とバージョン管理（`visup`）

```sh
vis add <name>[@<version>]      # vis.toml + vis.lock に追加し、ストアへ取得
vis add github:user/repo@v0.2.0 # GitHub から直接取得（レジストリ不要）
vis remove <name>               # パッケージを削除し、vis.lock を更新
vis sync                        # vis.toml + vis.lock を $VIS_HOME/store に同期
vis update                      # 現在の制約範囲内で更新
vis pkg vendor                  # オフライン環境向けに ./vendor へ複製
vis pkg verify                  # manifest/tree の整合性を検証（署名があれば署名も検証）
vis pkg pack | publish | keygen # パッケージ化、Sparse Index への公開、鍵生成

visup install stable            # visup-channel2 チャンネルからツールチェーンを導入
visup check                     # チャンネル上の新しい版を確認
visup update                    # 更新（最新であれば冪等）。既定ではダウングレードを拒否
visup update --allow-downgrade  # 意図的にダウングレードする場合にのみ明示指定
visup self update               # visup 自体を更新（既定ではダウングレードを拒否）
visup self update --allow-downgrade # 意図的に visup をダウングレードする場合にのみ明示指定
visup doctor                    # VIS_HOME / ツールチェーン / shim を診断
visup show                      # 現在使用中の vis バージョンを表示
```

`visup` のデータは単一の `$VIS_HOME`（既定は `~/.vis`）に配置されます。プロジェクト単位のツールチェーンは `vis.toml` の `[toolchain] vis = "..."` で固定できます。詳細は [`docs/VISUP.md`](docs/VISUP.md) を参照してください。

### セキュリティおよびリリース整合性（v0.45.0）

- `visup` の更新チャネル（`visup-channel2`）は Ed25519 署名付きマニフェスト（`channel-stable.json.sig`）を用います。`install` / `update` / `check` / `self update`（マニフェスト経路）は署名を検証し、署名が欠落または不正な場合は fail-closed で拒否します。`--allow-unsigned` はローカル／開発用チャネルに限り、明示指定した場合にのみ使用してください。
- `visup self update --from-file/--url` では、明示的な鍵（`--key` または `VISUP_DIST_KEY`）が指定された場合、`.sig` の提示と Ed25519 検証が必須です。`visup update` / `self update` は既定でダウングレードを拒否し、意図的な場合に限り `--allow-downgrade` を指定します。
- 公式リリース資産の組み立てでは、リリース資産スクリプトのフラグ `--require-sign`（`visup` のフラグではありません）を `--sign` と併用し、署名が必要な場面で署名欠落を fail-closed にします（例：`bin/vis-release-assets --require-sign --sign`）。

### よく使うコマンドの要約

| コマンド | 用途 |
|---|---|
| `vis run [フラグ] <ファイル.vis> [-- 引数…]` | プログラムを実行する（既定は **VM**。`-e <コード>`、`--interp`、`--stdin`、`--time`、`--grant`、`--dry`、`--sandbox`、`--workers N`） |
| `vis <ファイル.vis\|.vish\|.visb> [-- 引数…]` | `vis run` として自動ルーティングする |
| `vis check [--stdin] [--json] <ファイル…>` | 実行せずに構文と型を検査する |
| `vis test [--interp] [--filter <名前>] [パス]` | `test fn` 関数およびフィクスチャを実行する（既定は **VM**） |
| `vis bench [--interp] [--filter <名前>] [--list] [--json] [パス]` | `bench fn` マイクロベンチマークを計測する（既定は **VM**、プロセス内計時） |
| `vis add <spec> … \| vis remove <名前> \| vis sync \| vis update` | パッケージの追加・削除・同期・更新（`vis.toml` + `vis.lock` v4） |
| `vis fmt [--write\|--check [--diff\|--stat\|--json\|--list]] <ファイル\|ディレクトリ>` | ソースコードを書式整形する（`--normalize-space`、`--normalize-use` をサポート） |
| `vis new <ディレクトリ> [--template bin\|lib\|http\|cli\|etl]` | サンプルプロジェクト構成を生成する（`vis.toml`、`.gitignore`、`src/`、`tests/smoke.vis` を含む） |
| `vis init [--lib\|--bin]` | 現在のディレクトリに `vis.toml` + `.gitignore` を初期化する（既存ソースは上書きしない） |
| `vis watch [--once] <check\|run\|test> <ファイル> [-- 引数…]` | ファイル変更時に自動再実行する（ポーリング、デバウンス） |
| `vis bundle <ファイル.vis> [-o 出力.visb] [--force]` | モジュールグラフ全体を 1 つの `.visb` ファイルにパッケージする |
| `vis repl` | 1 行ずつ対話的に実行できる環境を開く |
| `vis explain [--lang vi\|en\|ja\|zh\|ko\|all] <VSxxxx>` | エラーコードの詳細を解説する（5 言語対応） |
| `vis doc <パス\|--std> [--format md\|json\|html] [--out <ディレクトリ>] [--module <名前>] [--public-only]` | `##` 注釈から Markdown/JSON/HTML ドキュメントを生成する、または `std.*` を参照する |
| `vis pkg <コマンド>` | レジストリの公開・管理（`pack`、`publish`、`vendor`、`list`、`tree`、`outdated`、`verify`、`keygen`、`gc`） |
| `vis cache [--path\|--clear]` | バイトコードキャッシュを表示または削除する |
| `vis version [--json]` | `vis` / ツールチェーンのバージョンを表示する（CI 向け JSON 出力に対応） |
| `vis plugin check\|run <plugin.wasm>` | WASI プラグインを検査・実行する |
| `vis lsp --stdio` | エディタ向けに Language Server を起動する |
| `vis doctor [--json]` | 環境情報とビルド機能を確認する |

---

## 4. 5分で構文を学ぶ

以下のコード断片は、いずれも完全な ViScript プログラムです（`test/readme-examples.py` により自動検証されています）。`.vis` ファイルにコピーし、`vis run` で実行してください。

### 変数（`let`、`var`）、関数、条件分岐

```python title="ViScript"
let name = "あおい"      # let: 不変（再代入不可）
var age = 17         # var: 可変
age += 1

fn grade(score: float) -> str:
    if score >= 8.0:
        "優秀"
    elif score >= 6.5:
        "良好"
    else:
        "もっと頑張ろう"

print("こんにちは {name}さん（{age}歳） - {grade(8.5)}")
```

```text
こんにちは あおいさん（18歳） - 優秀
```

> 関数本体の最終行は自動的に戻り値となります（`return` は不要です）。インデントにはスペース 4 個を用います。

### ループ、リスト、集合 `set`、`map`、`stream`

```python title="ViScript"
for i in 0..3:
    print("ラウンド {i}")

let xs = [1, 2, 3, 4]
print(xs.map(x => x * 2))
print(xs.filter(x => x > 2).sum())

let seen = set{1, 2, 2, 3}
print(seen.len(), seen.has(2))

let scores = {"あおい": 8.5, "ゆい": 7.0}
print(scores["あおい"], scores.keys())

# stream[T]: 遅延プル処理（中間リストを生成しない）
let result = xs.stream().filter(x => x % 2 == 0).map(x => x * 10).collect()
print(result)
```

```text
ラウンド 0
ラウンド 1
ラウンド 2
[2, 4, 6, 8]
7
3 true
8.5 [あおい, ゆい]
[20, 40]
```

> `0..3` は `0, 1, 2` を表します。`3` を含める場合は `0..=3` と記述します。

### レコード（`type`）、`enum`、`match`、`trait` / `dyn Trait`

```python title="ViScript"
type Student:
    name: str
    score: float = 0.0

enum Shape:
    Circle(r: float)
    Square(side: float)

fn area(s: Shape) -> float:
    match s:
        Shape.Circle(r): 3.14 * r * r
        Shape.Square(c): c * c

trait Describe:
    fn describe(self) -> str

impl Describe for Student:
    fn describe(self) -> str:
        "{self.name}: {self.score}"

let s1 = Student(name: "あおい", score: 8.5)
let s2 = s1 with score: 9.0
let group: list[dyn Describe] = [s1, s2]
for x in group:
    print(x.describe())
print(area(Shape.Circle(2.0)))
```

```text
あおい: 8.5
あおい: 9
12.56
```

> `class` や継承はありません。`with` は元のレコードを変更せずに新しいレコードを生成します。`match` はすべての分岐を網羅することが要求されます。

### 欠落し得る値（`T?`）とエラー処理（`Result`）

```python title="ViScript"
fn divide(a: int, b: int) -> Result[int, str]:
    if b == 0:
        return Err("0で割る")
    Ok(a // b)

fn main():
    let xs = [10, 20, 30]
    let o = xs.get(1)            # Some(20)
    if let Some(v) = o:
        print("{v} あります")
    print(xs[9]? ?? -1)          # 安全な添字は T? を返し、既定値 -1

    print(divide(10, 2))
    print(divide(10, 0))

    let r = divide(10, 0)
    let result = r else err:
        print("エラー: {err}")
        return
    print(result)
```

```text
20 あります
-1
Ok(5)
Err(0で割る)
エラー: 0で割る
```

> `/` は常に `float` を返します（`7 / 2 == 3.5`）。`//` は整数除算です（`7 // 2 == 3`）。数値の明示的変換には `int(x)` / `float(x)` を、文字列の解析には `str.parse_int` / `str.parse_float` を用いてください。

### 組み込み単位と JSON

```python title="ViScript"
use std/json

type Loan:
    name: str
    amount: int

print(1kb + 1kib)     # サイズ: 異なる単位の加算（例: 1kb + 1h）はコンパイルエラー
print(2h + 30m)       # 時間

let k = Loan(name: "本", amount: 80000)
let text = json.encode(k) else err:
    print("符号化エラー: {err}")
    return
print(text)
print(json.decode(text))
```

```text
2.02kb
2h30m
{"name":"本","amount":80000}
Ok(Obj({"name": Str(本), "amount": Num(80000)}))
```

### `async`、`spawn`、チャネル `chan` による並行処理

```python title="ViScript"
async fn gui(c: Chan[int], v: int) -> ():
    let _ = c.send(v)

fn main():
    let c = chan[int](0)        # ランデブー型チャネル（バッファなし）
    let w = spawn gui(c, 42)
    let nhan = c.recv() ?? 0
    let _ = await w
    print(nhan)
```

```text
42
```

### ファイル内にテストを直接記述する

```python title="ViScript"
fn cong(a: int, b: int) -> int:
    a + b

test fn cong_so_duong():
    assert cong(1, 2) == 3

test fn cong_so_am():
    assert cong(-1, -2) == -3
```

`vis test cong.vis` を実行します。

```text
TAP version 13
1..2
ok 1 - cong_so_duong
ok 2 - cong_so_am
```

### 初学者向けの注意点

| 混同しやすい点 | ViScript における正しい記法 |
|---|---|
| `let` 変数への再代入 | `let` は不変です。値を変更する場合は `var` を用います |
| `1 < x < 10` | 明示的に `1 < x and x < 10` と記述します |
| `7 / 2` が整数になる | `/` は常に `float`（`3.5`）を返します。整数除算には `//`（`3`）を用います |
| 範囲外の `ds[9]` | trap ではなく `T?` を返す `ds[9]?` または `ds.get(9)` を用います |
| 分岐が不足した `match` | すべての分岐を列挙するか、`_` を追加する必要があります |
| ファイルアクセスで `VS0604` が発生する | `--strict-caps` が既定で有効です。`main` に `cap[Dir]` を宣言するか、試行時のみ `--no-strict-caps` を用いてください |

### クイックリファレンス：ViScript ↔ Python ↔ Rust

| タスク | ViScript | Python | Rust |
|---|---|---|---|
| 不変／可変の変数 | `let x = 1` / `var x = 1` | `x = 1` | `let x = 1;` / `let mut x = 1;` |
| 関数 | `fn f(x: int) -> int:` | `def f(x):` | `fn f(x: i64) -> i64 { }` |
| 条件分岐 | `if` / `elif` / `else:` | 同様 | `if` / `else if` / `else` |
| ループ | `for i in 0..3:` | `for i in range(3):` | `for i in 0..3 { }` |
| コレクション | `[1, 2]` / `set{1, 2}` / `{"a": 1}` | `[1, 2]` / `{1, 2}` / `{"a": 1}` | `vec![]` / `HashSet` / `HashMap` |
| データ型 | `type U:` / `enum S:` | `@dataclass` / `Enum` | `struct U` / `enum S` |
| 欠落値とエラー | `int?`, `None`, `??` / `Result[T, E]`, `?` | `int \| None` / `try/except` | `Option<i64>` / `Result<T, E>` |
| 文字列整形 | `"こんにちは {name}さん, {x:.2}"` | `f"こんにちは {name}さん, {x:.2f}"` | `format!("こんにちは {name}さん, {x:.2}")` |

---

## 5. 対応プラットフォームと標準ライブラリ

| プラットフォーム | サポートレベル（`v0.21.0`） |
|---|---|
| **Linux `x86_64`** | **Tier 1** — `.tar.gz` パッケージ、`visup`、Landlock `--sandbox` を提供 |
| **Windows `x86_64`** | **Tier 1** — `.zip` パッケージ、`visup.exe`（Landlock ではなくパスベースの `FsGuard` により権限を検査）。CSPRNG `crypto.*` は `ring::rand::SystemRandom` を使用（`windows-csprng` feature、`v0.7.0` 以降。旧版は `VS0604` で trap） |
| **macOS `arm64` および `x86_64`** | **Tier 1** — `.tar.gz` パッケージ、`visup`（Landlock なし。`x86_64` 版は Rosetta でスモーク検証済み） |
| **WASI (`wasm32-wasip1`)** | preopen スコープ付きランナー（`vis-host-wasm`） |

**標準ライブラリ（`API-STD = 685`、`v0.91.0` は 36 モジュール 685 関数（API 変更なし）。履歴 `v0.90.0`: 665/35、`v0.89.0` は 665/35、`v0.88.0` は 665/35、`v0.87.0` は 665/35、`v0.86.0` は 665/35、`v0.85.0` は 665/35、`v0.84.0` は 665/35、`v0.83.0` は 665/35、`v0.82.0` は 665/35、`v0.81.0` は 665/35、`v0.80.0` は 665/35、`v0.79.0` は 665/35、`v0.78.0` は 665/35、`v0.77.0` は 665/35、`v0.76.0` は 665/35、`v0.75.0` は 665/35、`v0.74.0` は 665/35、`v0.73.0` は 665/35、`v0.72.0` は 665/35、`v0.71.0` は 665/35、`v0.70.0` は 665/35、`v0.69.0` は 665/35、`v0.68.0` は 665/35、`v0.67.0` は 665/35、`v0.66.0` は 665/35、`v0.65.0` は 665/35、`v0.64.0` は 665/35、`v0.63.0` は 665/35、`v0.62.0` は 665/35、`v0.61.0` は 665/35、`v0.60.0` は 665/35、`v0.59.0` は 665/35、`v0.58.0` は 665/35、`v0.57.0` は 665/35、`v0.56.0` は 665/35、`v0.55.0` は 665/35、`v0.54.0` は 665/35、`v0.53.0` は 665/35、`v0.52.0` は 665/35、`v0.51.0` は 665/35、`v0.50.0` は 665/35、`v0.49.0` は 665/35、`v0.48.0` は 665/35、`v0.43.0` は 665/35、`v0.42.0` は 663/35、`v0.41.0` は 661/35、`v0.40.0` は 657/35、`v0.39.0` は 654/35、`v0.38.0` は 648/35、`v0.37.0` は 643/35、`v0.36.0` は 642/35、`v0.35.0` は 641/35、`v0.34.0` は 640/35、`v0.33.0` は 639/35、`v0.32.0` は 637/35、`v0.31.0` は 635/35、`v0.30.0` は 632/35、`v0.29.0` は 630/35、`v0.28.0` は 627/35、`v0.27.0` は 624/35、`v0.26.0` は 621/35、`v0.25.0` は 618/35、`v0.24.0` は 615/35、`v0.23.0` は 612/35、`v0.22.0` は 610/35、`v0.21.0` は 608/35、`v0.20.0` は 605/35、`v0.19.0` は 603/35、`v0.18.0` は 601/35、`v0.17.0` は 599/35、`v0.16.0` は 597/35、`v0.15.0` は 594/35、`v0.14.0` は `565/34`、`v0.13.0` は `502/34`、`v0.12.0` は `461/29`）** — `vis doc --std` または [`docs/ja/stdlib-overview.md`](docs/ja/stdlib-overview.md) を参照してください。

| モジュール | 主な内容 |
|---|---|
| `std/fs` | ファイル読取/書込、`read_json`/`write_json`/`write_lines`、`remove_dir`/`remove_all`、`copy_all`/`replace`、`read_raw`/`write_raw`（`bytes`）、`read_lines_stream`、`temp_dir`/`temp_file` |
| `std/path` | join/normalize/parts、`is_absolute`/`extension`/`file_name` |
| `std/str` | 検索/分割/置換、`parse_*_or`、`remove_prefix`/`remove_suffix`、Unicode スカラー単位の `slice`、`is_alphabetic`、`escape_html` |
| `std/list` | `map/filter/reduce/sort/group_by/partition`、`insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`/`slice`、`min_max`/`first`/`last`/`stdev`/`count`/`get_or` |
| `std/map` | `get`/`insert`/`remove`/`keys`/`values`/`entries`、`invert`/`filter`/`from_entries`/`values_sorted` |
| `std/json` | `decode`/`encode`、`get_path`/`set_path`/`remove_path`/pointer、`merge_patch`、`decode_lines`/`encode_lines`（NDJSON） |
| `std/time` | 85 関数：UTC ISO-8601、`format`/`parse_with`、`sleep_ms`（sync）、`parse_duration`/`format_duration`、`weekday`/`add_days`/`parts`、`monotonic_ns`。`v0.13.0` 追加：RFC 3339 と IANA/DST `zone_offset`/`format_rfc3339_zone`（TZif v1–v4、`VIS_TZDIR`/`TZDIR`）。`v0.15.0` 追加：7 つの一級型 `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime` + 63 関数、DST gap/fold `reject\|earlier\|later\|compatible`、ネイティブ向け 33 タイムゾーン tzdb フォールバック内蔵（WASM には含めない）、method sugar `d.format()`/`i.epoch_ms()` など |
| `std/crypto` | SHA-256/512、HMAC-SHA256/512、`ct_eq`、hex、`random_bytes`/`random_token`/`uuid_v4`（CSPRNG：Unix `/dev/urandom`、Windows `ring`。WASI は `VS0604` で trap）。`v0.13.0` 追加：`blake3`/`blake3_bytes`、`blake3_keyed`/`blake3_keyed_bytes`（32 バイト hex、純粋 Rust、32 バイトキー。derive/XOF/SIMD は未対応） |
| `std/hash` | CRC-32 IEEE |
| `std/net` | TCP connect/listen/read/write（cap に従う）。`v0.13.0` 追加：UDP `udp_bind`/`udp_local_addr`/`udp_send_to`/`udp_recv_from`/`udp_close` と DNS `resolve`（ハンドル `U<n>`、`cap[Net]`、max_bytes 1..=65507、timeout 0 = ブロック、非 UTF-8 ⇒ `Err`） |
| `std/http` | HTTP/1.1 keep-alive + HTTP/2 クライアント、TLS、`gzip`。`request/get_json/...`。サーバ `serve`/`serve_once`/`resp`/`resp_bytes`/`sse`/`json`。`parse_multipart`、`get_bytes`/`get_bytes_timeout`（`v0.16.0` から）、`request_bytes`/`request_bytes_timeout`（`v0.17.0` から）、`get_resp_bytes`/`get_resp_bytes_timeout`（`v0.19.0` から） |
| `std/sqlite` | パラメータ化クエリ、`row_maps`/`row_map`/`as_*`、`transaction` |
| `std/math` | f64/i64、`gcd/lcm/is_prime`、`signum`/`clamp_int`/`min_int`/`max_int`、三角関数/双曲線関数 |
| `std/base64` | 標準 + URL-safe。`encode_bytes`/`decode_bytes`。`encode_url_bytes`/`decode_url_bytes`（`v0.19.0` から）。`encode_url_str`/`decode_url_str`（`v0.25.0` から） |
| `std/env` | `get`/`has`/`vars`/`os`/`arch`/`home_dir`/`temp_dir`/`get_or`/`require`/`parse` |
| `std/io` | `eprint`/`eprintln`/`is_tty`/`read_stdin` |
| `std/rand` | seed 付き PRNG（決定的、非 CSPRNG）：`int`/`float`/`bool`/`bytes`/`uuid`/`choice`/`shuffle` |
| `std/url` | `encode`/`decode`/`parse`/`parse_query`/`build_query`/`join` |
| `std/csv` | RFC 4180 parse/encode、`column`/`records`/`encode_records`、区切り文字指定、`stream` |
| `std/regex` | `is_match`/`find`/`replace_*`/`split`/`captures`/`captures_all`/`escape`（`regex-lite`） |
| `std/proc` | `run`/`run_with`/`run_out`/`run_with_out`（`ProcOut`）、`spawn`/`spawn_with`（timeout/idle/stderr）、`pid`/`exit` |
| `std/bytes` | 真の `bytes`：`len/slice/concat/from_*`/`to_str`/`hex`/`list`、エンディアン `read/write_u16/32/64_le/be`、`get`、`split`/`replace`（`v0.23.0` から）、`join`/`split_once`/`rsplit_once`（`v0.24.0` から）、`rsplit`/`replace_first`/`replace_last`（`v0.25.0` から）、`trim`/`trim_start`/`trim_end`（`v0.26.0` から）、`last_index_of`/`contains`/`count`（`v0.27.0` から）、`trim_matches`/`trim_start_matches`/`trim_end_matches`（`v0.28.0` から）、`trim_ascii`/`trim_ascii_start`/`trim_ascii_end`（`v0.29.0` から）、`splitn`/`replace_n`（`v0.30.0` から）、`eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`（`v0.31.0` から）、`starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`（`v0.32.0` から）、`find_ignore_ascii_case`/`contains_ignore_ascii_case`（`v0.33.0` から）、`count_ignore_ascii_case`（`v0.34.0` から）、`rsplitn`（`v0.35.0` から）、`split_inclusive`（`v0.36.0` から）、`split_terminator`（`v0.37.0` から）、`is_ascii`/`is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace`（`v0.38.0` から）、`is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation`（`v0.39.0` から）、`is_empty`/`repeat`/`reverse`（`v0.40.0` から）、`remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`（`v0.41.0` から）、`chunks`/`windows`（`v0.42.0` から）、`chunks_exact`/`rchunks`（`v0.43.0` から） |
| `std/toml` | decode/encode サブセット（テーブル、dotted key、テーブル配列、inline table）。`v0.13.0` 追加：RFC 3339 offset date-time を正規化文字列として decode/encode。`v0.15.0` 追加：local date/time/local date-time を正規化文字列として decode/encode（`1979-05-27`、`07:32:00`、`1979-05-27T07:32:00.123`） |
| `std/args` | CLI spec `long|short:kind=default` を `Json` に解析。`--`/`--k=v`/結合フラグをサポート |
| `std/log` | `debug/info/warn/error/with_fields`、`VIS_LOG_LEVEL` によるフィルタ、`VIS_LOG_FORMAT=text|json` |
| `std/ini` | フラットな `section.key` 形式の INI parse/encode、コメント `;`/`#` |
| `std/semver` | `is_valid`/`compare`（SemVer 2.0.0、build metadata は無視） |
| `std/bit` | `band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr` |
| `std/term` | `supports_color`/`paint`/`table`/`width` |
| `std/text` | `v0.13.0` 追加：`normalize`（NFC/NFD/NFKC/NFKD）、近似 `casefold`、UAX #29 近似 `graphemes`、`word_count` |
| `std/compress` | `v0.13.0` 追加：`bytes` 上の gzip/zlib（`gzip_encode`/`gzip_decode`/`zlib_encode`/`zlib_decode`。`MultiGzDecoder`、64 MiB 上限）。`v0.20.0` 追加：生 DEFLATE RFC 1951（`deflate_encode`/`deflate_decode`、64 MiB 上限）。`v0.21.0` 追加：`gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`（レベル 0..=9、範囲外 ⇒ `Err`） |
| `std/coll` | `v0.13.0` 追加：`sorted_insert`/`sorted_remove`/`merge_sorted`（`Result[list[T], Error]`、未整列/`NaN` でエラー）、`rotate_left`/`rotate_right`（`list[T]`） |
| `std/testing` | `v0.13.0` 追加：`assert_eq`/`assert_ne`/`assert_true`/`assert_false`/`assert_ok`/`assert_err`（`Result[(), Error]`、panic しない） |
| `std/shell` | `v0.13.0` 追加：POSIX/Windows の argv quote/join/split 純粋関数（`Result[..., Error]`、NUL ⇒ `Err`、展開なし、`cmd.exe` のエスケープではない） |

> リリース注記：**`v0.91.0`**（2026-12-30）は**大型機能リリース**：`std/decimal`（16 個の正確な小数関数、`Decimal { mantissa, scale }`、`scale 0..=18`、正規化、0 から遠い方への四捨五入、不正データ・桁あふれ・0 除算は `Err`）、バイナリ HTTP multipart `http.parse_multipart_bytes`/`http.multipart_encode`（`MultipartPart`、生バイト保持）、リダイレクト追従 GET bytes `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout`（最大 5 回、4xx/5xx/304 を含む最終応答、2xx gzip 展開、同期 H1/H2 + async）、ループラベル `ten: for/while/loop` + `break ten`/`continue ten`（静的ラベル検査、interpreter ≡ VM、`defer`/`scope` 維持）。**API-STD = 685/36**（`685 = 286 Result + 70 Option + 329 非チャネル`）；`API-CODES = 59`、`VBC1 = 2`、ABI v3、lock v4、`Value` 32B、`unsafe` 0 件、新規 Cargo 依存なし、`vis migrate` なし；`v0.91.0` タグのみ、`1.0.0` なし；詳細は [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md)。

> リリース注記（前版）：**`v0.90.0`**（2026-12-26）は **アーキテクチャ & パフォーマンス（`bytes` の比較/affix と ASCII 大小文字高速経路の拡張）** リリース（**API/ABI/format 変更なし**、`vis migrate` なし、`v0.90.0` のみタグ、`1.0.0` なし）：`bytes_contains_nhanh` に `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`、`coll_nhanh` に `bytes.to_ascii_lowercase`/`to_ascii_uppercase` を追加 — 引数 1 回評価、stdlib と同一意味論、R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；VM 不変。リリースバイナリ A/B（`taskset -c 3`、21 ペア、`--interp --time --no-cache --unlimited-budget`）：bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%、stdout 一致。不変条件：`API-STD 665/35`、`API-CODES = 59`、`VBC1 = 2`、`VIS_PLUGIN_ABI_V3 = 3`、`vis.lock` v4、`Value` 32B、`unsafe` 0 件、ADR-043 例外、`rusqlite =0.37.0` 固定；履歴 `v0.89.0 = 665/35`、`v0.88.0 = 665/35`；キャッシュラベル `0.90.0+v090-2026-12-26-0.90-bytes-affix-case-fast-path`；非目標：新 API なし・意味論変更なし、soak 24h 未実施。詳細は [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md)。

---

## 6. さらに学ぶ・ドキュメント

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md) — ViScript ↔ Python ↔ Rust ↔ TS/JS の詳細対照表。
- [`web/server/static/content/examples/`](web/server/static/content/examples/) — 実行可能な例：`xin-chao.vis`、`var-vong-lap.vis`（var/range）、`ham.vis`、`danh-sach.vis`、`danh-sach-nang-cao.vis`（min_by/max_by/count/remove_at）、`don-vi.vis`、`test.vis`、`bao-cao-lop.vis`、`cli-chao.vis`、`csv-join.vis`、`args-log.vis`（args+log+env）、`toml-config.vis`（TOML+merge_patch）、`tsv-report.vis`（CSV 区切り文字 TSV）、`etl-sqlite.vis`（CSV→SQLite）、`log-analyzer.vis`（regex captures）、`version-gate.vis`（SemVer gate）、`bao-cao-so.vis`（group_by + math）、`json-cau-hinh.vis`（fs/JSON）、`chuoi-unicode.vis`（Unicode スカラー）、`tong-hop.vis`（reduce + sort_desc + map.invert）、`ten-tieng-viet.vis`（ベトナム語のアクセント付き名称）、`ban-ghi-with.vis`（type + with）、`enum-match.vis`（enum/match）、`ket-qua-result.vis`（Result + ?）、`closure-ham-bac-cao.vis`（closure/set）、`bat-dong-bo-async.vis`（async/await + spawn）、`trait-impl.vis`（trait/impl）、`dyn-trait.vis`（dyn Trait）、`kenh-chan.vis`（chan）、`duong-dan.vis`（path）、`chuoi-bao-cao.vis`（str）、`json-sua.vis`（JSON patch）、`csv-tong-hop.vis`（CSV）、`url-truy-van.vis`（URL）、`thoi-gian.vis`（time）、`bytes-bam.vis`（bytes/SHA-256/base64）、`thong-ke.vis`（list/map）、`mang-echo.vis`（net loopback）、`tep-walk.vis`（fs walk/glob）、`don-thu-muc.vis`（fs remove_dir/remove_all）、`http-get.vis`（http client + mock）、`sqlite-giao-dich.vis`（transaction + NULL）。タスク別目次：[`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md)。
- [`docs/VISUP.md`](docs/VISUP.md) — `visup` による導入、バージョン切替、署名検証、オフライン利用の完全ガイド。
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) — 12 件のマイクロベンチマークにおける ViScript（interp/VM）・Python 3・Rust の比較結果と再現手順。
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) — 公開版 `v0.91.0` の安定性契約（2026-12-30 リリース、SemVer `0.x`）。
- [`docs/vi/nang-cap-0.16-len-0.17.md`](docs/vi/nang-cap-0.16-len-0.17.md) — 0.16 → 0.17.0 アップグレードガイド（前版、2026-12-25、ベトナム語。`http.request_bytes`/`http.request_bytes_timeout` sync H1/H2 + async reactor、`{status, headers, body: bytes}` map、`599/35`（履歴）。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md) — 0.90 → 0.91.0 アップグレードガイド（2026-12-30、リリース済み。`std/decimal`、バイナリ multipart、リダイレクト追従 GET bytes、ループラベル、`API-STD 685/36`、追加型・互換性破壊なし）。
- [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md) — 0.89 → 0.90.0 アップグレードガイド（2026-12-26、リリース済み。`bytes` の `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*` 高速経路の拡張、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.88-replace-0.89.md`](docs/vi/nang-cap-0.88-replace-0.89.md) — 0.88 → 0.89.0 アップグレードガイド（2026-12-26、前版。2 引数 `str.replace`/`replace_first`/`replace_last` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.87-coll-0.88.md`](docs/vi/nang-cap-0.87-coll-0.88.md) — 0.87 → 0.88.0 アップグレードガイド（2026-12-26、前版。引数なし `map.keys`/`values`、`list.reverse`、`bytes.hex`/`list`/`reverse` の高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.86-misc-0.87.md`](docs/vi/nang-cap-0.86-misc-0.87.md) — 0.86 → 0.87.0 アップグレードガイド（2026-12-26、前版。`str` 高速経路の集約と `split`/`trim_matches`/`lines`/`split_whitespace`、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.85-split-0.86.md`](docs/vi/nang-cap-0.85-split-0.86.md) — 0.85 → 0.86.0 アップグレードガイド（2026-12-26、前版。`str` の `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches` 高速経路の拡張、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.84-str-0.85.md`](docs/vi/nang-cap-0.84-str-0.85.md) — 0.84 → 0.85.0 アップグレードガイド（2026-12-26、前版。単一引数 `str` の `find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` 高速経路の拡張、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.83-lookup-0.84.md`](docs/vi/nang-cap-0.83-lookup-0.84.md) — 0.83 → 0.84.0 アップグレードガイド（2026-12-26、前版。単一引数 `list`/`map`/`bytes` 参照の高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.82-bidx-0.83.md`](docs/vi/nang-cap-0.82-bidx-0.83.md) — 0.82 → 0.83.0 アップグレードガイド（2026-12-26、前版。`bytes.index_of`/`count` 高速経路の拡張、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.81-bytes-0.82.md`](docs/vi/nang-cap-0.81-bytes-0.82.md) — 0.81 → 0.82.0 アップグレードガイド（2026-12-26、前版。単一引数 `bytes` 述語群の高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.80-parse-0.81.md`](docs/vi/nang-cap-0.80-parse-0.81.md) — 0.80 → 0.81.0 アップグレードガイド（2026-12-26、前版。引数なし `str.parse_int`/`str.parse_float`/`str.parse_bool` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.79-meta-0.80.md`](docs/vi/nang-cap-0.79-meta-0.80.md) — 0.79 → 0.80.0 アップグレードガイド（2026-12-26、前版。引数なし `str.byte_len`/`str.char_count`/`str.reverse` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.78-upper-0.79.md`](docs/vi/nang-cap-0.78-upper-0.79.md) — 0.78 → 0.79.0 アップグレードガイド（2026-12-26、前版。引数なし `str.upper`/`str.lower` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.77-trim-0.78.md`](docs/vi/nang-cap-0.77-trim-0.78.md) — 0.77 → 0.78.0 アップグレードガイド（2026-12-26、前版。引数なし `str.trim`/`trim_start`/`trim_end` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.76-pred-0.77.md`](docs/vi/nang-cap-0.76-pred-0.77.md) — 0.76 → 0.77.0 アップグレードガイド（2026-12-26、前版。引数なし `str` 述語群の高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.75-isascii-0.76.md`](docs/vi/nang-cap-0.75-isascii-0.76.md) — 0.75 → 0.76.0 アップグレードガイド（2026-12-26、前版。引数なし `str.is_ascii()` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.74-prefix-0.75.md`](docs/vi/nang-cap-0.74-prefix-0.75.md) — 0.74 → 0.75.0 アップグレードガイド（2026-12-26、前版。単一引数 `str.starts_with`/`ends_with` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.73-contains-0.74.md`](docs/vi/nang-cap-0.73-contains-0.74.md) — 0.73 → 0.74.0 アップグレードガイド（2026-12-26、前版。単一引数 `str.contains(sub)` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.72-std-lookup-0.73.md`](docs/vi/nang-cap-0.72-std-lookup-0.73.md) — 0.72 → 0.73.0 アップグレードガイド（2026-12-26、前版。`StdId::from_name` による `sig_of(std/*)` O(1) 検索、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.71-set-add-0.72.md`](docs/vi/nang-cap-0.71-set-add-0.72.md) — 0.71 → 0.72.0 アップグレードガイド（2026-12-26、前版。単一引数 `set.add(v)`/`set.remove(v)` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.70-push-0.71.md`](docs/vi/nang-cap-0.70-push-0.71.md) — 0.70 → 0.71.0 アップグレードガイド（2026-12-26、前版。単一引数 `list.push(v)` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.69-pool-0.70.md`](docs/vi/nang-cap-0.69-pool-0.70.md) — 0.69 → 0.70.0 アップグレードガイド（2026-12-26、前版。`call_hfn_than` の一時 `Vec` プール、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.68-set-0.69.md`](docs/vi/nang-cap-0.68-set-0.69.md) — 0.68 → 0.69.0 アップグレードガイド（2026-12-26、前版。単一引数 `set.union/intersect/diff` 高速経路 + `set` helper 共通化、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.67-len-0.68.md`](docs/vi/nang-cap-0.67-len-0.68.md) — 0.67 → 0.68.0 アップグレードガイド（2026-12-26、前版。単一引数 `set.has(k)` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.66-len-0.67.md`](docs/vi/nang-cap-0.66-len-0.67.md) — 0.66 → 0.67.0 アップグレードガイド（2026-12-26、前版。引数なし `.is_empty()` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.65-len-0.66.md`](docs/vi/nang-cap-0.65-len-0.66.md) — 0.65 → 0.66.0 アップグレードガイド（2026-12-26、前版。ASCII 文字列 `.len()` 高速化、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.64-len-0.65.md`](docs/vi/nang-cap-0.64-len-0.65.md) — 0.64 → 0.65.0 アップグレードガイド（2026-12-26、前版。単一引数 `map.get`/`has` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.63-len-0.64.md`](docs/vi/nang-cap-0.63-len-0.64.md) — 0.63 → 0.64.0 アップグレードガイド（2026-12-26、前版。引数なし `.len()` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.62-len-0.63.md`](docs/vi/nang-cap-0.62-len-0.63.md) — 0.62 → 0.63.0 アップグレードガイド（2026-12-26、前版。単純変数の複合代入 `x += rhs` 高速経路、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.61-len-0.62.md`](docs/vi/nang-cap-0.61-len-0.62.md) — 0.61 → 0.62.0 アップグレードガイド（2026-12-26、前版。10 進整数リテラル高速経路 + `_` なし float の一時割り当て廃止、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.60-len-0.61.md`](docs/vi/nang-cap-0.60-len-0.61.md) — 0.60 → 0.61.0 アップグレードガイド（2026-12-26、前版。`xs[i]=v` env 直接書き込み、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.59-len-0.60.md`](docs/vi/nang-cap-0.59-len-0.60.md) — 0.59 → 0.60.0 アップグレードガイド（2026-12-26、前版。`HExpr::Interp` O(1) 容量見積もり、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.58-len-0.59.md`](docs/vi/nang-cap-0.58-len-0.59.md) — 0.58 → 0.59.0 アップグレードガイド（2026-12-26、前版。`int` 比較 + `%` fast path、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.57-len-0.58.md`](docs/vi/nang-cap-0.57-len-0.58.md) — 0.57 → 0.58.0 アップグレードガイド（2026-12-26、前版。`HExpr::Interp` 事前確保、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.56-len-0.57.md`](docs/vi/nang-cap-0.56-len-0.57.md) — 0.56 → 0.57.0 アップグレードガイド（2026-12-26、前版。`worker_tick` の inline guard + `worker_tick_cham`、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.55-len-0.56.md`](docs/vi/nang-cap-0.55-len-0.56.md) — 0.55 → 0.56.0 アップグレードガイド（2026-12-26、前版。`charge` を inline fast-path + `charge_cham` に分割、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.54-len-0.55.md`](docs/vi/nang-cap-0.54-len-0.55.md) — 0.54 → 0.55.0 アップグレードガイド（2026-12-26、前版。予算オフ時の `charge` 省略、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.53-len-0.54.md`](docs/vi/nang-cap-0.53-len-0.54.md) — 0.53 → 0.54.0 アップグレードガイド（2026-12-26、前版。`x = x + rhs` fast-path、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.52-len-0.53.md`](docs/vi/nang-cap-0.52-len-0.53.md) — 0.52 → 0.53.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（assign-var fast-path + inline value-ops）、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.51-len-0.52.md`](docs/vi/nang-cap-0.51-len-0.52.md) — 0.51 → 0.52.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（`HExpr::Bin` の `int op int` fast-path）、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.50-len-0.51.md`](docs/vi/nang-cap-0.50-len-0.51.md) — 0.50 → 0.51.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（`assign_depth` fast-path）、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.49-len-0.50.md`](docs/vi/nang-cap-0.49-len-0.50.md) — 0.49 → 0.50.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（interpreter 内部シンボル表の FNV ハッシュ）、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.48-len-0.49.md`](docs/vi/nang-cap-0.48-len-0.49.md) — 0.48 → 0.49.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（interpreter ホットパス）、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.47-len-0.48.md`](docs/vi/nang-cap-0.47-len-0.48.md) — 0.47 → 0.48.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（無効予算 fast-path）、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.46-len-0.47.md`](docs/vi/nang-cap-0.46-len-0.47.md) — 0.46 → 0.47.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（interpreter `EnvMap` の FNV ハッシュ）、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.45-len-0.46.md`](docs/vi/nang-cap-0.45-len-0.46.md) — 0.45 → 0.46.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（`Show`/JSON フォーマット）一時割り当てなし、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.44-len-0.45.md`](docs/vi/nang-cap-0.44-len-0.45.md) — 0.44 → 0.45.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス（文字列補間）`show_into`、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.43-len-0.44.md`](docs/vi/nang-cap-0.43-len-0.44.md) — 0.43 → 0.44.0 アップグレードガイド（2026-12-26、前版。アーキテクチャ & パフォーマンス `stream_pull` リファクタ、`API-STD 665/35` 不変。互換性破壊なし）。
- [`docs/vi/nang-cap-0.42-len-0.43.md`](docs/vi/nang-cap-0.42-len-0.43.md) — 0.42 → 0.43.0 アップグレードガイド（2026-12-26、前版。`bytes.chunks_exact`/`bytes.rchunks`、`API-STD 665/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.41-len-0.42.md`](docs/vi/nang-cap-0.41-len-0.42.md) — 0.41 → 0.42.0 アップグレードガイド（2026-12-26、前版。`bytes.chunks`/`bytes.windows`、`API-STD 663/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.40-len-0.41.md`](docs/vi/nang-cap-0.40-len-0.41.md) — 0.40 → 0.41.0 アップグレードガイド（2026-12-26、前版。`bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` バイナリ、`API-STD 661/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.39-len-0.40.md`](docs/vi/nang-cap-0.39-len-0.40.md) — 0.39 → 0.40.0 アップグレードガイド（前版、2026-12-26。`bytes.is_empty`/`repeat`/`reverse` バイナリ、`API-STD 657/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.38-len-0.39.md`](docs/vi/nang-cap-0.38-len-0.39.md) — 0.38 → 0.39.0 アップグレードガイド（前版、2026-12-25。`bytes.is_ascii_*` ASCII 分類 バイナリ、`API-STD 654/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.37-len-0.38.md`](docs/vi/nang-cap-0.37-len-0.38.md) — 0.37 → 0.38.0 アップグレードガイド（前版、2026-12-25。`bytes.is_ascii*` バイナリ、`API-STD 648/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.36-len-0.37.md`](docs/vi/nang-cap-0.36-len-0.37.md) — 0.36 → 0.37.0 アップグレードガイド（前版、2026-12-25。`bytes.split_terminator` バイナリ、`API-STD 643/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.35-len-0.36.md`](docs/vi/nang-cap-0.35-len-0.36.md) — 0.35 → 0.36.0 アップグレードガイド（前版、2026-12-25。`bytes.split_inclusive` バイナリ、`API-STD 642/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.34-len-0.35.md`](docs/vi/nang-cap-0.34-len-0.35.md) — 0.34 → 0.35.0 アップグレードガイド（前版、2026-12-25。`bytes.rsplitn` バイナリ、`API-STD 641/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.33-len-0.34.md`](docs/vi/nang-cap-0.33-len-0.34.md) — 0.33 → 0.34.0 アップグレードガイド（前版、2026-12-25。`bytes.count_ignore_ascii_case` バイナリ、`API-STD 640/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.32-len-0.33.md`](docs/vi/nang-cap-0.32-len-0.33.md) — 0.32 → 0.33.0 アップグレードガイド（前版、2026-12-25。`bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` バイナリ、`API-STD 639/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.31-len-0.32.md`](docs/vi/nang-cap-0.31-len-0.32.md) — 0.31 → 0.32.0 アップグレードガイド（前版、2026-12-25。`bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` バイナリ、`API-STD 637/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.30-len-0.31.md`](docs/vi/nang-cap-0.30-len-0.31.md) — 0.30 → 0.31.0 アップグレードガイド（前版、2026-12-25。`bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` バイナリ、`API-STD 635/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.29-len-0.30.md`](docs/vi/nang-cap-0.29-len-0.30.md) — 0.29 → 0.30.0 アップグレードガイド（前版、2026-12-25。`bytes.splitn`/`bytes.replace_n` バイナリ、`API-STD 632/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.28-len-0.29.md`](docs/vi/nang-cap-0.28-len-0.29.md) — 0.28 → 0.29.0 アップグレードガイド（前版、2026-12-25。`bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` バイナリ、`API-STD 630/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.27-len-0.28.md`](docs/vi/nang-cap-0.27-len-0.28.md) — 0.27 → 0.28.0 アップグレードガイド（前版、2026-12-25。`bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` バイナリ、`API-STD 627/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.26-len-0.27.md`](docs/vi/nang-cap-0.26-len-0.27.md) — 0.26 → 0.27.0 アップグレードガイド（前版、2026-12-25。`bytes.last_index_of`/`contains`/`count` バイナリ、`API-STD 624/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.25-len-0.26.md`](docs/vi/nang-cap-0.25-len-0.26.md) — 0.25 → 0.26.0 アップグレードガイド（前版、2026-12-25。`bytes.trim`/`trim_start`/`trim_end` バイナリ、`API-STD 621/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.24-len-0.25.md`](docs/vi/nang-cap-0.24-len-0.25.md) — 0.24 → 0.25.0 アップグレードガイド（前版、2026-12-25。`bytes.rsplit`/`replace_first`/`replace_last` バイナリ、`API-STD 618/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.23-len-0.24.md`](docs/vi/nang-cap-0.23-len-0.24.md) — 0.23 → 0.24.0 アップグレードガイド（前版、2026-12-25。`bytes.join`/`split_once`/`rsplit_once` バイナリ、`API-STD 615/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.22-len-0.23.md`](docs/vi/nang-cap-0.22-len-0.23.md) — 0.22 → 0.23.0 アップグレードガイド（前版、2026-12-25。`bytes.split`/`bytes.replace` バイナリ、`API-STD 612/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.21-len-0.22.md`](docs/vi/nang-cap-0.21-len-0.22.md) — 0.21 → 0.22.0 アップグレードガイド（前版、2026-12-25。`base64.encode_url_str`/`decode_url_str` `str` 向け URL-safe パディングなし、厳密 UTF-8、`API-STD 610/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.20-len-0.21.md`](docs/vi/nang-cap-0.20-len-0.21.md) — 0.20 → 0.21.0 アップグレードガイド（前版、2026-12-25。`compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` レベル 0..=9、`API-STD 608/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.19-len-0.20.md`](docs/vi/nang-cap-0.19-len-0.20.md) — 0.19 → 0.20.0 アップグレードガイド（前版、2026-12-25。`compress.deflate_encode`/`deflate_decode` 生 DEFLATE RFC 1951、`API-STD 605/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.18-len-0.19.md`](docs/vi/nang-cap-0.18-len-0.19.md) — 0.18 → 0.19.0 アップグレードガイド（前版、2026-12-25。`base64.encode_url_bytes`/`decode_url_bytes`、base64/hex エンコード最適化、`API-STD 603/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.17-len-0.18.md`](docs/vi/nang-cap-0.17-len-0.18.md) — 0.17 → 0.18.0 アップグレードガイド（前版、2026-12-25、ベトナム語。`http.get_resp_bytes`/`get_resp_bytes_timeout` バイナリ GET status+headers+body、`base64` デコード −76%、`601/35`。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.15-len-0.16.md`](docs/vi/nang-cap-0.15-len-0.16.md) — 前版アップグレードガイド 0.15 → 0.16.0（2026-12-25。`http.get_bytes*` sync+async、`http.parse_multipart`（`filename*`/obs-fold/CTL）、json/toml/stream 最適化、INI 修正、lint `--fix` L003、固定定数チェック、fuzz/soak。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.14-len-0.15.md`](docs/vi/nang-cap-0.14-len-0.15.md) — 前版アップグレードガイド 0.14 → 0.15.0（2026-12-21。`select:`、`Error.kind`/`code`、`std/sync` 26 関数、HTTP SSE/drain、シグナル/キャンセル、プラグイン stress、wasm。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.13-len-0.14.md`](docs/vi/nang-cap-0.13-len-0.14.md) — 0.13 → 0.14.0 アップグレードガイド（2026-12-19 リリース、ベトナム語。7 つの一級時刻型、63 の `std/time` 関数、`v0.14.0: 565/34`、DST gap/fold、IANA tzdb + 33 ゾーン内蔵フォールバック、method sugar、TOML local date-time。追加型で互換性破壊なし）。
- [`docs/vi/nang-cap-0.12-len-0.13.md`](docs/vi/nang-cap-0.12-len-0.13.md) — 履歴：0.12 → 0.13.0 アップグレードガイド（2026-12-19 リリース。`ref[T]`/`weak[T]` 実装、`defer`、API-STD 502/34、`vis lint`、JUnit/SARIF/snapshot、REPL/LSP auto-import、プラグイン ABI v3、`cap[Env]`/`cap[Term]` 強制、`std/time` IANA/DST、遅延 stream adapter、`Default`/`Ord`/`Hash` derives、`vis run --profile` を掲載）。
- [`docs/SPEC.md`](docs/SPEC.md) および [`docs/SPEC-lex.md`](docs/SPEC-lex.md) — 語彙、構文、型システム、権限、CLI に関する規範仕様。
- [`editors/vscode/README.md`](editors/vscode/README.md) — VS Code 拡張機能の導入と設定。

---

## ソースからのコンパイル

リポジトリから直接ビルドする場合は、**Rust `1.100.1`** が必要です（リポジトリは [`rust-toolchain.toml`](rust-toolchain.toml) で固定しています。導入は <a href="https://rustup.rs" target="_blank" rel="noopener noreferrer">rustup.rs</a> を参照してください）。

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run web/server/static/content/examples/xin-chao.vis
```

Windows では、本節の `sh` コマンドを **Git Bash** または **WSL** で実行してください（PowerShell は `./` 形式の sh スクリプトを直接解釈しません）。

リリース用バイナリをパッケージします（内部テスト用バイナリは含みません）。

```sh
./bin/vis-release
```

公式リリース資産を署名付きで組み立てる場合は、リリース資産スクリプトで `--require-sign --sign` を指定します（`--require-sign` は `visup` のフラグではなく、リリース資産スクリプトのフラグです。署名が必要な場面で署名欠落を fail-closed にします）。

```sh
./bin/vis-release-assets --require-sign --sign
```

### リポジトリ構成とコントリビューション

- `crates/` — メインワークスペースの Rust クレート 24 個（`0.91.0`、2026-12-30 リリース）、5 層 DAG アーキテクチャ、`unsafe` 0 件。
- `vis-host-wasm/` — WASI ランナー（`wasm32-wasip1`）用の独立ワークスペース。
- `bin/` — 開発・リリース用ツール群（`vis`、`vis-dev`、`vis-release`、`vis-targets` など）。
- `docs/`、`web/server/static/content/examples/`、`test/`、`editors/vscode/` — 仕様、例、テスト一式、VS Code 拡張機能。

PR を提出する前に、必須ゲート `./vis-dev gate --fast` を実行し、[`CONTRIBUTING.md`](CONTRIBUTING.md) および [`AGENTS.md`](AGENTS.md) を確認してください。README 内の ViScript コードブロックは、GitHub 上での暫定的なシンタックスハイライトのために `python title="ViScript"` フェンスを使用しており（[`infra/linguist/`](infra/linguist/) を参照）、`python3 test/readme-examples.py` により自動検証されます。

## ライセンス

ソースコードはデュアルライセンス **MIT OR Apache-2.0** で公開されています。

[`resources/brand/`](resources/brand/) 内のロゴ、ワードマーク、ブランド資産は上記 2 つのライセンスの対象には**含まれません**。詳細は [`TRADEMARKS.md`](TRADEMARKS.md) を参照してください。
