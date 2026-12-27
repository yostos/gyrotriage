# Gyroflow Toolbox (DaVinci Resolve Plugin) パラメータ仕様

## 概要

Gyroflow Toolbox は Gyroflow の DaVinci Resolve 向け OpenFX プラグインである。
スタンドアロン版 Gyroflow と同じ `gyroflow_core` エンジンを使用するが、
プラグインUI で公開されるパラメータはスタンドアロン版の一部に限られる。

ソースコード: [gyroflow/gyroflow-plugins](https://github.com/gyroflow/gyroflow-plugins) `common/src/lib.rs`

---

## 調整可能パラメータ一覧

### 1. Smoothness（スムージング強度）

| 項目 | 値 |
|---|---|
| 範囲 | 1.0 – 300.0 |
| デフォルト | 50.0 |
| 単位 | %（内部では÷100して使用） |

ジャイロデータに対するスムージングフィルタの強度。値が高いほど仮想カメラの動きが滑らかになるが、
ブラックエッジを隠すためのクロップが増える。

- プラグイン 50.0 = スタンドアロン 0.5（デフォルト）
- KeyframeType: `SmoothingParamSmoothness`

### 2. Zoom Limit（ズーム上限）

| 項目 | 値 |
|---|---|
| 範囲 | 51.0 – 300.0 |
| デフォルト | 130.0 |
| 単位 | % |

ダイナミックズーム時の最大ズーム倍率の上限。130 = 最大130%（30%クロップ）まで許容。
急激な動きでの過剰クロップを防ぐ。上限に達した場合、Gyroflow はスムージングを自動的に弱める。

- KeyframeType: `MaxZoom`

### 3. Lens Correction（レンズ補正強度）

| 項目 | 値 |
|---|---|
| 範囲 | 0.0 – 100.0 |
| デフォルト | 100.0 |
| 単位 | %（内部では÷100） |

レンズプロファイルによる歪み補正の適用強度。100% で完全補正（直線化）、0% で補正なし。
FPV の広角ルックを残したい場合に下げる。

- KeyframeType: `LensCorrectionStrength`

### 4. Horizon Lock（水平ロック量）

| 項目 | 値 |
|---|---|
| 範囲 | 0.0 – 100.0 |
| デフォルト | 0.0 |
| 単位 | % |

加速度センサーの重力ベクトルを使い、水平を維持する強度。100% で完全水平ロック。
クロップが大幅に増加するため、アクロバティックなFPV飛行には不向き。

**注意:** Integration Method が "None" または "Simple gyro" の場合は動作しない。

- KeyframeType: `LockHorizonAmount`

### 5. Horizon Roll（水平ロールオフセット）

| 項目 | 値 |
|---|---|
| 範囲 | -100.0 – 100.0 |
| デフォルト | 0.0 |
| 単位 | 度 |

水平ロック時の「水平」の基準角度をオフセットする。カメラの取り付け角度補正や
意図的なダッチアングルに使用。Horizon Lock が 0 の場合は効果なし。

- KeyframeType: `LockHorizonRoll`

### 6. Additional Pitch（追加ピッチ回転）

| 項目 | 値 |
|---|---|
| 範囲 | -180.0 – 180.0 |
| デフォルト | 0.0 |
| 単位 | 度 |

スタビライズ後の3D回転（上下方向）。カメラの取り付けチルト角の補正やリフレーミングに使用。

- KeyframeType: `AdditionalRotationY`

### 7. Additional Yaw（追加ヨー回転）

| 項目 | 値 |
|---|---|
| 範囲 | -180.0 – 180.0 |
| デフォルト | 0.0 |
| 単位 | 度 |

スタビライズ後の3D回転（左右方向）。水平方向のずれ補正やリフレーミングに使用。

- KeyframeType: `AdditionalRotationX`

### 8. Video Rotation（映像回転）

| 項目 | 値 |
|---|---|
| 範囲 | -360.0 – 360.0 |
| デフォルト | 0.0 |
| 単位 | 度 |

スタビライズ完了後の2D回転。縦横変換（90°回転）や角度補正に使用。3D回転ではない。

- KeyframeType: `VideoRotation`

### 9. Input Rotation（入力回転）

| 項目 | 値 |
|---|---|
| 範囲 | -360.0 – 360.0 |
| デフォルト | 0.0 |
| 単位 | 度 |

**プラグイン専用パラメータ。** ホストアプリ（DaVinci Resolve）がプラグインにピクセルを渡す前に
適用した回転を通知する。Gyroflow は生のピクセル向きを期待するため、
ホスト側の自動回転と組み合わせる場合に必要。スタンドアロン版には存在しない。

### 10. FOV（視野角倍率）

| 項目 | 値 |
|---|---|
| 範囲 | 0.1 – 3.0 |
| デフォルト | 1.0 |
| 単位 | 倍率 |

スタビライズ後のズーム/スケール。1.0 がデフォルト。
>1.0 でズームアウト（ブラックエッジが見える＝診断用）、<1.0 でズームイン。
スタビライズ自体には影響しない。

- KeyframeType: `Fov`

### 11. Video Speed（映像速度）

| 項目 | 値 |
|---|---|
| 範囲 | 0.0001 – 1000.0 |
| デフォルト | 100.0 |
| 単位 | %（内部では÷100） |

エディタ上の再生速度を Gyroflow に通知し、ジャイロデータとフレームの同期を維持する。
スピードランプを使う場合はキーフレームで追従させる必要がある。
エディタ内蔵のスピード変更ではなく、このスライダーで速度を制御することが推奨されている。

- KeyframeType: `VideoSpeed`

### 12. Disable Gyroflow's Stretch（ストレッチ無効化）

| 項目 | 値 |
|---|---|
| タイプ | チェックボックス |
| デフォルト | OFF |

アナモルフィックレンズプロファイルの内部デスクイーズを無効化する。
エディタ側で既にデスクイーズ済みの場合に有効にし、二重ストレッチを防ぐ。

**プラグイン専用。** スタンドアロン版は常に自身でストレッチを処理する。

### 13. Integration Method（IMU統合方式）

| 項目 | 値 |
|---|---|
| タイプ | ドロップダウン |
| 選択肢 | None / Complementary / VQF / Simple gyro / Simple gyro + accel / Mahony / Madgwick |
| デフォルト | VQF |

ジャイロ・加速度センサーの生データからカメラ姿勢（クォータニオン）を算出するセンサーフュージョンアルゴリズム。

| 方式 | 説明 | 水平ロック |
|---|---|---|
| **None** | カメラが事前計算したクォータニオンを使用（DJI/GoPro Hero8+） | × |
| **VQF** | 最新のロバストなアルゴリズム。大半のケースで最適 | ○ |
| **Complementary** | 実績のあるフィルタ。水平ロックの精度が高い場合がある | ○ |
| **Madgwick** | 勾配降下法ベースのクォータニオン推定 | ○ |
| **Mahony** | PI制御器によるジャイロバイアス補正 | ○ |
| **Simple gyro** | ジャイロのみ（加速度なし） | × |
| **Simple gyro + accel** | ジャイロ＋加速度。水平ロック可能 | ○ |

**DJI ドローン（Avata/Neo）の場合:** MP4 にクォータニオンが直接記録されるため **"None"** が正しい選択。

---

## プラグインのその他の設定（スライダーではない）

| 設定 | デフォルト | 説明 |
|---|---|---|
| Stabilization overview | OFF | ブラックエッジを含む全体表示（診断用） |
| Don't draw outside source clip | OFF | 出力をソースクリップ範囲に制約 |
| Embed .gyroflow data in plugin | OFF | .gyroflowデータをプロジェクトに埋め込み |
| Use Gyroflow's keyframes | OFF | .gyroflowファイルのキーフレームを使用 |
| Adjust stabilization to speed | ON | スピードランプ時のスタビライズ補正 |
| Interpolation | Lanczos4 | ワープ時の補間方式 |

---

## スタンドアロン版との対応表

| プラグインパラメータ | スタンドアロン版 | 対応 |
|---|---|---|
| Smoothness | Smoothness | ✓ 直接対応（スケール÷100） |
| Zoom limit | Max zoom | ✓ 直接対応 |
| Lens correction | Lens correction strength | ✓ 直接対応（スケール÷100） |
| Horizon lock | Horizon lock amount | ✓ 直接対応 |
| Horizon roll | Horizon lock roll | ✓ 直接対応 |
| Additional pitch | Additional 3D rotation (pitch) | ✓ 直接対応 |
| Additional yaw | Additional 3D rotation (yaw) | ✓ 直接対応 |
| Video rotation | Video rotation | ✓ 直接対応 |
| FOV | FOV | ✓ 直接対応 |
| Video speed | Video speed | ✓ 直接対応 |
| Input rotation | — | プラグイン専用 |
| Disable stretch | — | プラグイン専用 |
| — | **Max smoothness** | ✗ プラグイン未公開 |
| — | **Max smoothness at high velocity** | ✗ プラグイン未公開 |
| — | **Zooming speed** | ✗ プラグイン未公開 |
| — | **Per-axis smoothness** | ✗ プラグイン未公開 |

**重要:** プラグインで未公開のパラメータ（max_smoothness, max@hv, zooming_speed 等）は、
スタンドアロン版で .gyroflow プロジェクトファイルに保存し、
プラグイン側で "Use Gyroflow's keyframes" を有効にすることで間接的に適用可能。

---

## gyrotriage 現行推奨パラメータとの対応

| gyrotriage 出力 | プラグイン対応 | 直接設定可能か |
|---|---|---|
| Smoothness (15-50%) | Smoothness | ✓ |
| Max smoothness (0.3-2.0s) | — | ✗（.gyroflow経由のみ） |
| Max smoothness@hv (0.03-0.3s) | — | ✗（.gyroflow経由のみ） |
| Zoom limit (105-140%) | Zoom limit | ✓ |
| Zooming speed (2.0-6.0s) | — | ✗（.gyroflow経由のみ） |

プラグインで直接設定できるのは **Smoothness** と **Zoom limit** の2つのみ。
残り3パラメータはプラグインUIに存在しないため、
DaVinci Resolve ワークフローをサポートするには以下のいずれかが必要:

1. .gyroflow プロジェクトファイルの出力機能を追加し、プラグインで読み込む
2. プラグインで直接設定可能なパラメータのみに推奨を絞る
3. Lens correction / Horizon lock 等、プラグイン固有パラメータの推奨を追加する
