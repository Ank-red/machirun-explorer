/**
 * Machirun Explorer 共通ドメイン型定義（Rust `models/mod.rs` と 1:1 対応）。
 */

// --- Constants ---

/** 既定の汎用公文書 PDF テンプレート設定 */
export const DEFAULT_REPORT_TEMPLATE: ReportTemplateSettings = {
  organizationName: "",
  recipientTitle: "",
  documentTitle: "現地調査報告書",
  stampTop: "受付",
  stampBottom: "済",
  footerName: "Machirun Explorer",
};

// --- App Mode & Common Types ---

/** アプリケーションの表示タブ（report: 報告書 / map: 地図 / history: 履歴 / info: 情報） */
export type AppMode = "report" | "map" | "history" | "info";

/** 設定ダイアログのカテゴリ識別子 */
export type SettingsCategoryId = "template" | "osc" | "vr" | "about";

/** アップデートチャンネル識別子 */
export type UpdateChannel = "stable" | "pre-release";

/** アップデート適用対象スコープ（同一メジャー更新 / 大型メジャー引き上げ） */
export type UpdateScope = "same-major" | "major";

/** 汎用公文書 PDF テンプレート設定 */
export interface ReportTemplateSettings {
  /** 発行・所属組織名（空欄時は PDF ヘッダー／フッターから省略） */
  organizationName: string;
  /** 宛先名・役職（例: "関係各位" / "管理者 殿"） */
  recipientTitle: string;
  /** 文書表題（既定: "現地調査報告書"） */
  documentTitle: string;
  /** 受付印スタンプ上段ラベル（上下とも空欄時はスタンプ非描画） */
  stampTop: string;
  /** 受付印スタンプ下段ラベル */
  stampBottom: string;
  /** フッターに表示する生成ツール表記（既定: "Machirun Explorer"） */
  footerName: string;
}

/** 報告書メタデータの共通コア項目（座標は一切含めない） */
export interface ReportCoreFields {
  /** 文書番号（任意） */
  documentNumber: string;
  /** 報告日（YYYY-MM-DD） */
  reportDate: string;
  /** 調査件名（必須） */
  title: string;
  /** 報告者名（任意） */
  reporter: string;
  /** 対象地区・区分（任意） */
  area: string;
  /** 調査報告内容・所見（任意） */
  summary: string;
}

/** Discord 貼り付け用 Markdown 整形入力（座標非含有） */
export interface DiscordReportInput extends ReportCoreFields {
  /** 発行・所属組織名（任意） */
  organizationName?: string;
  /** 文書表題（既定: "現地調査報告書"） */
  documentTitle?: string;
  /** 参考写真ファイル名のみ（フルパス・座標なし） */
  sourcePhotoName?: string | null;
  /** 座標キャッシュ状態ラベル（`"cached"` | `"not_found"`） */
  poseStatus?: string;
}

/** 「報告書作成」コマンド入力 */
export interface CreateReportInput extends ReportCoreFields {
  /** 報告書控えの保存先親ディレクトリ */
  reportsBaseDir: string;
  /** 公文書テンプレート設定 */
  template: ReportTemplateSettings;
  /** 選択中の VRChat 写真ファイルパス（未選択時は null） */
  selectedPhotoPath: string | null;
  /** 控えフォルダへメタデータ除去済み写真ファイルを複製するか */
  copyPhotoLocally: boolean;
}

/** ローカル報告書一覧で扱う 1 件のサマリー（座標なし） */
export interface ReportRecordSummary extends ReportCoreFields {
  /** 報告書ディレクトリ ID（`YYYYMMDD_HHMMSS_<件名>`） */
  id: string;
  /** 報告書控えディレクトリの絶対パス */
  rootDir: string;
  /** 生成済み PDF ファイルの絶対パス */
  pdfPath: string;
  /** PDF ファイルが実在するかどうか */
  hasPdf: boolean;
  /** 生成時の組織名スナップショット */
  organizationName: string;
  /** 生成時の宛先名スナップショット */
  recipientTitle: string;
  /** 生成時の文書表題スナップショット */
  documentTitle: string;
  /** 参照した VRChat 写真ファイル名（座標・フルパスなし） */
  sourcePhotoName: string | null;
  /** 控えフォルダへ複製されたクリーン写真ファイル名 */
  copiedPhotoFile: string | null;
  /** 座標キャッシュ状態（`"cached"` | `"not_found"` — 数値なし） */
  poseStatus: string;
  /** 控えフォルダ合計サイズ（バイト） */
  totalBytes: number;
  /** 作成日時（UTC ISO-8601 文字列） */
  createdAt: string;
}

/** 「報告書作成」コマンド実行結果 */
export interface CreateReportResult {
  /** 保存されたローカル報告書サマリー */
  record: ReportRecordSummary;
  /** 生成された PDF の総ページ数 */
  pageCount: number;
}

/** OS 標準ディレクトリから解決された既定パス情報 */
export interface DefaultPaths {
  /** 報告書控え保存先の既定ディレクトリ */
  reportsBaseDir: string;
  /** VRChat スクリーンショットの既定監視ディレクトリ */
  watchDir: string;
}

/** ローカルに永続化するフォルダパス設定 */
export interface SurveySettings {
  /** 報告書控え保存先ディレクトリ */
  reportsBaseDir: string;
  /** VRChat スクリーンショット監視ディレクトリ */
  watchDir: string;
}

// --- Photo & Survey Mode Types ---

/** VRChat 写真フォルダから検出・一覧取得した画像メタ情報（Read-Only・座標なし） */
export interface VrchatPhotoItem {
  /** 画像ファイルの絶対パス */
  path: string;
  /** 画像ファイル名 */
  fileName: string;
  /** 写真ルートからの相対パス */
  relativePath: string;
  /** ファイルサイズ（バイト） */
  sizeBytes: number;
  /** 最終更新日時（UTC ISO-8601 文字列） */
  modifiedAt: string;
  /** シャッター検知時の座標がメモリ上にあるかどうか */
  poseCached: boolean;
}

/** シャッター検知時のフロントエンド通知ペイロード（生座標は含めない） */
export interface PhotoDetectedEvent {
  /** 検出された写真の絶対パス */
  path: string;
  /** 写真ファイル名 */
  fileName: string;
  /** 有効な OSC 座標をキャッシュできたか */
  poseCached: boolean;
  /** 有効座標を保持するキャッシュ済み写真件数 */
  cachedPhotoCount: number;
  /** 検知日時（UTC ISO-8601 文字列） */
  detectedAt: string;
}

/** カメラの空間座標・姿勢（VRChat OSC Read-Only 生値・インメモリ専用） */
export interface Pose {
  /** ワールド X 座標 */
  x: number;
  /** ワールド Y 座標 */
  y: number;
  /** ワールド Z 座標 */
  z: number;
  /** X 軸回転角（度） */
  rx: number;
  /** Y 軸回転角（度） */
  ry: number;
  /** Z 軸回転角（度） */
  rz: number;
}

/** OSC 受信の接続設定（ループバック限定・Read-Only） */
export interface OscConfig {
  /** バインド先ホスト（`"127.0.0.1"` | `"::1"`、既定: `"127.0.0.1"`） */
  host: string;
  /** VRChat からの OSC 受信 UDP ポート（既定: `9001`） */
  recvPort: number;
}

/** ローカルループバック OSC 共有リレー上の稼働役割 */
export type OscRelayRole = "stopped" | "leader" | "follower" | "conflict";

/** バックエンドから取得する OSC 受信サービスの稼働ステータス */
export interface OscStatus {
  /** UDP 受信ループが稼働中かどうか */
  isListening: boolean;
  /** バインド対象ホスト */
  host: string;
  /** 受信ポート番号 */
  recvPort: number;
  /** 共有リレー上の現在役割（`stopped` / `leader` / `follower` / `conflict`） */
  relayRole: OscRelayRole;
  /** 直近で受信した空間座標・姿勢 */
  latestPose: Pose | null;
  /** 直近の座標受信日時（UTC ISO-8601 文字列） */
  lastReceivedAt: string | null;
}

/** OSC 座標受信イベントのペイロード */
export interface OscPoseEvent {
  /** 受信した最新の空間座標・姿勢 */
  pose: Pose;
  /** 受信日時（UTC ISO-8601 文字列） */
  receivedAt: string;
}

/** 現在の調査中モード・写真監視・キャッシュ件数・OSC ステータス一式 */
export interface SurveyStatus {
  /** 調査中モードが ON かどうか */
  surveyMode: boolean;
  /** 写真フォルダ監視が ON かどうか */
  isMonitoring: boolean;
  /** 現在監視対象のディレクトリパス */
  watchDir: string | null;
  /** バックエンドメモリに保持中の有効な写真座標キャッシュ件数 */
  cachedPhotoCount: number;
  /** OSC 受信サービスの現在状態 */
  osc: OscStatus;
}

/** 調査中モード切替コマンドの実行結果 */
export interface SurveyModeResult {
  /** 切替後の最新ステータス */
  status: SurveyStatus;
  /** 監視フォルダ未存在などの非致命警告メッセージ */
  warning: string | null;
}

// --- VR Overlay Types (toolkit-vr 2.0 対応) ---

/** オーバーレイ装着対象の手 */
export type HandSide = "left" | "right";

/** 外部オーバーレイとの干渉回避用マウントプリセット */
export type MountPreset =
  "leftInnerWrist" | "leftForearm" | "leftBackHand" | "rightInnerWrist";

/** 同一手に複数対応アプリが起動した際の競合調停モード */
export type CoexistenceMode = "exclusiveTab" | "stackedOffset";

/** パネルを置く場所（手首 / 視界に固定） */
export type PanelPlacement = "wrist" | "headLocked";

/** 視界固定時にボタン群を置く側 */
export type ScreenSide = "left" | "right";

/** 視界固定時に情報欄を置く位置 */
export type HudInfoPosition = "above" | "below" | "oppositeSide" | "hidden";

/** 視界固定時にボタンを指して押す手 */
export type PointerHand = "either" | "left" | "right";

/** 視界固定時の置き方と見た目の設定 */
export interface VrHeadLockedConfig {
  /** ボタン群を置く側 */
  side: ScreenSide;
  /** 情報欄を置く位置 */
  infoPosition: HudInfoPosition;
  /** 正面からボタン群側へ振る角度 [deg]（0〜60） */
  horizontalAngleDeg: number;
  /** 正面からの上下角度 [deg]（上が正、-45〜45） */
  verticalAngleDeg: number;
  /** 目からパネルまでの距離 [m]（0.3〜3.0） */
  distanceM: number;
  /** ボタン群の横幅 [m] */
  buttonsWidthM: number;
  /** 情報欄の横幅 [m] */
  infoWidthM: number;
  /** 非ホバー時のボタン不透明度（0.1〜1.0） */
  idleAlpha: number;
  /** 情報欄の不透明度（0.1〜1.0） */
  infoAlpha: number;
  /** ボタンを押せる手 */
  pointerHand: PointerHand;
  /** 光線の最大到達距離 [m]（0.3〜3.0） */
  rayMaxDistanceM: number;
}

/** マウント位置・角度の微調整オフセット */
export interface VrCustomOffset {
  /** X オフセット [m] */
  xM: number;
  /** Y オフセット [m] */
  yM: number;
  /** Z オフセット [m] */
  zM: number;
  /** X 軸回転 [deg] */
  pitchDeg: number;
  /** Y 軸回転 [deg] */
  yawDeg: number;
  /** Z 軸回転 [deg] */
  rollDeg: number;
}

/** 腕時計チラ見ジェスチャー判定パラメータ */
export interface VrWatchGestureConfig {
  /** ジェスチャー連動表示を有効にするか */
  enabled: boolean;
  /** 表示開始法線角度上限 [deg] */
  showNormalAngleDeg: number;
  /** 非表示復帰法線角度閾値 [deg] */
  hideNormalAngleDeg: number;
  /** 表示開始視線角度上限 [deg] */
  showGazeAngleDeg: number;
  /** 非表示復帰視線角度閾値 [deg] */
  hideGazeAngleDeg: number;
  /** 有効最小距離 [m] */
  minDistanceM: number;
  /** 有効最大距離 [m] */
  maxDistanceM: number;
}

/** タッチ・光線操作の判定パラメータ */
export interface VrTouchConfig {
  /** 光線の最大到達距離 [m] */
  rayMaxDistanceM: number;
  /** 連続押下デバウンス時間 [ms] */
  debounceMs: number;
  /** 押下時の振動パルス時間 [us] */
  hapticPulseUs: number;
  /** 先端オフセット [m] (X, Y, Z) */
  pointerOffsetM: [number, number, number];
}

/** VR オーバーレイ動作設定 */
export interface VrOverlayConfig {
  /** パネル横幅 [m] */
  widthM: number;
  /** パネル不透明度 (0.2〜1.0) */
  alpha: number;
  /** OpenVR 描画優先度 */
  sortOrder: number;
  /** 装着プリセット */
  mountPreset: MountPreset;
  /** 複数対応アプリ共存モード */
  coexistenceMode: CoexistenceMode;
  /** 装着位置・角度の微調整 */
  customOffset: VrCustomOffset;
  /** 腕時計チラ見ジェスチャー設定 */
  watchGesture: VrWatchGestureConfig;
  /** タッチ操作設定 */
  touch: VrTouchConfig;
  /** 任意フォントパス */
  fontPath: string | null;
  /** 任意 OpenVR ライブラリパス */
  openvrDllPath: string | null;
  /** ピア調停ディレクトリ上書き */
  peerDir: string | null;
  /** 追加外部オーバーレイキー */
  extraExternalKeys: string[];
  /** 外部競合時の自動退避フラグ */
  autoEvadeExternal: boolean;
  /** 退避時の描画優先度ブースト */
  evadeSortOrderBoost: number;
  /** 診断モードフラグ */
  diagnosticsEnabled: boolean;
  /** 診断ログ出力先パス */
  diagnosticsLogPath: string | null;
  /** パネルの置き場所 */
  placement: PanelPlacement;
  /** 視界固定時の配置設定 */
  headLocked: VrHeadLockedConfig;
}

/** フロントエンドから Rust 側 VR パネルへ同期する較正済み方位・速度情報 */
export interface VrCalibratedHeadingPayload {
  /** 自動方位補正適用後の進行方位角（度、0〜360 未満） */
  yawDeg: number;
  /** 自動方位補正が確立済みかどうか */
  headingCalibrated: boolean;
  /** 平滑化済みの移動速度（メートル/秒、0 以上） */
  speedMps: number;
}

/** 同一手上の対応ピア情報 */
export interface VrOverlayPeerInfo {
  /** アプリ ID */
  appId: string;
  /** 正式表示名 */
  displayName: string;
  /** 短縮ラベル */
  shortLabel: string;
  /** アクセント色（`#RRGGBB`） */
  accentHex: string;
  /** 装着中の手 */
  hand: HandSide;
  /** マウントプリセット */
  mountPreset: MountPreset;
  /** プロセス ID */
  pid: number;
  /** 最終更新 UNIX 時刻 [ms] */
  updatedAtMs: number;
}

/** VR オーバーレイの現在ランタイム状態 */
export interface VrOverlayStatus {
  /** 稼働中かどうか */
  running: boolean;
  /** SteamVR に接続中かどうか */
  steamvrConnected: boolean;
  /** 使用中バックエンド名 */
  backendName: string;
  /** VR 空間上で可視状態かどうか */
  visible: boolean;
  /** アクティブピアかどうか */
  isActivePeer: boolean;
  /** 現在のアクティブピア ID */
  activePeerId: string | null;
  /** 検出済みピア一覧 */
  peers: VrOverlayPeerInfo[];
  /** 外部オーバーレイ競合名一覧 */
  externalConflicts: string[];
  /** ホバー中のボタン ID */
  hoveredButtonId: string | null;
  /** 現在の装着プリセット */
  mountPreset: MountPreset;
  /** 自動退避後の実効装着プリセット */
  effectiveMountPreset: MountPreset;
  /** 自動退避中かどうか */
  autoEvaded: boolean;
  /** 共存モード */
  coexistenceMode: CoexistenceMode;
  /** 直近エラーまたは接続待機理由 */
  lastError: string | null;
  /** 診断要約文字列 */
  diagnosticsSummary: string | null;
}

// --- Updater, Changelog & Attribution Types ---

/** 利用可能なアップデート情報 */
export interface AvailableUpdateInfo {
  /** 新バージョン文字列 */
  version: string;
  /** リリースノート本文 */
  body: string;
  /** 公開日時文字列 */
  date: string | null;
}

/** 同一メジャー更新・大型アップデートの分離確認結果 */
export interface UpdateCheckSummary {
  /** 同一メジャーバージョン内の更新 */
  sameMajor: AvailableUpdateInfo | null;
  /** メジャーバージョンを引き上げる更新 */
  majorUpgrade: AvailableUpdateInfo | null;
}

/** アップデートダウンロード進捗イベント */
export interface UpdateProgressEvent {
  /** 累計ダウンロードバイト数 */
  downloadedBytes: number;
  /** 総バイト数（不明時は null） */
  totalBytes: number | null;
  /** 進捗率 (0〜100) */
  percent: number;
}

/** ビルド時に注入されるフラットコミット履歴の 1 件 */
export interface CommitEntry {
  /** 短縮コミットハッシュ */
  hash: string;
  /** コミット日付 */
  date: string;
  /** コミットメッセージ 1 行目 */
  subject: string;
  /** 付与されたバージョンタグ（未タグ時は null/undefined） */
  versionTag?: string | null;
}

/** ライセンス帰属表示エントリ */
export interface LicenseAttribution {
  /** ソフトウェア・ライブラリ・フォント名 */
  name: string;
  /** ライセンス種別 */
  license: string;
  /** 用途・説明 */
  description: string;
  /** 参照先 URL */
  url: string;
}
