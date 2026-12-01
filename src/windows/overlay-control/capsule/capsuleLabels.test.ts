import { expect, it } from "vitest";
import { capsuleLabels } from "./capsuleLabels";

it("keeps Vietnamese error and language complete with intentional short labels", () => {
  expect(capsuleLabels({ sourceLanguage: "auto", targetLanguage: "zh" }, "error", "vi"))
    .toEqual({ source: "Tự động", target: "Tiếng Trung", phase: "Lỗi" });
});

it("preserves original-only meaning and full phase labels in every UI language", () => {
  for (const language of ["en", "ja"] as const) {
    const settings = { sourceLanguage: "auto", targetLanguage: "zh" } as const;
    expect(capsuleLabels({ ...settings, targetLanguage: "original" }, null, language).target)
      .not.toBe(capsuleLabels(settings, null, language).target);
    expect(capsuleLabels(settings, "error", language).phase).not.toContain("…");
    expect(capsuleLabels(settings, "paused", language)).not.toHaveProperty("mode");
  }
});

it.each([
  ["vi", "Tiếng Pháp", "Tiếng Trung (Phồn thể)"],
  ["en", "French", "Traditional Chinese"],
  ["ja", "フランス語", "繁体中国語"],
] as const)("localizes extended languages with a script-aware %s fallback", (locale, source, target) => {
  expect(capsuleLabels({ sourceLanguage: "fr", targetLanguage: "zh_tw" }, null, locale))
    .toEqual({ source, target, phase: null });
});

it("does not claim automatic language detection for an arbitrary custom endpoint", () => {
  const settings = { sourceLanguage: "auto", targetLanguage: "original", activeProfileId: "custom", profiles: [{ id: "custom", name: "Custom", provider: "customOpenAIASR", credentialState: "present" }] } as const;
  expect(capsuleLabels({ ...settings, profiles: [...settings.profiles] }, null, "vi").source).toBe("Mặc định dịch vụ");
});

it("uses a compact German automatic label without abbreviating the selected language", () => {
  expect(capsuleLabels({ sourceLanguage: "auto", targetLanguage: "zh" }, "translating", "de"))
    .toEqual({ source: "Auto", target: "Chinesisch", phase: "Wird übersetzt" });
});
