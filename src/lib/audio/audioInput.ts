import { isSystemAudioPermissionDenied, systemAudioPermissionCopy } from "./systemAudioPermissions";
import { SUPPLEMENTAL_EN } from "../locales/supplemental-schema";
import { supplemental } from "../locales/supplemental";
import { effectiveUiLanguage, I18N } from "../i18n";
import type { AudioInput, SystemAudioTarget } from "../types";

export function audioInputLabel(input: AudioInput = "system", target?: SystemAudioTarget): string {
  const systemLabel = target?.kind === "application" ? target.name : I18N.settings.audioInputSystem;
  return input === "both"
    ? `${systemLabel} + ${I18N.settings.audioInputMicrophone}`
    : input === "microphone" ? I18N.settings.audioInputMicrophone : systemLabel;
}

const copy = {
  en: SUPPLEMENTAL_EN.audioInput_copy,
  ja: {
    unavailable: "マイク入力は一時的に利用できません。システム音声を使用してください。",
    missing: "利用できるマイクがありません。接続して、システムの既定の入力に設定してください。",
    permission: "マイクへのアクセスが拒否されました。システムのプライバシー設定で Mimi のマイク利用を許可し、再試行してください。",
    start: "マイクを開始できませんでした。システムの既定の入力とマイクの権限を確認し、再試行してください。",
    running: "音声の取得はすでに実行中です。", cancelled: "音声の取得をキャンセルしました。",
    stopping: "音声の取得を停止中です。しばらくしてから再試行してください。",
    format: "この音声形式を処理できません。システムのサウンド設定で選択した入力を確認してください。",
    stopped: "音声の取得が予期せず停止しました。選択した入力を確認し、字幕を再開してください。",
    timeout: "音声の取得開始がタイムアウトしました。選択した入力を確認し、再試行してください。",
    server: "PulseAudio、または PulseAudio 対応の PipeWire に接続して、再試行してください。",
    switchBusy: "現在の接続処理が完了してから再試行してください。",
    switchSuperseded: "字幕の状態が変わりました。状態を確認してから再試行してください。",
    switchSave: "音声入力を保存できませんでした。再試行してください。",
    switchStop: "以前の音声入力を停止できませんでした。字幕を停止してから再試行してください。",
  },
  ...supplemental.audioInput_copy,
};

const errors: Record<string, keyof typeof copy.en> = {
  microphone_input_unavailable: "unavailable",
  audio_input_switch_busy: "switchBusy",
  audio_input_switch_superseded: "switchSuperseded",
  audio_input_switch_save_failed: "switchSave",
  audio_input_switch_stop_failed: "switchStop",
  "No default microphone is available.": "missing",
  "Microphone capture permission was denied.": "permission",
  "Microphone capture could not be started.": "start",
  "Audio capture is already running.": "running",
  "Audio capture start was cancelled.": "cancelled",
  "The previous audio capture is still stopping.": "stopping",
  "Audio capture could not process the device audio format.": "format",
  "Audio capture stopped unexpectedly.": "stopped",
  "Audio capture setup timed out.": "timeout",
  "Connect to PulseAudio or PipeWire with PulseAudio support to capture audio.": "server",
};

/** Match only safe native labels; never reinterpret arbitrary provider messages. */
export function audioInputErrorMessage(message: string): string | null {
  if (isSystemAudioPermissionDenied(message)) return systemAudioPermissionCopy().denied;
  const key = errors[message];
  return key ? copy[effectiveUiLanguage()][key] : null;
}
