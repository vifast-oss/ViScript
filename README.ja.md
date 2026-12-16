<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <a href="README.md">Tiếng Việt</a> · 🇬🇧 <a href="README.en.md">English</a> · 🇯🇵 <strong>日本語</strong> · 🇨🇳 <a href="README.zh.md">简体中文</a> · 🇰🇷 <a href="README.ko.md">한국어</a>
</p>

# ViScript

**現代的で安全、すぐに使い始められるプログラミング言語――Pythonのように簡潔な構文、Rustのように厳格な静的型検査、ベトナム語での名前付けとエラー診断をサポートします。**

バージョン：**`v0.8.0`** · 現在の公開版（2026-12-17） · 旧版 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.7.0" target="_blank" rel="noopener noreferrer"><code>v0.7.0</code></a> · ポインタなし、`unsafe`なし、クラス継承なし · `vis run`という1つのコマンドで実行します。

Webで今すぐ試す（プレイグラウンド、REPL、ミニゲーム、23課のツアー）：<a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · 最新リリース版のダウンロードは <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a> から。

---

## 1. インストール

最速の方法は、バージョン管理ツール **`visup`** をインストールすることです――公式リリース版を自動でダウンロードし、SHA-256による必須の検証を行い、`vis`コマンドをインストールします（Rustのインストールや自己コンパイルは不要です）。

### LinuxとmacOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

インストーラは自動で`visup`をインストールし、stableチャンネルの最新ツールチェーンをダウンロードしてデフォルトに設定します。
新しい`PATH`を有効にするためターミナルを再起動してください（インストーラは`$SHELL`に応じて`~/.zshrc`または`~/.bashrc`/`~/.profile`を選び、読み込みコマンドも表示します）。
または、現在のターミナル用に`export PATH="$HOME/.vis/bin:$PATH"`を追加してください。いつでも同じ1行を再実行すれば、`visup`とツールチェーンの両方を更新できます（`visup self update` + `visup update stable`）。

### Windows（PowerShell）

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*（`install.ps1`を実行した後、新しい`PATH`を有効にするためPowerShellを再起動するか、`$env:USERPROFILE\.vis\bin`を`PATH`に追加してください。更新するには上の2行を再実行してください。）*

> **ViScriptを初めて使う方へ？** [クイックスタート](docs/ja/getting-started.md)をお読みください――インストールから初めてのプログラムまで5分で、終了コードの表と、知っておくべき実際の制限付きです。

### インストール後の確認

```sh
vis --version     # vis 0.8.0
visup --version   # visup 0.8.0 (+net-sig) (+embedded-key 6b8cd006…)
```

### VS Code拡張機能（オプション）

<a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.8.0" target="_blank" rel="noopener noreferrer">GitHub リリース <code>v0.8.0</code></a> からファイル`viscript-0.8.0.vsix`をダウンロードしてインストールすると、構文の色付け、自動補完（`.`の後でも）、定義への移動、`vis lsp`経由の即時エラー報告が利用できます：

```sh
code --install-extension viscript-0.8.0.vsix
```

> **オフラインでインストールする、またはバイナリを直接ダウンロードする：** <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.8.0" target="_blank" rel="noopener noreferrer">GitHub リリース <code>v0.8.0</code></a> のリリースファイル、[`docs/VISUP.md`](docs/VISUP.md) のガイド、または[ソースからのコンパイル](#ソースからのコンパイル)をご覧ください。macOS用バイナリはAppleによる正式なコード署名がされていません。ブラウザでダウンロードした際にGatekeeperにブロックされた場合は、`xattr -d com.apple.quarantine <visへのパス>`で隔離を解除してください。

---

## 2. 60秒で使い始める

### 方法1 - `.vis`ファイルをすぐ実行する

`hello.vis`ファイルを作成します：

```python title="ViScript"
let name = "ViScript"
print("こんにちは、{name}！")
```

実行します：

```sh
vis run hello.vis
```

```text
こんにちは、ViScript！
```

### 方法2 - REPLで直接試す

```sh
vis repl
```

式を入力すればすぐ実行できます。型を表示するには`:type <式>`、コマンドを表示するには`:help`、終了するには`:quit`を使います。

**インストールなしでブラウザで試す**：`bin/vis-web-build --apply`でプレイグラウンドをビルドし、ブラウザで`web/dist/`を開きます（プレイグラウンドはタブ内でWASMを実行し、[`web/server/static/examples.json`](web/server/static/examples.json) に用意されたレッスンが付属しています）。

### 方法3 - 完全なプロジェクトを作成する

```sh
vis new my-app
cd my-app
vis run               # プログラムを実行（vis.toml の entry `src/main.vis`）
vis check             # 実行せずに構文と型を検査
vis test              # テストスイートを実行（tests/smoke.vis）
vis bench             # bench fn を計測
vis fmt --write .     # ソースの書式を整える
```

---

## 3. 日常的な使い方ガイド

### コマンドライン引数の渡し方

プログラムへの引数は`--`の後に置き、`main(args: list[str])`で受け取ります：

```python title="ViScript"
fn main(args: list[str]):
    let name = args.get(0) ?? "あなた"
    print("こんにちは、{name}！")
```

```sh
vis run hello.vis -- あおい
vis hello.vis -- あおい            # 自動ルーティング: `vis run hello.vis -- あおい` と同じ
```

### コード断片を素早く実行する

`vis run -e '<コード>'`は、ファイルを作らずバイトコードキャッシュを使わずに、インラインのソースコードを実行します：

```sh
vis run -e 'print("こんにちは、ViScript！")'
vis run --interp -e 'print(1 + 2)'   # HIR インタプリタエンジン（参照/デバッグ）
```

スクリプトファイル内の1行目`#!...`は`#`コメントと同様に無視されるため、shebangを使うことができます：

```python title="ViScript"
#!/usr/bin/env vis
fn main():
    print("直接実行します")
```

```sh
chmod +x hello.vis
./hello.vis
```

### バイトコードVM（デフォルト）と`--interp`

デフォルトでは`vis run`/`vis test`/`vis bench`は**バイトコードVM**上で実行されます（インタプリタエンジンより4～19倍高速で、次回実行のためにバイトコードキャッシュを自動保存します）。HIRインタプリタ（リファレンス／デバッグ用エンジン）で実行するには`--interp`を追加してください。旧フラグ`--vm`は削除されました（未知のフラグとして終了コード2）。

```sh
vis run hello.vis
vis run --interp hello.vis   # 参照エンジン（低速）
```

### `cap[...]`権限による安全なファイルの読み書き

`v0.1.0`以降、ViScriptは**デフォルトで権限保護を有効にします（`--strict-caps`）**。プログラムは、`main`に権限`cap[...]`を宣言していない限り、勝手にファイルを読み書きしたりネットワークを呼び出したりできません：

```python title="ViScript"
use std/fs

fn main(du_lieu: cap[Dir] @ p"./data") -> Result[(), Error]:
    let noi_dung = fs.read("./data/ghi-chu.txt")?
    print(noi_dung)
    Ok(())
```

`./data/ghi-chu.txt`がある状態で実行するか、`--grant`で権限の基点`du_lieu`を拡張してください（ここでは`.`とし、コード内の`./data/...`というパスがcapの中に収まるようにします）：

```sh
vis run doc.vis
vis run doc.vis --grant du_lieu=.
```

- プログラムが実行前にどのような権限を要求するかを確認したい場合：`vis run --dry doc.vis`。
- 素早く試作するスクリプトを書くときに権限チェック機構を一時的に無効にしたい場合：`--no-strict-caps`を追加してください（警告だけを表示する場合は`--audit-caps`）。
- Linuxでは、`--sandbox`を追加するとLinuxカーネルのLandlockによるファイルシステム隔離レイヤーを有効にできます。

### エラーをその場で理解して修正する

コンパイル時および実行時のすべてのエラーには、明確なコード`VSxxxx`が付いています：

```text
prog.vis:3:7: error VS0414: 演算子`+`：`str`と`int`の型/単位が一致しません
```

詳細な解説を調べます（ベトナム語、English、日本語をサポート）：

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

### パッケージ管理（`vis add`、`vis pkg`）とバージョン管理（`visup`）

```sh
vis add <name>[@<req>]          # vis.toml + vis.lock に追加しストアへ取得
vis add github:user/repo@v0.2.0 # GitHub から直接（レジストリ不要）
vis remove <name>               # パッケージを削除し vis.lock を更新
vis sync                        # vis.toml + vis.lock を $VIS_HOME/store に同期
vis update                      # 既存制約の範囲で更新
vis pkg vendor                  # オフライン用に ./vendor へコピー
vis pkg verify                  # manifest/tree の整合性（署名があれば署名も）を検証
vis pkg pack | publish | keygen # パッケージ化、Sparse Index へ公開、鍵生成

visup install stable            # visup-channel2 からツールチェーンをインストール
visup check                     # チャンネルの最新版を確認
visup update                    # 更新（最新なら冪等）
visup self update               # visup 自体を更新
visup doctor                    # VIS_HOME／ツールチェーン／shim を診断
visup show                      # 使用中の vis バージョンを表示
```

`visup` のデータは単一の `$VIS_HOME`（既定 `~/.vis`）に置かれます。プロジェクトのツールチェーンは
`vis.toml` の `[toolchain] vis = "..."` で固定します。詳細: [`docs/VISUP.md`](docs/VISUP.md)。

### よく使うコマンドのまとめ

| コマンド | 用途 |
|---|---|
| `vis run [フラグ] <ファイル.vis> [-- 引数…]` | プログラムを実行する（デフォルトは**VM**。`-e <コード>`、`--interp`、`--stdin`、`--time`、`--grant`、`--dry`、`--sandbox`、`--workers N`） |
| `vis <ファイル.vis\|.vish\|.visb> [-- 引数…]` | `vis run`として自動振り分けする |
| `vis check [--stdin] [--json] <ファイル…>` | 実行せずに構文と型をチェックする |
| `vis test [--interp] [--filter <名前>] [パス]` | `test fn`関数とフィクスチャを実行する（デフォルトは**VM**） |
| `vis bench [--interp] [--filter <名前>] [--list] [--json] [パス]` | `bench fn`マイクロベンチマークを計測（デフォルト**VM**、プロセス内計時） |
| `vis add <spec> … \| vis remove <名前> \| vis sync \| vis update` | パッケージの追加・削除・同期・更新（`vis.toml` + `vis.lock` v4） |
| `vis fmt [--write\|--check [--diff\|--stat\|--json\|--list]] <ファイル\|ディレクトリ>` | ソースコードを整形する（`--normalize-space`、`--normalize-use`をサポート） |
| `vis new <ディレクトリ> [--template bin\|lib\|http\|cli\|etl]` | サンプルプロジェクト構成を素早く作成する（`vis.toml`、`.gitignore`、`src/`、`tests/smoke.vis`付き） |
| `vis init [--lib\|--bin]` | 現在のディレクトリに`vis.toml` + `.gitignore`を初期化（ソースは上書きしない） |
| `vis watch [--once] <check\|run\|test> <ファイル> [-- 引数…]` | ファイルが変更されたら自動で再実行する（ポーリング、デバウンス） |
| `vis bundle <ファイル.vis> [-o 出力.visb] [--force]` | モジュールグラフ全体を1つの`.visb`ファイルにパッケージする |
| `vis repl` | 1行ずつ対話的に実行できる環境を開く |
| `vis explain [--lang vi\|en\|ja\|zh\|ko\|all] <VSxxxx>` | エラーコードの詳細を解説する（5言語） |
| `vis doc <パス\|--std> [--format md\|json\|html] [--out <ディレクトリ>] [--module <名前>] [--public-only]` | `##`注釈からMarkdown/JSON/HTMLドキュメントを生成、または`std.*`を照会 |
| `vis pkg <コマンド>` | レジストリ公開・管理（`pack`、`publish`、`vendor`、`list`、`tree`、`outdated`、`verify`、`keygen`、`gc`） |
| `vis cache [--path\|--clear]` | バイトコードキャッシュを表示する、または削除する |
| `vis version [--json]` | `vis`／ツールチェーンのバージョンを表示する（CI用のJSON） |
| `vis plugin check\|run <plugin.wasm>` | WASIプラグインをチェック／実行する |
| `vis lsp --stdio` | エディタ向けにLanguage Serverを起動する |
| `vis doctor [--json]` | 環境情報とビルド機能をチェックする |

---

## 4. 5分で構文を速く学ぶ

以下のすべてのコード断片は完全なViScriptプログラムです（`test/readme-examples.py`で自動テストされています）――`.vis`ファイルにコピーして`vis run`で実行してください。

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

> 関数本体の最後の行は自動的に戻り値になります（`return`は不要です）。インデントはスペース4つを使います。

### ループ、リスト、集合`set`、`map`、`stream`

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

# stream[T]: 遅延プル処理（中間リストなし）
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

> `0..3`は`0, 1, 2`です。`3`も含めたい場合は`0..=3`と書きます。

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

> `class`や継承はありません。`with`は元のレコードを変更せずに新しいレコードを作成します。`match`はすべての分岐を網羅するよう強制されます。

### 欠け得る値（`T?`）とエラー処理（`Result`）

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

> `/`は常に`float`を返します（`7 / 2 == 3.5`）。`//`は整数除算です（`7 // 2 == 3`）。数値を強制変換するには`int(x)` / `float(x)`を、文字列については`str.parse_int` / `str.parse_float`を使ってください。

### 組み込みの単位とJSON

```python title="ViScript"
use std/json

type Loan:
    name: str
    amount: int

print(1kb + 1kib)     # サイズ: 異なる単位の加算（例 1kb + 1h）はコンパイルエラー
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

### `async`、`spawn`、チャネル`chan`による並行処理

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

### ファイル内にそのままテストを書く

```python title="ViScript"
fn cong(a: int, b: int) -> int:
    a + b

test fn cong_so_duong():
    assert cong(1, 2) == 3

test fn cong_so_am():
    assert cong(-1, -2) == -3
```

`vis test cong.vis`を実行します：

```text
TAP version 13
1..2
ok 1 - cong_so_duong
ok 2 - cong_so_am
```

### 初心者向けの短い注意点

| 混同しやすいもの | ViScriptでの正しい書き方 |
|---|---|
| `let`変数への再代入 | `let`は不変です。値を変えたい場合は`var`を使います |
| `1 < x < 10` | 明示的に`1 < x and x < 10`と書きます |
| `7 / 2`が整数になる | `/`は常に`float`になります（`3.5`）。整数除算には`//`を使います（`3`） |
| 範囲外の`ds[9]` | トラップではなく`T?`を返す`ds[9]?`または`ds.get(9)`を使います |
| 分岐が不足した`match` | すべての分岐を列挙するか、`_`を追加しなければなりません |
| ファイルアクセスで`VS0604`が報告される | `--strict-caps`がデフォルトで有効になっています――`main`に`cap[Dir]`を宣言するか、素早く試すときは`--no-strict-caps`を使ってください |

### クイックリファレンス：ViScript ↔ Python ↔ Rust

| タスク | ViScript | Python | Rust |
|---|---|---|---|
| 不変／可変の変数 | `let x = 1` / `var x = 1` | `x = 1` | `let x = 1;` / `let mut x = 1;` |
| 関数 | `fn f(x: int) -> int:` | `def f(x):` | `fn f(x: i64) -> i64 { }` |
| 条件分岐 | `if` / `elif` / `else:` | 同じ | `if` / `else if` / `else` |
| ループ | `for i in 0..3:` | `for i in range(3):` | `for i in 0..3 { }` |
| 集合 | `[1, 2]` / `set{1, 2}` / `{"a": 1}` | `[1, 2]` / `{1, 2}` / `{"a": 1}` | `vec![]` / `HashSet` / `HashMap` |
| データ型 | `type U:` / `enum S:` | `@dataclass` / `Enum` | `struct U` / `enum S` |
| 欠けている値とエラー | `int?`, `None`, `??` / `Result[T, E]`, `?` | `int \| None` / `try/except` | `Option<i64>` / `Result<T, E>` |
| 文字列の書式 | `"こんにちは {name}さん, {x:.2}"` | `f"こんにちは {name}さん, {x:.2f}"` | `format!("こんにちは {name}さん, {x:.2}")` |

---

## 5. 対応プラットフォームと標準ライブラリ

| プラットフォーム | サポートレベル（`v0.8.0`） |
|---|---|
| **Linux `x86_64`** | **Tier 1** ― `.tar.gz`パッケージ、`visup`、Landlock `--sandbox`あり |
| **Windows `x86_64`** | **Tier 1** ― `.zip`パッケージ、`visup.exe`（Landlockではなくパスベースの`FsGuard`で権限をチェック）。CSPRNG `crypto.*`は`v0.7.0`以降`ring::rand::SystemRandom`（`windows-csprng`フィーチャー）を使用。旧版はトラップ`VS0604` |
| **macOS `arm64`および`x86_64`** | **Tier 1** ― `.tar.gz`パッケージ、`visup`（Landlockなし。x86_64版はRosettaでスモークテスト済み） |
| **WASI (`wasm32-wasip1`)** | preopenスコープ付きランナー（`vis-host-wasm`） |

**標準ライブラリ（`API-STD = 461`、29モジュール、`v0.8.0`。`v0.7.0`リリースは457で凍結、`ST-975/VD-922`で4関数追加。`ST-878/VD-904`で`time.monotonic_ns`、`assert_eq`/`assert_ne`/`assert_err`、`bench fn`/`vis bench`、`ST-873/VD-897`で`fs.read_raw`/`write_raw`、`proc.run_out`/`run_with_out` + `ProcOut`、Windows CSPRNG、`ST-874/VD-898`で`fs.read_lines_stream`、`csv.stream`、`json.decode_lines_stream`を追加）：** `std.fs`（read_json/write_json/write_lines、remove_dir/remove_all、`modified`、`copy_all`、`replace`、実体の`bytes`を使う`read_raw`/`write_raw`付き）、`std.path`、`std.str`（`parse_int_or`/`parse_float_or`/`parse_bool_or`、`remove_prefix`/`remove_suffix`、Unicodeスカラー単位の`slice`、Unicode `is_alphabetic`、`escape_html`付き）、`std.list`（`insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`付き。frequency/group_by/partition + sort_desc/sort_by_desc + reduce + `slice` + `first`/`last`/`stdev`/`count`/`take_while`、`std.map`（insert/invert/filter/get/from_entries付き）、`std.json`（`decode_lines`/`encode_lines` NDJSON付き）、`std.time`（UTC ISO-8601 + カスタム`format`、`sleep_ms`は同期専用、`parse_duration`/`format_duration`、`parse_with`、`weekday`/`add_days`/`parts`）、`std.crypto`（SHA-256/SHA-512、HMAC-SHA256/512、`ct_eq`、hex、`random_bytes`/`random_token`/`uuid_v4`。CSPRNGはUnixで`/dev/urandom`、Windowsで`windows-csprng`フィーチャー経由の`ring`、WASIは`VS0604`トラップ）、`std.hash`（CRC-32 IEEE）、`std.net`、`std.http`（HTTP/1.1キープアライブおよびHTTP/2、TLS、`gzip`、`request`/`post`/`put`/`patch`/`delete`、`HttpResp`、`serve`/`serve_once`/`resp`/`resp_bytes`/`json`、`get_json`/`get_json_timeout`）、`std.sqlite`（`as_int`/`as_str`/`as_float`、`row_maps`付き）、`std.math`（純粋なf64/i64。gcd/lcm/is_prime。signum/is_finite。atan/cbrt/tanh。`min_int`/`max_int`/`clamp_int`/`signum_int`）、`std.base64`（標準 + URL-safe）、`std.env`（get/has/vars/os/arch/home_dir/temp_dir/get_or/require/parse）、`std.io`（eprint/eprintln/is_tty/read_stdin）、`std.rand`（seeded/int/float/bool/bytes/uuid/choice/shuffle。決定的PRNG、CSPRNGではない）、`std.url`（encode/decode/parse/parse_query/build_query/join）、`std.csv`（RFC 4180のparse/encode、`column_index`/`column`/`records`/`encode_records` + カスタム区切り文字のparse_with/encode_with）、`std.regex`（`regex-lite`経由のis_valid/is_match/find/find_all/group/replace_first/replace_all/split/captures/captures_all/escape）、`std.proc`（外部プログラム向けのrun/run_with、引数のみ（argv-only）、stdout/stderr/code/okをマップで返す。`run_with`はcwd + envも追加で設定する。`run_out`/`run_with_out`は`ProcOut{code:int, stdout:str, stderr:str}`レコードを返す。`pid`/`exit`）、`std.bytes`（本物の`bytes`型に対するlen/slice/concat/from_str/from_list/from_hex/to_str/hex/list/starts_with/ends_with/index_of。`slice`はPython形式、`to_str`は厳格なUTF-8）、`std.json`ヘルパー（`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null/pointer/merge_patch` + `get_path_str/int/bool/float/list/map` + `set_path`/`remove_path`/`set_pointer`/`remove_pointer`および型付きの`pointer_str/int/bool/float`）、`std.toml`（decode/encodeのサブセット：テーブル、ドット記法キー、テーブルの配列、string/number/array/inline table。date/timeは未サポート）、`std.args`（parse/help：仕様`long|short:kind=default`、`Json`ツリーを返す。`--`、`--k=v`、`-sV`、短いフラグの結合に対応）、`std.log`（debug/info/warn/error/with_fields。`VIS_LOG_LEVEL`によるフィルタ、`VIS_LOG_FORMAT=text|json`、stderrへの出力、タイムスタンプなし）、`std.ini`（フラットな`section.key`形式のINIのparse/encode、コメント`;`/`#`、クォート + エスケープ）、`std.semver`（SemVer 2.0.0のis_valid/compare。`compare`はビルドメタデータを無視する）、`std.bit`（7ビット演算`band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr`）、`std.term`（`supports_color`/`paint`/`table`/`width`）。完全なシグネチャ（`fs.read_lines_stream`/`temp_dir`/`temp_file`、`proc.spawn`、`csv.stream`、`json.decode_lines_stream`、`bytes`の12個のエンディアン関数、`sqlite.transaction`/`as_bool`/`row_map`、`time.monotonic_ns`を含む）：`vis doc --std`または[`docs/thu-vien-chuan.md`](docs/thu-vien-chuan.md)。

---

## 6. さらに学ぶ・ドキュメント

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md) ― ViScript ↔ Python ↔ Rust ↔ TS/JSの詳細リファレンス表。
- [`web/server/static/content/examples/`](web/server/static/content/examples/) ― 実行可能な例：`xin-chao.vis`、`var-vong-lap.vis`（var/範囲）、`ham.vis`、`danh-sach.vis`、`danh-sach-nang-cao.vis`（min_by/max_by/count/remove_at）、`don-vi.vis`、`test.vis`、`bao-cao-lop.vis`、`cli-chao.vis`、`csv-join.vis`、`args-log.vis`（args+log+env）、`toml-config.vis`（TOML+merge_patch）、`tsv-report.vis`（CSV区切り文字TSV）、`etl-sqlite.vis`（CSV→SQLite）、`log-analyzer.vis`（regex captures）、`version-gate.vis`（SemVer gate）、`bao-cao-so.vis`（group_by + math）、`json-cau-hinh.vis`（fs/JSON）、`chuoi-unicode.vis`（Unicodeスカラー）、`tong-hop.vis`（reduce + sort_desc + map.invert）、`ten-tieng-viet.vis`（アクセント付きベトナム語の名前）、`ban-ghi-with.vis`（type + with）、`enum-match.vis`（enum/match）、`ket-qua-result.vis`（Result + ?）、`closure-ham-bac-cao.vis`（closure/set）、`bat-dong-bo-async.vis`（async/await + spawn）、`trait-impl.vis`（trait/impl）、`dyn-trait.vis`（dyn Trait）、`kenh-chan.vis`（chan）、`duong-dan.vis`（path）、`chuoi-bao-cao.vis`（str）、`json-sua.vis`（JSON patch）、`csv-tong-hop.vis`（CSV）、`url-truy-van.vis`（URL）、`thoi-gian.vis`（time）、`bytes-bam.vis`（bytes/SHA-256/base64）、`thong-ke.vis`（list/map）、`mang-echo.vis`（net loopback）、`tep-walk.vis`（fs walk/glob）、`don-thu-muc.vis`（fs remove_dir/remove_all）、`http-get.vis`（http client + mock）、`sqlite-giao-dich.vis`（transaction + NULL）。タスク別目次：[`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md)。
- [`docs/VISUP.md`](docs/VISUP.md) ― `visup`によるインストール、バージョン切り替え、署名検証、オフライン利用の完全ガイド。
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) ― 12のマイクロベンチマークでViScript（interp/VM）とPython 3およびRustを比較した測定結果と、再現方法。
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) ― 公開版`v0.8.0`の安定性契約（2026-12-17リリース。SemVer `0.x`）。
- [`docs/SPEC.md`](docs/SPEC.md) および [`docs/SPEC-lex.md`](docs/SPEC-lex.md) ― 語彙、構文、型システム、権限、CLIに関する完全な規範仕様。
- [`editors/vscode/README.md`](editors/vscode/README.md) ― VS Code拡張機能のインストールと設定。

---

## ソースからのコンパイル

リポジトリから直接ビルドしたい場合は（**Rust `1.100.1`** が必要です――リポジトリは[`rust-toolchain.toml`](rust-toolchain.toml)で固定し、<a href="https://rustup.rs" target="_blank" rel="noopener noreferrer">rustup.rs</a> からインストールします）：

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run web/server/static/content/examples/xin-chao.vis
```

Windowsでは、この節の`sh`コマンドを**Git Bash**または**WSL**で実行してください（PowerShellは`./`形式のshスクリプトを直接理解しません）。

リリース用バイナリをパッケージします（内部テスト用バイナリは含みません）：

```sh
./bin/vis-release
```

### リポジトリ構成とコントリビューション

- `crates/` ― メインワークスペースのRustクレート24個（`0.8.0`、2026-12-17リリース）、5層DAGアーキテクチャ、`unsafe` 0個。
- `vis-host-wasm/` ― WASIランナー（`wasm32-wasip1`）用の独立ワークスペース。
- `bin/` ― 開発・リリース用ツール一式（`vis`、`vis-dev`、`vis-release`、`vis-targets`、…）。
- `docs/`、`web/server/static/content/examples/`、`test/`、`editors/vscode/` ― 仕様、例、テスト一式、VS Code拡張機能。

PRを送る前に、必須ゲート`./vis-dev gate --fast`を実行し、[`CONTRIBUTING.md`](CONTRIBUTING.md)と[`AGENTS.md`](AGENTS.md)をお読みください。README内のViScriptコードブロックは、GitHubで一時的に色付けするためフェンス`python title="ViScript"`を使い（[`infra/linguist/`](infra/linguist/) を参照）、`python3 test/readme-examples.py`で自動チェックされます。

## ライセンス

ソースコードはデュアルライセンス **MIT OR Apache-2.0** で公開されています。

[`resources/brand/`](resources/brand/) 内のロゴ、ワードマーク、ブランドリソースは上記2つのライセンスの範囲には**含まれません**――[`TRADEMARKS.md`](TRADEMARKS.md)をご覧ください。
