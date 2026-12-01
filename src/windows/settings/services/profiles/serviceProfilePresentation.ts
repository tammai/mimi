import { I18N } from "../../../../lib/i18n";
import {
  isCustomSpeechProvider,
  isIndependentAsrProfile,
  textTranslationForProfile,
} from "../../../../lib/providers/providerCapabilities";
import { speechRecognitionDisplayName } from "../../../../lib/providers/speechRecognitionName";
import { textTranslationDisplayName } from "../../../../lib/providers/textTranslationName";
import type { CredentialState, ServiceProfile, ServiceProvider } from "../../../../lib/types";

export function profileDescription(profile: ServiceProfile): string {
  if(profile.provider === "appleSpeech") return I18N.settings.appleSpeechDescription;
  if(isCustomSpeechProvider(profile.provider)) {
    return [I18N.settings.customSpeechDescription, I18N.settings.customSpeechLanguages].join("\n");
  }
  if(isIndependentAsrProfile(profile)) {
    const translation = textTranslationForProfile(profile);
    return [
      `${I18N.settings.speechRecognition}: ${speechRecognitionDisplayName(profile)}`,
      `${I18N.settings.textTranslationLabel}: ${translation === "followService"
        ? I18N.settings.customSpeechNoTranslation
        : textTranslationDisplayName(profile)}`,
      I18N.settings.customSpeechTranslationHelp,
    ].join(
      "\n"
    );
  }
  return providerDescription(profile.provider);
}

export function profileSecondaryLabel(profile: ServiceProfile): string | null {
  // The primary mark already identifies the provider. Only a user-defined
  // recognizer alias adds information beyond the configuration name and mark.
  const alias = profile.speechRecognitionName?.trim();
  return isCustomSpeechProvider(profile.provider) && alias
    && alias.toLowerCase() !== profile.name.trim().toLowerCase()
    ? alias
    : null;
}

export function providerDescription(provider: ServiceProvider): string {
  switch(provider) {
    case "appleSpeech":
      return I18N.settings.appleSpeechDescription;
    case "customOpenAIASR":
      return [I18N.settings.customSpeechRequirementsOpenAI, I18N.settings.customSpeechLanguages].join("\n");
    case "openAIRealtime":
      return I18N.settings.providerOpenAIDescription;
    case "googleGeminiLive":
      return I18N.settings.providerGoogleGeminiDescription;
    case "azureOpenAIRealtime":
      return I18N.settings.providerAzureOpenAIDescription;
    case "xAIRealtime":
      return I18N.settings.providerXAIDescription;
  }
}

export function credentialStateText(state: CredentialState, nativeSpeech = false): string {
  if(nativeSpeech) {
    return state === "present"
      ? I18N.settings.appleSpeechServiceReady
      : state === "missing"
        ? I18N.settings.appleSpeechNeedsSetup
        : I18N.settings.appleSpeechUnavailable;
  }
  switch(state) {
    case "present":
      return I18N.settings.credentialPresent;
    case "missing":
      return I18N.settings.credentialMissing;
    case "unavailable":
      return I18N.settings.credentialUnavailable;
  }
}
