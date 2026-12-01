import { SUPPLEMENTAL_EN } from "../locales/supplemental-schema";
import { supplemental } from "../locales/supplemental";
import { openAIRealtimeErrorMessage } from "../locales/openaiRealtimeErrors";
import { effectiveUiLanguage, I18N } from "../i18n";
import type { ConnectionDiagnostic, SettingsNavigationTarget } from "../ipc";

export type DiagnosticPlatform = "macos" | "windows" | "linux";
const copy = {
  en: SUPPLEMENTAL_EN.connectionDiagnostics_copy,
  ja: {
    storage: "サービスの認証情報を読めません。ローカルファイルへのアクセスを確認するか、再保存してください。",
    linuxStorage: "デスクトップのパスワードストアにアクセスできません。現在のデスクトップセッションで GNOME Keyring などの Secret Service がインストールされ、有効になっていることを確認してください。ストアのロックを解除するかシステムのアクセス許可を承認して、再確認してください。",
    serviceUnavailable: "Linux Secret Service を利用できません。現在のデスクトップセッションで GNOME Keyring などの対応サービスをインストールするか有効にしてください。デスクトップの設定に応じてログアウトして再ログインし、再確認してください。",
    accessDenied: "システムの認証情報ストアがロックされているか、アクセスが拒否されました。ロックを解除するかシステムのアクセス許可を承認して、再確認してください。",
    missing: "認証情報が未設定です。まずサービス設定を保存してください。",
    invalid: "保存された認証情報を読めません。もう一度保存してください。",
    auth: "認証が拒否されました。キーとアカウントの権限を確認し、認証情報を更新してください。",
    quota: "サービスの上限に達しました。しばらくして再試行するか、利用枠を確認してください。",
    translationLimited: "サービスの制限が続いています。しばらくして再試行してください。",
    translationTemporary: "翻訳を一時的に利用できません。再接続してください。",
    translationBacklog: "翻訳が遅れています。再接続してください。",
    translationSourceUnsupported: "現在の翻訳モデルは検出された言語に対応していません。",
    subtitleTooLarge: "サービスの字幕が長すぎます。再接続してください。",
    timeout: "接続がタイムアウトしました。ネットワークやプロキシを確認してください。",
    unreachable: "安全な接続に失敗しました。ネットワーク、プロキシ、システム時刻を確認してください。",
    speechUnreachable: "音声認識サービスに接続できません。サービスの URL、ネットワーク、プロキシを確認してください。ローカルサービスの場合は起動を確認してください。",
    speechTimeout: "音声認識の接続がタイムアウトしました。サービスの準備ができていることと、URL、ネットワーク、プロキシを確認して再試行してください。",
    test: "接続を確認", testing: "確認中…",
    available: "接続可能", unavailable: "利用不可", notTested: "未確認",
    checkSkipped: "UI プレビューモードでは接続を確認できません。通常モードで確認してください。",
    elapsed: "確認時間",
    elapsedHelp: "音声認識はセッション開始、翻訳は短文リクエストの所要時間です。字幕のリアルタイム遅延ではありません。",
    checkFailed: "確認に失敗しました。もう一度お試しください。",
    macosRecovery: "キーチェーンのロック解除かアクセス許可後、再確認してください。",
    windowsRecovery: "資格情報マネージャーのアクセスを確認し、再試行してください。",
    linuxRecovery: "パスワードストアのロック解除かアクセス許可後、再確認してください。",
    reasons: {
      credentialsMissing: "認証情報を保存してください。",
      textTranslationNotConfigured: "文字翻訳サービスを選択して保存してください。",
      credentialsUnavailable: "ローカルファイルへのアクセスを確認するか、認証情報を再保存してください。",
      credentialsServiceUnavailable: "GNOME Keyring などの Secret Service を有効にし、再確認してください。",
      credentialsAccessDenied: "認証情報ストアのロックを解除するかアクセスを許可してください。",
      invalidConfiguration: "サービス設定を確認してください。",
      unsupportedLanguage: "選択した入力言語に対応していません。入力言語または音声認識サービスを変更してください。",
      authenticationRejected: "認証情報とアカウントの権限を確認してください。",
      serviceRejected: "サービスがリクエストを拒否しました。",
      quotaExhausted: "サービスの利用枠または残高が不足しています。利用中のサービスの料金と使用量を確認してください。",
      concurrencyLimited: "サービスのリクエスト制限に達しました。しばらくして再試行するか、同時リクエスト数を減らしてください。",
      timeout: "接続がタイムアウトしました。",
      unreachable: "サービスに接続できません。",
    },
  },
  ...supplemental.connectionDiagnostics_copy,
};
export function diagnosticPlatform(userAgent = typeof navigator === "undefined" ? "" : navigator.userAgent): DiagnosticPlatform {
  return /Mac/.test(userAgent) ? "macos" : /Windows/.test(userAgent) ? "windows" : "linux";
}
export function diagnosticCopy(platform: DiagnosticPlatform = diagnosticPlatform()) {
  const labels = copy[effectiveUiLanguage()];
  const recovery = labels[`${platform}Recovery`];
  return {
    ...labels,
    storage: labels.storage,
    reasons: { ...labels.reasons, credentialsAccessDenied: recovery,
      protocolInvalid: I18N.settings.customSpeechProtocolInvalid,
      appleSpeechAssetsMissing: I18N.settings.appleSpeechAssetsMissing,
      appleSpeechPreparing: I18N.settings.appleSpeechPreparationInProgress,
      appleSpeechStatusFailed: I18N.settings.appleSpeechLoadFailed,
      appleSpeechLanguageUnsupported: I18N.settings.appleSpeechLanguageUnsupported,
      appleSpeechUnavailable: I18N.settings.appleSpeechUnavailable,
      appleSpeechRecognitionFailed: I18N.settings.appleSpeechRecognitionFailed,
      appleTranslationAssetsMissing: I18N.settings.appleTranslationAssetsMissing,
      appleTranslationLanguageUnsupported: I18N.settings.appleTranslationUnsupported,
      appleTranslationUnavailable: I18N.settings.appleTranslationUnavailable,
      appleTranslationFailed: I18N.settings.appleTranslationFailed,
    },
  };
}
export function credentialUnavailableHelp(platform: DiagnosticPlatform = diagnosticPlatform()): string {
  return diagnosticCopy(platform).storage;
}
export function connectionDiagnosticMessage(result: ConnectionDiagnostic, platform?: DiagnosticPlatform): string {
  const labels = diagnosticCopy(platform);
  if (result.service === "available") return labels.available;
  const credentialReason = {
    missing: "credentialsMissing", unavailable: "credentialsUnavailable",
    serviceUnavailable: "credentialsServiceUnavailable", accessDenied: "credentialsAccessDenied", invalid: "invalidConfiguration",
  } as const;
  const reasonCode = result.reason ?? (result.credential === "present" ? null : credentialReason[result.credential]);
  const reason = reasonCode ? labels.reasons[reasonCode] : null;
  if (reason) return `${labels.unavailable}: ${reason}`;
  if (result.service === "notTested") return labels.checkSkipped;
  return result.service === "unavailable" ? labels.unavailable : labels.checkFailed;
}
const deepLXErrors = {
  en: SUPPLEMENTAL_EN.connectionDiagnostics_deepLXErrors,
  ja: {
    timeout: "DeepLX がタイムアウトしました。文字翻訳 URL、ネットワーク、サーバーを確認し、字幕を再開してください。",
    connection: "DeepLX に接続できません。文字翻訳 URL、ネットワーク、サーバーを確認し、字幕を再開してください。",
    response: "DeepLX の翻訳が無効または空です。文字翻訳 URL が DeepLX /translate JSON API に対応しているか確認してください。",
    size: "DeepLX の応答が大きすぎます。サーバーの /translate 応答を確認してください。",
    rejected: "DeepLX がリクエストを拒否しました。文字翻訳 URL と任意の Bearer token をサーバー管理者に確認してください。",
  },
  ...supplemental.connectionDiagnostics_deepLXErrors,
};
const openAICompatibleErrors = {
  en: SUPPLEMENTAL_EN.connectionDiagnostics_openAICompatibleErrors,
  ja: {
    timeout: "外部翻訳サービスがタイムアウトしました。サービスとネットワークを確認し、字幕を再開してください。",
    connection: "外部翻訳サービスに接続できません。URL とネットワークを確認し、字幕を再開してください。",
    response: "外部翻訳サービスのテキストが無効または空です。非ストリーミング Chat Completions と choices[0].message.content の応答に対応しているか確認してください。",
    size: "外部翻訳サービスの応答が大きすぎます。サーバーの応答を確認してください。",
    rejected: "外部翻訳サービスがリクエストを拒否しました。API Key、モデル名、サービス URL を確認してください。",
  },
  ...supplemental.connectionDiagnostics_openAICompatibleErrors,
};
// These are exact, content-free labels emitted by the built-in clients. Keep
// provider response bodies and native transport details outside this allowlist.
const builtinServiceErrors = {
  unreachable: new Set([
    "The OpenAI Realtime Translation connection failed.",
    "The OpenAI Realtime Translation session is not connected.",
    "The Gemini Live Translation connection failed.",
    "The Gemini Live Translation session is not connected.",
    "The Azure OpenAI Realtime Translation connection failed.",
    "The Azure OpenAI Realtime Translation session is not connected.",
    "The xAI Grok Voice connection failed.",
    "The xAI Grok Voice session is not connected.",
  ]),
  timeout: new Set([
    "The OpenAI Realtime Translation connection stopped responding.",
    "OpenAI Realtime Translation did not confirm the session configuration in time.",
    "The Gemini Live Translation connection stopped responding.",
    "Gemini Live Translation did not confirm the session configuration in time.",
    "The Azure OpenAI Realtime Translation connection stopped responding.",
    "Azure OpenAI Realtime Translation did not confirm the session configuration in time.",
    "The xAI Grok Voice connection stopped responding.",
    "xAI Grok Voice did not confirm the session configuration in time.",
    "xAI Grok Voice did not finish the final turn in time.",
  ]),
  rejected: new Set([
    "OpenAI Realtime Translation rejected the session configuration.",
    "OpenAI Realtime Translation rejected the session.",
    "Gemini Live Translation rejected the session configuration.",
    "Gemini Live Translation rejected the session.",
    "Azure OpenAI Realtime Translation rejected the session configuration.",
    "Azure OpenAI Realtime Translation rejected the session.",
    "xAI Grok Voice rejected the session configuration.",
    "xAI Grok Voice rejected the session.",
  ]),
  missing: new Set([
    "Add an OpenAI API key in Settings.",
    "Add a Google Gemini API key in Settings.",
    "Add an Azure OpenAI API key in Settings.",
    "Add an xAI API key in Settings.",
  ]),
  invalidConfiguration: new Set([
    "Enter a valid Azure OpenAI resource endpoint in Settings.",
    "Enter Azure OpenAI translation and transcription deployment names in Settings.",
    "The Azure OpenAI endpoint must be an official HTTPS resource endpoint.",
    "The Azure OpenAI deployment name is invalid.",
  ]),
  unsupportedLanguage: new Set([
    "OpenAI Realtime Translation requires a translated output language.",
    "Gemini Live Translation requires a translated output language.",
    "Azure OpenAI Realtime Translation requires a translated output language.",
    "xAI Grok Voice requires a translated output language.",
  ]),
  interrupted: new Set([
    "gemini_live_service_unavailable",
    "OpenAI Realtime Translation returned an invalid response.",
    "Gemini Live Translation returned an invalid response.",
    "Azure OpenAI Realtime Translation returned an invalid response.",
    "xAI Grok Voice returned an invalid response.",
    "xAI Grok Voice did not complete the current turn.",
  ]),
};

function builtinServiceErrorMessage(error: string): string | null {
  const labels = diagnosticCopy();
  if (["openai_realtime_provider_error", "xai_realtime_provider_error", "gemini_live_provider_error"].includes(error)) return labels.reasons.serviceRejected;
  if (builtinServiceErrors.unreachable.has(error)) return labels.unreachable;
  if (builtinServiceErrors.timeout.has(error)) return labels.timeout;
  if (builtinServiceErrors.missing.has(error)) return labels.missing;
  if (builtinServiceErrors.invalidConfiguration.has(error)) return labels.reasons.invalidConfiguration;
  if (builtinServiceErrors.unsupportedLanguage.has(error)) return I18N.settings.languageSwitchUnsupported;
  if (builtinServiceErrors.interrupted.has(error)) return labels.translationTemporary;
  if (builtinServiceErrors.rejected.has(error)) return `${labels.reasons.serviceRejected} ${labels.reasons.invalidConfiguration}`;
  return null;
}

/** Match only sanitized backend labels; never interpolate arbitrary native errors. */
export function credentialErrorMessage(error: unknown, platform?: DiagnosticPlatform): string | null {
  if (typeof error !== "string") return null;
  if (error === "apple_translation_assets_missing") return I18N.settings.appleTranslationAssetsMissing;
  if (error === "apple_translation_source_required") return I18N.settings.appleTranslationChooseSource;
  if (error === "apple_translation_language_unsupported") return I18N.settings.appleTranslationUnsupported;
  if (error === "apple_translation_unavailable" || error === "apple_translation_ui_test_unavailable") return I18N.settings.appleTranslationUnavailable;
  if (error === "apple_translation_status_failed") return I18N.settings.appleTranslationStatusFailed;
  if (error === "apple_translation_prepare_failed") return I18N.settings.appleTranslationPrepareFailed;
  if (error === "apple_translation_cancelled") return I18N.settings.appleTranslationCancelled;
  if (error === "apple_translation_busy") return I18N.settings.appleTranslationBusy;
  if (["apple_translation_timeout", "apple_translation_failed", "apple_translation_invalid_input", "apple_translation_invalid_result"].includes(error)) return I18N.settings.appleTranslationFailed;
  if (error === "apple_speech_assets_missing") return I18N.settings.appleSpeechAssetsMissing;
  if (error === "apple_speech_language_unsupported") return I18N.settings.appleSpeechLanguageUnsupported;
  if (error === "apple_speech_translation_language_unsupported") return I18N.settings.appleSpeechTranslationLanguageUnsupported;
  if (error === "apple_speech_unavailable" || error === "apple_speech_ui_test_unavailable") return I18N.settings.appleSpeechUnavailable;
  if (error === "apple_speech_status_failed") return I18N.settings.appleSpeechLoadFailed;
  if (error === "apple_speech_prepare_failed") return I18N.settings.appleSpeechPrepareFailed;
  if (error === "apple_speech_service_unavailable" || error === "apple_speech_runtime_service_unavailable") return I18N.settings.appleSpeechServiceUnavailable;
  if (error === "apple_speech_reservation_limit") return I18N.settings.appleSpeechReservationLimit;
  if (error === "apple_speech_download_cancelled") return I18N.settings.appleSpeechDownloadCancelled;
  if (error === "apple_speech_download_timeout") return I18N.settings.appleSpeechDownloadTimeout;
  if (error === "apple_speech_download_network") return I18N.settings.appleSpeechDownloadNetwork;
  if (error === "apple_speech_download_storage") return I18N.settings.appleSpeechDownloadStorage;
  if (error === "apple_speech_resources_unavailable") return I18N.settings.appleSpeechResourcesUnavailable;
  if (error === "apple_speech_preparing") return I18N.settings.appleSpeechPreparationInProgress;
  if (["apple_speech_setup_timeout", "apple_speech_start_failed", "apple_speech_recognition_failed", "apple_speech_runtime_timeout", "apple_speech_stream_closed", "apple_speech_audio_failed", "apple_speech_not_connected", "apple_speech_result_backlog", "apple_speech_invalid_result", "apple_speech_finalize_timeout"].includes(error)) return I18N.settings.appleSpeechRecognitionFailed;
  if (error === "gemini_transcribe_credentials_missing") return diagnosticCopy().missing;
  if (error === "gemini_transcribe_authentication_failed") return diagnosticCopy().auth;
  if (error === "gemini_transcribe_language_unsupported") return diagnosticCopy().reasons.unsupportedLanguage;
  if (error === "gemini_transcribe_unreachable" || error === "gemini_transcribe_not_connected") return diagnosticCopy().speechUnreachable;
  if (error === "gemini_transcribe_setup_timeout" || error === "gemini_transcribe_health_timeout") return diagnosticCopy().speechTimeout;
  if (error === "gemini_transcribe_session_rejected") return diagnosticCopy().reasons.serviceRejected;
  if (error === "gemini_transcribe_protocol_invalid" || error === "gemini_transcribe_audio_invalid") return diagnosticCopy().checkFailed;
  if (error === "xai_stt_credentials_missing") return diagnosticCopy().missing;
  if (error === "xai_stt_authentication_failed") return diagnosticCopy().auth;
  if (error === "xai_stt_language_unsupported") return diagnosticCopy().reasons.unsupportedLanguage;
  if (error === "xai_stt_unreachable" || error === "xai_stt_not_connected") return diagnosticCopy().speechUnreachable;
  if (error === "xai_stt_setup_timeout" || error === "xai_stt_health_timeout") return diagnosticCopy().speechTimeout;
  if (error === "xai_stt_session_rejected") return diagnosticCopy().reasons.serviceRejected;
  if (error === "xai_stt_protocol_invalid" || error === "xai_stt_audio_invalid") return diagnosticCopy().checkFailed;
  if (error === "Enter a valid xAI text model name (up to 256 bytes).") return I18N.settings.openAICompatibleModelInvalid;
  if (error === "Invalid xAI speech mode or text model." || error === "xAI speech options require an xAI configuration.") return diagnosticCopy().reasons.invalidConfiguration;
  if (error === "custom_speech_endpoint_invalid") return I18N.settings.customSpeechEndpointInvalid;
  if (error === "custom_speech_model_invalid") return I18N.settings.customSpeechModelInvalid;
  if (error === "custom_speech_session_rejected") return I18N.settings.customSpeechRejected;
  if (error === "custom_speech_unreachable") return I18N.settings.customSpeechUnreachable;
  if (error === "custom_speech_protocol_invalid") return I18N.settings.customSpeechProtocolInvalid;
  if (error === "custom_speech_credentials_missing") return diagnosticCopy().missing;
  if (error === "custom_speech_authentication_failed") return diagnosticCopy().auth;
  if (error === "custom_speech_setup_timeout" || error === "custom_speech_health_timeout") return diagnosticCopy().timeout;
  if (error === "custom_speech_not_connected") return I18N.settings.customSpeechUnreachable;
  if (error === "custom_speech_audio_invalid") return I18N.settings.customSpeechProtocolInvalid;
  if (error === "text_translation_credentials_missing") return diagnosticCopy().missing;
  if (error === "translation_rate_limited") return diagnosticCopy().translationLimited;
  if (error === "translation_temporarily_unavailable") return diagnosticCopy().translationTemporary;
  if (error === "translation_source_unsupported") return diagnosticCopy().translationSourceUnsupported;
  if (error === "subtitle_text_too_large" || error === "The subtitle service returned too much text.") return diagnosticCopy().subtitleTooLarge;
  if (error === "Translation fell behind live audio. mimi is reconnecting.") return diagnosticCopy().translationBacklog;
  if (error.startsWith("You exceeded your current quota, please check your plan and billing details.")) return diagnosticCopy().quota;
  const dlx = deepLXErrors[effectiveUiLanguage()];
  if (error.startsWith("DeepLX timed out.")) return dlx.timeout;
  if (error.startsWith("Could not connect to DeepLX.")) return dlx.connection;
  if (error.startsWith("DeepLX returned an invalid or empty translation.")) return dlx.response;
  if (error.startsWith("DeepLX returned too much data.")) return dlx.size;
  const rejected = /^DeepLX rejected the request \(code (\d{1,3})\)\./.exec(error);
  if (rejected) return `${dlx.rejected} (${rejected[1]})`;

  const compatible = openAICompatibleErrors[effectiveUiLanguage()];
  if (error === "The OpenAI-compatible endpoint is invalid." || error.startsWith("Use an HTTPS OpenAI-compatible endpoint") || error.startsWith("Check the custom translation service address.")) return I18N.settings.deepLXEndpointInvalid;
  if (error === "The OpenAI-compatible model name is invalid." || error.startsWith("Enter a model name without control characters")) return I18N.settings.openAICompatibleModelInvalid;
  if (error.startsWith("Enter a valid API key for the custom translation service.")) return I18N.settings.openAICompatibleApiKeyInvalid;
  if (error.startsWith("The selected language is not supported by this custom translation route.")) return diagnosticCopy().translationSourceUnsupported;
  if (error.startsWith("The custom translation service timed out.")) return compatible.timeout;
  if (error.startsWith("Could not connect to the custom translation service.")) return compatible.connection;
  if (error.startsWith("The custom translation service returned invalid or empty text.")) return compatible.response;
  if (error.startsWith("The custom translation service returned too much data.")) return compatible.size;
  const compatibleRejected = /^The custom translation service rejected the request \(HTTP (\d{1,3})\)\./.exec(error);
  if (compatibleRejected) return `${compatible.rejected} (HTTP ${compatibleRejected[1]})`;

  if (error === "credential_service_unavailable") return diagnosticCopy(platform).serviceUnavailable;
  if (error === "credential_store_access_denied") return diagnosticCopy(platform).accessDenied;
  if (error === "credential_store_unavailable" || error === "The system credential store is unavailable.") return diagnosticCopy(platform).storage;
  const builtinMessage = openAIRealtimeErrorMessage(error) ?? builtinServiceErrorMessage(error);
  if (builtinMessage) return builtinMessage;
  if (error === "credential_authentication_failed") return diagnosticCopy().auth;
  if (/^Add the connection credentials for .+ in Settings\.$/.test(error)) return diagnosticCopy().missing;
  if (/^(The saved credentials could not be read\.|The saved credentials do not match the selected service\.|One or more credential fields are invalid\.)$/.test(error)) return diagnosticCopy().invalid;
  return null;
}
export function profileErrorMessage(error: unknown, fallback = I18N.settings.profileActionFailed): string {
  const label = error instanceof Error ? error.message : error;
  if (label === "profile_language_preset_unsupported") return I18N.settings.profileLanguagesUnsupported;
  if (label === "profile_switch_recording_requires_stop") return I18N.settings.profileSwitchRecordingRequiresStop;
  if (label === "profile_switch_busy" || label === "profile_switch_superseded") return I18N.settings.profileSwitchBusy;
  if (typeof error === "string" && error.startsWith("Use an HTTPS DeepLX endpoint")) return I18N.settings.deepLXEndpointInvalid;
  return sessionActionErrorMessage(label, fallback);
}

/** Exact safe labels only: navigation never starts capture or downloads resources. */
export function sessionErrorSettingsTarget(error: unknown): SettingsNavigationTarget | null {
  const label = error instanceof Error ? error.message : error;
  if (typeof label === "string" && [
    "apple_speech_assets_missing", "apple_speech_preparing", "apple_speech_prepare_failed",
    "apple_speech_service_unavailable", "apple_speech_reservation_limit", "apple_speech_download_cancelled",
    "apple_speech_download_timeout", "apple_speech_download_network", "apple_speech_download_storage",
    "apple_speech_resources_unavailable",
  ].includes(label)) {
    return "appleSpeechResources";
  }
  if (typeof label !== "string") return null;
  if (["apple_speech_language_unsupported", "apple_speech_translation_language_unsupported",
    "apple_translation_source_required", "apple_translation_language_unsupported",
    "source_switch_unsupported", "target_switch_unsupported", "translation_source_unsupported",
    "gemini_transcribe_language_unsupported"].includes(label) ||
    builtinServiceErrors.unsupportedLanguage.has(label)) return "voice";
  if ([
    "apple_translation_assets_missing",
    "apple_translation_unavailable",
    "apple_translation_prepare_failed",
    "apple_translation_status_failed",
    "credential_authentication_failed",
    "custom_speech_authentication_failed",
    "custom_speech_credentials_missing",
    "custom_speech_endpoint_invalid",
    "custom_speech_model_invalid",
    "text_translation_credentials_missing",
    "gemini_transcribe_credentials_missing",
    "gemini_transcribe_authentication_failed",
    "xai_stt_credentials_missing",
    "xai_stt_authentication_failed",
    "xai_stt_language_unsupported",
    "Enter a valid xAI text model name (up to 256 bytes).",
    "Invalid xAI speech mode or text model.",
    "openai_realtime_permission_denied",
    "openai_realtime_quota_exhausted",
    "openai_realtime_model_unavailable",
    "openai_realtime_invalid_request",
  ].includes(label) || builtinServiceErrors.missing.has(label) ||
    builtinServiceErrors.invalidConfiguration.has(label)) return "service";
  return null;
}

/** Keep language failures actionable without exposing arbitrary IPC/provider text. */
export function languageActionErrorMessage(error: unknown, fallback: string): string {
  const label = error instanceof Error ? error.message : error;
  if (label === "source_switch_busy" || label === "target_switch_busy") return I18N.settings.languageSwitchBusy;
  if (label === "source_switch_superseded" || label === "language_switch_superseded") return I18N.settings.languageSwitchSuperseded;
  if (label === "source_switch_unsupported" || label === "target_switch_unsupported") return I18N.settings.languageSwitchUnsupported;
  if (label === "source_switch_save_failed" || label === "target_switch_save_failed") return I18N.settings.languageSaveFailed;
  if (label === "source_switch_profile" || label === "target_switch_profile") return I18N.settings.languageSwitchProfileUnavailable;
  if (label === "Listening settings cannot be changed while a session is active.") return I18N.settings.languageChangeRequiresStop;
  return sessionActionErrorMessage(label, fallback);
}


/** Reuse the same allowlisted provider causes for pause/resume and start actions. */
export function sessionActionErrorMessage(error: unknown, fallback: string): string {
  const label = error instanceof Error ? error.message : error;
  return credentialErrorMessage(label) ?? fallback;
}
