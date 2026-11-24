# Microwave Roast Log · Prototype No. 2

## 起動

`web/index.html` を Firefox または Chrome のウィンドウにドロップしてください。ブラウザで Ctrl+O を押して同じファイルを選ぶこともできます。ビルド済みの Rust/Wasm と画面一式がこの HTML に入っています。起動時のインストール、HTTP サーバー、ネット接続は不要です。

## 最初の1工程を試す

1. ログの `00` 行で、焙煎前の体積・温度・総重量を入力します。`Mass` は容器・ふたを含む値です。各セルを押し、数値を入力して **Apply** を押します。
2. `01` 行の **MicW** を試しに `3` 秒にします。**Start step** を押すとステップ01が始まります。3秒で Microwave が止まり、Interval が数え始めます。
3. 観測した体積を `01` 行の **Vol** に入力します。**End & start step** を押すと、その時点のインターバル秒数が記録され、ステップ02の計時が始まります。
4. **Obs.M** を開くと複数の観察マークを選択できます。**Observation note** には `単ハゼ` など日本語も入力できます。
5. **Finish roasting** を押すと、直ちに両タイマーが止まります。仕上がりの豆だけの重量と豆温度を入力し、丸い **Finish** ボタンで保存します。最終行の **Intv** を後から `0` に直し、体積を空欄にできます。**Start step** で次の有効行から再開できます。

## ログの扱い

- 時間を数えている間も、過去・現在・予定の全行を編集できます。数値入力は空欄から始まり、既存値は薄字で表示されます。既存値を消すときは **Clear** を押します。
- 行頭の丸ボタンで有効・無効を切り替えます。青が有効、緑が現在、灰色が無効です。行番号は固定です。**Log options** で行数を初期40行から最大100行へ増やせます。温度と重量の表示単位もここで変更できます。
- 確定した編集は同じブラウザ・同じ保存場所に自動保存します。画面下部で保存状態を確認できます。ブラウザをまたいでログを共有する場合や記録をファイルとして保管する場合は **Export JSON** を使います。Firefox と Chrome のブラウザ内保存は別々です。ローカル HTML の移動・改名、プライベートウィンドウの終了、ブラウザデータの削除に備え、残したい焙煎は JSON に書き出してください。
- 別の焙煎を始めるには、停止中に **Log options → New roast…** を選びます。確認後、新しいログがブラウザ内の1件を置き換えます。

## ソースからの再ビルド（Windows PowerShell）

Rust stable を使用します。初回は Wasm ターゲットと対応する CLI を準備します。

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.128 --locked
```

この README があるディレクトリで実行します。

```powershell
cargo test --locked
.\build.ps1
```

既存の CLI を使う場合は `.\build.ps1 -Bindgen 'C:\path\to\wasm-bindgen.exe'` と指定できます。出力は `web/index.html` です。`src/model.rs` が焙煎データと状態遷移、`src/lib.rs` がイベント処理、`src/editor.rs` と `src/table.rs` が編集画面とログ表、`src/dom.rs` がブラウザとの接続を担当します。

要件との対応、資料間の不一致に対する判断、動作確認の範囲は [DECISIONS_JA.md](DECISIONS_JA.md) に記載しています。
