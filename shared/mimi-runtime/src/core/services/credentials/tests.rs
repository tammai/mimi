#[test]
fn azure_asr_storage_and_drafts_do_not_require_an_unused_translation_deployment() {
    use super::*;
    let mut profile =
        ServiceProfile::new("azure", "Azure", ProviderKind::AzureOpenAIRealtime).unwrap();
    profile
        .set_speech_translation_mode(SpeechTranslationMode::AsrMt)
        .unwrap();
    let credentials = ProviderCredentials::AzureOpenAI {
        endpoint: "https://synthetic.openai.azure.com".into(),
        deployment: String::new(),
        transcription_deployment: "speech-alias".into(),
        api_key: "synthetic-key".into(),
    };
    let encoded = credentials.encode_for_profile(&profile).unwrap();
    assert_eq!(
        ProviderCredentials::decode_for_profile(&profile, &encoded).unwrap(),
        credentials
    );
    let blank = ProviderCredentials::AzureOpenAI {
        endpoint: String::new(),
        deployment: String::new(),
        transcription_deployment: String::new(),
        api_key: String::new(),
    };
    assert_eq!(
        blank
            .resolve_draft_for_profile(&profile, Some(&credentials))
            .unwrap(),
        credentials
    );
    profile
        .set_speech_translation_mode(SpeechTranslationMode::Simultaneous)
        .unwrap();
    assert!(credentials.encode_for_profile(&profile).is_err());
    assert!(ProviderCredentials::decode_for_profile(&profile, &encoded).is_err());
}

#[test]
fn apple_credentials_cannot_be_saved_decoded_or_revealed_as_a_secret() {
    let profile = ServiceProfile::new("apple", "Apple", ProviderKind::AppleSpeech).unwrap();
    assert_eq!(
        ProviderCredentials::AppleSpeech.validated_for(profile.provider),
        Ok(ProviderCredentials::AppleSpeech)
    );
    assert!(ProviderCredentials::AppleSpeech
        .encode_for_keychain(profile.provider)
        .is_err());
    assert!(ProviderCredentials::decode_from_keychain(
        profile.provider,
        "{\"kind\":\"appleSpeech\"}"
    )
    .is_err());
    assert!(!CredentialRevealField::ApiKey.allowed_for(&profile, None));
    assert_eq!(ProviderCredentials::AppleSpeech.direct_api_key(), None);
}

use super::*;

#[test]
fn text_draft_merging_binds_optional_auth_to_route_and_endpoint() {
    for route in [
        TextTranslation::OpenAICompatible,
        TextTranslation::ChatMock,
        TextTranslation::DeepLX,
    ] {
        let saved = TextTranslationCredentials::resolve_update(
            route,
            None,
            "https://text.example/v1",
            Some("synthetic-saved"),
            "saved-model",
        )
        .unwrap();
        let same = TextTranslationCredentials::resolve_update(
            route,
            Some(&saved),
            "https://text.example/v1",
            None,
            "draft-model",
        )
        .unwrap();
        let changed = TextTranslationCredentials::resolve_update(
            route,
            Some(&saved),
            "https://other.example/v1",
            None,
            "draft-model",
        )
        .unwrap();
        let key = |value: &TextTranslationCredentials| match value {
            TextTranslationCredentials::OpenAICompatible { api_key, .. }
            | TextTranslationCredentials::ChatMock { api_key, .. } => api_key.clone(),
            TextTranslationCredentials::DeepLX { token, .. } => token.clone(),
            _ => unreachable!(),
        };
        assert_eq!(key(&same), "synthetic-saved");
        assert!(key(&changed).is_empty());
        let cleared =
            TextTranslationCredentials::resolve_update(route, Some(&saved), "", Some(""), "")
                .unwrap();
        assert!(key(&cleared).is_empty());
        if route.uses_chat_completions() {
            let other_route = if route == TextTranslation::ChatMock {
                TextTranslation::OpenAICompatible
            } else {
                TextTranslation::ChatMock
            };
            let other = TextTranslationCredentials::resolve_update(
                other_route,
                Some(&saved),
                "https://text.example/v1",
                None,
                "other-model",
            )
            .unwrap();
            assert!(key(&other).is_empty());
        }
    }
}

#[test]
fn azure_drafts_compare_canonical_resource_owners_before_retaining_keys() {
    let draft = ProviderCredentials::AzureOpenAI {
        endpoint: String::new(),
        deployment: String::new(),
        transcription_deployment: String::new(),
        api_key: String::new(),
    };
    for endpoint in [
        "https://saved.openai.azure.com/",
        " https://SAVED.openai.azure.com/// ",
    ] {
        let saved = ProviderCredentials::AzureOpenAI {
            endpoint: endpoint.into(),
            deployment: "translate".into(),
            transcription_deployment: "transcribe".into(),
            api_key: "synthetic-saved-key".into(),
        };
        let resolved = draft
            .resolve_draft(ProviderKind::AzureOpenAIRealtime, Some(&saved))
            .unwrap();
        assert_eq!(
            resolved.azure_openai(),
            Some((
                "https://saved.openai.azure.com",
                "translate",
                "transcribe",
                "synthetic-saved-key"
            ))
        );
        let changed = ProviderCredentials::AzureOpenAI {
            endpoint: "https://different.openai.azure.com".into(),
            deployment: String::new(),
            transcription_deployment: String::new(),
            api_key: String::new(),
        };
        assert!(changed
            .resolve_draft(ProviderKind::AzureOpenAIRealtime, Some(&saved))
            .is_err());
    }
    let damaged = ProviderCredentials::AzureOpenAI {
        endpoint: "invalid-legacy-endpoint".into(),
        deployment: String::new(),
        transcription_deployment: String::new(),
        api_key: "synthetic-old-key".into(),
    };
    let replacement = ProviderCredentials::AzureOpenAI {
        endpoint: "https://replacement.openai.azure.com".into(),
        deployment: "translate".into(),
        transcription_deployment: "transcribe".into(),
        api_key: "synthetic-explicit-key".into(),
    };
    assert_eq!(
        replacement.resolve_draft(ProviderKind::AzureOpenAIRealtime, Some(&damaged)),
        Ok(replacement)
    );
}

#[test]
fn general_drafts_reuse_keys_only_for_unchanged_service_identity() {
    let saved = ProviderCredentials::AzureOpenAI {
        endpoint: "https://old.openai.azure.com".into(),
        deployment: "translate".into(),
        transcription_deployment: "transcribe".into(),
        api_key: "synthetic-azure".into(),
    };
    let blank = ProviderCredentials::AzureOpenAI {
        endpoint: String::new(),
        deployment: "new-deployment".into(),
        transcription_deployment: String::new(),
        api_key: String::new(),
    };
    let changed = ProviderCredentials::AzureOpenAI {
        endpoint: "https://new.openai.azure.com".into(),
        deployment: String::new(),
        transcription_deployment: String::new(),
        api_key: String::new(),
    };
    let provider = ProviderKind::AzureOpenAIRealtime;
    assert!(blank.resolve_draft(provider, Some(&saved)).is_ok());
    assert!(changed.resolve_draft(provider, Some(&saved)).is_err());
}

#[test]
fn custom_speech_draft_does_not_reuse_key_or_model_for_changed_endpoint() {
    let saved = ProviderCredentials::CustomSpeech {
        endpoint: "wss://speech.example/realtime".into(),
        model: "saved-model".into(),
        api_key: "synthetic-key".into(),
    };
    let draft = ProviderCredentials::CustomSpeech {
        endpoint: String::new(),
        model: "new-model".into(),
        api_key: String::new(),
    };
    let resolved = draft
        .resolve_draft(ProviderKind::CustomOpenAIASR, Some(&saved))
        .unwrap();
    assert!(
        matches!(resolved, ProviderCredentials::CustomSpeech { api_key, model, .. } if api_key == "synthetic-key" && model == "new-model")
    );
    let changed = ProviderCredentials::CustomSpeech {
        endpoint: "wss://other.example/realtime".into(),
        model: "new-model".into(),
        api_key: String::new(),
    };
    assert!(changed
        .resolve_draft(ProviderKind::CustomOpenAIASR, Some(&saved))
        .is_err());
}

#[test]
fn custom_speech_credentials_are_independent_scoped_and_debug_redacted() {
    {
        let provider = ProviderKind::CustomOpenAIASR;
        let credentials = ProviderCredentials::CustomSpeech {
            endpoint: " wss://speech.example/recognition ".into(),
            model: " synthetic-speech-model ".into(),
            api_key: " synthetic-speech-key ".into(),
        };
        let encoded = credentials.encode_for_keychain(provider).unwrap();
        let validated = ProviderCredentials::decode_from_keychain(provider, &encoded).unwrap();
        assert_eq!(validated.direct_api_key(), Some("synthetic-speech-key"));
        assert!(
            matches!(&validated, ProviderCredentials::CustomSpeech { endpoint, model, .. }
            if endpoint == "wss://speech.example/recognition" && model == "synthetic-speech-model")
        );
        assert_eq!(
            validated.validated_for(ProviderKind::OpenAIRealtime),
            Err(ProviderCredentialsError::ProviderMismatch)
        );
        assert_eq!(
            ProviderCredentials::api_key("synthetic").validated_for(provider),
            Err(ProviderCredentialsError::ProviderMismatch)
        );
        let profile = ServiceProfile::new("custom", "Speech", provider).unwrap();
        assert_eq!(
            validated.revealed_field(&profile, CredentialRevealField::ApiKey, None),
            Ok(Some("synthetic-speech-key"))
        );
        assert_eq!(
            validated.revealed_field(&profile, CredentialRevealField::Token, None),
            Err(ProviderCredentialsError::InvalidRevealField)
        );
        for value in [
            "speech.example",
            "synthetic-speech-model",
            "synthetic-speech-key",
        ] {
            assert!(!format!("{validated:?}").contains(value));
        }
    }
    assert!(serde_json::from_str::<ProviderCredentials>(r#"{"kind":"customSpeech","endpoint":"wss://speech.example","model":"model","apiKey":"synthetic","token":"wrong-destination"}"#).is_err());
}

#[test]
fn independent_text_credentials_validate_without_any_recognition_key() {
    let destinations = [
        TextTranslationCredentials::DeepL {
            api_key: " synthetic-deepl:fx ".into(),
        },
        TextTranslationCredentials::DeepLX {
            endpoint: "https://destination.example/translate".into(),
            token: " synthetic-deeplx ".into(),
        },
        TextTranslationCredentials::OpenAICompatible {
            endpoint: "https://destination.example/v1".into(),
            model: " synthetic-text-model ".into(),
            api_key: " synthetic-text-key ".into(),
        },
    ];
    for destination in destinations {
        let validated = destination.validated().unwrap();
        assert_eq!(validated.translation(), destination.translation());
        for value in [
            "destination.example",
            "synthetic-deepl",
            "synthetic-deeplx",
            "synthetic-text-model",
            "synthetic-text-key",
        ] {
            assert!(!format!("{validated:?}").contains(value));
        }
    }
    assert_eq!(
        TextTranslationCredentials::DeepL { api_key: "".into() }.validated(),
        Err(ProviderCredentialsError::MissingTextTranslation)
    );
    let anonymous = TextTranslationCredentials::OpenAICompatible {
        endpoint: "http://127.0.0.1:8000/v1".into(),
        model: "model".into(),
        api_key: "".into(),
    }
    .validated()
    .unwrap();
    assert!(
        matches!(anonymous, TextTranslationCredentials::OpenAICompatible { api_key, .. } if api_key.is_empty())
    );
}

#[test]
fn credential_reveal_is_single_field_and_provider_scoped() {
    let azure = ServiceProfile::new("azure", "Azure", ProviderKind::AzureOpenAIRealtime).unwrap();
    let credentials = ProviderCredentials::AzureOpenAI {
        endpoint: "https://synthetic.openai.azure.com".into(),
        deployment: "translate".into(),
        transcription_deployment: "transcribe".into(),
        api_key: "synthetic-key".into(),
    };
    assert_eq!(
        credentials.revealed_field(&azure, CredentialRevealField::ApiKey, None),
        Ok(Some("synthetic-key"))
    );
    let openai = ServiceProfile::openai_default();
    assert_eq!(
        credentials.revealed_field(&openai, CredentialRevealField::ApiKey, None),
        Err(ProviderCredentialsError::InvalidRevealField)
    );
    assert_eq!(
        credentials.revealed_field(&azure, CredentialRevealField::Token, None),
        Err(ProviderCredentialsError::InvalidRevealField)
    );
    assert!(!format!("{credentials:?}").contains("synthetic"));
    for field in ["endpoint", "appId", "secretId", "api_key", "unknown"] {
        assert!(serde_json::from_str::<CredentialRevealField>(&format!("\"{field}\"")).is_err());
    }
}

#[test]
fn credential_reveal_rejects_corrupt_field_without_echoing_it() {
    let profile = ServiceProfile::openai_default();
    for value in ["synthetic-private\nbody".into(), "x".repeat(1_025)] {
        let error = ProviderCredentials::api_key(value)
            .revealed_field(&profile, CredentialRevealField::ApiKey, None)
            .unwrap_err();
        assert_eq!(error, ProviderCredentialsError::InvalidStoredValue);
        assert!(!error.to_string().contains("synthetic-private"));
    }
}

#[test]
fn historical_single_api_keys_remain_raw_and_readable() {
    let credentials =
        ProviderCredentials::decode_from_keychain(ProviderKind::OpenAIRealtime, "  sk-legacy  ")
            .unwrap();
    assert_eq!(
        credentials
            .encode_for_keychain(ProviderKind::OpenAIRealtime)
            .unwrap(),
        "sk-legacy"
    );
}

#[test]
fn openai_compatible_credentials_fail_closed_on_missing_or_invalid_fields() {
    for (endpoint, api_key, model, expected) in [
        (
            "http://example.com/v1",
            "synthetic",
            "model",
            ProviderCredentialsError::InvalidOpenAICompatibleEndpoint,
        ),
        (
            "https://example.com/v1?secret=synthetic",
            "synthetic",
            "model",
            ProviderCredentialsError::InvalidOpenAICompatibleEndpoint,
        ),
        (
            "https://example.com/v1",
            "synthetic\ninjected",
            "model",
            ProviderCredentialsError::InvalidField,
        ),
        (
            "https://example.com/v1",
            "synthetic",
            "",
            ProviderCredentialsError::InvalidOpenAICompatibleModel,
        ),
        (
            "https://example.com/v1",
            "synthetic",
            "synthetic\ninjected",
            ProviderCredentialsError::InvalidOpenAICompatibleModel,
        ),
    ] {
        let error = TextTranslationCredentials::OpenAICompatible {
            endpoint: endpoint.into(),
            api_key: api_key.into(),
            model: model.into(),
        }
        .validated()
        .unwrap_err();
        assert_eq!(error, expected);
        assert!(!error.to_string().contains("synthetic"));
    }
    assert_eq!(
        TextTranslationCredentials::OpenAICompatible {
            endpoint: "https://example.com/v1".into(),
            api_key: "key".into(),
            model: "x".repeat(257),
        }
        .validated()
        .unwrap_err(),
        ProviderCredentialsError::InvalidOpenAICompatibleModel
    );
}

#[test]
fn frontend_camel_case_ipc_shapes_deserialize_for_every_credential_kind() {
    let cases = [
        (
            r#"{"kind":"apiKey","apiKey":"sk-test"}"#,
            ProviderCredentials::api_key("sk-test"),
        ),
        (
            r#"{"kind":"azureOpenAI","endpoint":"https://mimi.openai.azure.com","deployment":"translate","transcriptionDeployment":"transcribe","apiKey":"azure-secret"}"#,
            ProviderCredentials::AzureOpenAI {
                endpoint: "https://mimi.openai.azure.com".into(),
                deployment: "translate".into(),
                transcription_deployment: "transcribe".into(),
                api_key: "azure-secret".into(),
            },
        ),
        (
            r#"{"kind":"customSpeech","endpoint":"wss://speech.example","model":"model","apiKey":"speech-secret"}"#,
            ProviderCredentials::CustomSpeech {
                endpoint: "wss://speech.example".into(),
                model: "model".into(),
                api_key: "speech-secret".into(),
            },
        ),
    ];

    for (json, expected) in cases {
        assert_eq!(
            serde_json::from_str::<ProviderCredentials>(json).unwrap(),
            expected
        );
    }
}

#[test]
fn credential_ipc_shape_rejects_snake_case_and_unknown_fields() {
    for json in [
        r#"{"kind":"apiKey","api_key":"sk-test"}"#,
        r#"{"kind":"azureOpenAI","endpoint":"https://mimi.openai.azure.com","deployment":"translate","transcription_deployment":"transcribe","apiKey":"secret"}"#,
        r#"{"kind":"customSpeech","endpoint":"wss://speech.example","model":"model","apiKey":"secret","extra":"not-allowed"}"#,
        r#"{"kind":"tencentCloud","appId":"123456","secretId":"AKIDexample","secretKey":"secret"}"#,
        r#"{"kind":"baiduTranslate","appId":"app_123","appKey":"secret"}"#,
        r#"{"kind":"alibabaTranslation","apiKey":"","textTranslation":"deepLX","endpoint":"","token":""}"#,
    ] {
        assert!(serde_json::from_str::<ProviderCredentials>(json).is_err());
    }
}

#[test]
fn providers_reject_the_wrong_credential_shape() {
    assert_eq!(
        ProviderCredentials::api_key("sk-test")
            .validated_for(ProviderKind::AzureOpenAIRealtime)
            .unwrap_err(),
        ProviderCredentialsError::ProviderMismatch
    );
}

#[test]
fn azure_accepts_only_official_resource_endpoints() {
    let valid = ProviderCredentials::AzureOpenAI {
        endpoint: " https://mimi-test.openai.azure.com/ ".into(),
        deployment: " translate-prod ".into(),
        transcription_deployment: " transcribe-prod ".into(),
        api_key: " azure-secret ".into(),
    }
    .validated_for(ProviderKind::AzureOpenAIRealtime)
    .unwrap();
    assert_eq!(
        valid.azure_openai(),
        Some((
            "https://mimi-test.openai.azure.com",
            "translate-prod",
            "transcribe-prod",
            "azure-secret"
        ))
    );

    for endpoint in [
        "http://mimi.openai.azure.com",
        "https://example.com",
        "https://mimi.openai.azure.com/path",
        "https://mimi.openai.azure.com?secret=value",
        "https://user@mimi.openai.azure.com",
    ] {
        assert_eq!(
            ProviderCredentials::AzureOpenAI {
                endpoint: endpoint.into(),
                deployment: "translate".into(),
                transcription_deployment: "transcribe".into(),
                api_key: "secret".into(),
            }
            .validated_for(ProviderKind::AzureOpenAIRealtime)
            .unwrap_err(),
            ProviderCredentialsError::InvalidAzureEndpoint
        );
    }
}

#[test]
fn anonymous_openai_compatible_keys_are_isolated_from_required_recognition_credentials() {
    let credentials = TextTranslationCredentials::OpenAICompatible {
        endpoint: "http://127.0.0.1:8000/v1".into(),
        model: "synthetic-model".into(),
        api_key: String::new(),
    }
    .validated()
    .unwrap();
    assert!(
        matches!(credentials, TextTranslationCredentials::OpenAICompatible { api_key, .. } if api_key.is_empty())
    );
    for key in [
        "\n".into(),
        "bad\r\nkey".into(),
        "x".repeat(MAXIMUM_CREDENTIAL_FIELD_LENGTH + 1),
    ] {
        assert_eq!(
            TextTranslationCredentials::OpenAICompatible {
                endpoint: "http://127.0.0.1:8000/v1".into(),
                model: "synthetic-model".into(),
                api_key: key,
            }
            .validated(),
            Err(ProviderCredentialsError::InvalidField)
        );
    }
    assert_eq!(
        TextTranslationCredentials::DeepL {
            api_key: String::new()
        }
        .validated(),
        Err(ProviderCredentialsError::MissingTextTranslation)
    );
}
#[test]
fn chatmock_credentials_keep_route_identity_and_scoped_optional_authentication() {
    let text = TextTranslationCredentials::ChatMock {
        endpoint: "http://127.0.0.1:8000/v1".into(),
        model: "synthetic-model".into(),
        api_key: "".into(),
    }
    .validated()
    .unwrap();
    assert_eq!(text.translation(), TextTranslation::ChatMock);
    for (endpoint, model, key) in [
        ("http://remote.example/v1", "model", ""),
        ("http://127.0.0.1:8000/v1", "", ""),
        ("http://127.0.0.1:8000/v1", "model", "bad\nkey"),
    ] {
        assert!(TextTranslationCredentials::ChatMock {
            endpoint: endpoint.into(),
            model: model.into(),
            api_key: key.into()
        }
        .validated()
        .is_err());
    }
}
