<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# はじめに

[Tiếng Việt](../getting-started.md) · [English](../en/getting-started.md) · **日本語** · [简体中文](../zh/getting-started.md) · [한국어](../ko/getting-started.md)

## `visup`でインストール

Linux / macOS:

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
.\install.ps1
```

`visup`は公式リリースをダウンロードし、SHA-256を検証して`vis`と`visup`をインストールし、`PATH`を通します。
Rustは不要です。同じワンライナーの再実行で両方を更新できます。

## 最初のプログラム

`hello.vis`を作成します:

```vis
let name = "ViScript"
print("こんにちは、{name}！")
```

実行します:

```sh
vis run hello.vis
```

出力: `こんにちは、ViScript！`

## 日常的なコマンド

```sh
vis check hello.vis   # 実行せずに型検査
vis fmt hello.vis     # 整形結果を標準出力へ（保存は --write）
vis test              # 現在のプロジェクトのテストを実行
vis new myapp         # 新規プロジェクトを作成
```

対話REPL（v2）は複数行ブロックを受け付け、式の結果を表示します:

```sh
vis repl
```

## 終了コード

| コード | 意味 |
|---|---|
| 0 | 正常終了 |
| 1 | `main`が`Err`を返す、または検査コマンドが失敗 |
| 2 | 実行前の構文／型エラー、誤ったコマンド使用、ケーパビリティ拒否（`VS0604`） |
| 3 | サンドボックスカーネルを強制できない（ケーパビリティ拒否は `2`/`VS0604`） |
| 4 | `--sandbox-check` が LSM 状態を読めない |
| 101 | 実行時トラップ（`VS05xx`）：`assert`失敗、ゼロ除算、範囲外インデックス、予算超過 |
| 130 | REPL での Ctrl-C |

注意：`fn main() -> int`が`3`を返しても終了コードは`0`です — 戻り値は終了コードではありません。`main`からの`Result::Err`のみが終了コード`1`を与えます。

## 診断の言語

診断の既定はベトナム語です。`--lang ja`で切り替えます（`VIS_LANG=ja`、または`vis.toml`の`[diagnostics] lang = "ja"`でも可）:

```sh
vis run --lang ja hello.vis
vis explain VS0412   # エラーコードを解説
```

## v0.8.0 の既知の制限

- macOSバイナリはまだApple公証を受けていません。Gatekeeperがブラウザダウンロードをブロックする場合は
  `xattr -d com.apple.quarantine <visへのパス>`で隔離を解除してください。
- `ST-873`（`main`）以降、WindowsのCSPRNGは`ring::rand::SystemRandom`（`windows-csprng`フィーチャー）を使用します。該当しない環境は`VS0604`トラップのままです。
- `visup update`は設定されたチャンネルに従います（既定はstable）。
