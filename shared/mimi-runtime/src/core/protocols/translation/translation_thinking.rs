//! Non-thinking requests for known optional-thinking text translation routes.
//!
//! A Chat Completions URL alone does not establish support for extra fields.
//! Keep unknown gateways and mandatory-thinking models on their existing wire
//! contract. Never silently switch models or retry with thinking enabled.

use serde_json::{json, Value};

pub(in crate::core::protocols) fn disable(body: &mut Value, endpoint: &url::Url) {
    let model = body["model"].as_str().unwrap_or_default();
    let host = endpoint.host_str().unwrap_or_default();
    let field = match host {
        "api.openai.com" if openai_optional_thinking(model) => {
            Some(("reasoning_effort", json!("none")))
        }
        "api.x.ai" if named(model, &["grok-4.3"]) => Some(("reasoning_effort", json!("none"))),
        "generativelanguage.googleapis.com" if gemini_optional_thinking(model) => {
            Some(("reasoning_effort", json!("none")))
        }
        "openrouter.ai" if openrouter_optional_thinking(model) => {
            Some(("reasoning", json!({"enabled": false})))
        }
        _ => None,
    };
    if let Some((key, value)) = field {
        body[key] = value;
    }
}

// Allow aliases and dated snapshots, not similarly named model variants:
// a similarly named "-pro" or "-thinking" model must not inherit a disable parameter.
fn named(model: &str, aliases: &[&str]) -> bool {
    aliases.iter().any(|alias| {
        model == *alias
            || model.strip_prefix(alias).is_some_and(|suffix| {
                let bytes = suffix.as_bytes();
                bytes.len() == 11
                    && bytes[0] == b'-'
                    && bytes[5] == b'-'
                    && bytes[8] == b'-'
                    && bytes
                        .iter()
                        .enumerate()
                        .all(|(index, byte)| matches!(index, 0 | 5 | 8) || byte.is_ascii_digit())
            })
    })
}

fn openai_optional_thinking(model: &str) -> bool {
    named(
        model,
        &[
            "gpt-5.1",
            "gpt-5.2",
            "gpt-5.4",
            "gpt-5.4-mini",
            "gpt-5.4-nano",
            "gpt-5.5",
            "gpt-5.6",
            "gpt-5.6-sol",
            "gpt-5.6-terra",
            "gpt-5.6-luna",
            "gpt-6-sol",
            "gpt-6-luna",
            "gpt-6.1-terra",
        ],
    )
}

// Google routes gemini-2.5-flash to gemini-3.5-flash-lite starting 2026-12-01,
// and gemini-3.5-flash-lite rejects reasoning_effort="none" with HTTP 400.
fn gemini_optional_thinking(model: &str) -> bool {
    matches!(
        model,
        "gemini-2.5-flash-lite" | "gemini-2.5-flash-lite-preview-06-17"
    )
}

fn openrouter_optional_thinking(model: &str) -> bool {
    match model.split_once('/') {
        Some(("openai", model)) => openai_optional_thinking(model),
        Some(("google", model)) => gemini_optional_thinking(model),
        _ => false,
    }
}
