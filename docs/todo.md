# TODO: 未決定事項・今後の課題

## 未解決

- [ ] スコアキャリブレーション: Peak 644°/sはクォータニオン不連続点の可能性がある。外れ値フィルタリングの検討
- [ ] v3: --html レポート出力
- [ ] `--style` の係数・上限・Lens correctionを実写で検証し調整する → `docs/plugin-recommendation-spec.md`

## 解決済み

すべて仕様に反映済み。詳細は各ドキュメントを参照。

- [x] ブレスコア算出式 → `docs/spec.md`
- [x] 判定レベル閾値 → `docs/spec.md`
- [x] モーションデータ非対応ファイルの扱い → `docs/spec.md`
- [x] Gyroflow推奨パラメータ算出ロジック → `docs/recommendation-algorithm.ja.md`
- [x] 意図的カメラワークとブレの区別方針 → `docs/spec.md`
- [x] MVP出力フォーマット → `docs/spec.md`
- [x] `--visual` グラフ設計 → `docs/architectural-decision.md` ADR-004
- [x] HUDスタイルレイアウト実装 → `src/chart.rs`
- [x] Gyroflow Toolboxプラグイン向け推奨パラメータ（`--style`） → `docs/plugin-recommendation-spec.md`、`src/plugin.rs`
