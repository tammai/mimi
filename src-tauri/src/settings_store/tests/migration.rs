//! Migration behavior regressions.

use super::super::profiles::LEGACY_ENV_GEMINI_PROFILE_ID;
use super::*;

#[test]
fn development_ignores_env_and_keeps_saved_credentials_editable_after_restart() {
    let directory = tempfile::tempdir().unwrap();
    let env = directory.path().join(".env");
    std::fs::write(&env, "OPENAI_API_KEY=synthetic-unused\ninvalid-line").unwrap();
    let load = || {
        SettingsStore::load(
            directory.path().into(),
            false,
            DEVELOPMENT_APPLICATION_IDENTIFIER,
        )
    };
    let store = load();
    assert_eq!(store.credential_storage(), "localFile");
    assert!(store.profile_catalog().unwrap().1.is_empty());
    let profile = store
        .create_profile(ProviderKind::OpenAIRealtime, "Editable OpenAI")
        .unwrap();
    assert_eq!(store.credential_state(&profile), CredentialState::Missing);
    store
        .save_api_key(&profile.id, "synthetic-saved-key")
        .unwrap();
    store.update_profile(&profile.id, "Renamed OpenAI").unwrap();
    drop(store);
    let reopened = load();
    let profile = reopened.active_profile().unwrap();
    assert_eq!(profile.name, "Renamed OpenAI");
    assert_eq!(
        reopened.credential_state(&profile),
        CredentialState::Present
    );
    assert_eq!(
        reopened
            .configuration()
            .unwrap()
            .credentials
            .direct_api_key(),
        Some("synthetic-saved-key")
    );
    reopened
        .save_api_key(&profile.id, "synthetic-replacement")
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(env).unwrap(),
        "OPENAI_API_KEY=synthetic-unused\ninvalid-line"
    );
}

#[test]
fn former_env_profiles_are_ordinary_editable_profiles_without_native_import() {
    let directory = tempfile::tempdir().unwrap();
    let profile = ServiceProfile::new(
        LEGACY_ENV_GEMINI_PROFILE_ID,
        "Google Gemini",
        ProviderKind::GoogleGeminiLive,
    )
    .unwrap();
    let catalog = ProfileCatalog {
        active_profile_id: profile.id.clone(),
        profiles: vec![profile.clone()],
        ..ProfileCatalog::default()
    };
    std::fs::write(
        directory.path().join(PROFILE_CATALOG_FILE),
        serde_json::to_vec(&catalog).unwrap(),
    )
    .unwrap();
    let store = SettingsStore::load(
        directory.path().into(),
        false,
        DEVELOPMENT_APPLICATION_IDENTIFIER,
    );
    assert_eq!(store.profile_catalog().unwrap().1, vec![profile.clone()]);
    assert_eq!(store.credential_storage(), "localFile");
    store
        .save_api_key(&profile.id, "synthetic-former-preset-key")
        .unwrap();
    store.update_profile(&profile.id, "My Gemini").unwrap();
    assert_eq!(
        store.configuration().unwrap().credentials.direct_api_key(),
        Some("synthetic-former-preset-key")
    );
    assert_eq!(store.active_profile().unwrap().name, "My Gemini");
    assert_eq!(store.secret.pending_imports().unwrap(), 0);
}

#[test]
fn pre_catalog_preferences_start_with_an_empty_catalog() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join("preferences.json"),
        serde_json::to_vec(&Preferences::default()).unwrap(),
    )
    .unwrap();
    let store = fresh_store(directory.path(), &FakeSecretStore::default());
    assert!(store.profile_catalog().unwrap().1.is_empty());
}

#[test]
fn profile_stage_proxies_persist_and_legacy_routes_remain_isolated() {
    use crate::core::services::network_proxy::ProxyMode;
    let directory = tempfile::tempdir().unwrap();
    let fake = FakeSecretStore::default();
    let mut store = SettingsStore::at_path(directory.path().into(), Box::new(fake.clone()));
    let profile = select_expanded_language_profile(&store);
    let inherited = ProxyConfig {
        mode: ProxyMode::Custom,
        url: Some("http://127.0.0.1:7890/".into()),
    };
    store
        .save_preferences_for_active_profile(|prefs| prefs.network_proxy = inherited.clone())
        .unwrap();
    let previous = store.configuration().unwrap();
    let text = ProxyConfig {
        mode: ProxyMode::Direct,
        url: None,
    };
    store
        .update_profile_options(
            &profile.id,
            None,
            None,
            Some(text.clone()),
            None,
            None,
            None,
            None,
        )
        .unwrap();
    let updated = store.active_profile().unwrap();
    assert_eq!(updated.speech_network_proxy, None);
    assert_eq!(store.configuration().unwrap().network_proxy, inherited);
    assert_eq!(store.configuration().unwrap().text_network_proxy, text);
    assert_eq!(
        store
            .configuration_for_text_probe(&updated)
            .unwrap()
            .network_proxy,
        text
    );
    assert_eq!(
        store
            .configuration_for_speech_probe(&updated)
            .unwrap()
            .network_proxy,
        inherited
    );
    assert_eq!(previous.text_network_proxy, inherited);
    let other = store
        .create_profile(ProviderKind::OpenAIRealtime, "Other")
        .unwrap();
    store.save_api_key(&other.id, "synthetic-other").unwrap();
    store.select_profile(&other.id).unwrap();
    assert_eq!(store.configuration().unwrap().text_network_proxy, inherited);
    let speech = ProxyConfig {
        mode: ProxyMode::Custom,
        url: Some("socks5h://127.0.0.1:1080".into()),
    };
    store
        .update_profile_options(
            &profile.id,
            Some("Renamed"),
            Some(speech.clone()),
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
    store.select_profile(&profile.id).unwrap();
    let reloaded = SettingsStore::at_path(directory.path().into(), Box::new(fake.clone()));
    assert_eq!(reloaded.configuration().unwrap().network_proxy, speech);
    assert_eq!(reloaded.configuration().unwrap().text_network_proxy, text);
    assert_eq!(
        reloaded
            .configuration_for_profile_probe(&reloaded.active_profile().unwrap())
            .unwrap()
            .text_network_proxy,
        text
    );
    assert_eq!(reloaded.preferences().network_proxy, inherited);
    let before = store.active_profile().unwrap();
    let bytes = std::fs::read(&store.catalog_path).unwrap();
    assert!(store
        .update_profile_options(
            &profile.id,
            Some("Rejected"),
            None,
            Some(ProxyConfig {
                mode: ProxyMode::Custom,
                url: Some("http://user:private-value@localhost:7890".into())
            }),
            None,
            None,
            None,
            None,
        )
        .is_err());
    assert_eq!(store.active_profile().unwrap(), before);
    assert_eq!(std::fs::read(&store.catalog_path).unwrap(), bytes);
    store.catalog_path = directory.path().join("blocked-catalog");
    std::fs::create_dir(&store.catalog_path).unwrap();
    assert!(store
        .update_profile_options(
            &profile.id,
            Some("Unpersisted"),
            Some(ProxyConfig::default()),
            None,
            None,
            None,
            None,
            None,
        )
        .is_err());
    assert_eq!(store.active_profile().unwrap(), before);
    assert_eq!(reloaded.active_profile().unwrap(), before);
}

#[test]
fn audio_input_legacy_default_and_explicit_selection_round_trip() {
    let legacy: super::Preferences = serde_json::from_str("{}").unwrap();
    assert_eq!(legacy.audio_input, AudioInput::System);
    assert!(!legacy.record_session_audio);
    for input in [AudioInput::System, AudioInput::Microphone, AudioInput::Both] {
        let mut preferences = legacy.clone();
        preferences.apply_audio_preferences(Some(input), None);
        let restored: super::Preferences =
            serde_json::from_str(&serde_json::to_string(&preferences).unwrap()).unwrap();
        assert_eq!(restored.audio_input, input);
        assert!(!restored.record_session_audio);
    }
}

#[test]
fn legacy_preferences_keep_both_export_options_off() {
    let preferences: super::Preferences = serde_json::from_str("{}").unwrap();
    assert!(!preferences.retain_session_history);
    assert!(!preferences.record_session_audio);
    let enabled = super::Preferences {
        retain_session_history: true,
        record_session_audio: true,
        ..Default::default()
    };
    let restored: super::Preferences =
        serde_json::from_str(&serde_json::to_string(&enabled).unwrap()).unwrap();
    assert!(restored.retain_session_history && restored.record_session_audio);
}

#[test]
fn legacy_preferences_default_to_centered_card_presentation() {
    let preferences: Preferences = serde_json::from_str("{}").unwrap();

    assert!(preferences.subtitle_font_family.is_empty());
    assert_eq!(preferences.subtitle_background_opacity, 80);
    assert_eq!(preferences.subtitle_color, SubtitleColor::White);
    assert_eq!(preferences.subtitle_alignment, SubtitleAlignment::Center);
    assert_eq!(
        preferences.subtitle_display_mode,
        SubtitleDisplayMode::Translation
    );
    assert!(!preferences.subtitle_blends_with_background);
    assert!(preferences.show_intermediate_subtitles);
    assert!(!preferences.show_subtitle_dividers);
    assert!(!preferences.show_subtitle_timestamps);
    assert_eq!(preferences.pulse_style, PulseStyle::Ribbon);
}

#[test]
fn pulse_style_migration_preserves_existing_motion_choices() {
    for json in [
        r#"{"font_size":19,"pulse_animation":false,"subtitle_animation":true}"#,
        r#"{"font_size":19,"pulse_animation":false,"subtitle_animation":true,"pulse_style":"classic"}"#,
        r#"{"font_size":19,"pulse_animation":false,"subtitle_animation":true,"pulse_style":"futureStyle"}"#,
    ] {
        let prefs: Preferences = serde_json::from_str(json).unwrap();
        assert_eq!(prefs.pulse_style, PulseStyle::Ribbon);
        assert_eq!(serde_json::to_value(prefs.pulse_style).unwrap(), "ribbon");
        assert_eq!(prefs.font_size, 19.0);
        assert_eq!(prefs.pulse_animation, Some(false));
        assert_eq!(prefs.subtitle_animation, Some(true));
    }
}

#[test]
fn legacy_translation_modes_migrate_to_turbo_without_loading_credentials() {
    for mode in ["lowLatency", "highQuality", "turbo"] {
        let directory = tempfile::tempdir().unwrap();
        let fake = FakeSecretStore::default();
        std::fs::write(
            directory.path().join("preferences.json"),
            serde_json::to_vec(&serde_json::json!({
                "translation_mode": mode,
                "pulse_style": "classic",
                "pulse_animation": false,
                "show_in_dock": false,
                "font_size": 19
            }))
            .unwrap(),
        )
        .unwrap();
        let store = SettingsStore::at_path(directory.path().into(), Box::new(fake.clone()));
        let prefs = store.preferences();
        assert_eq!(prefs.translation_mode, TranslationMode::Turbo);
        assert_eq!(prefs.pulse_style, PulseStyle::Ribbon);
        assert_eq!(prefs.pulse_animation, Some(false));
        assert_eq!(prefs.font_size, 19.0);
        assert!(!prefs.show_in_dock);
        store
            .save_preferences(|prefs| prefs.translation_mode = TranslationMode::HighQuality)
            .unwrap();
        let persisted: Preferences = serde_json::from_slice(
            &std::fs::read(directory.path().join("preferences.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(persisted.translation_mode, TranslationMode::Turbo);
        assert_eq!(persisted.pulse_style, PulseStyle::Ribbon);
        assert!(!persisted.show_in_dock);
        assert!(fake.state.lock().unwrap().loads.is_empty());
    }
}

#[test]
fn development_scope_does_not_read_or_migrate_release_credentials() {
    let fake = FakeSecretStore::default();
    fake.put(
        PROFILE_KEYCHAIN_SERVICE,
        &credential_account(&ServiceProfile::openai_default()),
        "sk-release-profile",
    );
    let store = SettingsStore::in_memory_with_scope(
        Box::new(fake.clone()),
        false,
        DEVELOPMENT_PROFILE_KEYCHAIN_SERVICE,
    );

    assert_eq!(store.load_api_key().unwrap(), None);
    store
        .save_api_key(DEFAULT_PROFILE_ID, "sk-development")
        .unwrap();
    assert_eq!(
        fake.value(
            DEVELOPMENT_PROFILE_KEYCHAIN_SERVICE,
            &credential_account(&ServiceProfile::openai_default())
        )
        .as_deref(),
        Some("sk-development")
    );
    assert_eq!(
        fake.value(
            PROFILE_KEYCHAIN_SERVICE,
            &credential_account(&ServiceProfile::openai_default())
        )
        .as_deref(),
        Some("sk-release-profile")
    );
}
