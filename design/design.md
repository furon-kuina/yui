# yui - Design Document

## 1. 概要

yui は、AIエージェント（Claude Code 等）の動作状態をかわいいデスクトップペットとして可視化するコンパニオンアプリケーションである。

画面上を自由に歩き回るキャラクターが、AIエージェントの状態（思考中・作業中など）に応じてアニメーションを変化させ、吹き出しで状態を通知する。将来的には、diff表示などのリッチなUIパネルも提供する。

### プロジェクト基本情報

| 項目 | 決定事項 |
|------|----------|
| ライセンス | MIT |
| 配布形態 | OSS（配布方法は後日決定） |
| 対象OS | Linux, macOS, Windows |
| 技術スタック | Rust + iced（GUI フレームワーク） |
| 設定形式 | TOML |

---

## 2. アーキテクチャ

### 2.1 全体構成

```
┌─────────────────────────────────────────────┐
│                   yui                        │
│                                              │
│  ┌──────────┐  ┌───────────┐  ┌───────────┐ │
│  │ Renderer │  │   Core    │  │    IPC    │ │
│  │ (iced)   │◄─┤  State    ├──┤  Server   │ │
│  │          │  │  Machine  │  │           │ │
│  └──────────┘  └─────┬─────┘  └─────┬─────┘ │
│                      │              │        │
│               ┌──────┴──────┐       │        │
│               │   Theme     │       │        │
│               │   Engine    │       │        │
│               └─────────────┘       │        │
└─────────────────────────────────────┼────────┘
                                      │
                          ┌───────────┴───────────┐
                          │   Agent Adapters      │
                          │  ┌─────────────────┐  │
                          │  │ Claude Code     │  │
                          │  │ Adapter         │  │
                          │  └─────────────────┘  │
                          │  ┌─────────────────┐  │
                          │  │ (将来) Codex    │  │
                          │  │ Adapter         │  │
                          │  └─────────────────┘  │
                          └───────────────────────┘
```

### 2.2 コンポーネント

| コンポーネント | 責務 |
|----------------|------|
| **Renderer** | iced による描画。透明ウィンドウ、スプライトアニメーション、吹き出し表示 |
| **Core State Machine** | エージェント状態の管理、歩行ロジック、アニメーション遷移 |
| **IPC Server** | エージェントアダプターからのイベント受信（Unix ドメインソケット / Named Pipe） |
| **Theme Engine** | キャラクターテーマの読み込み・管理 |
| **Agent Adapters** | 各AIエージェント固有の統合ロジック（プラグイン形式） |

---

## 3. コア機能

### 3.1 状態管理

キャラクターは以下の5つの基本状態を持つ。

| 状態 | 説明 | キャラクターの挙動イメージ |
|------|------|--------------------------|
| `Idle` | エージェントが何もしていない | のんびり歩き回る |
| `Thinking` | エージェントがLLMの応答を待っている | 立ち止まって考え込む |
| `Working` | エージェントがコード編集・コマンド実行中 | 忙しそうに動く |
| `Waiting` | ユーザーの入力・承認を待っている | こちらを見つめる・手を振る |
| `Completed` | タスクが完了した | 喜ぶ・ガッツポーズ |

```
              ┌──────────┐
   agent start│          │agent stop
  ┌──────────►│  Idle    ├──────────►(非表示)
  │           │          │
  │           └────┬─────┘
  │                │
  │    ┌───────────┼───────────┐
  │    ▼           ▼           ▼
  │ ┌──────┐  ┌────────┐  ┌────────┐
  │ │Think │  │Working │  │Waiting │
  │ │-ing  │  │        │  │        │
  │ └──┬───┘  └───┬────┘  └───┬────┘
  │    │          │            │
  │    ▼          ▼            │
  │ ┌─────────────────┐       │
  └─┤   Completed     │◄──────┘
    └─────────────────┘
```

### 3.2 歩行システム

キャラクターは画面上を自由に歩き回る。

- **物理モード**（設定で切り替え可能）:
  - **床歩きモード**: 画面下端（タスクバーの上）を左右に歩く。重力あり。
  - **自由浮遊モード**: 画面全体を自由に移動する。

- **歩行ロジック（MVP）**:
  - ランダムな方向に一定時間歩く
  - 画面端で折り返す
  - 状態に応じて歩行速度・パターンが変わる（Thinking時は立ち止まる等）

- **将来拡張**:
  - ウィンドウの端に座る
  - タスクバーの上を歩く
  - モニター間を移動

### 3.3 表示モード

設定で以下を切り替え可能。

| モード | 説明 |
|--------|------|
| **クリックスルー** | 常に最前面に表示。マウスクリックはキャラクターを貫通して背後のウィンドウに届く |
| **トレイ常駐** | システムトレイに常駐し、必要時にポップアップ表示 |

### 3.4 エージェント未起動時の挙動

監視対象のエージェントが1つも起動していない場合、キャラクターは**非表示**になりシステムトレイに格納される。エージェントが起動されると自動的に表示される。

---

## 4. キャラクターテーマシステム

### 4.1 テーマディレクトリ構造

ユーザーは画像ファイルを差し替えることでキャラクターをカスタマイズできる。

```
~/.config/yui/themes/<theme-name>/
├── theme.toml          # テーマメタデータ・アニメーション定義
├── idle.png            # 静止画の場合: 状態ごとに1ファイル
├── thinking.png
├── working.png
├── waiting.png
├── completed.png
├── walk_left.png       # 歩行アニメーション用スプライトシート（任意）
└── walk_right.png
```

### 4.2 テーマ定義ファイル (theme.toml)

```toml
[theme]
name = "default"
author = "yui contributors"
version = "0.1.0"
size = 128                  # キャラクターサイズ（px）。デフォルト128

# アニメーション定義
# 静止画の場合は file のみ指定
# スプライトシートの場合は frames と fps も指定
[animations.idle]
file = "idle.png"

[animations.thinking]
file = "thinking.png"

[animations.working]
file = "working.png"
frames = 4                  # スプライトシートのフレーム数
fps = 6                     # アニメーション速度
direction = "horizontal"    # フレームの並び方向

[animations.waiting]
file = "waiting.png"

[animations.completed]
file = "completed.png"
frames = 8
fps = 8
direction = "horizontal"
loop = false                # 1回再生後 idle に戻る

[animations.walk]
file_left = "walk_left.png"
file_right = "walk_right.png"
frames = 4
fps = 6
direction = "horizontal"
```

### 4.3 画像フォーマット

- **静止画**: PNG（透過対応必須）
- **アニメーション**: PNG スプライトシート、または GIF/APNG
- **デフォルトサイズ**: 128x128 px（設定で変更可能）
- **透過**: アルファチャンネル必須

---

## 5. エージェント統合

### 5.1 IPC プロトコル

yui は起動時にローカルソケットサーバーを立ち上げ、エージェントアダプターからのイベントを受け付ける。

- **Linux/macOS**: Unix ドメインソケット (`/tmp/yui.sock` または `$XDG_RUNTIME_DIR/yui.sock`)
- **Windows**: Named Pipe (`\\.\pipe\yui`)

#### イベント形式（JSON）

```json
{
  "agent": "claude-code",
  "event": "state_change",
  "state": "thinking",
  "message": "コードを分析中...",
  "timestamp": "2025-01-01T00:00:00Z"
}
```

#### イベント一覧

| event | 説明 | 追加フィールド |
|-------|------|---------------|
| `state_change` | エージェント状態の変更 | `state`, `message`（任意） |
| `agent_start` | エージェントが起動した | `agent` |
| `agent_stop` | エージェントが終了した | `agent` |
| `notification` | 通知メッセージを表示 | `message`, `level`（info/warn/error） |

### 5.2 CLI クライアント

hooks などのシェルコマンドから簡単に使えるよう、CLI クライアントを提供する。

```bash
# 状態変更を通知
yui notify --agent claude-code --state thinking --message "分析中..."

# エージェント起動を通知
yui notify --agent claude-code --event agent_start

# 任意のメッセージを表示
yui notify --message "ビルドが完了しました！" --level info
```

### 5.3 Claude Code アダプター

初期サポートとして Claude Code の hooks を利用してイベントを送信する。

Claude Code の hooks 設定例（`~/.claude/settings.json`）:

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "",
        "hooks": [
          {
            "type": "command",
            "command": "yui notify --agent claude-code --state working --message \"ツールを実行中...\""
          }
        ]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "",
        "hooks": [
          {
            "type": "command",
            "command": "yui notify --agent claude-code --state thinking"
          }
        ]
      }
    ],
    "Stop": [
      {
        "matcher": "",
        "hooks": [
          {
            "type": "command",
            "command": "yui notify --agent claude-code --state completed --message \"タスク完了！\""
          }
        ]
      }
    ]
  }
}
```

### 5.4 プラグイン拡張設計

将来的に他のエージェント（Codex, Copilot 等）をサポートするため、エージェントアダプターはプラグインとして実装する。

```rust
/// エージェントアダプターのトレイト
pub trait AgentAdapter {
    /// アダプター名
    fn name(&self) -> &str;

    /// セットアップ手順の説明（ユーザー向け）
    fn setup_instructions(&self) -> &str;

    /// アダプターが利用可能かチェック
    fn is_available(&self) -> bool;
}
```

MVP では Claude Code アダプターのみ実装し、トレイトは将来の拡張ポイントとして定義する。

---

## 6. 通知システム

### 6.1 カスタム吹き出し

キャラクターの近くにカスタム描画の吹き出しを表示する。OSネイティブ通知は使用しない。

- 吹き出しはキャラクターの上部に表示
- 一定時間（設定可能、デフォルト5秒）後に自動的に消える
- 状態変化時にメッセージがあれば表示

### 6.2 将来拡張: リッチパネル

MVP 後の機能として、クリックで展開される詳細パネルを検討する。

- diff 表示（シンタックスハイライト付き）
- エージェント作業ログのタイムライン表示
- 承認/却下ボタン

---

## 7. 設定

### 7.1 設定ファイルの場所

```
~/.config/yui/config.toml
```

### 7.2 設定項目

```toml
[general]
# 表示モード: "overlay" | "tray"
display_mode = "overlay"
# システム起動時に自動起動するか
autostart = false

[character]
# 使用するテーマ名（~/.config/yui/themes/ 以下のディレクトリ名）
theme = "default"
# 表示サイズ（px）。テーマの size を上書き
size = 128
# 表示の不透明度 (0.0 - 1.0)
opacity = 1.0

[behavior]
# 物理モード: "gravity" | "float"
physics = "gravity"
# 歩行速度（px/秒）
walk_speed = 60
# アイドル時にランダムに立ち止まる確率 (0.0 - 1.0)
idle_pause_chance = 0.3

[notification]
# 吹き出し表示時間（秒）
bubble_duration = 5
# 吹き出しを表示するか
show_bubbles = true

[ipc]
# ソケットパス（空の場合はデフォルトパスを使用）
socket_path = ""
```

---

## 8. MVP スコープ

### 8.1 MVP に含まれる機能

| 機能 | 詳細 |
|------|------|
| デスクトップペット表示 | 透明オーバーレイウィンドウにキャラクターを表示 |
| 自由歩行 | 画面上をランダムに歩き回る（画面端で折り返し） |
| 5状態のアニメーション切替 | Idle, Thinking, Working, Waiting, Completed |
| 物理モード切替 | 床歩き / 自由浮遊を設定で切替 |
| 表示モード切替 | クリックスルーオーバーレイ / トレイ常駐 |
| IPC サーバー | Unix ドメインソケット / Named Pipe でイベント受信 |
| CLI クライアント | `yui notify` コマンドでイベント送信 |
| Claude Code 連携 | hooks 経由での状態取得 |
| カスタム吹き出し | キャラクター近くにメッセージ表示 |
| テーマシステム | 画像差し替えによるキャラクターカスタマイズ |
| TOML 設定 | 設定ファイルによる動作カスタマイズ |
| プレースホルダーアセット | デフォルトキャラクターのダミー画像 |
| シングルモニター | マルチモニターは非対応 |

### 8.2 MVP に含まれない機能（将来ロードマップ）

| 機能 | フェーズ |
|------|----------|
| 環境認識歩行（ウィンドウ端に座る等） | v0.2 |
| リッチパネル（diff 表示等） | v0.2 |
| GUI 設定画面 | v0.3 |
| マルチモニター対応 | v0.3 |
| 追加エージェントアダプター（Codex 等） | v0.3+ |
| パッケージマネージャー配布 | v1.0 |

---

## 9. 技術選定の根拠

### 9.1 iced を選択した理由

| 観点 | iced | Tauri | SDL2 | egui |
|------|------|-------|------|------|
| メモリ使用量 | ~15MB | ~30-50MB | ~10MB | ~15MB |
| 透明ウィンドウ | ○ | ○ | △（要プラットフォーム固有コード） | ○ |
| クリックスルー | 要プラットフォーム固有コード | ○ | 要プラットフォーム固有コード | △ |
| スプライトアニメ | ○（Canvas相当） | ○（HTML Canvas） | ◎（ネイティブ対応） | ○ |
| UI パネル構築 | ○（ウィジェット豊富） | ◎（HTML/CSS） | ✕（UI機能なし） | ○ |
| バイナリサイズ | ~5-8MB | ~5-10MB | ~5MB | ~5-8MB |
| 言語統一 | Rust のみ | Rust + JS/TS | Rust + C バインディング | Rust のみ |
| CPU 使用率 | 低（イベント駆動） | 低 | 低 | やや高（即時モード） |

**選定理由**: 軽量性・言語統一（Rust のみ）・UI構築能力のバランスが最も良い。将来のリッチパネルも iced のウィジェットシステムで実装可能。

### 9.2 IPC にソケットを選択した理由

- Claude Code の hooks はシェルコマンドを実行するため、CLI クライアントとの相性が良い
- ファイルベースと比較して、リアルタイム性が高い
- HTTP サーバーと比較して、オーバーヘッドが小さい
- Unix ドメインソケット / Named Pipe はクロスプラットフォームで利用可能

---

## 10. ディレクトリ構成（想定）

```
yui/
├── Cargo.toml
├── LICENSE
├── README.md
├── design/
│   ├── draft.md
│   └── design.md
├── src/
│   ├── main.rs              # エントリーポイント
│   ├── app.rs                # iced Application 実装
│   ├── state.rs              # 状態マシン
│   ├── renderer/
│   │   ├── mod.rs
│   │   ├── character.rs      # キャラクター描画
│   │   ├── bubble.rs         # 吹き出し描画
│   │   └── overlay.rs        # オーバーレイウィンドウ管理
│   ├── theme/
│   │   ├── mod.rs
│   │   ├── loader.rs         # テーマ読み込み
│   │   └── animation.rs      # アニメーション管理
│   ├── behavior/
│   │   ├── mod.rs
│   │   ├── walk.rs           # 歩行ロジック
│   │   └── physics.rs        # 物理シミュレーション
│   ├── ipc/
│   │   ├── mod.rs
│   │   ├── server.rs         # ソケットサーバー
│   │   ├── protocol.rs       # イベントプロトコル定義
│   │   └── client.rs         # CLI クライアント
│   ├── adapter/
│   │   ├── mod.rs
│   │   └── claude_code.rs    # Claude Code アダプター
│   └── config.rs             # 設定管理
└── assets/
    └── default/              # デフォルトテーマ（プレースホルダー）
        ├── theme.toml
        ├── idle.png
        ├── thinking.png
        ├── working.png
        ├── waiting.png
        └── completed.png
```

---

## 11. 既知の技術的課題

| 課題 | 影響 | 対策案 |
|------|------|--------|
| Linux Wayland での透明ウィンドウ | 一部の Wayland コンポジタで制限あり | X11 フォールバック、wlr-layer-shell プロトコル対応 |
| クリックスルーのプラットフォーム差異 | iced 標準では未対応の可能性 | winit の platform-specific API を利用するか、プラットフォーム固有コードを追加 |
| 常時最前面表示 | OS によって制御方法が異なる | iced/winit の window level API を利用 |
| システムトレイ | iced 標準ではトレイ対応が限定的 | `tray-icon` クレートなど外部ライブラリで対応 |
