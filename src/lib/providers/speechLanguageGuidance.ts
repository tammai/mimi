import { I18N, providerDisplayName } from "../i18n";
import { activeServiceProfile, isCustomSpeechProvider, usesBuiltinAsr, sourceLanguagesForSettings, textTranslationForProfile } from "./providerCapabilities";
import { textTranslationDisplayName } from "./textTranslationName";
import { SOURCE_LANGUAGE_DISPLAY_NAMES, type SettingsSnapshot, type SourceLanguage } from "../types";

type LanguageSettings = Pick<SettingsSnapshot, "profiles" | "activeProfileId" | "targetLanguage" | "languageCapabilities">;

/** Describe the actual request semantics, never infer a custom model's capabilities. */
export function speechLanguageGuidance(settings: LanguageSettings) {
  const profile = activeServiceProfile(settings);
  const provider = profile?.provider ?? "openAIRealtime";
  const custom = isCustomSpeechProvider(provider);
  const appleTranslation = profile && textTranslationForProfile(profile) === "apple" && settings.targetLanguage !== "original";
  const sources = sourceLanguagesForSettings(settings);
  const meaning = provider === "appleSpeech" ? I18N.settings.appleSpeechLanguageHelp : provider === "googleGeminiLive" && !usesBuiltinAsr(profile!) ? I18N.settings.recognitionGeminiAutomaticHelp : custom ? I18N.settings.recognitionCustomHelp
    : provider === "xAIRealtime" || !!profile && usesBuiltinAsr(profile)
      ? I18N.settings.recognitionHintHelp
      : sources.length === 1 && sources[0] === "auto"
        ? I18N.settings.recognitionAutomaticHelp : I18N.settings.recognitionExplicitHelp;
  const parameter = provider === "customOpenAIASR" ? I18N.settings.recognitionOpenAIParameter : "";
  return {
    help: [meaning, parameter, appleTranslation ? I18N.settings.appleTranslationChooseSource : ""].filter(Boolean).join("\n"),
    notice: custom ? profile?.customSpeechSourceLanguages == null ? I18N.settings.recognitionCustomNotice : I18N.settings.recognitionDeclaredNotice : null,
    catalogHelp: provider === "appleSpeech" ? I18N.settings.appleSpeechLanguageHelp : I18N.settings.languageConfigurationHelp(providerDisplayName(provider), settings.targetLanguage === "original" ? I18N.settings.skipTranslation : profile ? textTranslationDisplayName(profile) : providerDisplayName(provider)),
    optionLabel: (source: SourceLanguage) => custom && source === "auto" ? I18N.settings.recognitionServiceDefault : SOURCE_LANGUAGE_DISPLAY_NAMES[source],
  };
}
