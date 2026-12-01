# Speech services and language setup

[English README](../README_EN.md) · [Vietnamese README](../README.md)

## English

For ordinary service setup, use the [service guide](provider-setup.md#choose). This page covers custom protocols and language parameters.

A third-party service can use a language selected in Mimi **only if its endpoint, protocol and model accept the parameter Mimi sends**. Choosing a language does not add it to a model. Speech recognition and text translation are separate stages.

### Configure a custom recognition service

1. Open **Settings → Models & Services**, add **Custom Recognition (OpenAI Realtime Compatible)**.
2. Enter its **full WebSocket URL**, deployed **recognition model ID**, and API key. A website, HTTP file-transcription endpoint, or Chat Completions endpoint cannot be used as live recognition.
3. Save recognition settings and select the profile. Optionally declare the recognition languages documented by that deployment; leave the range undeclared if unknown. The declaration is saved with this profile and filters the language picker, but does not query or change the model. An empty declaration leaves only Service default. Select **Translate to → Original only** in **Audio & Languages** to test recognition alone. Choose its current recognition and translation languages in **Audio & Languages**.
4. Choose **Service default** to omit language parameters. Use a specific language only when the service documents that code and parameter. Saving only stores the configuration. A successful recognition check confirms the setup exchange, not recognition quality or support for every displayed language.
5. Use **Check recognition** beside recognition. Once recognition works, configure and check text translation separately, then choose a translation target in Audio & Languages.

Examples of configuration values (use your own service key; region/account availability still applies):

| Protocol | Full WebSocket address | Recognition model example | Specific English choice sends |
| --- | --- | --- | --- |
| OpenAI standalone transcription | `wss://api.openai.com/v1/realtime` | `gpt-4o-mini-transcribe` | `session.audio.input.transcription.language: "en"` |
| OpenAI live transcription family | Same standalone transcription URL, or a documented compatible endpoint | `gpt-live-transcribe` | `session.audio.input.transcription.languages: ["en"]` |

The model name selects the field shape; it does not establish compatibility of a custom host. Remote addresses require `wss://`; only loopback accepts `ws://`. No URL query parameters are accepted by the custom editor. Bearer authentication, PCM format, acknowledgements and result events must match the selected protocol. See [OpenAI transcription](https://developers.openai.com/api/docs/guides/realtime-transcription).

The custom picker exposes Mimi’s complete encodable registry. This is **not a model support list**. A profile’s declaration narrows these choices. Independent translation further intersects the recognition and text service catalogs. Original-only retains the recognition catalog. OpenAI-compatible/ChatMock targets remain configurable instructions whose support depends on the selected model.

### Official API audit — 2026-10-06

These are documentation and request-contract checks, not live acceptance tests for every language. Settings, tray and floating subtitle controls share the same capability resolver and saved source/target selection. Tray and floating controls also expose the target picker for integrated services such as Gemini. Native target switching rejects an unsupported direction before saving rather than substituting another target; a listening session reconnects, while a paused session stays paused.

| Current service/model | Automatic input and language choices | Primary evidence |
| --- | --- | --- |
| OpenAI `gpt-realtime-translate` | Automatic input, all 13 documented targets already present. | [Dedicated model language table](https://developers.openai.com/cookbook/examples/voice_solutions/realtime_translation_guide#supported-languages) |
| Azure deployment of `gpt-realtime-translate` | Automatic input; remove Mimi’s three-target guard and use the model’s 13 targets. Microsoft directly demonstrates German; the full catalog follows the same model’s publisher documentation. This is a model-identity inference, not live Azure proof. | [Microsoft model identity](https://learn.microsoft.com/en-us/azure/foundry/openai/concepts/gpt-realtime-translate), [Microsoft translation example](https://learn.microsoft.com/en-us/azure/foundry/openai/how-to/realtime-audio-websockets#translate-audio-in-real-time), OpenAI table above |
| Google `gemini-3.5-live-translate-preview` | Automatic input already present; expand 30 to 78 targets. Preserve `zh→zh-Hans`, `zh_tw→zh-Hant`, `tl→fil`, and explicit `pt-BR`/`pt-PT`. Generic Live transcription hints do not establish fixed-source support for this model. | [Model language table](https://ai.google.dev/gemini-api/docs/live-api/live-translate#supported-languages), [generic transcription field](https://ai.google.dev/api/live#AudioTranscriptionConfig) |
| xAI `grok-voice-latest` | Auto omits `language_hint`. Expose all 20 documented codes for explicit hints and prompt-directed targets. Arabic/Spanish/Portuguese regions remain distinct; a hint is not a strict filter. | [Speech-to-speech languages and hints](https://docs.x.ai/developers/model-capabilities/audio/speech-to-speech#supported-languages) |
| DeepL text | Expand the local adapter to 114 source and 120 target codes/aliases. Automatic source omits `source_lang`. Recognition choices still depend on the selected ASR. No account language lookup is made. | [Language API documentation](https://developers.deepl.com/docs/getting-started/supported-languages), [official SDK types](https://github.com/DeepLcom/deepl-node/blob/main/src/types.ts), [request contract](https://developers.deepl.com/api-reference/translate/request-translation) |
| DeepLX text | Separate 32 source / 38 target choices including aliases and regional outputs; automatic source uses `auto`. Actual support depends on the deployed compatible server version. | [Upstream supported language table](https://deeplx.owo.network/endpoints/free.html#supported-languages) |
| Apple Speech / Translation | Read current system languages and readiness. Explicit source required; recognition and translation packs are separate. New regional choices require exact native support. | [SpeechTranscriber](https://developer.apple.com/documentation/speech/speechtranscriber), [Translation](https://developer.apple.com/documentation/translation) |

The checked automatic modes were already exposed. No universal Auto option is invented for an explicit-input API. Catalogs use the integrated model’s documented scope rather than another model from the same company. Unsupported language pairs fail before connection; changing a source keeps the target when legal and otherwise chooses a supported fallback.

Shared wire fixtures are consumed by the Rust tests. The encodable registry and provider catalogs are checked separately so adding one service’s language cannot silently broaden another. No paid cloud audio request was made for this audit.

### Recheck — 2026-10-13

DeepLX exposes its 38 documented canonical source choices, including the six
regional/Traditional Chinese choices. Its
[current endpoint documentation](https://deeplx.owo.network/endpoints/free.html#supported-languages)
validates the same source/target registry. Preserve DeepL's separate catalog.

The OpenAI, Gemini, Azure, xAI, DeepL and DeepLX API documentation was rechecked
against the existing request catalogs. Custom compatible models remain
deployment-dependent and Apple remains a native runtime catalog. Azure's
complete list remains the model-identity inference described above. No
real/paid provider requests or audio capture were made for this recheck.
