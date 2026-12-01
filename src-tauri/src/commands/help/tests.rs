//! Help command behavior and capability regressions.

use super::*;

#[test]
fn text_setup_pages_resolve_only_catalog_destinations() {
    assert_eq!(
        text_translation_setup_url("openai", TextTranslationSetupPage::ApiKey),
        Some("https://platform.openai.com/api-keys")
    );
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../../../shared/provider-copy.json")).unwrap();
    for preset in catalog["compatiblePresets"].as_array().unwrap() {
        let id = preset["id"].as_str().unwrap();
        assert_eq!(
            text_translation_setup_url(id, TextTranslationSetupPage::Guide),
            preset["guideUrl"].as_str()
        );
        assert_eq!(
            text_translation_setup_url(id, TextTranslationSetupPage::ApiKey),
            preset["apiKeyUrl"].as_str().filter(|url| !url.is_empty())
        );
    }
    for id in [
        "unknown",
        "https://example.com",
        "file:///tmp/test",
        "openai/../",
        "",
    ] {
        assert_eq!(
            text_translation_setup_url(id, TextTranslationSetupPage::Guide),
            None
        );
    }
    for id in ["ollama", "lmStudio", "indexTranslate"] {
        assert_eq!(
            text_translation_setup_url(id, TextTranslationSetupPage::ApiKey),
            None
        );
    }
    for page in ["https://example.com", "models", "ApiKey", ""] {
        assert!(
            serde_json::from_value::<TextTranslationSetupPage>(serde_json::json!(page)).is_err()
        );
    }
}

#[test]
fn service_setup_pages_keep_speech_and_text_products_separate() {
    for (id, expected) in [
        ("openAIRealtime", "https://platform.openai.com/api-keys"),
        ("googleGeminiLive", "https://aistudio.google.com/apikey"),
    ] {
        assert_eq!(
            catalog_setup_url("serviceSetups", id, TextTranslationSetupPage::ApiKey),
            Some(expected)
        );
    }
    for id in [
        "unknown",
        "https://example.com",
        "openAIRealtime/../",
        "appleSpeech",
        "customOpenAIASR",
        "volcanoEngine",
        "baiduTranslate",
        "tencentCloud",
        "",
    ] {
        assert_eq!(
            catalog_setup_url("serviceSetups", id, TextTranslationSetupPage::ApiKey),
            None
        );
    }
}
