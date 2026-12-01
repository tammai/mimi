import { afterEach, expect, it } from "vitest";
import nativeModels from "../../../../shared/mimi-runtime/src/core/models.rs?raw";
import { setStoredUiLanguage } from "../../i18n";
import {
  SOURCE_LANGUAGE_CODES,
  TARGET_LANGUAGE_CODES,
  SOURCE_LANGUAGE_DISPLAY_NAMES,
  TARGET_LANGUAGE_DISPLAY_NAMES,
  sourceLanguageStatusDisplayName,
} from "../../types";

afterEach(() => setStoredUiLanguage("en"));

it.each(["vi", "en", "ja", "de", "fr", "ko", "th", "ru"] as const)("localizes every selectable wire code in %s", (locale) => {
  setStoredUiLanguage(locale);
  expect(Object.keys(SOURCE_LANGUAGE_DISPLAY_NAMES)).toEqual(["auto", ...SOURCE_LANGUAGE_CODES]);
  expect(Object.keys(TARGET_LANGUAGE_DISPLAY_NAMES)).toEqual(["original", ...TARGET_LANGUAGE_CODES]);
  for (const [code, name] of Object.entries(SOURCE_LANGUAGE_DISPLAY_NAMES)) {
    expect(name.trim()).not.toBe("");
    expect(name).not.toBe(code);
  }
  for (const [code, name] of Object.entries(TARGET_LANGUAGE_DISPLAY_NAMES)) {
    expect(name.trim()).not.toBe("");
    expect(name).not.toBe(code);
  }
});

it("updates expanded language labels in place and preserves stage/script distinctions", () => {
  setStoredUiLanguage("vi");
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.fr).toBe("Tiếng Pháp");
  expect(TARGET_LANGUAGE_DISPLAY_NAMES.fa).toBe("Tiếng Ba Tư");
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.zh).toBe("Tiếng Trung");
  expect(TARGET_LANGUAGE_DISPLAY_NAMES.zh).toBe("Tiếng Trung (giản thể)");
  expect(TARGET_LANGUAGE_DISPLAY_NAMES.zh_tw).toBe("Tiếng Trung (Phồn thể)");
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.tl).toBe("Tiếng Philippines");
  expect(TARGET_LANGUAGE_DISPLAY_NAMES.tl).toBe("Tiếng Tagalog");
  setStoredUiLanguage("en");
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.fr).toBe("French");
  expect(TARGET_LANGUAGE_DISPLAY_NAMES.zh_tw).toBe("Traditional Chinese");
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.tl).toBe("Filipino");
  expect(TARGET_LANGUAGE_DISPLAY_NAMES.tl).toBe("Tagalog");
  setStoredUiLanguage("ja");
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.fr).toBe("フランス語");
  expect(TARGET_LANGUAGE_DISPLAY_NAMES.fa).toBe("ペルシア語");
  expect(sourceLanguageStatusDisplayName("fr", null, "zh")).toBe("フランス語");
});


it("keeps the complete serializable registry in sync with the native models", () => {
  expect(SOURCE_LANGUAGE_CODES).toContain("uk");
  expect(SOURCE_LANGUAGE_CODES).toContain("yue");
  expect(TARGET_LANGUAGE_CODES).toContain("pt-BR");
  expect(TARGET_LANGUAGE_CODES).toContain("ast");
  for (const [type, codes, sentinel] of [
    ["SourceLanguage", SOURCE_LANGUAGE_CODES, "auto"],
    ["TargetLanguage", TARGET_LANGUAGE_CODES, "original"],
  ] as const) {
    const block = nativeModels.split(`impl ${type} {`)[1].split("pub fn raw_value")[1].split("\n    }")[0];
    const nativeCodes = Array.from(block.matchAll(/=> "([^"]+)"/g), match => match[1]);
    expect(nativeCodes).toEqual([sentinel, ...codes]);
    expect(new Set(codes).size).toBe(codes.length);
  }
});

it("distinguishes regional variants and mixed Chinese-English from automatic recognition", () => {
  setStoredUiLanguage("vi");
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.zh_en).toBe("Tiếng Trung + Tiếng Anh");
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.zh_en).not.toBe(SOURCE_LANGUAGE_DISPLAY_NAMES.auto);
  expect(TARGET_LANGUAGE_DISPLAY_NAMES["pt-BR"]).not.toBe(TARGET_LANGUAGE_DISPLAY_NAMES["pt-PT"]);
  expect(SOURCE_LANGUAGE_DISPLAY_NAMES.zh_tw).toBe("Tiếng Trung (Phồn thể)");
});
