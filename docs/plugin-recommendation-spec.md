# Gyroflow Toolbox プラグイン向け推奨パラメータ仕様

## 概要

gyrotriageの推奨パラメータ出力を、Gyroflow Toolbox（DaVinci Resolve OpenFXプラグイン）の全パラメータに対応させる。動画の分析データとフライトスタイル指定の掛け合わせにより、プラグインUI上の全パラメータについてユーザーに情報を提示する。

## CLIインターフェース

```
gyrotriage <FILE> --style <STYLE> [OPTIONS]
```

### `--style` オプション

| スタイル | 説明 |
|---|---|
| `cinematic` | 空撮・風景。最大限の安定性と水平維持を重視 |
| `acro` | アクロバット飛行。追従性と広角の没入感を重視 |
| `freestyle` | フリースタイル。安定性と追従性のバランス |
| `proximity` | 近接飛行。没入感と広角ルックを最大限維持 |

`--style` 省略時は現行動作を維持（スタンドアロン版Gyroflow向け5パラメータのみ出力）。

---

## パラメータ決定方式

全パラメータは以下の4つの方式のいずれかで決定する。

| 方式 | 説明 |
|---|---|
| **分析 × スタイル** | 動画の分析データをベースにスタイル補正を適用して算出 |
| **DJI固定** | DJI機であれば一意に決まる値 |
| **スタイル固定** | 分析データに依存せずスタイルのみで決まる値 |
| **ガイダンス** | 撮影・編集状況に依存するためユーザーへのガイダンスを表示 |

---

## 全パラメータ仕様

### 1. Smoothness

| 項目 | 内容 |
|---|---|
| 決定方式 | 分析 × スタイル |
| 範囲 | 1.0 – 300.0（デフォルト 50.0） |

#### 算出ロジック

現行のPSDベース算出（`smoothness_from_spectrum`）をベースに、スタイル係数を乗算する。

```
base = smoothness_from_spectrum(spectrum, rms_velocity)   // 現行: 15–50%
smoothness = clamp(base × style_factor, 10, 80)
```

| スタイル | style_factor | 結果レンジ | 理由 |
|---|---|---|---|
| cinematic | 1.5 | 22–75% | 安定性最優先。クロップ増を許容 |
| freestyle | 1.0 | 15–50% | バランス。現行と同じ |
| acro | 0.6 | 9–30% | 追従性重視。動きを残す |
| proximity | 0.5 | 7–25% | 没入感重視。最小限の補正 |

---

### 2. Zoom limit

| 項目 | 内容 |
|---|---|
| 決定方式 | 分析 × スタイル |
| 範囲 | 51.0 – 300.0（デフォルト 130.0） |

#### 算出ロジック

Smoothnessに連動して算出。スタイルによる上限キャップを設ける。

```
base = estimate_zoom_limit(smoothness, rms_velocity)   // 現行ロジック
zoom_limit = clamp(base, 105, style_max)
```

| スタイル | style_max | 理由 |
|---|---|---|
| cinematic | 160% | 安定性のためにクロップを許容 |
| freestyle | 140% | 現行と同じ |
| acro | 120% | 画角維持。過剰クロップを防止 |
| proximity | 115% | 広い画角を最大限維持 |

---

### 3. Lens correction

| 項目 | 内容 |
|---|---|
| 決定方式 | スタイル固定 |
| 範囲 | 0.0 – 100.0（デフォルト 100.0） |

分析データからは算出不可（映像の見た目の好み）。スタイルでプリセット値を提示する。

| スタイル | 推奨値 | 理由 |
|---|---|---|
| cinematic | 100 | 完全な歪み補正。直線的な映像 |
| freestyle | 50 | 適度に広角ルックを残す |
| acro | 20 | 魚眼ルックを維持。没入感 |
| proximity | 10 | ほぼ無補正。最大限の広角 |

---

### 4. Horizon lock

| 項目 | 内容 |
|---|---|
| 決定方式 | 分析 × スタイル |
| 範囲 | 0.0 – 100.0（デフォルト 0.0） |

#### 算出ロジック

ロール軸のRMS角速度から水平ロックの適性を判定し、スタイルと組み合わせて値を決定する。

```
roll_rms = AxisStats.roll.avg   // ロール軸の平均角速度
```

**cinematic の場合:**

| roll_rms | Horizon lock | 理由 |
|---|---|---|
| < 5°/s | 100 | 穏やかな飛行。完全水平ロック可能 |
| 5–15°/s | 50 | 中程度の動き。クロップとのバランス |
| > 15°/s | 0 + 警告 | 激しい動き。水平ロックはクロップ過大 |

**freestyle の場合:**

| roll_rms | Horizon lock | 理由 |
|---|---|---|
| < 5°/s | 50 | 穏やかなら控えめにロック |
| ≥ 5°/s | 0 | 動きが大きければロックしない |

**acro / proximity:** 常に 0（ロール方向の回転が意図的な表現であるため）

---

### 5. Horizon roll

| 項目 | 内容 |
|---|---|
| 決定方式 | ガイダンス |
| 範囲 | -100.0 – 100.0（デフォルト 0.0） |

推奨値の自動算出は不可。以下のガイダンスを表示する。

```
Horizon roll: 0.0 (default)
  → Adjust if camera was mounted at an angle.
    Only effective when Horizon lock > 0.
```

---

### 6. Additional pitch

| 項目 | 内容 |
|---|---|
| 決定方式 | ガイダンス |
| 範囲 | -180.0 – 180.0（デフォルト 0.0） |

```
Additional pitch: 0.0 (default)
  → Adjust to correct camera tilt angle or reframe vertically.
```

---

### 7. Additional yaw

| 項目 | 内容 |
|---|---|
| 決定方式 | ガイダンス |
| 範囲 | -180.0 – 180.0（デフォルト 0.0） |

```
Additional yaw: 0.0 (default)
  → Adjust to correct horizontal misalignment or reframe.
```

---

### 8. Video rotation

| 項目 | 内容 |
|---|---|
| 決定方式 | ガイダンス |
| 範囲 | -360.0 – 360.0（デフォルト 0.0） |

```
Video rotation: 0.0 (default)
  → Use 90/180/270 for portrait-to-landscape conversion.
```

---

### 9. Input rotation

| 項目 | 内容 |
|---|---|
| 決定方式 | ガイダンス |
| 範囲 | -360.0 – 360.0（デフォルト 0.0） |

```
Input rotation: 0.0 (default)
  → Set only if DaVinci Resolve has auto-rotated the clip.
    Typically 0 for DJI FPV footage.
```

---

### 10. FOV

| 項目 | 内容 |
|---|---|
| 決定方式 | ガイダンス |
| 範囲 | 0.1 – 3.0（デフォルト 1.0） |

```
FOV: 1.000 (default)
  → Leave at 1.0 for normal output. Increase to see stabilization borders (diagnostic).
```

---

### 11. Video speed

| 項目 | 内容 |
|---|---|
| 決定方式 | ガイダンス |
| 範囲 | 0.0001 – 1000.0（デフォルト 100.0） |

```
Video speed: 100 (default)
  → Match to your timeline speed. Use 50 for 50% slow motion, etc.
    Use this instead of DaVinci Resolve's built-in speed change.
```

---

### 12. Disable Gyroflow's stretch

| 項目 | 内容 |
|---|---|
| 決定方式 | DJI固定 |
| 値 | ON（チェック） |

DJI FPVカメラはアナモルフィックレンズではないが、プラグインのデフォルト動作との相互作用を避けるため ON を推奨。

```
Disable Gyroflow's stretch: ON
  → DJI drones do not use anamorphic lenses. Keep enabled.
```

---

### 13. Integration method

| 項目 | 内容 |
|---|---|
| 決定方式 | DJI固定 |
| 値 | None |

DJIドローンはカメラ内でクォータニオンを事前計算してMP4に記録するため、IMUセンサーフュージョンは不要。

```
Integration method: None
  → DJI drones record pre-computed quaternions. No sensor fusion needed.
```

---

## パラメータ決定方式サマリ

| パラメータ | 方式 | 分析データ | スタイル | 備考 |
|---|---|---|---|---|
| Smoothness | 分析 × スタイル | PSD shake ratio + RMS | 係数乗算 | 現行ロジック拡張 |
| Zoom limit | 分析 × スタイル | Smoothness + RMS | 上限キャップ | 現行ロジック拡張 |
| Lens correction | スタイル固定 | — | プリセット値 | 好みに依存 |
| Horizon lock | 分析 × スタイル | ロール軸RMS | スタイル別閾値 | 新規追加 |
| Horizon roll | ガイダンス | — | — | デフォルト + 説明 |
| Additional pitch | ガイダンス | — | — | デフォルト + 説明 |
| Additional yaw | ガイダンス | — | — | デフォルト + 説明 |
| Video rotation | ガイダンス | — | — | デフォルト + 説明 |
| Input rotation | ガイダンス | — | — | デフォルト + 説明 |
| FOV | ガイダンス | — | — | デフォルト + 説明 |
| Video speed | ガイダンス | — | — | デフォルト + 説明 |
| Disable Gyroflow's stretch | DJI固定 | — | — | ON固定 |
| Integration method | DJI固定 | — | — | None固定 |

---

## 出力フォーマット

`--style` 指定時の出力例（`--style cinematic`）:

```
File:        DJI_20260227_0001.MP4
Duration:    120.5s (24100 samples @ 200Hz)
Score:       72 / 100
Level:       MODERATE
RMS:         14.4 °/s
Peak:        45.2 °/s
Pitch:       avg=8.2°/s  std=4.5°/s  max=32.1°/s
Roll:        avg=3.4°/s  std=2.2°/s  max=18.7°/s
Yaw:         avg=5.6°/s  std=3.1°/s  max=24.4°/s
---
Gyroflow Toolbox (cinematic):
  Smoothness:                  42.0
  Zoom limit:                  135.0
  Lens correction:             100.0
  Horizon lock:                100.0
  Horizon roll:                0.0      → Adjust if camera was mounted at an angle
  Additional pitch:            0.0      → Adjust to correct camera tilt
  Additional yaw:              0.0      → Adjust to correct horizontal alignment
  Video rotation:              0.0      → Use 90/180/270 for orientation change
  Input rotation:              0.0      → Set if DaVinci Resolve auto-rotated the clip
  FOV:                         1.000    → Leave at 1.0 for normal output
  Video speed:                 100      → Match to your timeline speed
  Disable Gyroflow's stretch:  ON       → DJI: no anamorphic lens
  Integration method:          None     → DJI: pre-computed quaternions
```

---

## スタイル別推奨値早見表

分析結果が `RMS=14.4°/s, shake_power_ratio=0.5, roll_rms=3.4°/s` の場合の推奨値例:

| パラメータ | cinematic | freestyle | acro | proximity |
|---|---|---|---|---|
| Smoothness | 48.8 | 32.5 | 19.5 | 16.3 |
| Zoom limit | 140.0 | 125.6 | 118.0 | 115.0 |
| Lens correction | 100 | 50 | 20 | 10 |
| Horizon lock | 100 | 50 | 0 | 0 |
| Horizon roll | 0.0 | 0.0 | 0.0 | 0.0 |
| Additional pitch | 0.0 | 0.0 | 0.0 | 0.0 |
| Additional yaw | 0.0 | 0.0 | 0.0 | 0.0 |
| Video rotation | 0.0 | 0.0 | 0.0 | 0.0 |
| Input rotation | 0.0 | 0.0 | 0.0 | 0.0 |
| FOV | 1.000 | 1.000 | 1.000 | 1.000 |
| Video speed | 100 | 100 | 100 | 100 |
| Disable Gyroflow's stretch | ON | ON | ON | ON |
| Integration method | None | None | None | None |

---

## 現行5パラメータとの関係

`--style` 指定時はプラグイン向け13パラメータを出力する。
スタンドアロン版Gyroflow向けの3パラメータ（Max smoothness / Max smoothness at high velocity / Zooming speed）はプラグインUIに存在しないため、`--style` 指定時は出力しない。

| 現行パラメータ | --style 指定時 |
|---|---|
| Smoothness | ✓ スタイル補正して出力 |
| Max smoothness | ✗ 出力しない（プラグインに設定項目なし） |
| Max smoothness at high velocity | ✗ 出力しない（プラグインに設定項目なし） |
| Zoom limit | ✓ スタイル補正して出力 |
| Zooming speed | ✗ 出力しない（プラグインに設定項目なし） |

`--style` 省略時は現行の5パラメータ出力を維持し、後方互換性を保つ。

---

## 制約と注意事項

- 推奨値はあくまで調整の出発点。最終的なパラメータはGyroflow Toolboxのプレビューで映像を見ながらユーザーが決定する
- Horizon lockの分析ベース判定はロール軸のRMSのみを使用。ピッチ・ヨーの影響は考慮しない
- Lens correctionのスタイル固定値はDJI FPV機（広角レンズ）を前提とする
- DJI固定値（Integration method, Disable Gyroflow's stretch）は他メーカーのカメラには適用不可
