計時中の上部表示（2026年12月9日）

焙煎中はタイマーと工程表に集中できるよう、Main UI の上部にある Roast log、Export JSON、Log options を帯ごと隠し、空いた分だけタイマーと工程表を上に詰める。既存の data-phase に連動し、Microwave と Interval で非表示、Ready と Stopped で表示する。計時中は JSON 出力と設定操作も利用できない。Finish 画面へのリンクと工程表の編集は維持する。保存形式は変更しない。

Rust テスト6件、配布 HTML の再ビルド、tests/bundle.mjs が成功。Firefox MCP で照射中の非表示、工程表への体積入力、インターバル中の再読み込み後も非表示が続くこと、Finish 後の再表示を確認した。テスト用 Firefox の終了も確認した。
