import { SUPPLEMENTAL_EN } from "../locales/supplemental-schema";
import { supplemental } from "../locales/supplemental";
import { effectiveUiLanguage } from "../i18n";

export interface AudioApplication { id: string; name: string; iconDataUrl?: string | null }
export interface ApplicationSnapshot { supported: boolean; applications: AudioApplication[] }
const copy = {
  en: SUPPLEMENTAL_EN.applicationAudio_copy,
  ja: {
    title: "音声を取得するアプリ", all: "すべてのアプリ", application: "アプリ",
    search: "アプリを検索", refresh: "アプリ一覧を更新", refreshed: "アプリ一覧を更新しました。", loading: "アプリを読み込み中…",
    empty: "アプリが見つかりません。対象のアプリを開いて更新してください。", noMatch: "一致するアプリがありません。", missing: "利用不可",
    unavailable: "選択したアプリを利用できません。アプリを開いて選び直すか、すべてのアプリを選択してください。",
    unsupported: "アプリ音声の取得は macOS と Windows 11（ビルド 20348 以降）に対応しています。",
    failed: "アプリを読み込めません。一覧を更新して再試行してください。", saveFailed: "音声を取得するアプリを切り替えられませんでした。字幕の状態を確認して再試行してください。",
    help: "選択したアプリの音声だけを取得します。ブラウザーのタブは同じアプリに属します。選択してもアプリはミュートされません。Windows ではアプリを開き直した後に再選択が必要です。",
  },
  ...supplemental.applicationAudio_copy,
};
const playbackStreamCopy = {
  en: SUPPLEMENTAL_EN.playbackStream_copy,
  ja: {
    title: "取得する音声ストリーム", all: "すべてのシステム音声", application: "音声ストリーム",
    search: "音声ストリームを検索", refresh: "音声ストリームを更新", refreshed: "音声ストリーム一覧を更新しました。", loading: "音声ストリームを読み込み中…",
    empty: "音声ストリームがありません。音を再生して更新してください。", noMatch: "一致する音声ストリームがありません。", missing: "利用不可",
    unavailable: "この音声ストリームは利用できません。音を再生して選び直すか、すべてのシステム音声を選択してください。",
    unsupported: "音声ストリームの取得には Linux の PulseAudio または PipeWire-Pulse が必要です。",
    failed: "音声ストリームを読み込めません。更新して再試行してください。", saveFailed: "音声ストリームを切り替えられません。字幕の状態を確認して再試行してください。",
    help: "一つの再生ストリームを取得します。同じアプリの複数のストリームは個別に表示されます。再生先や音量は変更しません。ストリーム終了後や Mimi の再起動後は再選択が必要です。",
  },
  ...supplemental.playbackStream_copy,
};
/** Platform changes wording only; native capability decides whether selection is available. */
export function usesPlaybackStreams() { return typeof navigator !== "undefined" && /Linux/i.test(navigator.userAgent); }
export function applicationAudioCopy(language = effectiveUiLanguage()) { return usesPlaybackStreams() ? playbackStreamCopy[language] : copy[language]; }
export function applicationAudioError(message: string): string | null {
  const text = applicationAudioCopy();
  switch (message) {
    case "application_audio_unavailable": return text.unavailable;
    case "application_audio_unsupported": return text.unsupported;
    case "application_audio_list_failed": return text.failed;
    case "application_audio_invalid_target": return text.saveFailed;
    default: return null;
  }
}
