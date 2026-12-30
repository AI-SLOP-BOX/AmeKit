# AmeKit — AI-SLOP-Family 共通 UI コンポーネント集

`AmeUI` アプリ（Kagari / Hirari / Kaze / Iroai 等）で共通して使える、レイアウト崩れ対策済みの汎用 `.ame` UI コンポーネント一覧です。

## 設計ルール
- **オプトイン（選択インポート）**: 必要なファイル／コンポーネントだけを `import` して使えます（使わない部品は含めなくてよい）。
- **固定幅 SVG 罠の排除**: テキストを含むピルやボタンに固定幅 `<svg>` を使わず、`Surface` + `Padding` で文字長・多言語翻訳に合わせて自動伸縮させます。
- **横軸・縦中央揃えの徹底**: 横並び（`HStack`）には原則 `align_items: center` を指定し、可変テキスト列は `Grow(1)` で包みます。
- **コンポーネント引数は名前渡し**: 現行の Ame パーサは位置引数に対応していないため、必ず `Name(param: value)` 形式で呼び出します。
- **文字列・色・数値は補間リテラル経由**: `TextField` プレースホルダー / `HitArea` 名 / `Surface(background:)` / `Slider(min:, max:)` 等は現在リテラル専用のため、変数は `"{var}"` 補間で渡します（AmeUI REQ-633 参照）。
- **`Text(変数)` 直接式対応（AmeUI REQ-634 修正済）**: `Text` / `Text(変数, size: N)` は変数を直接渡せるようになったため、単一変数テンプレート `Text("{var}")` は `Text(var)` に移行済み。`Title` / `Caption` / `Badge` は引き続きテンプレート専用。
- **ウィジェット列内にコメントを書かない**: レガシー文法ではウィジェット列内の `//` コメントがパースエラーになります（AmeUI REQ-634 参照）。

## アクション配線（REQ-632 対応済）
AmeUI が `Action` 型コンポーネントパラメータ（**AmeUI REQ-632**）に対応したため、インタラクティブな AmeKit コンポーネントは `on_*: Action` パラメータを受け取り、ボディ内の `Button` / `Checkbox` / `TextField` 等に配線します。ホストアプリはアクションを宣言し、呼び出し側で渡します:

```ame
action amekit_toggle_change { hw_decode = !hw_decode; }

ToggleRow(label: "ハードウェアデコード", checked: toggle_hw, on_change: amekit_toggle_change)
```

同一コンポーネントの複数インスタンスに**それぞれ別のアクション**を渡せます（旧・正規アクション名方式の制約は解消）。命名の目安は `amekit_<用途>_<イベント>` のまま（例: `amekit_transport_play`）。showcase.ame では 2 つ目の `SidebarNavItem` に別アクションを渡して per-instance ハンドリングを実証しています。

## 書き出し部品の確認

[export_controls.ame](export_controls.ame) は、出力先の入力例、FPS 表示の有無、確認バーの折り返しを比較する小さなサンプルです。Browse はサンプルの値を設定し、Back と Overwrite は表示だけを変更します。実ファイルには書き込みません。自由入力の反映はホストで `edit_path` を処理します。

```sh
python3 check_export_controls.py "$(command -v amec)"
amec check export_controls.ame
amec measure export_controls.ame --viewport 360x300 --max-overflows 0 --snapshot export-controls.png
```

`hint` と `btn_label` は表示する文字列または文字列の状態変数で渡します。翻訳用の `{t.key}` は引数として渡すと展開されないため、Kagari では取り込み時にウィジェット内に配置しています。

## コンポーネント一覧

| カテゴリ | ファイル | コンポーネント | 用途 |
|---|---|---|---|
| **入力・操作** | [components/inputs.ame](components/inputs.ame) | `UnifiedSearchBar` | 1つの角丸ピル内に虫眼鏡・入力欄・`Ctrl+K` を統合した検索バー |
| | | `PillActionButton` | 文字長に応じて自動伸縮するピル型ボタン |
| | | `PathPickerRow` | `TextField` + `参照…` ボタンの統一ファイル選択行 |
| | | `PathPickerRowWithHint` | `hint` で入力例を指定できるパス選択行。既存の `PathPickerRow` と同じ操作を渡す |
| | | `NumberStepperRow` | `−` / 値 / `＋` が縦ズレせず揃うステッパー行 |
| | | `IconSliderPill` | 左右アイコン＋スライダーが上下中央に揃うピル型バー |
| **フォーム・設定** | [components/forms.ame](components/forms.ame) | `ToggleRow` | 説明文付きの統一設定トグル行 |
| | | `UnitSliderRow` | 左ラベル幅固定＋スライダー＋単位の整列行 |
| | | `ReadOnlyCopyRow` | パス・コマンド等の 1 クリックコピー行 |
| | | `DangerActionRow` | リセット・削除等の破壊的操作カード行 |
| **レイアウト・情報** | [components/layout.ame](components/layout.ame) | `AccentHeader` | 左アクセントバーと十分な余白を持つ見出し |
| | | `SectionDivider` / `LabeledDivider` | 1px 区切り線（単線／中央ラベル付き） |
| | | `EmptyStateCard` | 0件・空状態用のアイコン／説明／アクションカード |
| | | `KeyValueRow` | 左キー・右値のメタデータ表示行 |
| **データ・履歴** | [components/data.ame](components/data.ame) | `FileAssetRow` | 種別バッジ＋ファイル名＋アクションボタンの行 |
| | | `TaskProgressCard` | 進捗バー＋状態＋中止ボタン付きジョブカード |
| | | `ActivityLogRow` | 時刻・ドット付き履歴／コミットログ行 |
| **ワークスペース** | [components/workspace.ame](components/workspace.ame) | `AppTopBarShell` | ブランド＋主要 CTA 付きトップバー |
| | | `AppStatusBarShell` | ドット＋バッジ＋情報＋右端ステータスの下部バー |
| | | `SidebarNavItem` | 固定 SVG なし・縦ズレなしの左ナビ項目 |
| **カード・統計** | [components/cards.ame](components/cards.ame) | `FeatureActionCard` | ホーム・新規作成向けの主要アクションカード |
| | | `StatMetricCard` | バッジ付きの KPI・統計値表示カード |
| | | `ShortcutHintRow` | キーキャップ付きのショートカット一覧行 |
| | | `StepProgressHeader` | ステップバッジ＋プログレスバー付き見出し |
| **ナビ・バッジ** | [components/navigation.ame](components/navigation.ame) | `SegmentedBar` | 2択〜3択の排他切替バー |
| | | `BreadcrumbBar` | 親フォルダーへ戻るボタンと現在地を一列に表示 |
| | | `StatusBadge` | 状態ドット＋ラベルピル |
| | | `KbdCap` | `Ctrl+K` 等のショートカットキーキャップ |
| **通知・メディア** | [components/feedback.ame](components/feedback.ame) | `InlineBanner` | 情報・警告をコンパクトに表示する帯バナー |
| | | `ConfirmBar` | 上書き・削除などの 2 択確認バー。横幅が不足するとボタン群を次の行へ送る |
| | | `MediaTransportRow` | `⏮ ▶ ⏭` 均等配置のトランスポート行 |
| | | `InspectorCardHeader` | タイトル＋右端追加ボタンのインスペクター見出し |
| | [components/media.ame](components/media.ame) | `ZoomControlStrip` | `− / 100% / ＋ / 全体` ズームバー |
| **映像・VFX** | [components/creative.ame](components/creative.ame) | `TimecodeMonitorBar` | タイムコード・解像度・ズーム倍率・Fit ボタンのモニターバー |
| | | `NodeViewerToolbar` | `1` / `2` ビューワー・`Bypass`・`Group`・`Live` ノード操作バー |
| | | `AudioChannelStripHeader` | チャンネル名・dB・`M`/`S` トグル付きオーディオストリップ |
| | | `ColorScopeToolbar` | スコープモード切替・リセット用ツールバー |
| | | `SplitPreviewHeader` | 比較ワイプ切替付きプレビュー見出し |
| | | `TimecodeBadge` | タイムコード＋FPS ピル。`fps_text: ""` の場合は時刻のみ |
| **モーダル・ツアー** | [components/overlays.ame](components/overlays.ame) | `ModalCardHeader` | 閉じるボタン付きモーダル見出し |
| | | `ConfirmDialogCard` | モーダル型 2 択確認ダイアログ |
| | | `GuideTourCard` | ステップ進行付きガイドツアーカード |
| **スタジオ・コントロール** | [components/studio.ame](components/studio.ame) | `MacroKnobRow` | ラベル・値表示付き Knob 行（呼び出し側ごとに別アクションを配線可） |
| | | `TunedValueRow` | 単位付き `ValueSlider` 調整行 |
| | | `SwitchSettingRow` | 説明文付き `Switch` 設定行 |
| | | `StepAmountRow` | `Stepper` による段階値調整行 |
| | | `SnapSelectBar` | `Select` を使ったスナップ/モード選択バー |
| | | `TabbedPaneCard` | 1 面を `slot` で差し替えられる 2 面タブカード |
| | | `UnitAmountRow` | 値＋単位を同時編集する `UnitPicker` 行 |
| | | `TintSwatchCard` | `ColorSwatches` による色見本選択カード（top-level `bind` 接続） |
| | | `NotePadCard` | 複数行 `TextArea` メモカード |
| | | `PageNavFooter` | `Pagination` によるページ送りフッター |
| | | `HairlineDivider` | 上下余白付き細区切り線 |
| **エージェント・ワークフロー** | [components/agent.ame](components/agent.ame) | `StepLogRow` / `StepLogRowDone` | OpenCode 風の進行・完了（`#2fb246`）縦バー付きログ行 |
| | | `ContextTokenPill` | 右上に置くコンパクトなトークン使用量ピル（例: `114k`） |
| | | `StatusHeaderBar` | `app / workspace / title`＋トークンピルの静かな上部バー |
| | | `CommandComposerBox` | 入力欄＋モード／モデル表示＋送信ボタン統合コンポーザー |
| **メディアプレイヤー（Yureru 系）** | [components/player.ame](components/player.ame) | `ModeSwitchPill` | `動画 / ジャケット` の控えめな排他切替ピル |
| | | `NowPlayingHeader` | 曲タイトル・アーティスト・タイマー／お気に入り操作行 |
| | | `SeekBarWithTime` | 左右に経過・総時間を持つフル幅シークバー |
| | | `PlayerTransportDeck` | 5 ボタン均等配置のトランスポートデッキ |
| | | `UpNextTriggerRow` | 中央揃えの「次のコンテンツ」展開トリガー行 |
| **ライブラリ・キュー・歌詞（Yureru 系）** | [components/library.ame](components/library.ame) | `QueueTrackRow` / `QueueTrackRowActive` | 再生キュー・プレイリスト行（再生中は `#2fb246` バー付き） |
| | | `LyricLineRow` | 同期歌詞の現在行ハイライト／非アクティブ減光行 |
| | | `MiniPlayerBar` | 下部常駐ミニプレイヤーバー |
| | | `AlbumArtCard` | ホーム・コレクション棚用のボーダーレスカード |
| **ダイアログ・通知・空状態** | [components/dialogs.ame](components/dialogs.ame) | `ToastNotice` / `ToastErrorNotice` | 成功（`#2fb246`）・エラー（`#231518`）トースト通知 |
| | | `ShortcutCheatRow` | 設定・ヘルプ向けのキーマップ一覧行 |
| | | `ConfirmSheetCard` | ボーダーレス確認シートダイアログ |
| | | `EmptyFilterCard` | 検索 0 件・空状態用のアクションカード |
| **サイドバー・フィルタ・差分** | [components/sidebar.ame](components/sidebar.ame) | `SidebarSectionHeader` / `SidebarTreeRow` | 件数バッジ・選択バー付きのツリーナビ |
| | | `FilterTabStrip` | 3 択の横並びフィルタタブストリップ |
| | | `DiffSummaryPill` | `+42 / -18` 型のコンパクト差分バッジ |
| | | `InlineKeyValueCard` | 2 カラムのメタデータ要約カード |
| **設定・プリファレンス** | [components/settings.ame](components/settings.ame) | `SettingsSectionHeader` | タイトル＋説明文付き設定セクション見出し |
| | | `SettingsRowSwitch` / `SettingsRowChoice` / `SettingsRowAction` | ON/OFF 切替・選択肢ピル・操作ボタンの設定行 |
| | | `DangerZoneRow` | 初期化・削除向けの抑制ローズ危険操作行 |
| **テーブル・ジョブ・KPI** | [components/table.ame](components/table.ame) | `TableHeaderRow` / `TableDataRow` | 4 カラム整列のモダンデータテーブル行 |
| | | `JobStatusRow` | 進捗バー＋状態縦バー（`#2fb246` / `#6d6f75`）付きジョブ行 |
| | | `MetricTile` | 差分表示付きのコンパクト KPI タイル |
| | | `PaginationBar` | 前後ページ送りの静かなフッター |

## ショーケース
- [showcase.ame](showcase.ame): 全コンポーネントを 1 画面で確認できるプレビューアプリ。全アクション宣言を含むため、`amec check` はこのファイル経由で行う（`components/*.ame` 単体は `app` を持たないため `expected app` エラーになる）

## 検証コマンド
```bash
amec check showcase.ame
amec measure showcase.ame --width 480 --height 360   # layout_overflows: 0 / clipped_text_pixels: 0 を確認
```
2026-11-28 時点: `check` 合格、480×360 / 400×300 / 640×480 いずれも clipped_text_pixels: 0。

## Rust ホスト向け部品

`native/` は AmeUI の Rust API を使うホスト向けの MIT ライセンスのクレートです。AmeKit と AmeUI は同じ親ディレクトリに置きます。

```toml
[dependencies]
ame-kit = { path = "../AmeKit/native" }
```

| API | 用途 |
|---|---|
| `button_glyph` | 横に伸びるボタンの内部でアイコンを中央揃え |
| `fixed_button_glyph` | 指定サイズのツールバーボタンにアイコンを中央揃え |
| `glass_panel` | すりガラス、枠、ホバー、影をひとつのパネルに合成 |
| `segmented_stereo_meter` | 左右のピーク値を独立したセグメントメーターに表示 |

Hirari はこれらの部品に配色、SVG、測定値を渡しています。再生、ルーティング、ミキサー操作はホストに実装します。
