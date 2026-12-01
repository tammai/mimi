# Desktop platform maintenance

The supported live-session providers use one Rust implementation in
`shared/mimi-runtime`: provider selection, protocol clients, independent text
translation, speculative preview, prioritized final requests, bounded PCM/event
queues, reconnect policy, health timing and the session controller. The desktop
`core/` and `clients/` modules are re-export facades.

`shared/mimi-core` remains the pure subtitle/reduction contract. The overlay
consumes its current complete pair and replaceable realtime projection.
`shared/translation-contracts.json` and `shared/realtime-display-contracts.json`
provide common synthetic wire and display cases. Native capture, credentials,
trust/proxy, lifecycle and UI stay in `src-tauri` adapters and need their own
macOS, Windows and Linux evidence.

Run `python3 -B scripts/shared/check-shared-runtime.py` to check repository path
dependencies and the desktop re-export facades. Canonical/shared checks and CI
run the guard and its mutation regressions. It prevents the covered structural
forks; it does not prove native capture or rendering on each OS.

## xAI recognition and text translation

Desktop exposes xAI streaming ASR through its existing independent
text-service editor. New xAI profiles select ASR and Grok text translation;
profiles saved without a mode retain Grok Voice. ASR can use other supported text
services, and Grok is available to other supported independent recognizers.
Each stage stores its own key and has a separate proxy snapshot and check.
The same existing xAI key may be entered in both fields. Old STT profiles receive
one verified same-profile migration; later deletion never borrows the speech key.
Original-only captions skip text credentials and requests. Grok Voice retains its
integrated route and hides, without deleting, the independent selection.

## OpenAI, Gemini and Azure speech modes

Desktop offers simultaneous translation and ASR + MT for OpenAI, Gemini
and Azure OpenAI. New profiles and profiles without `speechTranslationMode`
default to simultaneous translation. Mode changes require a stopped session.
Switching hides, without deleting, the saved independent text destination, its
credentials and proxy. Simultaneous sessions never use that hidden destination.

ASR + MT uses the existing shared recognition/MT pipeline and independent text
editor. OpenAI uses dedicated realtime transcription; Azure uses the configured
transcription deployment and resource API key; Gemini uses dedicated Live
transcription. Azure ASR does not require a translation deployment. Switching
back preserves editable saved fields while refusing to start simultaneous
translation until that deployment is supplied. Recognition and text checks
resolve only their own credentials; original-only captions require no MT setup.

Recognition hints and exact wire spellings come from
`shared/provider-language-catalogs.json`. Gemini uses its published BCP-47
catalog. The OpenAI/Azure explicit hint picker currently exposes the examples
documented by the realtime transcription guide, not a claimed full model
language catalog; automatic detection remains available. Selected text services
further restrict language choices according to their own capability contract.

## Native audio target differences

| Platform | Selected system-audio target | Identity |
| --- | --- | --- |
| macOS | Application | Existing native application selection |
| Windows | Application on supported process-loopback versions | Live PID and creation time |
| Linux | One playback stream through PulseAudio / PipeWire-Pulse | Opaque connection/stream-lifetime token |

Linux never groups streams by application or reroutes playback. Deleted streams,
server disconnects and app restarts require explicit reselection. A live stream
moving outputs uses desktop capture recovery. Desktop system/microphone lanes,
pause, target switching, confirmed subtitles and recording consent retain their
common implementation. Discovery and capture remain native adapters, separate
from shared provider/translation rules.

All three desktop application/stream pickers use optional bounded embedded PNG
icons. Linux resolves stream properties and installed desktop entries through
GTK's local icon theme; missing artwork keeps a selectable neutral fallback.

## Shared behavior

- DeepL, DeepLX, ChatMock and OpenAI-compatible services are text translators, separate from speech
  recognition. They receive confirmed recognized text and their own credentials.
- DeepL uses a required API key and the official Free/Pro origin. DeepLX uses its own JSON
  protocol and an optional Bearer token. OpenAI-compatible services allow a blank key when
  authentication is not required; never substitute a speech key or reuse a key after a
  destination change.
- ChatMock and OpenAI compatible are independent saved choices using one transport. Only
  a new ChatMock draft defaults to `http://127.0.0.1:8000/v1`; the model remains required.
  Existing combined-entry settings remain OpenAI compatible, and credentials never move
  between choices. Localhost means the device running Mimi, while translation models are
  still called online through the signed-in ChatMock account.
- OpenAI-compatible/ChatMock text translation accepts the represented source and target language codes, including Traditional Chinese. These are configurable request values, not a discovery result or guarantee of model support. Existing Chinese/English/Japanese prompts are unchanged; shared fixtures cover the additional mappings. DeepL/DeepLX retain their separate implemented catalogs.
- Provider language catalogs are model-specific and checked against `shared/provider-language-catalogs.json` and shared wire fixtures. Settings, tray and floating controls resolve the same saved source/target pair. DeepL and DeepLX keep separate source/target catalogs.
- Endpoint prefixes are preserved. An OpenAI-compatible base receives `/chat/completions`;
  use an explicit `/v1` base for ChatMock. Complete endpoints remain unchanged. HTTPS is
  the default; the explicit local transport boundary remains enforced.
- Only complete translation text is displayed. Leading ChatMock reasoning blocks are
  removed; unfinished responses and malformed/empty data fail without echoing their text.
- Shared subtitle fields preserve complete text within the same 65,536-byte UTF-8 limit; punctuation
  and long sentences do not cause suffix-only display or cropped confirmed history.
  One complete current pair is retained independently of optional history. Raw drafts
  cannot clear that retained pair; shared `realtimePreview` can display newer realtime
  lanes while it remains available. Previous final lanes and different sentence owners
  cannot accompany a new draft. Older confirmed identities cannot overwrite newer complete owners.
  Stop keeps bounded confirmed content readable until a new session begins.
- Final work keeps its own immutable source identity, one active request, at most three
  waiting requests and a 45-second total budget including waiting and retries. Retry
  classification, attempt bounds and backoff come from shared Rust policy. Explicit stop
  uses bounded provider/final grace windows; aborts cancel immediately. Late retired-
  generation results cannot enter a new session. Previews never confirm history.
  The shared high-quality client deduplicates finish against a known source
  revision, or the same local confirmation when the ASR has no ID. Equal text
  from separate confirmations stays independent.
- OpenAI/Azure append-only streams share timing/punctuation alignment and safe
  tail flush. A jointly covered interval stays whole: independently trimming
  each lane at its last punctuation can put adjacent sentences in the wrong
  pair. `transcript-continuity-contracts.json` checks this through direct Rust tests. Their shared runtime detects sustained translation without
  source progress (20 seconds, at least eight updates and 64 characters, with
  no translation gap over five seconds); silence alone does not trigger it.
  This retires the stale source preview, bounds the unpaired translation to
  320 characters, and keeps the connection and translated output running. A new
  original starts a fresh block without inheriting that orphan translation.
  Missing optional source transcription is not a transport failure; Gemini's
  separate block protocol does not use this rule.
  Gemini transcription options belong to setup, and language-only text updates
  are empty deltas. Its ID-less continuous transcript uses the shared complete-
  block checkpoint after 2 seconds without changing text, including unpunctuated
  paired text and unequal sentence counts. Fragments append verbatim; strict
  cumulative extensions replace the current lane, with drafts published first.
  This heuristic can delay confirmation during continuous speech;
  drafts stay bounded at 5,120 characters. The client retains explicit turn
  boundaries with a shared 500 ms late-tail grace; interruptions discard buffers.
  Gemini Stop allows 4.5 seconds inside the six-second provider budget so its
  two-second paired quiet checkpoint can finish without `turnComplete`. A
  deadline or one-sided tail is never promoted into a final pair.
- Configuration changes are drafts until the explicit save action. Field labels and
  errors stay legible; protocol explanations use help controls. Provider artwork comes
  from the existing desktop asset source.

## Verification and change review

- Run `./scripts/check.sh`, including the shared core and fixture tests.
- CI runs the Rust suite on macOS, Windows and Linux. CI never substitutes for an
  actual provider/account/device session.
- Review queue bounds, lock ordering, cancellation, stale generations and final
  deadlines when changing scheduling. Repair provider rules in shared Rust.

## Interface languages

The desktop interface supports Vietnamese, English, Japanese, German, Korean,
French, Thai and Russian, with regional system-language detection and in-place
window updates. Recognition/translation language support is independent of the
interface language and still follows each provider's capabilities.
