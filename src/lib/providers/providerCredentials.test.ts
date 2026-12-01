import { describe, expect, it } from "vitest";
import {
  buildProviderCredentials,
  buildProviderProbeCredentials,
  buildCustomSpeechCredentials,
  customSpeechEndpointIsValid,
  buildTextTranslationCredentials,
  deepLXEndpointIsValid,
  credentialFieldsForProvider,
  emptyCredentialDraft,
  openAICompatibleModelIsValid,
} from "./providerCredentials";

it("switches to Apple without leaking old text fields or requiring a missing cloud text key", () => {
  const profile = { id: "asr", name: "ASR", provider: "customOpenAIASR", credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing", textTranslation: "deepL" } as const;
  const draft = { ...emptyCredentialDraft(), endpoint: "https://example.com", token: "synthetic-old-text-token", model: "old-model" };
  expect(buildTextTranslationCredentials(profile, draft, "apple")).toEqual({ kind: "textTranslation", textTranslation: "apple", endpoint: "", token: "", model: "" });
  expect(buildTextTranslationCredentials({ ...profile, provider: "appleSpeech" }, { ...draft, apiKey: "never-text" }, "apple")).not.toHaveProperty("apiKey");
});

it("has no Apple speech credentials while preserving independent optional-auth text translation", () => {
  const profile = { id: "apple", name: "Apple Speech", provider: "appleSpeech", credentialState: "missing", textCredentialState: "missing" } as const;
  expect(credentialFieldsForProvider("appleSpeech")).toEqual([]);
  expect(buildProviderCredentials("appleSpeech", emptyCredentialDraft())).toBeNull();
  expect(buildCustomSpeechCredentials(profile, { endpoint: "ws://127.0.0.1:1", model: "model", apiKey: "synthetic" })).toBeNull();
  expect(buildTextTranslationCredentials(profile, { ...emptyCredentialDraft(), endpoint: "http://127.0.0.1:18080/v1", model: "synthetic-model", apiKey: "never-send-asr-key" }, "openAICompatible"))
    .toEqual({ kind: "textTranslation", textTranslation: "openAICompatible", endpoint: "http://127.0.0.1:18080/v1", token: "", model: "synthetic-model" });
});

it("restricts custom speech to secure full WebSocket addresses or loopback", () => {
  for (const endpoint of ["https://example.com", "ws://example.com/asr", "wss://user:password@example.com", "wss://example.com?intent=transcription", "wss://example.com#", "wss://example.com\n"]) expect(customSpeechEndpointIsValid(endpoint), endpoint).toBe(false);
  for (const endpoint of ["wss://example.com/asr", "ws://localhost:1888/asr", "ws://127.0.0.1:1888", "ws://[::1]:1888"]) expect(customSpeechEndpointIsValid(endpoint), endpoint).toBe(true);
});
it("never reuses a saved recognition key at a different address", () => {
  const profile = { id: "asr", name: "ASR", provider: "customOpenAIASR", credentialState: "missing", speechCredentialState: "present" } as const;
  expect(buildCustomSpeechCredentials(profile, { endpoint: "wss://new.example", model: "", apiKey: "" })).toBeNull();
  expect(buildCustomSpeechCredentials(profile, { endpoint: "", model: "new-model", apiKey: "" })).toEqual({ kind: "customSpeech", endpoint: "", model: "new-model", apiKey: "" });
  expect(buildCustomSpeechCredentials({ ...profile, speechCredentialState: "missing" }, { endpoint: "", model: "new-model", apiKey: "synthetic-key" })).toBeNull();
});
it("uses the independent text state and never sends a custom ASR key in text-only saves", () => {
  const profile = { id: "asr", name: "ASR", provider: "customOpenAIASR", credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing", textTranslation: "deepL" } as const;
  expect(buildTextTranslationCredentials(profile, emptyCredentialDraft(), "deepL")).toBeNull();
  expect(buildTextTranslationCredentials(profile, { ...emptyCredentialDraft(), apiKey: "synthetic-asr-must-not-send", token: "synthetic-text-key" }, "deepL"))
    .toEqual({ kind: "textTranslation", textTranslation: "deepL", endpoint: "", token: "synthetic-text-key", model: "" });
  expect(buildTextTranslationCredentials({ ...profile, speechCredentialState: "missing" }, { ...emptyCredentialDraft(), apiKey: "synthetic-asr", token: "synthetic-text-key" }, "deepL")).toMatchObject({ token: "synthetic-text-key" });
});

describe("provider credential payloads", () => {
  it("keeps one-key providers on the compact credential shape", () => {
    const draft = emptyCredentialDraft();
    draft.apiKey = "  sk-test  ";
    expect(buildProviderCredentials("googleGeminiLive", draft)).toEqual({
      kind: "apiKey",
      apiKey: "sk-test",
    });
  });

  it("requires every provider-specific field", () => {
    expect(credentialFieldsForProvider("azureOpenAIRealtime")).toEqual([
      "endpoint",
      "deployment",
      "transcriptionDeployment",
      "apiKey",
    ]);
    const draft = emptyCredentialDraft();
    draft.endpoint = "https://mimi.openai.azure.com";
    draft.deployment = "translate";
    draft.transcriptionDeployment = "transcribe";
    expect(buildProviderCredentials("azureOpenAIRealtime", draft)).toBeNull();
    draft.apiKey = "secret";
    expect(buildProviderCredentials("azureOpenAIRealtime", draft)).toEqual({
      kind: "azureOpenAI",
      endpoint: "https://mimi.openai.azure.com",
      deployment: "translate",
      transcriptionDeployment: "transcribe",
      apiKey: "secret",
    });
  });

});

describe("temporary provider check payloads", () => {
  it.each(["openAIRealtime", "googleGeminiLive", "xAIRealtime"] as const)(
    "keeps an empty %s saved key in native storage and prefers an explicit replacement", provider => {
      const draft = emptyCredentialDraft();
      expect(buildProviderProbeCredentials(provider, draft)).toBeNull();
      expect(buildProviderProbeCredentials(provider, draft, ["apiKey"])).toEqual({ kind: "apiKey", apiKey: "" });
      expect(buildProviderCredentials(provider, draft)).toBeNull();
      expect(buildProviderProbeCredentials(provider, { ...draft, apiKey: "  synthetic-new-key  " }, ["apiKey"]))
        .toEqual({ kind: "apiKey", apiKey: "synthetic-new-key" });
      expect(draft).toEqual(emptyCredentialDraft());
    },
  );

  it("requires Azure endpoint and deployment metadata while allowing only its known saved key to remain blank", () => {
    const draft = { ...emptyCredentialDraft(), endpoint: " https://synthetic.openai.azure.com ", deployment: " changed-translation ", transcriptionDeployment: " saved-transcription " };
    expect(buildProviderProbeCredentials("azureOpenAIRealtime", draft, ["apiKey"])).toEqual({
      kind: "azureOpenAI", endpoint: "https://synthetic.openai.azure.com", deployment: "changed-translation",
      transcriptionDeployment: "saved-transcription", apiKey: "",
    });
    for (const field of ["endpoint", "deployment", "transcriptionDeployment"] as const) {
      expect(buildProviderProbeCredentials("azureOpenAIRealtime", { ...draft, [field]: "" }, ["apiKey"])).toBeNull();
    }
    expect(buildProviderProbeCredentials("azureOpenAIRealtime", draft, ["token"])).toBeNull();
    expect(buildProviderCredentials("azureOpenAIRealtime", draft)).toBeNull();
  });


});


it("rejects unsafe or invalid DeepLX endpoints before credential submission", () => {
  for (const endpoint of ["not-a-url", "bad", "http://example.com", "https://user:password@example.com", "https://example.com?token=synthetic", "https://example.com#fragment", "https://example.com?", "https://example.com#", "https://example.com\n", "https://example.com/" + "x".repeat(2048)]) {
    expect(deepLXEndpointIsValid(endpoint), endpoint).toBe(false);
  }
  for (const endpoint of ["https://example.com", "https://example.com/api/translate", " http://localhost:1188/translate ", "http://127.0.0.1:1188", "http://[::1]:1188"]) {
    expect(deepLXEndpointIsValid(endpoint), endpoint).toBe(true);
  }
});


const CUSTOM_ASR = { id: "asr", name: "ASR", provider: "customOpenAIASR", credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing" } as const;

it("requires a DeepLX address for a new destination and reuses only the saved one", () => {
  const draft = { ...emptyCredentialDraft(), endpoint: " https://example.com " };
  expect(buildTextTranslationCredentials(CUSTOM_ASR, draft, "deepLX")).toEqual({ kind: "textTranslation", model: "", textTranslation: "deepLX", endpoint: "https://example.com", token: "" });
  expect(buildTextTranslationCredentials({ ...CUSTOM_ASR, provider: "openAIRealtime" }, draft, "deepLX")).toBeNull();
  expect(buildTextTranslationCredentials(CUSTOM_ASR, emptyCredentialDraft(), "deepLX")).toBeNull();
  expect(buildTextTranslationCredentials(CUSTOM_ASR, emptyCredentialDraft(), "followService")?.kind).toBe("textTranslation");
  expect(buildTextTranslationCredentials({ ...CUSTOM_ASR, textTranslation: "deepLX", textCredentialState: "present" }, emptyCredentialDraft(), "deepLX")?.kind).toBe("textTranslation");
});

it("requires a DeepL key for a new destination and never sends an address", () => {
  const draft = { ...emptyCredentialDraft(), endpoint: "https://example.com/translate", token: " synthetic-deepl-key " };
  expect(buildTextTranslationCredentials(CUSTOM_ASR, emptyCredentialDraft(), "deepL")).toBeNull();
  expect(buildTextTranslationCredentials(CUSTOM_ASR, draft, "deepL")).toEqual({ kind: "textTranslation", model: "", textTranslation: "deepL", endpoint: "", token: "synthetic-deepl-key" });
  expect(buildTextTranslationCredentials({ ...CUSTOM_ASR, textTranslation: "deepL", textCredentialState: "present" }, emptyCredentialDraft(), "deepL")).toEqual({ kind: "textTranslation", model: "", textTranslation: "deepL", endpoint: "", token: "" });
});

it("requires a model and endpoint but permits an unauthenticated OpenAI-compatible destination", () => {
  const draft = { ...emptyCredentialDraft(), endpoint: " https://api.openai.com/v1 ", token: " synthetic-translation-key ", model: " gpt-test " };
  expect(buildTextTranslationCredentials(CUSTOM_ASR, draft, "openAICompatible")).toEqual({ kind: "textTranslation", textTranslation: "openAICompatible", endpoint: "https://api.openai.com/v1", token: "synthetic-translation-key", model: "gpt-test" });
  for (const field of ["endpoint", "model"] as const) {
    expect(buildTextTranslationCredentials(CUSTOM_ASR, { ...draft, [field]: "" }, "openAICompatible")).toBeNull();
  }
  expect(buildTextTranslationCredentials(CUSTOM_ASR, { ...draft, token: "" }, "openAICompatible")).toMatchObject({ token: "" });
  expect(buildTextTranslationCredentials({ ...CUSTOM_ASR, textTranslation: "openAICompatible", textCredentialState: "present" }, emptyCredentialDraft(), "openAICompatible")).toEqual({ kind: "textTranslation", textTranslation: "openAICompatible", endpoint: "", token: "", model: "" });
});

it("sends an empty optional key for a changed address and preserves native reuse for model-only edits", () => {
  const profile = { ...CUSTOM_ASR, textCredentialState: "present", textTranslation: "openAICompatible" } as const;
  expect(buildTextTranslationCredentials(profile, { ...emptyCredentialDraft(), endpoint: "http://localhost:8080/v1" }, "openAICompatible")).toEqual({ kind: "textTranslation", textTranslation: "openAICompatible", endpoint: "http://localhost:8080/v1", token: "", model: "" });
  expect(buildTextTranslationCredentials(profile, { ...emptyCredentialDraft(), model: "new-model" }, "openAICompatible")).toEqual({ kind: "textTranslation", textTranslation: "openAICompatible", endpoint: "", token: "", model: "new-model" });
});

it("distinguishes explicit translation-key removal from blank saved fields", () => {
  const profile = { ...CUSTOM_ASR, textCredentialState: "present", textTranslation: "openAICompatible" } as const;
  const draft = { ...emptyCredentialDraft(), token: "synthetic-replacement" };
  expect(buildTextTranslationCredentials(profile, draft, "openAICompatible", true)).toEqual({ kind: "textTranslation", textTranslation: "openAICompatible", endpoint: "", token: "", model: "", clearToken: true });
  expect(buildTextTranslationCredentials(profile, draft, "deepL", true)).toMatchObject({ token: "synthetic-replacement" });
  expect(buildTextTranslationCredentials(profile, draft, "deepL", true)).not.toHaveProperty("clearToken");
});

it.each(["customOpenAIASR"] as const)("does not borrow the %s recognition key for a keyless ChatMock destination", (provider) => {
  const profile = { id: "asr", name: "ASR", provider, credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing" } as const;
  const draft = { ...emptyCredentialDraft(), endpoint: "http://localhost:8080/v1", model: "synthetic-model", apiKey: "synthetic-asr-must-not-send" };
  expect(buildTextTranslationCredentials(profile, draft, "openAICompatible")).toEqual({ kind: "textTranslation", textTranslation: "openAICompatible", endpoint: "http://localhost:8080/v1", token: "", model: "synthetic-model" });
  expect(buildCustomSpeechCredentials({ ...profile, speechCredentialState: "missing" }, { endpoint: "wss://synthetic.example/asr", model: "synthetic-asr", apiKey: "" })).toBeNull();
});

it("bounds OpenAI-compatible model names by bytes and rejects control characters", () => {
  for (const value of ["", "   ", "model\n", "model\u007f", "model\u0085", "x".repeat(257), "模".repeat(86)]) {
    expect(openAICompatibleModelIsValid(value), value).toBe(false);
  }
  for (const value of ["gpt-test", "provider/model-name", "x".repeat(256), "模".repeat(85)]) {
    expect(openAICompatibleModelIsValid(value), value).toBe(true);
  }
});


it.each(["xAIRealtime", "customOpenAIASR", "appleSpeech"] as const)("builds independent Grok text credentials for %s without sending its recognition key", provider => {
  const profile = { id: "speech", name: "Speech", provider, xaiSpeechMode: "asrMt", credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing", textTranslation: "xAI" } as const;
  expect(buildTextTranslationCredentials(profile, { ...emptyCredentialDraft(), apiKey: "never-speech-key", token: "synthetic-text-key", model: "grok-4.3", endpoint: "https://never.example" }, "xAI"))
    .toEqual({ kind: "textTranslation", textTranslation: "xAI", endpoint: "", token: "synthetic-text-key", model: "grok-4.3" });
  expect(buildTextTranslationCredentials(profile, { ...emptyCredentialDraft(), apiKey: "never-speech-key", model: "grok-4.3" }, "xAI")).toBeNull();
  expect(buildTextTranslationCredentials(profile, { ...emptyCredentialDraft(), token: "synthetic-text-key" }, "xAI")).toBeNull();
});

it("requires Azure translation deployment only for simultaneous mode and preserves a saved value", () => {
  const draft = { ...emptyCredentialDraft(), endpoint: "https://synthetic.openai.azure.com", transcriptionDeployment: "transcribe", apiKey: "synthetic-key" };
  expect(buildProviderCredentials("azureOpenAIRealtime", draft)).toBeNull();
  expect(buildProviderCredentials("azureOpenAIRealtime", draft, "simultaneous")).toBeNull();
  expect(buildProviderCredentials("azureOpenAIRealtime", draft, "asrMt")).toMatchObject({ kind: "azureOpenAI", deployment: "", transcriptionDeployment: "transcribe" });
  expect(buildProviderCredentials("azureOpenAIRealtime", { ...draft, deployment: "saved-translate" }, "asrMt")).toMatchObject({ deployment: "saved-translate" });
});

it.each(["openAIRealtime", "googleGeminiLive", "azureOpenAIRealtime"] as const)("keeps %s speech keys out of independent text saves", provider => {
  const profile = { id: provider, name: provider, provider, speechTranslationMode: "asrMt", credentialState: "missing", speechCredentialState: "present", textCredentialState: "missing" } as const;
  const draft = { ...emptyCredentialDraft(), apiKey: "never-send-speech-key", endpoint: "https://synthetic.example/v1", model: "synthetic-model", token: "synthetic-text-key" };
  expect(buildTextTranslationCredentials(profile, draft, "openAICompatible")).toEqual({ kind: "textTranslation", textTranslation: "openAICompatible", endpoint: "https://synthetic.example/v1", token: "synthetic-text-key", model: "synthetic-model" });
  expect(buildTextTranslationCredentials({ ...profile, speechTranslationMode: "simultaneous" }, draft, "openAICompatible")).toBeNull();
});
