import languageCatalogs from "../../../shared/provider-language-catalogs.json";
import contract from "../../../shared/translation-contracts.json";
import xaiStt from "../../../shared/mimi-runtime/src/core/protocols/recognition/xai_stt.rs?raw";
import { describe, expect, it } from "vitest";
import { SOURCE_LANGUAGE_CODES, TARGET_LANGUAGE_CODES, type SettingsSnapshot } from "../types";
import {
  SERVICE_PROVIDERS,
  capabilitiesForProvider,
  OPENAI_TRANSLATION_TARGETS,
  textTranslationForProfile,
  activeServiceProfile,
  capabilitiesForProfile,
  credentialStateForTarget,
  sourceLanguagesForSettings,
  subtitlePreferencesChanged,
  targetLanguageAfterSourceSwitch,
  targetLanguagesForSettings,
  translationModesForSettings,
} from "./providerCapabilities";

it("treats no selected profile as setup required and preserves genuine storage failures", () => {
  expect(credentialStateForTarget(undefined, "zh")).toBe("missing");
  expect(credentialStateForTarget({ id: "saved", name: "Saved", provider: "googleGeminiLive", credentialState: "unavailable" }, "zh")).toBe("unavailable");
});

it("requires only custom speech credentials for Original while translated targets require both stages", () => {
  const profile = { id: "custom", name: "Custom", provider: "customOpenAIASR", credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing", textTranslation: "deepL" } as const;
  expect(credentialStateForTarget(profile, "original")).toBe("present");
  expect(credentialStateForTarget(profile, "zh")).toBe("missing");
  expect(capabilitiesForProfile(profile).targetLanguages).toEqual(["original", ...languageCatalogs.deepL.targetLanguages]);
  expect(capabilitiesForProfile({ ...profile, textTranslation: "followService" }).targetLanguages).toEqual(["original"]);
});

const BASE_SETTINGS: SettingsSnapshot = {
  profiles: [
    {
      id: "gemini",
      name: "Google Gemini",
      provider: "googleGeminiLive",
      credentialState: "present",
    },
    {
      id: "openai",
      name: "OpenAI Realtime",
      provider: "openAIRealtime",
      credentialState: "missing",
    },
  ],
  activeProfileId: "gemini",
  sourceLanguage: "auto",
  targetLanguage: "zh",
  translationMode: "highQuality",
  fontSize: 18,
  subtitleBackgroundOpacity: 80,
  subtitleColor: "white",
  subtitleAlignment: "center",
  subtitleDisplayMode: "translation",
  showSubtitleDividers: false,
  pulseAnimation: null,
  pulseStyle: "ribbon",
  subtitleAnimation: null,
  subtitleBlendsWithBackground: false,
  isOverlayLocked: false,
  uiLanguage: null,
  retainSessionHistory: false,
  recordSessionAudio: false, audioInput: "system",
  windowsAudioSource: "",
  systemAudioTarget: { kind: "system" },
  showInDock: false,
  networkProxy: { mode: "system", url: null },
};

it("uses only a matching native Apple text catalog, including an empty catalog", () => {
  const profile = { id: "xai", name: "xAI", provider: "xAIRealtime", xaiSpeechMode: "asrMt", textTranslation: "apple", credentialState: "present" } as const;
  const base = { ...BASE_SETTINGS, profiles: [profile], activeProfileId: profile.id };
  expect(sourceLanguagesForSettings(base)).toEqual([]);
  expect(targetLanguagesForSettings(base)).toEqual(["original"]);
  const languageCapabilities = { profileId: profile.id, provider: profile.provider, xaiSpeechMode: "asrMt", textTranslation: "apple", targetLanguage: "zh", sourceLanguages: ["en", "ja"], targetLanguages: ["original", "zh", "en", "ja"] } as const;
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities })).toEqual(["en", "ja"]);
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities: { ...languageCapabilities, sourceLanguages: ["auto"] } })).toEqual([]);
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities: { ...languageCapabilities, sourceLanguages: [] } })).toEqual([]);
  expect(targetLanguagesForSettings({ ...base, languageCapabilities: { ...languageCapabilities, textTranslation: "deepL" } })).toEqual(["original"]);
  expect(sourceLanguagesForSettings({ ...base, targetLanguage: "original" })).toContain("auto");
});

it("accepts a custom Apple catalog only for the current recognition declaration and never adds auto", () => {
  const profile = { id: "custom", name: "Custom", provider: "customOpenAIASR", textTranslation: "apple", credentialState: "present", customSpeechSourceLanguages: ["en", "fr"] } as const;
  const base = { ...BASE_SETTINGS, profiles: [{ ...profile, customSpeechSourceLanguages: [...profile.customSpeechSourceLanguages] }], activeProfileId: profile.id };
  const languageCapabilities = { profileId: profile.id, provider: profile.provider, textTranslation: "apple", targetLanguage: "zh", sourceLanguages: ["en", "fr", "ja"], targetLanguages: ["original", "zh", "en"], customSpeechSourceLanguages: profile.customSpeechSourceLanguages } as const;
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities })).toEqual(["en", "fr"]);
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities: { ...languageCapabilities, customSpeechSourceLanguages: ["en"] } })).toEqual([]);
});

it("uses only this Mac's stamped Apple languages without inventing automatic detection or a fallback", () => {
  const apple = { id: "apple", provider: "appleSpeech", name: "Apple Speech", credentialState: "missing", speechCredentialState: "present", textTranslation: "openAICompatible" } as const;
  const base = { ...BASE_SETTINGS, profiles: [apple], activeProfileId: apple.id };
  expect(sourceLanguagesForSettings(base)).toEqual([]);
  const languageCapabilities = { profileId: apple.id, provider: apple.provider, textTranslation: apple.textTranslation, targetLanguage: "zh", sourceLanguages: ["en", "fr"], targetLanguages: ["original", "zh", "en", "ja"] } as const;
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities })).toEqual(["en", "fr"]);
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities: { ...languageCapabilities, sourceLanguages: ["auto"] } })).toEqual([]);
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities: { ...languageCapabilities, sourceLanguages: [] } })).toEqual([]);
  expect(sourceLanguagesForSettings({ ...base, languageCapabilities: { ...languageCapabilities, profileId: "old" } })).toEqual([]);
  expect(credentialStateForTarget(apple, "original")).toBe("present");
  expect(credentialStateForTarget(apple, "zh")).toBe("missing");
});

it.each(["deepL", "deepLX"] as const)("accepts stamped Apple sources for the %s text encoder without a stale legacy filter", route => {
  const profile = { id: "apple", name: "Apple Speech", provider: "appleSpeech", credentialState: "present", textTranslation: route } as const;
  const languageCapabilities = { profileId: profile.id, provider: profile.provider, textTranslation: route, targetLanguage: "en", sourceLanguages: ["en", "fr"], targetLanguages: ["original", "zh", "en", "ja"] } as const;
  const settings = { ...BASE_SETTINGS, profiles: [profile], activeProfileId: profile.id, targetLanguage: "en" as const, languageCapabilities };
  expect(sourceLanguagesForSettings(settings)).toEqual(["en", "fr"]);
  expect(sourceLanguagesForSettings({ ...settings, targetLanguage: "original", languageCapabilities: { ...languageCapabilities, targetLanguage: "original" } })).toEqual(["en", "fr"]);
});

describe("provider capabilities", () => {


  it("limits OpenAI Realtime to auto, supported targets, and turbo", () => {
    const settings = { ...BASE_SETTINGS, activeProfileId: "openai" };

    expect(activeServiceProfile(settings)?.provider).toBe("openAIRealtime");
    expect(sourceLanguagesForSettings(settings)).toEqual(["auto"]);
    expect(targetLanguagesForSettings(settings)).toEqual(OPENAI_TRANSLATION_TARGETS);
    expect(translationModesForSettings(settings)).toEqual(["turbo"]);
  });

  it("keeps the full target set for OpenAI automatic input", () => {
    expect(
      targetLanguagesForSettings({
        ...BASE_SETTINGS,
        activeProfileId: "openai",
        sourceLanguage: "auto",
      }),
    ).toEqual(OPENAI_TRANSLATION_TARGETS);
  });


  it("lists every provider exactly once with custom recognition protocols after built-in services", () => {
    expect(new Set(SERVICE_PROVIDERS).size).toBe(6);
    expect(SERVICE_PROVIDERS).toEqual([
      "openAIRealtime",
      "googleGeminiLive",
      "azureOpenAIRealtime",
      "xAIRealtime",
      "appleSpeech",
      "customOpenAIASR",
    ]);
  });

  it("uses automatic recognition for the integrated Gemini protocol", () => {
    const automatic = {
      ...BASE_SETTINGS,
      profiles: [
        {
          id: "google",
          name: "Google Gemini",
          provider: "googleGeminiLive" as const,
          credentialState: "missing" as const,
        },
      ],
      activeProfileId: "google",
    };
    expect(sourceLanguagesForSettings(automatic)).toEqual(["auto"]);
  });


  it("falls back to OpenAI capabilities when the active id is stale", () => {
    const settings = { ...BASE_SETTINGS, activeProfileId: "missing" };
    expect(activeServiceProfile(settings)).toBeUndefined();
    expect(sourceLanguagesForSettings(settings)).toEqual(["auto"]);
    expect(targetLanguagesForSettings(settings)).toEqual(OPENAI_TRANSLATION_TARGETS);
  });

  it("reports when profile selection normalizes subtitle preferences", () => {
    expect(
      subtitlePreferencesChanged(BASE_SETTINGS, {
        ...BASE_SETTINGS,
        sourceLanguage: "auto",
        targetLanguage: "zh",
        translationMode: "turbo",
      }),
    ).toBe(true);
    expect(subtitlePreferencesChanged(BASE_SETTINGS, { ...BASE_SETTINGS })).toBe(
      false,
    );
  });
});








const NATIVE_CAPABILITIES = {
  profileId: "gemini", provider: "googleGeminiLive", textTranslation: "followService", targetLanguage: "zh",
  sourceLanguages: ["auto", "fr"], targetLanguages: ["original", "zh", "fr"],
} as const;

it("uses actual stamped native options instead of an older local fallback", () => {
  const settings = { ...BASE_SETTINGS, languageCapabilities: NATIVE_CAPABILITIES };
  expect(sourceLanguagesForSettings(settings)).toEqual(["auto", "fr"]);
  expect(targetLanguagesForSettings(settings)).toEqual(["original", "zh", "fr"]);
  expect(translationModesForSettings(settings)).toEqual(["turbo"]);
});

it.each([
  { profileId: "old-profile" },
  { provider: "openAIRealtime" as const },
  { textTranslation: "deepL" as const },
  { targetLanguage: "original" as const },
])("rejects native options with an expired %j stamp", (changedStamp) => {
  const settings = { ...BASE_SETTINGS, languageCapabilities: { ...NATIVE_CAPABILITIES, ...changedStamp } };
  expect(sourceLanguagesForSettings(settings)).toEqual(sourceLanguagesForSettings(BASE_SETTINGS));
  expect(targetLanguagesForSettings(settings)).toEqual(targetLanguagesForSettings(BASE_SETTINGS));
});


it("falls back atomically for malformed native options and deduplicates valid lists", () => {
  for (const broken of [
    { sourceLanguages: [] }, { targetLanguages: [] },
    { sourceLanguages: ["unverified"] }, { targetLanguages: ["unverified"] },
  ]) {
    const settings = { ...BASE_SETTINGS, languageCapabilities: { ...NATIVE_CAPABILITIES, ...broken } } as SettingsSnapshot;
    expect(sourceLanguagesForSettings(settings)).toEqual(sourceLanguagesForSettings(BASE_SETTINGS));
    expect(targetLanguagesForSettings(settings)).toEqual(targetLanguagesForSettings(BASE_SETTINGS));
  }
  const settings = { ...BASE_SETTINGS, languageCapabilities: { ...NATIVE_CAPABILITIES, sourceLanguages: ["auto", "fr", "fr"] as const } };
  expect(sourceLanguagesForSettings(settings)).toEqual(["auto", "fr"]);
});




it("uses the same official language catalogs as the Rust encoders", () => {
  for (const entry of contract.speechLanguageCatalogs) {
    const provider = SERVICE_PROVIDERS.find(provider => provider === entry.provider)!;
    const capabilities = capabilitiesForProvider(provider);
    expect(capabilities.sourceLanguages, entry.id).toEqual(entry.expected.sourceLanguages);
    expect(capabilities.targetLanguages, entry.id).toEqual(entry.expected.targetLanguages);
  }
});
it.each(["customOpenAIASR"] as const)("exposes protocol codes for %s without bypassing the independent text encoder", provider => {
  const profile = { id: "custom", name: "Custom", provider, credentialState: "present", textTranslation: "deepL" } as const;
  expect(capabilitiesForProfile(profile, "original").sourceLanguages).toEqual(["auto", ...SOURCE_LANGUAGE_CODES]);
  expect(capabilitiesForProfile(profile, "zh").sourceLanguages).toContain("fr");
  expect(capabilitiesForProfile(profile, "zh").sourceLanguages).not.toContain("ak");
});


it.each(["customOpenAIASR"] as const)("filters %s by declaration and text encoder without inferring model support", provider => {
  const profile = { id: "custom", name: "Any model", provider, credentialState: "present" as const, customSpeechSourceLanguages: ["en", "fr"] as const };
  const declared = { ...profile, customSpeechSourceLanguages: [...profile.customSpeechSourceLanguages] };
  for (const textTranslation of ["openAICompatible", "chatMock"] as const) {
    expect(capabilitiesForProfile({ ...declared, textTranslation }).sourceLanguages).toEqual(["auto", "en", "fr"]);
    expect(capabilitiesForProfile({ ...declared, textTranslation }).targetLanguages).toEqual(["original", ...TARGET_LANGUAGE_CODES]);
  }
  expect(capabilitiesForProfile({ ...declared, textTranslation: "deepL" }).sourceLanguages).toEqual(["auto", "en", "fr"]);
  expect(capabilitiesForProfile({ ...declared, customSpeechSourceLanguages: [] }).sourceLanguages).toEqual(["auto"]);
});

it.each([undefined, null, ["en", "fr"] as const])("does not let a stale native custom list hide expanded or cleared declarations: %j", declaration => {
  const profile = { id: "custom", name: "Custom", provider: "customOpenAIASR" as const, credentialState: "present" as const, textTranslation: "openAICompatible" as const,
    customSpeechSourceLanguages: declaration ? [...declaration] : declaration };
  const snapshot: SettingsSnapshot = { ...BASE_SETTINGS, activeProfileId: profile.id, profiles: [profile], languageCapabilities: {
    profileId: profile.id, provider: profile.provider, textTranslation: profile.textTranslation, targetLanguage: "zh",
    sourceLanguages: ["auto", "en"], targetLanguages: ["original", "zh", "en", "ja"],
  } };
  expect(sourceLanguagesForSettings(snapshot)).toEqual(declaration ? ["auto", "en", "fr"] : ["auto", ...SOURCE_LANGUAGE_CODES]);
  expect(targetLanguagesForSettings(snapshot)).toEqual(["original", ...TARGET_LANGUAGE_CODES]);
});


it("accepts native catalog codes without treating a complete snapshot as malformed", () => {
  const profile = { id: "google", provider: "googleGeminiLive", name: "Google", credentialState: "present" } as const;
  const settings = { ...BASE_SETTINGS, activeProfileId: profile.id, profiles: [profile], languageCapabilities: {
    profileId: profile.id, provider: profile.provider, textTranslation: "followService", targetLanguage: "zh",
    sourceLanguages: ["auto"], targetLanguages: ["zh", "uk", "pt-BR", "pt-PT"],
  } } as const;
  expect(targetLanguagesForSettings({ ...settings, profiles: [...settings.profiles] })).toEqual(["zh", "uk", "pt-BR", "pt-PT"]);
});

it("keeps every audited provider catalog code serializable and localized", () => {
  for (const catalog of Object.values(languageCatalogs)) {
    expect(catalog.sourceLanguages.every(code => code === "auto" || SOURCE_LANGUAGE_CODES.includes(code as typeof SOURCE_LANGUAGE_CODES[number]))).toBe(true);
    expect(catalog.targetLanguages.every(code => TARGET_LANGUAGE_CODES.includes(code as typeof TARGET_LANGUAGE_CODES[number]))).toBe(true);
  }
});









it("keeps legacy xAI Voice separate from ASR + text and rejects a stale native mode catalog", () => {
  const profile = { id: "xai", name: "xAI", provider: "xAIRealtime", credentialState: "present" } as const;
  expect(capabilitiesForProfile(profile).targetLanguages).not.toContain("original");
  const asr = { ...profile, xaiSpeechMode: "asrMt" } as const;
  expect(capabilitiesForProfile(asr).sourceLanguages).toEqual(languageCatalogs.xAIStt.sourceLanguages);
  expect(capabilitiesForProfile(asr).sourceLanguages).toContain("yue");
  expect(capabilitiesForProfile(asr).sourceLanguages).not.toContain("bn");
  const codes = xaiStt.match(/pub const LANGUAGE_CODES: &\[&str\] = &\[([\s\S]*?)\];/)![1];
  expect(languageCatalogs.xAIStt.sourceLanguages).toEqual(["auto", ...Array.from(codes.matchAll(/"([^"]+)"/g), match => match[1])]);
  expect(capabilitiesForProfile(asr).targetLanguages).toEqual(["original", ...TARGET_LANGUAGE_CODES]);
  const settings = { profiles: [asr], activeProfileId: asr.id, sourceLanguage: "auto", targetLanguage: "zh",
    languageCapabilities: { profileId: asr.id, provider: asr.provider, textTranslation: "xAI", targetLanguage: "zh",
      xaiSpeechMode: "voice", sourceLanguages: ["auto"], targetLanguages: ["en"] } } satisfies Pick<SettingsSnapshot, "profiles" | "activeProfileId" | "sourceLanguage" | "targetLanguage" | "languageCapabilities">;
  expect(targetLanguagesForSettings(settings)).toContain("original");
  expect(targetLanguagesForSettings({ ...settings, languageCapabilities: { ...settings.languageCapabilities, xaiSpeechMode: "asrMt", targetLanguages: ["original", "zh"] } })).toEqual(["original", "zh"]);
});


it("combines xAI recognition with each independent route and makes followService original-only", () => {
  const profile = { id: "xai", name: "xAI", provider: "xAIRealtime", xaiSpeechMode: "asrMt", credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing" } as const;
  expect(capabilitiesForProfile({ ...profile, textTranslation: "followService" }).targetLanguages).toEqual(["original"]);
  expect(capabilitiesForProfile({ ...profile, textTranslation: "deepL" }).targetLanguages).toEqual(["original", ...languageCatalogs.deepL.targetLanguages]);
  expect(capabilitiesForProfile({ ...profile, textTranslation: "deepL" }).sourceLanguages).toEqual(languageCatalogs.xAIStt.sourceLanguages.filter(code => code === "auto" || (languageCatalogs.deepL.sourceLanguages as readonly string[]).includes(code)));
  expect(capabilitiesForProfile({ ...profile, textTranslation: "deepL" }, "original").sourceLanguages).toEqual(languageCatalogs.xAIStt.sourceLanguages);
  expect(capabilitiesForProfile({ ...profile, textTranslation: "xAI" }).targetLanguages).toEqual(["original", ...TARGET_LANGUAGE_CODES]);
  expect(credentialStateForTarget(profile, "original")).toBe("present");
  expect(credentialStateForTarget(profile, "zh")).toBe("missing");
  expect(textTranslationForProfile({ ...profile, xaiSpeechMode: "voice", textTranslation: "deepL" })).toBe("followService");
});

it.each(["openAIRealtime", "googleGeminiLive", "azureOpenAIRealtime"] as const)("keeps %s integrated by default and derives independent ASR capabilities from its selected translator", provider => {
  const profile = { id: provider, name: provider, provider, credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing", textTranslation: "deepL" } as const;
  expect(textTranslationForProfile(profile)).toBe("followService");
  expect(capabilitiesForProfile(profile)).toEqual(capabilitiesForProvider(provider));
  const asr = { ...profile, speechTranslationMode: "asrMt" } as const;
  const sources = (provider === "googleGeminiLive" ? languageCatalogs.googleGeminiASR : languageCatalogs.openAIASR).sourceLanguages;
  expect(capabilitiesForProfile(asr).sourceLanguages).toEqual(sources.filter(code => code === "auto" || (languageCatalogs.deepL.sourceLanguages as readonly string[]).includes(code)));
  expect(capabilitiesForProfile(asr).targetLanguages).toEqual(["original", ...languageCatalogs.deepL.targetLanguages]);
  expect(capabilitiesForProfile(asr, "original").sourceLanguages).toEqual(sources);
  expect(credentialStateForTarget(asr, "original")).toBe("present");
  expect(credentialStateForTarget(asr, "zh")).toBe("missing");
  expect(textTranslationForProfile({ ...asr, textTranslation: undefined })).toBe("openAICompatible");
  expect(capabilitiesForProfile({ ...asr, textTranslation: undefined }).targetLanguages).toEqual(["original", ...TARGET_LANGUAGE_CODES]);
  expect(capabilitiesForProfile({ ...asr, textTranslation: "followService" }).targetLanguages).toEqual(["original"]);
});

it("rejects stale native catalogs from a previous speech translation mode", () => {
  const profile = { id: "openai", name: "OpenAI", provider: "openAIRealtime", speechTranslationMode: "asrMt", textTranslation: "followService", credentialState: "present" } as const;
  const snapshot = { ...BASE_SETTINGS, profiles: [profile], activeProfileId: profile.id, targetLanguage: "original" as const,
    languageCapabilities: { profileId: profile.id, provider: profile.provider, textTranslation: "followService" as const, targetLanguage: "original" as const, sourceLanguages: ["auto"] as const, targetLanguages: ["zh"] as const } };
  expect(sourceLanguagesForSettings(snapshot)).toEqual(languageCatalogs.openAIASR.sourceLanguages);
  expect(targetLanguagesForSettings(snapshot)).toEqual(["original"]);
});

it("keeps a supported target and replaces only an equal one when switching an explicit source", () => {
  const profile = { id: "xai", name: "xAI", provider: "xAIRealtime", credentialState: "present" } as const;
  const settings = { ...BASE_SETTINGS, activeProfileId: profile.id, profiles: [profile], sourceLanguage: "en" as const, targetLanguage: "en" as const };
  expect(targetLanguageAfterSourceSwitch({ ...settings, sourceLanguage: "ja", targetLanguage: "en" }, "fr")).toBe("en");
  expect(targetLanguagesForSettings({ ...settings, sourceLanguage: "fr" })).not.toContain("fr");
  expect(targetLanguageAfterSourceSwitch({ ...settings, targetLanguage: "fr" }, "fr"))
    .toBe(targetLanguagesForSettings({ ...settings, sourceLanguage: "fr" })[0]);
});
