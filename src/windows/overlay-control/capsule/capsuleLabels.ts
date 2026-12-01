import { SUPPLEMENTAL_EN } from "../../../lib/locales/supplemental-schema";
import { supplemental } from "../../../lib/locales/supplemental";
import { activeServiceProfile, isCustomSpeechProvider } from "../../../lib/providers/providerCapabilities";
import { effectiveUiLanguage } from "../../../lib/i18n";
import { sourceLanguageDisplayName, targetLanguageDisplayName, type SettingsSnapshot } from "../../../lib/types";

const labels = {
  en: SUPPLEMENTAL_EN.capsuleLabels_labels,
  ja: { auto: "自動", serviceDefault: "サービス既定", zh: "中国語", en: "英語", ja: "日本語", ko: "韓国語", original: "原文", error: "エラー", idle: "待機", paused: "一時停止", translating: "翻訳中", connecting: "接続中", stopping: "終了中" },
  ...supplemental.capsuleLabels_labels,
  // Compact labels leave room for input/recording marks. Accessible status
  // still uses the complete localized phrases from the overlay copy.
  de: { ...supplemental.capsuleLabels_labels.de, auto: "Auto" },
  ru: { ...supplemental.capsuleLabels_labels.ru, paused: "Пауза" },
};

export function capsuleLabels(settings: Pick<SettingsSnapshot, "sourceLanguage" | "targetLanguage"> & Partial<Pick<SettingsSnapshot, "profiles" | "activeProfileId">>, phase: "error" | "idle" | "paused" | "translating" | "connecting" | "stopping" | null, language = effectiveUiLanguage()) {
  const text = labels[language];
  const profile = settings.profiles && settings.activeProfileId ? activeServiceProfile({ profiles: settings.profiles, activeProfileId: settings.activeProfileId }) : undefined;
  return {
    source: settings.sourceLanguage === "auto" && profile &&
      isCustomSpeechProvider(profile.provider)
      ? text.serviceDefault : settings.sourceLanguage in text
      ? text[settings.sourceLanguage as keyof typeof text]
      : sourceLanguageDisplayName(settings.sourceLanguage, language),
    target: settings.targetLanguage in text
      ? text[settings.targetLanguage as keyof typeof text]
      : targetLanguageDisplayName(settings.targetLanguage, language),
    phase: phase ? text[phase] : null,
  };
}
