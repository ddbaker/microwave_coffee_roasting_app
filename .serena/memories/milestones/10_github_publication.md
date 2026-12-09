## GitHub 公開と Windows ログイン名の非公開方針（2026年12月9日）

[ddbaker/microwave_coffee_roasting_app](https://github.com/ddbaker/microwave_coffee_roasting_app) を Public で公開した。既定ブランチは `main`。初回公開時の先頭は `030864e` で、ローカルと GitHub の一致を確認した。README はユーザー指定の `Under Construction` の1行とした。

### 公開範囲と履歴

- このリポジトリではコミットの著者・コミッター情報に Gmail アドレスを残すことは許可されている。**Windows ログイン名は公開しない。** 開発記録、設定、コミットメッセージ、生成物にも適用する。パスの説明には `%USERPROFILE%` やプロジェクト相対パスを使う。
- 初回公開前に、過去の開発記録に含まれるユーザー固有のパスを置き換え、配布 HTML に埋め込まれた Wasm 全4版を再ビルドした。元の5コミットの開発経緯は引き継ぎ、匿名化に伴ってコミット ID は変わった。元の履歴はローカル専用の `refs/private/before-publication` に退避した。この参照と元の履歴は公開しない。
- `_com_gpt/` は今後もローカル専用とし、現在の資料も将来追加するファイルも GitHub に公開しない。ルートの `.gitignore` に `/_com_gpt/` を登録済み（`f3f9905`）。強制追加や別の場所へのコピーによって公開対象に含めない。push 前に `rtk git check-ignore -v _com_gpt/` で除外規則を確認し、送信対象の履歴にも配下のファイルがないことを確認する。
- `.codex/firefox-runtime/` の実行環境、専用プロファイル、検証画像も公開対象から除外する。

### 今後のビルドと push

`build.ps1` は Rust の `--remap-path-prefix` でユーザープロファイルとプロジェクトのパスを置換する。生成した Wasm に一般的な Windows ユーザープロファイルの絶対パスが残っていれば、HTML の出力前に停止する。この検査だけでは単独のログイン名や別形式のパスは検出できない。

push 前に送信対象の履歴を確認し、ファイル名、本文、コミット情報、生成物にログイン名や認証情報が混入していないか調べる。`web/index.html` は Base64 を復号した Wasm も確認する。混入時は送信を止め、該当する未公開コミットから除去して再検査する。通常の公開は `rtk git push origin main` で対象を限定し、ローカル専用参照まで送る `--mirror` は使用しない。

### ライセンス

ユーザー指定の GPL 第3版を適用する。後続版の許諾は指定されていないため、Cargo の SPDX 識別子は `GPL-3.0-only` とした。リポジトリ直下の `LICENSE` には [GNU 公式の英文全文](https://www.gnu.org/licenses/gpl-3.0.txt) を収録する。
