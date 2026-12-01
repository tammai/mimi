//! Production adapters do not inspect or retain recognition/translation content.
use crate::core::protocols::translation::text_translation_error::TextTranslationError;
use serde_json::Value;
use std::future::Future;

pub type RequestContext = ();
pub struct TranslationAttemptTicket;

pub fn begin_attempt(_: Option<RequestContext>) -> TranslationAttemptTicket {
    TranslationAttemptTicket
}

pub fn scope_attempt<F: Future>(
    _: &TranslationAttemptTicket,
    future: F,
) -> impl Future<Output = F::Output> {
    future
}

impl TranslationAttemptTicket {
    pub fn complete(self, _: &Result<String, TextTranslationError>) {}
}

pub enum RequestProtocol {
    OpenaiCompatible,
    DeepL,
    DeepLX,
}

pub fn request(_: RequestProtocol, _: &Value) {}
