use super::capabilities::{independent_catalog, source_languages, target_languages};
use super::*;
use crate::core::models::{SourceLanguage, TargetLanguage, TranslationMode};
use crate::core::protocols::{
    realtime::gemini_live, realtime::openai_realtime, realtime::xai_realtime,
};
use crate::core::services::network_proxy::ProxyConfig;
use serde_json::json;

#[test]
fn realtime_modes_default_to_simultaneous_and_preserve_independent_selection() {
    for provider in [
        ProviderKind::OpenAIRealtime,
        ProviderKind::GoogleGeminiLive,
        ProviderKind::AzureOpenAIRealtime,
    ] {
        let mut profile = ServiceProfile::new("route", "Route", provider).unwrap();
        assert_eq!(
            profile.speech_translation_mode,
            SpeechTranslationMode::Simultaneous
        );
        let mut legacy = serde_json::to_value(&profile).unwrap();
        legacy
            .as_object_mut()
            .unwrap()
            .remove("speechTranslationMode");
        assert_eq!(
            serde_json::from_value::<ServiceProfile>(legacy)
                .unwrap()
                .speech_translation_mode,
            SpeechTranslationMode::Simultaneous
        );
        profile
            .set_speech_translation_mode(SpeechTranslationMode::AsrMt)
            .unwrap();
        assert_eq!(
            profile.text_translation(),
            TextTranslation::OpenAICompatible
        );
        assert!(profile.is_standalone_asr());
        assert!(profile
            .capabilities(TargetLanguage::Original)
            .target_languages
            .contains(&TargetLanguage::Original));
        profile.text_translation = Some(TextTranslation::DeepL);
        profile
            .set_speech_translation_mode(SpeechTranslationMode::Simultaneous)
            .unwrap();
        assert_eq!(profile.text_translation(), TextTranslation::FollowService);
        assert_eq!(
            profile.validated().unwrap().text_translation,
            Some(TextTranslation::DeepL)
        );
        profile
            .set_speech_translation_mode(SpeechTranslationMode::AsrMt)
            .unwrap();
        assert_eq!(profile.text_translation(), TextTranslation::DeepL);
    }
    assert!(
        ServiceProfile::new("other", "Other", ProviderKind::XAIRealtime)
            .unwrap()
            .set_speech_translation_mode(SpeechTranslationMode::AsrMt)
            .is_err()
    );
}

#[test]
fn xai_profiles_preserve_legacy_voice_and_opt_into_streaming_for_new_profiles() {
    let legacy: ServiceProfile =
        serde_json::from_str(r#"{"id":"legacy-xai","name":"xAI","provider":"xAIRealtime"}"#)
            .unwrap();
    let legacy = legacy.validated().unwrap();
    assert_eq!(legacy.xai_speech_mode, XAISpeechMode::Voice);
    assert!(!legacy
        .capabilities(TargetLanguage::Original)
        .target_languages
        .contains(&TargetLanguage::Original));
    let mut profile = ServiceProfile::new("new-xai", "xAI", ProviderKind::XAIRealtime).unwrap();
    assert!(profile.uses_xai_asr());
    assert_eq!(
        profile
            .capabilities(TargetLanguage::Original)
            .input_sample_rate_hz,
        16_000
    );
    assert!(profile
        .capabilities(TargetLanguage::Original)
        .target_languages
        .contains(&TargetLanguage::Original));
    profile
        .set_xai_speech(XAISpeechMode::AsrMt, " custom-text-model ")
        .unwrap();
    let restored: ServiceProfile =
        serde_json::from_value(serde_json::to_value(profile.validated().unwrap()).unwrap())
            .unwrap();
    assert_eq!(restored.xai_text_model, "custom-text-model");
    assert!(profile
        .set_xai_speech(XAISpeechMode::AsrMt, "bad\nmodel")
        .is_err());
    let mut other = ServiceProfile::openai_default();
    assert!(other
        .set_xai_speech(XAISpeechMode::AsrMt, DEFAULT_XAI_TEXT_MODEL)
        .is_err());
    assert!(other
        .set_xai_speech(XAISpeechMode::Voice, "other-model")
        .is_err());
}

#[test]
fn language_presets_survive_validation_but_reject_incompatible_activation() {
    let openai = ServiceProfile::openai_default();
    assert!(openai
        .validate_language_preset(ProfileLanguagePreset {
            source_language: SourceLanguage::Chinese,
            target_language: TargetLanguage::SimplifiedChinese,
        })
        .is_err());
    let mut profile = ServiceProfile::new("apple", "Apple", ProviderKind::AppleSpeech).unwrap();
    let pair = ProfileLanguagePreset {
        source_language: SourceLanguage::Japanese,
        target_language: TargetLanguage::SimplifiedChinese,
    };
    profile.text_translation = Some(TextTranslation::Apple);
    profile.validate_language_preset(pair).unwrap();
    profile.language_preset = Some(pair);
    profile.text_translation = None;
    let restored = profile.validated().unwrap();
    assert_eq!(restored.language_preset, Some(pair));
    assert_eq!(
        restored.validate_language_preset(pair).unwrap_err(),
        "profile_language_preset_unsupported"
    );
    let legacy = serde_json::to_value(ServiceProfile::openai_default()).unwrap();
    assert!(legacy.get("languagePreset").is_none());
    assert!(serde_json::from_value::<ServiceProfile>(legacy)
        .unwrap()
        .language_preset
        .is_none());
    assert!(serde_json::from_str::<ProfileLanguagePresetPatch>("{}").is_err());
    assert!(
        serde_json::from_str::<ProfileLanguagePresetPatch>(r#"{"preset": null}"#)
            .unwrap()
            .preset
            .is_none()
    );
    assert!(serde_json::from_str::<ProfileLanguagePresetPatch>(
        r#"{"preset": {"sourceLanguage": "bad", "targetLanguage": "zh"}}"#
    )
    .is_err());
}

#[test]
fn explicit_target_switches_work_for_translation_only_services() {
    for provider in [
        ProviderKind::GoogleGeminiLive,
        ProviderKind::OpenAIRealtime,
        ProviderKind::AzureOpenAIRealtime,
    ] {
        let profile = ServiceProfile::new("target-test", "Target", provider).unwrap();
        let prefs = ProviderPreferences {
            source_language: SourceLanguage::Automatic,
            target_language: TargetLanguage::SimplifiedChinese,
            translation_mode: TranslationMode::Turbo,
        };
        let selected = profile
            .preferences_after_target_switch(prefs, TargetLanguage::German)
            .unwrap();
        assert_eq!(selected.source_language, SourceLanguage::Automatic);
        assert_eq!(selected.target_language, TargetLanguage::German);
        assert_eq!(
            profile.preferences_after_target_switch(prefs, TargetLanguage::Original),
            None
        );
    }
}

#[test]
fn explicit_target_switches_reject_invalid_directions_without_substitution() {
    {
        let (source, accepted, rejected) = (
            SourceLanguage::French,
            TargetLanguage::English,
            TargetLanguage::French,
        );
        let mut profile =
            ServiceProfile::new("target-test", "Target", ProviderKind::XAIRealtime).unwrap();
        // Keep this check on the historical integrated Voice route.
        profile
            .set_xai_speech(XAISpeechMode::Voice, DEFAULT_XAI_TEXT_MODEL)
            .unwrap();
        let prefs = ProviderPreferences {
            source_language: source,
            target_language: TargetLanguage::SimplifiedChinese,
            translation_mode: TranslationMode::Turbo,
        };
        assert_eq!(
            profile
                .preferences_after_target_switch(prefs, accepted)
                .unwrap(),
            ProviderPreferences {
                target_language: accepted,
                ..prefs
            }
        );
        assert_eq!(
            profile.preferences_after_target_switch(prefs, rejected),
            None
        );
    }
    let mut profile =
        ServiceProfile::new("custom", "Custom", ProviderKind::CustomOpenAIASR).unwrap();
    profile.text_translation = Some(TextTranslation::OpenAICompatible);
    let prefs = ProviderPreferences {
        source_language: SourceLanguage::English,
        target_language: TargetLanguage::Original,
        translation_mode: TranslationMode::Turbo,
    };
    assert_eq!(
        profile
            .preferences_after_target_switch(prefs, TargetLanguage::English)
            .unwrap()
            .target_language,
        TargetLanguage::English
    );
    assert_eq!(
        profile.preferences_after_target_switch(prefs, TargetLanguage::Original),
        Some(prefs)
    );
}

#[test]
fn apple_text_route_preserves_recognition_identity_and_explicit_translated_sources() {
    assert_eq!(
        serde_json::to_string(&TextTranslation::Apple).unwrap(),
        "\"apple\""
    );
    for provider in [ProviderKind::CustomOpenAIASR, ProviderKind::AppleSpeech] {
        let mut profile = ServiceProfile::new("local", "Local", provider).unwrap();
        profile.text_translation = Some(TextTranslation::Apple);
        assert!(profile.validated().is_ok());
        assert!(!profile
            .capabilities(TargetLanguage::English)
            .source_languages
            .contains(&SourceLanguage::Automatic));
        assert!(profile
            .capabilities(TargetLanguage::English)
            .target_languages
            .contains(&TargetLanguage::TraditionalChinese));
        if provider != ProviderKind::AppleSpeech {
            assert!(profile
                .capabilities(TargetLanguage::Original)
                .source_languages
                .contains(&SourceLanguage::Automatic));
        }
    }
}

#[test]
fn apple_source_catalog_respects_the_selected_text_encoder() {
    for route in [TextTranslation::DeepL, TextTranslation::DeepLX] {
        let translated =
            ProviderKind::AppleSpeech.capabilities_for_route(route, TargetLanguage::English);
        let (sources, targets) = independent_catalog(route);
        assert_eq!(translated.source_languages, source_languages(sources));
        assert_eq!(
            translated.target_languages,
            [vec![TargetLanguage::Original], target_languages(targets)].concat()
        );
        assert!(translated
            .source_languages
            .contains(&SourceLanguage::French));
        assert!(!translated
            .source_languages
            .contains(&SourceLanguage::Automatic));
        assert!(!translated
            .source_languages
            .contains(&SourceLanguage::Asturian));
        let original =
            ProviderKind::AppleSpeech.capabilities_for_route(route, TargetLanguage::Original);
        assert!(original
            .source_languages
            .contains(&SourceLanguage::Asturian));
        assert!(!original
            .source_languages
            .contains(&SourceLanguage::Automatic));
    }
    for route in [TextTranslation::OpenAICompatible, TextTranslation::ChatMock] {
        let translated =
            ProviderKind::AppleSpeech.capabilities_for_route(route, TargetLanguage::English);
        assert!(translated
            .source_languages
            .contains(&SourceLanguage::French));
        assert!(translated
            .source_languages
            .contains(&SourceLanguage::Asturian));
        assert!(!translated
            .source_languages
            .contains(&SourceLanguage::Automatic));
    }
}

#[test]
fn profile_proxy_fields_read_legacy_and_normalize_without_losing_preferences() {
    use crate::core::services::network_proxy::ProxyMode;
    let legacy: ServiceProfile =
        serde_json::from_str(r#"{"id":"legacy","name":"Legacy","provider":"openAIRealtime"}"#)
            .unwrap();
    assert_eq!(legacy.speech_network_proxy, None);
    assert_eq!(legacy.text_network_proxy, None);
    let mut profile = legacy;
    profile.speech_network_proxy = Some(ProxyConfig {
        mode: ProxyMode::Custom,
        url: Some(" socks5h://127.0.0.1 ".into()),
    });
    profile.text_network_proxy = Some(ProxyConfig {
        mode: ProxyMode::Direct,
        url: Some("stale-address".into()),
    });
    let validated = profile.validated().unwrap();
    assert_eq!(
        validated
            .speech_network_proxy
            .as_ref()
            .unwrap()
            .url
            .as_deref(),
        Some("socks5h://127.0.0.1:1080")
    );
    assert_eq!(validated.text_network_proxy.as_ref().unwrap().url, None);
    let saved: ServiceProfile =
        serde_json::from_str(&serde_json::to_string(&validated).unwrap()).unwrap();
    assert_eq!(saved, validated);
    profile.speech_network_proxy.as_mut().unwrap().url =
        Some("http://user:private-value@localhost:7890".into());
    let error = profile.validated().unwrap_err();
    assert!(!error.to_string().contains("private-value"));
    assert_eq!(
        error.to_string(),
        "network_proxy_authentication_unsupported"
    );
    assert!(!format!("{profile:?}").contains("private-value"));
}

#[test]
fn chatmock_has_its_own_wire_identity_without_changing_generic_profiles() {
    {
        let provider = ProviderKind::CustomOpenAIASR;
        let mut generic = ServiceProfile::new("synthetic", "Synthetic", provider).unwrap();
        generic.text_translation = Some(TextTranslation::OpenAICompatible);
        let mut chatmock = generic.clone();
        chatmock.text_translation = Some(TextTranslation::ChatMock);
        assert_eq!(
            serde_json::to_value(&generic).unwrap()["textTranslation"],
            "openAICompatible"
        );
        assert_eq!(
            serde_json::to_value(&chatmock).unwrap()["textTranslation"],
            "chatMock"
        );
        let decoded: ServiceProfile =
            serde_json::from_value(serde_json::to_value(&chatmock).unwrap()).unwrap();
        assert_eq!(decoded.validated().unwrap(), chatmock);
        assert_eq!(
            chatmock.capabilities(TargetLanguage::SimplifiedChinese),
            generic.capabilities(TargetLanguage::SimplifiedChinese)
        );
    }
}

#[test]
fn custom_speech_declarations_are_optional_canonical_and_not_discovery() {
    let legacy: ServiceProfile = serde_json::from_value(json!({
        "id": "custom", "name": "Synthetic", "provider": "customOpenAIASR"
    }))
    .unwrap();
    assert_eq!(legacy.custom_speech_source_languages, None);
    assert_eq!(
        legacy
            .capabilities(TargetLanguage::Original)
            .source_languages,
        SourceLanguage::ALL
    );
    {
        let provider = ProviderKind::CustomOpenAIASR;
        let mut profile = ServiceProfile::new("custom", "Synthetic", provider).unwrap();
        profile
            .set_custom_speech_source_languages(Some(vec![
                SourceLanguage::German,
                SourceLanguage::English,
                SourceLanguage::German,
            ]))
            .unwrap();
        assert_eq!(
            profile.custom_speech_source_languages,
            Some(vec![SourceLanguage::English, SourceLanguage::German])
        );
        assert_eq!(
            profile
                .capabilities(TargetLanguage::Original)
                .source_languages,
            vec![
                SourceLanguage::Automatic,
                SourceLanguage::English,
                SourceLanguage::German
            ]
        );
        let restored: ServiceProfile =
            serde_json::from_value(serde_json::to_value(&profile).unwrap()).unwrap();
        assert_eq!(restored.validated().unwrap(), profile);
        profile
            .set_custom_speech_source_languages(Some(vec![]))
            .unwrap();
        assert_eq!(
            profile
                .capabilities(TargetLanguage::Original)
                .source_languages,
            vec![SourceLanguage::Automatic]
        );
        profile.set_custom_speech_source_languages(None).unwrap();
        assert_eq!(
            profile
                .capabilities(TargetLanguage::Original)
                .source_languages,
            SourceLanguage::ALL
        );
    }
}

#[test]
fn custom_declarations_intersect_only_the_actual_text_route_constraints() {
    let mut profile =
        ServiceProfile::new("custom", "Synthetic", ProviderKind::CustomOpenAIASR).unwrap();
    profile
        .set_custom_speech_source_languages(Some(vec![
            SourceLanguage::French,
            SourceLanguage::German,
            SourceLanguage::Asturian,
        ]))
        .unwrap();
    for route in [TextTranslation::OpenAICompatible, TextTranslation::ChatMock] {
        profile.text_translation = Some(route);
        let prefs = ProviderPreferences {
            source_language: SourceLanguage::German,
            target_language: TargetLanguage::French,
            translation_mode: TranslationMode::Turbo,
        };
        assert_eq!(profile.normalize_preferences(prefs), prefs);
        assert_eq!(
            profile
                .capabilities(TargetLanguage::French)
                .source_languages,
            vec![
                SourceLanguage::Automatic,
                SourceLanguage::French,
                SourceLanguage::German,
                SourceLanguage::Asturian
            ]
        );
        assert_eq!(
            profile
                .capabilities(TargetLanguage::French)
                .target_languages,
            TargetLanguage::ALL
        );
    }
    for route in [TextTranslation::DeepL, TextTranslation::DeepLX] {
        profile.text_translation = Some(route);
        assert_eq!(
            profile
                .capabilities(TargetLanguage::English)
                .source_languages,
            vec![
                SourceLanguage::Automatic,
                SourceLanguage::German,
                SourceLanguage::French
            ]
        );
        assert_eq!(
            profile
                .capabilities(TargetLanguage::Original)
                .source_languages,
            vec![
                SourceLanguage::Automatic,
                SourceLanguage::French,
                SourceLanguage::German,
                SourceLanguage::Asturian
            ]
        );
    }
}

#[test]
fn custom_language_declaration_validation_rejects_builtins_auto_and_unbounded_lists() {
    let mut builtin = ServiceProfile::openai_default();
    assert_eq!(
        builtin.set_custom_speech_source_languages(None),
        Err(ServiceProfileError::InvalidCustomSpeechLanguages)
    );
    builtin.custom_speech_source_languages = Some(vec![SourceLanguage::English]);
    assert_eq!(
        builtin.validated(),
        Err(ServiceProfileError::InvalidCustomSpeechLanguages)
    );
    let mut custom =
        ServiceProfile::new("custom", "Synthetic", ProviderKind::CustomOpenAIASR).unwrap();
    for languages in [
        vec![SourceLanguage::Automatic],
        vec![SourceLanguage::English; SourceLanguage::ALL.len()],
    ] {
        assert_eq!(
            custom.set_custom_speech_source_languages(Some(languages)),
            Err(ServiceProfileError::InvalidCustomSpeechLanguages)
        );
        assert_eq!(custom.custom_speech_source_languages, None);
    }
    let all_explicit = SourceLanguage::ALL
        .into_iter()
        .filter(|language| *language != SourceLanguage::Automatic)
        .collect::<Vec<_>>();
    custom
        .set_custom_speech_source_languages(Some(all_explicit.clone()))
        .unwrap();
    assert_eq!(custom.custom_speech_source_languages, Some(all_explicit));
    assert!(serde_json::from_value::<CustomSpeechLanguagesPatch>(
        json!({"languages": ["not-a-language"]})
    )
    .is_err());
    assert!(serde_json::from_value::<CustomSpeechLanguagesPatch>(json!({})).is_err());
    assert!(serde_json::from_value::<CustomSpeechLanguagesPatch>(
        json!({"languages": null, "unexpected": true})
    )
    .is_err());
    assert_eq!(
        serde_json::from_value::<CustomSpeechLanguagesPatch>(json!({"languages": null}))
            .unwrap()
            .languages,
        None
    );
    assert_eq!(
        serde_json::from_value::<CustomSpeechLanguagesPatch>(json!({"languages": []}))
            .unwrap()
            .languages,
        Some(vec![])
    );
}

#[test]
fn historical_profiles_and_supported_text_routes_round_trip() {
    // Removed provider identities never deserialize; the settings store drops them.
    for provider in [
        "alibabaCloud",
        "deepLX",
        "customDashScopeASR",
        "volcanoEngine",
        "tencentCloud",
        "baiduTranslate",
    ] {
        assert!(serde_json::from_value::<ServiceProfile>(
            json!({"id": "old", "name": "Old", "provider": provider})
        )
        .is_err());
    }
    let mut ordinary =
        ServiceProfile::new("custom", "Custom", ProviderKind::CustomOpenAIASR).unwrap();
    assert_eq!(ordinary.text_translation(), TextTranslation::FollowService);
    ordinary.text_translation = Some(TextTranslation::DeepLX);
    let json = serde_json::to_string(&ordinary).unwrap();
    assert!(json.contains(r#""textTranslation":"deepLX""#));
    let restored = serde_json::from_str::<ServiceProfile>(&json)
        .unwrap()
        .validated()
        .unwrap();
    assert_eq!(restored.text_translation(), TextTranslation::DeepLX);
}

#[test]
fn provider_wire_values_are_stable() {
    let cases = [
        (ProviderKind::OpenAIRealtime, "openAIRealtime"),
        (ProviderKind::GoogleGeminiLive, "googleGeminiLive"),
        (ProviderKind::AzureOpenAIRealtime, "azureOpenAIRealtime"),
        (ProviderKind::XAIRealtime, "xAIRealtime"),
        (ProviderKind::CustomOpenAIASR, "customOpenAIASR"),
        (ProviderKind::AppleSpeech, "appleSpeech"),
    ];
    for (provider, wire_value) in cases {
        assert_eq!(serde_json::to_value(provider).unwrap(), json!(wire_value));
        assert_eq!(
            serde_json::from_value::<ProviderKind>(json!(wire_value)).unwrap(),
            provider
        );
        assert_eq!(provider.wire_value(), wire_value);
    }
}

#[test]
fn custom_speech_keeps_protocol_identity_and_requires_an_independent_translation_route() {
    {
        let (provider, sample_rate) = (ProviderKind::CustomOpenAIASR, 24_000);
        let mut profile = ServiceProfile::new("custom", "Custom speech", provider).unwrap();
        assert_eq!(profile.validated().unwrap().provider, provider);
        assert_eq!(
            profile
                .capabilities(TargetLanguage::English)
                .target_languages,
            vec![TargetLanguage::Original]
        );
        for translation in [
            TextTranslation::DeepL,
            TextTranslation::DeepLX,
            TextTranslation::OpenAICompatible,
            TextTranslation::ChatMock,
        ] {
            profile.text_translation = Some(translation);
            assert_eq!(profile.validated().unwrap().provider, provider);
            let caps = profile.capabilities(TargetLanguage::English);
            assert_eq!(caps.input_sample_rate_hz, sample_rate);
            if translation.uses_chat_completions() {
                assert_eq!(caps.source_languages, SourceLanguage::ALL);
                assert_eq!(caps.target_languages, TargetLanguage::ALL);
                continue;
            }
            let (sources, targets) = independent_catalog(translation);
            assert_eq!(
                caps.source_languages,
                [vec![SourceLanguage::Automatic], source_languages(sources)].concat()
            );
            assert_eq!(
                caps.target_languages,
                [vec![TargetLanguage::Original], target_languages(targets)].concat()
            );
            assert!(caps.source_languages.contains(&SourceLanguage::French));
            assert!(!caps.source_languages.contains(&SourceLanguage::Asturian));
        }
        profile.text_translation = Some(TextTranslation::FollowService);
        let normalized = profile.normalize_preferences(ProviderPreferences {
            source_language: SourceLanguage::French,
            target_language: TargetLanguage::English,
            translation_mode: TranslationMode::Turbo,
        });
        assert_eq!(normalized.target_language, TargetLanguage::Original);
        assert_eq!(normalized.source_language, SourceLanguage::French);
    }
}

#[test]
fn provider_capabilities_match_transport_constraints() {
    for provider in [
        ProviderKind::OpenAIRealtime,
        ProviderKind::AzureOpenAIRealtime,
    ] {
        let caps = provider.capabilities();
        assert_eq!(caps.source_languages, vec![SourceLanguage::Automatic]);
        assert_eq!(
            caps.target_languages,
            target_languages(openai_realtime::TRANSLATION_LANGUAGE_CODES)
        );
        assert_eq!(caps.target_languages.len(), 13);
        assert_eq!(caps.input_sample_rate_hz, 24_000);
    }
    let gemini = ProviderKind::GoogleGeminiLive.capabilities();
    assert_eq!(
        gemini.target_languages,
        target_languages(gemini_live::LANGUAGE_CODES)
    );
    assert_eq!(gemini.target_languages.len(), 78);
    assert_eq!(gemini.source_languages, vec![SourceLanguage::Automatic]);
    assert_eq!(gemini.input_sample_rate_hz, 16_000);
    let xai = ProviderKind::XAIRealtime.capabilities();
    assert_eq!(
        xai.source_languages,
        [
            vec![SourceLanguage::Automatic],
            source_languages(xai_realtime::LANGUAGE_CODES)
        ]
        .concat()
    );
    assert_eq!(
        xai.target_languages,
        target_languages(xai_realtime::LANGUAGE_CODES)
    );
    assert_eq!(xai.target_languages.len(), 20);
    for provider in [
        ProviderKind::GoogleGeminiLive,
        ProviderKind::AzureOpenAIRealtime,
        ProviderKind::XAIRealtime,
    ] {
        assert_eq!(
            provider.capabilities().translation_modes,
            vec![TranslationMode::Turbo]
        );
    }
}

#[test]
fn openai_normalization_uses_supported_fallbacks() {
    let normalized = ProviderKind::OpenAIRealtime
        .capabilities()
        .normalize(ProviderPreferences {
            source_language: SourceLanguage::Japanese,
            target_language: TargetLanguage::Original,
            translation_mode: TranslationMode::HighQuality,
        });
    assert_eq!(
        normalized,
        ProviderPreferences {
            source_language: SourceLanguage::Automatic,
            target_language: TargetLanguage::SimplifiedChinese,
            translation_mode: TranslationMode::Turbo,
        }
    );
}

#[test]
fn translation_only_services_never_keep_a_same_language_target() {
    let capabilities = XAISpeechMode::Voice.capabilities();
    assert_eq!(
        capabilities
            .target_language_after_source_switch(SourceLanguage::French, TargetLanguage::English),
        TargetLanguage::English
    );
    assert_ne!(
        capabilities
            .target_language_after_source_switch(SourceLanguage::French, TargetLanguage::French),
        TargetLanguage::French
    );
}

#[test]
fn profiles_are_non_secret_and_trim_names() {
    let profile =
        ServiceProfile::new("openai-1", "  OpenAI Work  ", ProviderKind::OpenAIRealtime).unwrap();
    assert_eq!(profile.name, "OpenAI Work");
    let json = serde_json::to_value(&profile).unwrap();
    assert_eq!(json["provider"], "openAIRealtime");
    assert!(json.get("apiKey").is_none());
    assert!(json.get("credential").is_none());
}

#[test]
fn speech_recognition_names_are_optional_trimmed_custom_metadata() {
    {
        let provider = ProviderKind::CustomOpenAIASR;
        let mut profile: ServiceProfile = serde_json::from_value(serde_json::json!({
            "id": "legacy", "name": "Legacy", "provider": provider
        }))
        .unwrap();
        assert!(profile.speech_recognition_name.is_none());
        profile
            .set_speech_recognition_name("  Whisper · 本地  ")
            .unwrap();
        let restored = profile.validated().unwrap();
        assert_eq!(restored, profile);
        assert_eq!(restored.name, "Legacy");
        assert_eq!(
            serde_json::to_value(&restored).unwrap()["speechRecognitionName"],
            "Whisper · 本地"
        );
        profile.set_speech_recognition_name("  ").unwrap();
        assert!(profile.speech_recognition_name.is_none());
        assert!(serde_json::to_value(&profile)
            .unwrap()
            .get("speechRecognitionName")
            .is_none());
    }
}

#[test]
fn speech_recognition_names_reject_built_in_providers_and_invalid_names() {
    let mut profile =
        ServiceProfile::new("custom", "Custom", ProviderKind::CustomOpenAIASR).unwrap();
    profile
        .set_speech_recognition_name(&"😀".repeat(64))
        .unwrap();
    let saved = profile.clone();
    for name in [
        "😀".repeat(65),
        "line\nbreak".into(),
        "control\u{0000}".into(),
    ] {
        assert_eq!(
            profile.set_speech_recognition_name(&name),
            Err(ServiceProfileError::InvalidSpeechRecognitionName)
        );
        assert_eq!(profile, saved);
    }
    profile.provider = ProviderKind::OpenAIRealtime;
    assert_eq!(
        profile.set_speech_recognition_name("Alias"),
        Err(ServiceProfileError::UnsupportedSpeechRecognitionName)
    );
    assert_eq!(
        profile.validated(),
        Err(ServiceProfileError::UnsupportedSpeechRecognitionName)
    );
}

#[test]
fn text_translation_names_are_optional_trimmed_route_metadata() {
    let mut profile: ServiceProfile = serde_json::from_value(serde_json::json!({
        "id": "legacy", "name": "Legacy", "provider": "customOpenAIASR"
    }))
    .unwrap();
    assert!(profile.text_translation_names.is_empty());
    profile
        .set_text_translation_name(TextTranslation::OpenAICompatible, "  My translator  ")
        .unwrap();
    profile
        .set_text_translation_name(TextTranslation::DeepLX, "Local translator")
        .unwrap();
    let restored = profile.validated().unwrap();
    assert_eq!(restored, profile);
    let json = serde_json::to_value(&restored).unwrap();
    assert_eq!(
        json["textTranslationNames"]["openAICompatible"],
        "My translator"
    );
    assert_eq!(json["textTranslationNames"]["deepLX"], "Local translator");
    profile
        .set_text_translation_name(TextTranslation::OpenAICompatible, "  ")
        .unwrap();
    assert!(!profile
        .text_translation_names
        .contains_key(&TextTranslation::OpenAICompatible));
    assert_eq!(profile.text_translation_names.len(), 1);
}

#[test]
fn text_translation_names_reject_unsupported_routes_and_invalid_names() {
    let mut profile = ServiceProfile::openai_default();
    assert_eq!(
        profile.set_text_translation_name(TextTranslation::FollowService, "Alias"),
        Err(ServiceProfileError::UnsupportedTextTranslation)
    );
    for name in [
        "x".repeat(65),
        "line\nbreak".into(),
        "control\u{0000}".into(),
    ] {
        assert_eq!(
            profile.set_text_translation_name(TextTranslation::OpenAICompatible, &name),
            Err(ServiceProfileError::InvalidTextTranslationName)
        );
    }
    profile
        .set_text_translation_name(TextTranslation::OpenAICompatible, &"名".repeat(64))
        .unwrap();
}

#[test]
fn default_profile_is_openai_realtime() {
    let profile = ServiceProfile::default();
    assert_eq!(profile.id, DEFAULT_PROFILE_ID);
    assert_eq!(profile.provider, ProviderKind::OpenAIRealtime);
    assert_eq!(profile, ServiceProfile::openai_default());
}
