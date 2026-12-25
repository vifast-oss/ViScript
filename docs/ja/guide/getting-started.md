<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript 入門ガイド

[Tiếng Việt](../../vi/guide/getting-started.md) · [English](../../en/guide/getting-started.md) · **日本語** · [简体中文](../../zh/guide/getting-started.md) · [한국어](../../ko/guide/getting-started.md)

## 1. 目的と適用範囲

本書は、ViScript の最小限の導入手順、最初のプログラムをコンパイルおよび実行する方法、日常的に用いる運用コマンド、ならびに利用開始時に留意すべき既知の制約を示すものである。本書の内容は、安定版リリース `v0.36.0`（2026-12-25、タグは `v0.36.0` のみで `1.0.0` ではありません）に適用される。

## 2. 前提条件

- オペレーティングシステム: Linux、macOS、または Windows（PowerShell）。
- インストーラを取得するためのネットワークツール（Linux/macOS では `curl`、Windows では PowerShell）。
- 配布済みバイナリを利用する場合、Rust ツールチェーンの導入は不要である。
- `visup` の既定インストール先ディレクトリ（Linux/macOS では `~/.vis/`）への書き込み権限。

## 3. インストール手順

インストーラ `visup` は公式リリースを取得し、SHA-256 チェックサムによる検証を必須として実施したうえで、`vis` コマンドを `PATH` に配置する（`--no-modify-path` を指定した場合を除く）。

### 3.1. Linux および macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

インストーラは次の処理を行う。(i) `visup` をインストールする。(ii) `stable` チャンネルの最新ツールチェーンを取得する。(iii) 取得した版を既定値として設定する。インストール完了後は、更新された `PATH` を反映するために新しいターミナルセッションを開く（インストーラは `$SHELL` に応じて `~/.zshrc`、`~/.bashrc`、または `~/.profile` を選択する）。あるいは、現在のセッションで環境変数を読み込む。

```sh
export PATH="$HOME/.vis/bin:$PATH"
```

確認:

```sh
vis --version     # vis 0.36.0
visup --version   # visup 0.36.0
```

最新版へ更新するには、上記のインストールコマンドを再実行する（インストーラは `visup` とツールチェーンの双方を更新する）。または、次のコマンドを実行する。

```sh
visup update stable
visup default stable
```

### 3.2. Windows（PowerShell）

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

更新された `PATH` を反映するために PowerShell を開き直し、`vis --version` で確認する。

プラットフォームに関する注記: Windows では、`crypto.random_bytes`、`crypto.random_token`、`crypto.uuid_v4` は `ring::rand::SystemRandom`（`windows-csprng` feature）を用いて実装される。WASI 環境、または対応する feature が有効でない環境では、当該呼び出しは trap `VS0604` を発生させる。Windows 上の WASI ランタイムは、現時点では評価対象外である。

> **macOS:** リリースは `arm64` および `x86_64` のアセットを提供しており、上記と同一の手順でインストールできる。配布バイナリは Apple による正式な公証を受けていない。ブラウザ経由で取得したバイナリが Gatekeeper により阻止された場合は、`xattr -d com.apple.quarantine <vis へのパス>` により隔離属性を除去する。オフライン環境で導入する場合は、対象プラットフォームに対応するバイナリを含むディレクトリを指定して `--from-dir` / `-FromDir` を用いる。

## 4. 最小プログラム

`hello.vis` を作成する。

```vis
let name = "ViScript"
print("こんにちは、{name}！")
```

実行する。

```sh
vis run hello.vis
```

期待される出力:

```text
こんにちは、ViScript！
```

### 4.1. 初回利用時に把握すべき意味論上の特性

- **暗黙の `null` は存在しない:** 値の欠如は `T?` 型で表現され、`Some`/`None` により明示的に処理する。
- **データと振る舞いのモデル:** データは `type` で宣言し、振る舞いは `impl` により付与する。クラスおよび継承は用いない。
- **並行処理:** `spawn`/`await` と `chan` チャネルを組み合わせて用いる。
- **Unicode 識別子:** 変数名および関数名には、ベトナム語の声調記号付き文字を含む Unicode 識別子を使用できる。
- **標準ライブラリの命名:** 標準ライブラリのモジュールは `std/*` 名前空間を用いる（例: `use std/math`）。

課題指向の実行可能な教材はツアーで参照できる: <https://viscript.vifast.org/guide/tour>。

### 4.2. 簡易な試行

- REPL（ファイル作成は不要）: `vis repl`（型を確認するには `:type <式>`、終了するには `:quit` を入力する）。
- ブラウザ上の Playground: `bin/vis-web-build --apply` でビルドし、`web/dist/` を開く（公開デプロイ: <https://viscript.vifast.org/>）。

ソースリポジトリを clone 済みの環境で、同梱例を実行する場合:

```sh
vis run web/server/static/content/examples/xin-chao.vis   # Xin chào, ViScript!
vis run web/server/static/content/examples/ham.vis        # Chào Minh, hẹn gặp lại! + 49
```

## 5. 日常的に用いるコマンド

| コマンド | 機能 |
|---|---|
| `vis run <file.vis>` | プログラムをコンパイルして実行する。 |
| `vis check <file...>` | 実行せずに構文および静的型を検査する。 |
| `vis fmt <file>` | 正規化された書式のソースを出力する（上書きは `--write`、検証は `--check`）。 |
| `vis test` | 現在のディレクトリまたはプロジェクトのテストを実行する。 |
| `vis watch <check\|run\|test> <file...>` | ファイルまたはディレクトリの変更時に自動再実行する（CI では `--once`）。 |
| `vis bundle <file.vis> -o <out.visb>` | 複数ファイルを配布用の単一 `.visb` にパッケージ化する。 |
| `vis new <directory>` | サンプルプロジェクトを生成する（`vis.toml`、`src/`、`tests/smoke.vis`）。 |
| `vis init [--lib\|--bin]` | 既存ディレクトリに `vis.toml` と `.gitignore` を初期化する。 |
| `vis doc <path\|--std>` | `##` ドキュメントコメントから文書を生成するか、`std/<module>` の関数を参照する（`use std/<module>` + `<module>.<fn>`）。 |
| `vis explain <VSxxxx>` | 診断コードを解説する。 |
| `vis --help` | ヘルプを表示する（stdout、終了コード 0）。 |

## 6. 終了コードの規約

| コード | 運用上の意味 |
|---:|---|
| `0` | 正常終了。 |
| `1` | 診断が報告された（check/compiler）、`main` が `Result.Err` を返した、テストが失敗した、または `fmt --check` が未整形を検出した。 |
| `2` | CLI の誤用（`run` 時の構文/型エラーを含む）、またはケーパビリティ拒否（`VS0604`）。 |
| `3` | サンドボックスカーネルを強制できない（ケーパビリティ拒否自体は `2`/`VS0604` として報告される）。 |
| `4` | `--sandbox-check` が LSM 状態を読み取れない。 |
| `101` | 実行時トラップ（例: `assert` の失敗、ゼロ除算）。 |
| `130` | REPL における Ctrl-C による利用者中断。 |

注記: `fn main() -> int` が `3` を返した場合でも、プロセスの終了コードは `0` のままである。戻り値の整数はプロセス終了コードとして解釈されない。`main` から `Result::Err` を返した場合にのみ終了コード `1` となる。特定のプロセス終了コードで終了させるには、`proc.exit(code)` を用いる。

## 7. 既知の制限事項（留意点）

- **厳格ケーパビリティモード（strict-caps）:** 既定では、プログラムは `cap` により宣言された範囲内でのみ読み取り・書き込み・ネットワークアクセスを行える。任意のファイルを用いた迅速な試行には、一時的に `vis run --no-strict-caps <file>` を用いることができるが、`use pkg/...` を含むプログラムでは警告が出力される。
- **文単位の構文回復:** パーサは 1 回の実行で複数の独立したエラーを報告し得る。報告順に修正することが望ましい。
- **`"..."` 文字列内の JSON:** `{` は補間の開始として扱われ、`:` は書式指定子として解釈される場合がある。そのため、`"{\"a\":1}"` のような式は `VS0412` を生じ得る。生文字列 `r"""{"a":1}"""`、または波括弧のエスケープ `"{{\"a\":1}}"` を用いることが推奨される。
- **浮動小数点数 `float` の比較:** `0.1 + 0.2 == 0.3` は `false` と評価される。許容誤差を用いた比較（例: `math.abs(a - b) < 1e-6`）を行うべきである。`NaN == NaN` も `false` となる。
- **整数 `int` のオーバーフロー:** `vis check` は成功する場合があるが、実行時にはオーバーフローが trap `VS0507`（終了コード `101`）を発生させる。演算前に境界を確認する必要がある。
- **`int | str` のようなユニオン型は存在しない:** `enum`/`dyn Trait` を用いるか、関数を分離する（[`han-che-ngon-ngu.md`](../../vi/han-che-ngon-ngu.md) を参照）。
- **`for` の反復対象:** `list`/`set`/`map`/`str`/`range`/`stream`（およびタプル）の反復をサポートする。`for i in n` という形式は `VS0412` を報告するため、`for i in 0..n:` を用いる。
- **macOS:** 3.1/3.2 節の注記を参照のこと。

## 8. 参照資料

- 実行可能な例: [`web/server/static/content/examples/`](../../../web/server/static/content/examples/)（課題別索引: [`README.md`](../../../web/server/static/content/examples/README.md)）。
- 標準ライブラリ概要: [`docs/thu-vien-chuan.md`](../stdlib-overview.md)。
- CLI リファレンス: [`docs/cli.md`](../cli.md)。
- エラー処理: [`docs/xu-ly-loi.md`](../../vi/xu-ly-loi.md)。
- JSON の取り扱い: [`docs/xu-ly-json.md`](../../vi/xu-ly-json.md)。
- ファイルおよびパスの取り扱い: [`docs/xu-ly-tep.md`](../../vi/xu-ly-tep.md)。
- レベル別学習経路: [`docs/xu-ly-lo-trinh.md`](../../vi/xu-ly-lo-trinh.md)。
- 端から端までのサンプルプロジェクト（CSV→JSON CLI）: [`docs/xu-ly-du-an-mau.md`](../../vi/xu-ly-du-an-mau.md)。
- よくあるエラーの参照: [`docs/xu-ly-loi-thuong-gap.md`](../../vi/xu-ly-loi-thuong-gap.md)。
- チートシート: [`docs/xu-ly-cheat-sheet.md`](../../vi/xu-ly-cheat-sheet.md)。

その他のトピック別ガイド（HTTP、SQLite、regex、async、セキュリティ、Python/JS/Rust からの移行など）は、ドキュメント索引 [`docs/README.md`](../README.md) に列挙されている。
