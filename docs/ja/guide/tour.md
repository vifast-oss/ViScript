<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ツアーで学ぶ - 今すぐ実行できる23レッスン

[Tiếng Việt](../../vi/guide/tour.md) · [English](../../en/guide/tour.md) · **日本語** · [简体中文](../../zh/guide/tour.md) · [한국어](../../ko/guide/tour.md)

ツアーは学習順の23レッスンです。各レッスンは新しい概念を1〜2つ加え、前のレッスンの概念を再利用します。**このレッスンをプレイグラウンドで実行**を押すと、レッスンの正確なソースがエディタに読み込まれ、その場で実行できます - インストール不要です。エラーが出た場合は**よくあるエラー**を見てください。

各レッスンの下の期待出力は、そのレッスンが表示すべき文字列です。stdoutペインにそれらが見えればレッスンは正しく実行されています。

## レッスン1 - こんにちは（レベル 1/5）

printで最初の1行を表示します。

<!-- vis:example id="xin-chao" -->

表示されます: `こんにちは、ViScript！`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=xin-chao)

## レッスン2 - 変更可能な変数：var、const、範囲ループ（レベル 1/5）

`var`は再代入できますが`let`はできません。`const`は型付きの定数です。`for i in 0..4`は0から3まで（4を含まない）で、`0..=3`は3も含みます。

<!-- vis:example id="var-vong-lap" -->

表示されます: `0..4 の合計: 6`, `0..=3 の合計: 6`, `カウントダウン: 3`, `送料: 30000`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=var-vong-lap)

## レッスン3 - 単位付き数値（レベル 1/5）

単位付き数値を探ります：容量と時間の加算でも正しい結果が得られます。

<!-- vis:example id="don-vi" -->

表示されます: `2.02kb`, `2h30m`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=don-vi)


## レッスン4 - Unicode テキスト（レベル 2/5）

文字列は Unicode です。アクセント付きや非ラテン文字も安全に表示できます。識別子は英語のままです。

<!-- vis:example id="ten-tieng-viet" -->

表示されます: `こんにちは、さくら！`, `都市: 東京`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=ten-tieng-viet)

## レッスン5 - キーボード入力を読む（レベル 2/5）

io.eprintでプロンプトを出し、io.read_lineで1行を読みます。

<!-- vis:example id="nhap-ban-phim" -->

表示されます: 入力欄が空のときは `こんにちは、あなた！`。プレイグラウンドの入力欄に `ゆき` と `25` を入れると、結果は `こんにちは、ゆき！` と `年齢: 25` になります。

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=nhap-ban-phim)

## レッスン6 - 最初の関数（レベル 2/5）

型が明確な関数を定義し、挨拶や二乗に使います。

<!-- vis:example id="ham" -->

表示されます: `こんにちは ゆきさん、またね！`, `49`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=ham)

## レッスン7 - リストと変換（レベル 2/5）

map、filter、sumで数値リストを変換して畳み込みます。

<!-- vis:example id="danh-sach" -->

表示されます: `[2, 4, 6, 8]`, `10`, `Some(1)`, `None`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=danh-sach)

## レッスン8 - Unicode文字列（レベル 2/5）

文字列をUnicode文字に分割し、逆転させて回文か判定します。

<!-- vis:example id="chuoi-unicode" -->

表示されます: `tpircSiV`, `madam は回文=true`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=chuoi-unicode)

## レッスン9 - リストとmapの集計（レベル 3/5）

reduceで合計し、降順に並べ、地域コードmapを反転します。

<!-- vis:example id="tong-hop" -->

表示されます: `合計: 305`, `コードを逆転: {1: 北, 2: 南, 3: 中央}`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=tong-hop)

## レッスン10 - バージョン検証（レベル 3/5）

最小バージョンと比較し、合格・旧い・不正に分類します。

<!-- vis:example id="version-gate" -->

表示されます: `1.10.0-rc.1 合格`, `01.0.0 無効`, `ビルドメタデータは無視されます: 0`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=version-gate)

## レッスン11 - 売上レポート（レベル 3/5）

地域ごとに売上を集計し、頻度を数え、gcd・lcm・素数判定を使います。

<!-- vis:example id="bao-cao-so" -->

表示されます: `北: 240`, `合計: 520`, `97 は素数？ true`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=bao-cao-so)

## レッスン12 - メモリ内TSVレポート（レベル 4/5）

文字列からTSVを読み、地域別に収益を合計してTSVで書き戻します。

<!-- vis:example id="tsv-report" -->

表示されます: `北	150`, `南	95`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=tsv-report)

## レッスン13 - ログ解析（レベル 4/5）

正規表現でログ行を解析し、レベルを数え、時間とエラーを合計します。

<!-- vis:example id="log-analyzer" -->

表示されます: `行数=5 エラー数=2 合計ms=145`, `INFO=3`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=log-analyzer)

## レッスン14 - TOMLとJSONの設定（レベル 4/5）

ベースのTOML設定を読み、JSONマージ・パッチを重ね、統合済み設定を表示します。

<!-- vis:example id="toml-config" -->

表示されます: `port=9090`, `tls=true`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=toml-config)

## レッスン15 - 学級レポート（総合）（レベル 5/5）

Studentレコード、オプショナルな点数、エラー結果を総合して成績付きレポートを作ります。

<!-- vis:example id="bao-cao-lop" -->

表示されます: `あおい: 9 点 (優)`, `めぐみ: 8 点 (良)`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=bao-cao-lop)

## レッスン16 - レコードとwith更新（レベル 3/5）

3フィールドのレコードを定義し、{...}で値を作り、関数で合計し、withで更新します。

<!-- vis:example id="ban-ghi-with" -->

表示されます: `Tシャツ: 120 x 3 = 360`, `Tシャツ: 120 x 5 = 600`, `元のレコードはまだ 3 個`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=ban-ghi-with)

## レッスン17 - Resultによる制御されたエラー（レベル 3/5）

Result[T, E]でOk/Errを返し、プログラムを落とさずに処理します。

<!-- vis:example id="ket-qua-result" -->

表示されます: `10 / 2: Ok = 5`, `7 / 0: Err = 0 では割れません（分子 = 7）`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=ket-qua-result)

## レッスン18 - Enumと条件分岐match（レベル 4/5）

データを持つvariantを持つenumを定義し、matchで面積を計算します。

<!-- vis:example id="enum-match" -->

表示されます: `12.56`, `大きな円 (r=20)`, `正方形 4 x 4`, `空`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=enum-match)

## レッスン19 - クロージャと高階関数（レベル 4/5）

ラムダは外側の変数を捕捉し、map/filter/reduceに関数値として渡せます。

<!-- vis:example id="closure-ham-bac-cao" -->

表示されます: `factor=3 を掛ける: [3, 6, 9, 12, 15, 18]`, `合計（reduce + lambda）: 21`, `頻度 あおい=3, ゆい=2, はな=1`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=closure-ham-bac-cao)

## レッスン20 - spawn/awaitによる非同期（レベル 4/5）

spawnでタスクを作りawaitで待つと、値がタスクを流れます。

<!-- vis:example id="bat-dong-bo-async" -->

表示されます: `2つのタスクを作成しました`, `t1 の結果 = 10`, `合計 = 30`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=bat-dong-bo-async)

## レッスン21 - Traitとimpl（レベル 5/5）

1メソッドのtraitを宣言し、2つの型がimpl Trait for Typeで実装し、Showをderiveします。

<!-- vis:example id="trait-impl" -->

表示されます: `あおい は 9 点`, `ゆい は 数学 を教えています`, `生徒: あおい は 9 点`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=trait-impl)

## レッスン22 - dyn Traitによる動的ディスパッチ（レベル 5/5）

`list[dyn Showable]`には生徒と教師の両方が入り、具体的な型を気にせず`render()`を呼べます。`dyn Showable`を受け取る関数1つで、型ごとの関数2つを置き換えます。

<!-- vis:example id="dyn-trait" -->

表示されます: `あおい は 9 点`, `ゆい は 数学 を教えています`, `紹介: あおい は 9 点`, `グループの人数: 2`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=dyn-trait)

## レッスン23 - chanチャネル（レベル 5/5）

`produce`タスクが`chan[int](4)`チャネルに3つの値を送って`close()`します。メインは`recv()`でFIFOに受け取り、`None`まで合計します。

<!-- vis:example id="kenh-chan" -->

表示されます: `受け取り 10`, `3 件受け取り、合計 = 60`.

[このレッスンをプレイグラウンドで実行](https://viscript.vifast.org/ja/playground?lesson=kenh-chan)

---

## `v0.13.0` 向けの注記（2026-12-19 リリース）

上記レッスンに加え、`v0.13.0` では次が追加されました（[`../../SPEC.md`](../../SPEC.md)、
[`../../vi/nang-cap-0.12-len-0.13.md`](../../vi/nang-cap-0.12-len-0.13.md) 参照）:

- `std/time`: `time.zone_offset(ms, tz)` / `time.format_rfc3339_zone(ms, tz)` による IANA/DST（TZif 読み込み。
  tzdb なし/Windows/WASI では `Err`、`datetime`/`instant`/`timezone` の一級型は未対応）。
- `stream[T]`: コアメソッド 22 個（`flat_map`、`take_while`、`drop_while`、`enumerate`、`chain`、`zip`、
  `fold`、`any`、`all`、`find`、`last`、`nth` を追加、`ST-1415` で `try_collect`/`try_for_each`
  （`stream[Result[T,E]]` の `Err` で早期停止）を追加、`ST-1423` 以降 `flat_map` は `stream[U]` を返すコールバックも遅延フラット化）。
- `type`/`enum` の `derives Default, Ord, Hash`: `T.default()`/`T.default[int]()`、`x.cmp(y)`、`x.hash()`、
  bound `[T: Ord]`/`[T: Hash]`。`#[default]` は未対応、`float`/`fn` は `Ord`/`Hash` で拒否。
- `vis run --profile <file>` は実行後に 1 行 JSON プロファイルを書き出す（最小サブセット、DAP/coverage なし）。
