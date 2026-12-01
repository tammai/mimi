# Service setup guide

[Back to README](../README_EN.md) · [Usage & FAQ](usage.md)

Choose a service, get its credentials, and set it up in Mimi. You only need to enable the service you want to use.

<a id="choose"></a>

## Which setup fits?

| What you want | Choose |
| --- | --- |
| Already have OpenAI or Gemini API access | [OpenAI](#openai-realtime) or [Gemini](#google-gemini). Choose simultaneous translation, or ASR + MT to use a separate text translator |
| Already have an xAI API key | [xAI streaming recognition](#xai-grok), then [Grok text translation](#grok-text-translation) or another text service |
| Process locally on a Mac | [Apple Speech](#apple-speech) recognizes speech; [Apple Translation](#apple-translation) translates text. Requires Apple silicon, macOS 26+, and the language packs |
| Use Azure deployments for recognition and translation together | [Azure OpenAI](#azure-openai) |
| Use DeepL, Grok, or another text translator | Choose ASR + MT with [OpenAI](#openai-realtime), [Gemini](#google-gemini), or [Azure](#azure-openai), or use [xAI streaming recognition](#xai-grok). Then [set up text translation](#text-translation) |
| Use your own recognition endpoint | [Custom recognition](#custom-recognition), with translation configured separately; the service must support the matching realtime speech protocol |

Choose based on the languages you need, your accounts, and your budget. [Text translators](#text-translation) such as DeepL and OpenAI-compatible APIs only process text; they cannot listen to audio by themselves.

Service instructions last checked: **2026-10-06**. These instructions follow the current source. Older versions call Models & Services “Speech & Translation”; experimental features may not be released yet. Console menus, model access, trial allowances, and billing rules can change. Check the linked official documentation and your own account status.

<a id="setup"></a>

## Complete the setup in Mimi

1. Stop subtitles and open **Settings → Models & Services**. Choose a service on first use; otherwise select **Add configuration**.
2. Get the credentials using the instructions below, enter each value in its corresponding field, and save. Do not combine credentials into JSON or paste an entire code example.
3. Select the recognition and translation languages, then run the connection check beside the configuration. When using independent text translation, check recognition and translation separately.
4. Play a short clip containing speech, then turn on **Live Subtitles** to confirm that text appears. A successful connection check confirms only that check; it does not verify every language or long-running sessions.

Cloud recognition receives audio from the selected source, and remote text translation receives the recognized text. Running two audio sources generates separate service usage for each. **Mimi being free does not mean the service APIs are free**: check service activation, available credits, and billing before starting. Connection checks may also generate a small amount of API usage. Do not expose real credentials in issues, logs, or screenshots.

<a id="services"></a>

## Find your service

| Service in Mimi | Setup / management | What you need |
| --- | --- | --- |
| [Google Gemini](#google-gemini) | [Google AI Studio](https://aistudio.google.com/api-keys) | An API key with access to the translation or transcription model for your selected mode |
| [OpenAI Realtime](#openai-realtime) | [OpenAI API Keys](https://platform.openai.com/api-keys) | An API key for your OpenAI project |
| [Azure OpenAI](#azure-openai) | [Azure Portal](https://portal.azure.com/) / [Microsoft Foundry](https://ai.azure.com/) | Resource endpoint, transcription deployment name, and API key; simultaneous translation also needs a translation deployment |
| [xAI Grok](#xai-grok) | [xAI Console](https://console.x.ai/) | An xAI API key for the selected team |
| [Apple Speech](#apple-speech) | Choose and download a language inside Mimi | A supported Mac; no key is needed for recognition |
| [Custom Recognition (OpenAI Realtime Compatible)](#custom-recognition) | Your Realtime-compatible service | Full WebSocket URL, recognition model, and API key |

Only setting up text translation? Go to [Grok](#grok-text-translation), [Apple Translation](#apple-translation), [DeepL](#deepl), [DeepLX](#deeplx), [ChatMock](#chatmock), [OpenAI-compatible API](#openai-compatible), or [Original text only](#original-only). To check which models Mimi calls, see [Current models and request paths](#current-models).

<a id="google-gemini"></a>

## Google Gemini

Links: [Google AI Studio API Keys](https://aistudio.google.com/api-keys) · [Official key guide](https://ai.google.dev/gemini-api/docs/api-key) · [Live translation documentation](https://ai.google.dev/gemini-api/docs/live-api/live-translate)

1. Sign in to Google AI Studio, accept the terms when prompted, and create or select an associated Google Cloud project.
2. Create a key for that project in API Keys and confirm access to the model for the mode you want to use.
3. Add **Google Gemini** in Mimi and choose **Simultaneous translation** or **ASR + MT**. Enter the **API Key** and save. For ASR + MT, [configure text translation](#text-translation) separately.

Simultaneous translation uses `gemini-3.5-live-translate-preview`; ASR + MT uses `gemini-3.5-transcribe-live` for recognition, then the text service you choose. Use a Gemini Developer API key, not a Gemini website login or Vertex AI credentials. Model access, quotas, and network availability depend on your project.

Billing: check usage and the billing tier of the associated project in AI Studio, along with [Gemini API pricing](https://ai.google.dev/gemini-api/docs/pricing). Do not assume that another Gemini model's free allowance applies to Live translation.

<a id="openai-realtime"></a>

## OpenAI Realtime

Links: [OpenAI API Keys](https://platform.openai.com/api-keys) · [Realtime translation guide](https://developers.openai.com/api/docs/guides/realtime-translation)

1. Sign in to the OpenAI developer platform and select the project you want to use.
2. Set up API billing for the project and confirm access to the models for the mode you want to use.
3. Create a project key in API Keys. In Mimi's **OpenAI** configuration, choose **Simultaneous translation** or **ASR + MT**, enter the key, and save. For ASR + MT, [configure text translation](#text-translation) separately.

Simultaneous translation calls `gpt-realtime-translate` and uses `gpt-realtime-whisper` for the original text. ASR + MT uses `gpt-live-transcribe` for recognition, then the text service you choose. Enter an OpenAI API key, not a ChatGPT password or login token. **ChatGPT subscriptions and API billing are separate**; see the [official explanation](https://help.openai.com/en/articles/9039756-managing-billing-for-chatgpt-and-the-api-platform).

Billing: check [API pricing](https://developers.openai.com/api/docs/pricing) and project usage. Creating a key alone does not mean model access or API credits are ready.

<a id="azure-openai"></a>

## Azure OpenAI

Links: [Azure Portal](https://portal.azure.com/) · [Microsoft Foundry](https://ai.azure.com/) · [Official Realtime WebSocket guide](https://learn.microsoft.com/en-us/azure/foundry/openai/how-to/realtime-audio-websockets#translate-audio-in-real-time)

1. Create or select an **Azure OpenAI resource** in an active Azure subscription and a region that supports the required models.
2. Choose the mode you want in Mimi. **Simultaneous translation** needs a `gpt-realtime-translate` deployment and a compatible original-transcription deployment, such as `gpt-realtime-whisper`. **ASR + MT** needs only a realtime transcription deployment; [text translation](#text-translation) is configured separately. Check the [official transcription guidance](https://learn.microsoft.com/en-us/azure/foundry/openai/concepts/gpt-realtime-whisper) and your region's model availability. An ordinary chat deployment cannot replace a realtime model.
3. Copy the actual deployment names you need, plus the resource endpoint and key from **Keys and Endpoint**.
4. Fill in Mimi's **Azure OpenAI** configuration using the table below and save. ASR + MT does not require the Translation Deployment field.

| Mimi field | What to enter |
| --- | --- |
| Azure Resource Endpoint | The resource root URL, such as `https://YOUR-RESOURCE.openai.azure.com` |
| Translation Deployment | For simultaneous translation: the actual deployment name for `gpt-realtime-translate` in this resource |
| Transcription Deployment | The actual deployment name for a compatible realtime transcription model in the same resource |
| API Key | The key for this Azure OpenAI resource |

**A deployment name can differ from the model name.** Copy the name from the deployment list. Azure also requires an existing deployment name for input transcription; see the [Azure-specific Realtime rule](https://learn.microsoft.com/en-us/azure/foundry/openai/realtime-audio-reference). Enter only the resource root URL; do not append `/openai/v1` or an API path. Mimi currently accepts resource domains ending in `*.openai.azure.com`, `*.openai.azure.cn`, or `*.openai.azure.us`. An accepted domain does not mean the corresponding cloud or region offers the required models.

This service connects to **Azure OpenAI**, not an Azure Speech resource. A normal OpenAI API key, Speech key, or Azure subscription ID cannot replace the resource key here. Usage is billed to the Azure subscription; see [Azure OpenAI pricing](https://azure.microsoft.com/en-us/pricing/details/cognitive-services/openai-service/).

<a id="xai-grok"></a>

## xAI Grok

Links: [xAI Console](https://console.x.ai/) · [Official quickstart](https://docs.x.ai/developers/quickstart) · [Streaming STT](https://docs.x.ai/developers/model-capabilities/audio/speech-to-text) · [Grok Voice](https://docs.x.ai/developers/model-capabilities/audio/speech-to-speech)

1. Sign in to xAI Console and select or create a team. Check API access and credits for the xAI models you intend to use, then obtain an API key.
2. Add **xAI Grok** in Mimi. New configurations select **Streaming speech recognition (ASR)** and **xAI Grok** text translation. Enter the recognition key under **Speech recognition** and save it.
3. Under **Text translation**, keep **xAI Grok** or choose another supported text service. For Grok, enter its API key, choose the text model (default `grok-4.3`), and click **Save translation configuration**. Model edits remain drafts until saved, just like other text services.
4. Recognition and translation save their credentials separately. You may enter the same existing xAI key in both fields or use different keys; Mimi does not borrow a missing translation key from recognition. Check each stage separately.
5. Choose **No translation (original only)** or **Skip translation** when you do not need translated text. Recognition continues without text translation requests.

The streaming mode uses `grok-voice-transcribe-2.0` for recognition. Confirmed segments go to the independently selected text service; changing that service or its model does not change recognition. Grok text translation also works with the [other supported recognizers](#text-translation).

Existing Voice configurations retain **Grok Voice**, which uses `grok-voice-latest` and translates after speech pauses. Change the speech mode explicitly to try ASR, then configure text translation. If you tested the earlier unreleased combined ASR/Grok mode, Mimi copies that profile's saved key and model into its independent text settings once; later credential deletions are preserved.

Check allowances and charges in the console and [xAI API pricing](https://docs.x.ai/developers/pricing); a consumer subscription alone does not establish API availability.

<a id="apple-speech"></a>

## Apple Speech (local recognition on Mac)

Apple Speech is available only on a Mac with **Apple silicon, macOS 26 or later, and an available system recognition engine**. Recognition requires no cloud service account or API key.

1. Stop subtitles and add an **Apple Speech** configuration.
2. Choose a language under **Recognition Language**. If it is missing, choose **Download and use** beside its status. Apple provides the packs, so this step may need an internet connection; Mimi selects the language when the download finishes.
3. For an already downloaded language, choose **Set recognition language**, then start subtitles. You do not need to find a language-pack setting in macOS System Settings. Download or save failures keep their error and retry action beside the selected language.
4. Select **No translation (original only)** if you only need the original text. To get translated text, configure one of the text translation services below separately.

Automatic language detection is not supported. The settings list shows this Mac’s supported languages and download status; a language can be applied only when its resources are ready and the translation configuration supports it. Tray and floating controls use that saved source and offer only ready, compatible choices. Apple Speech does not provide text translation itself; it can use the separate Apple Translation service. Using a remote translator still sends text to that service. See [platform parity](development/platform-parity.md) for platform requirements and [language setup](speech-language-setup.md#english) for language parameters.

<a id="custom-recognition"></a>

## Custom speech recognition

This option is for users who already have an OpenAI Realtime-compatible speech service.

1. Add **Custom Recognition (OpenAI Realtime Compatible)**.
2. Obtain the **full WebSocket URL, deployed recognition model ID, and API key** from the service provider. All three fields are required in the current Mimi app; the optional-key rule for text translation does not apply here.
3. Use `wss://` for remote addresses; `ws://` is allowed only for loopback addresses on the same device. Do not include a username, password, query parameters, or fragment in the URL. Mimi adds the connection parameters required for OpenAI transcription.
4. Enable **Skip translation** first, check recognition, and test a short speech sample. Once recognition works, configure independent text translation.

A normal webpage URL, HTTP file-transcription endpoint, or Chat Completions endpoint cannot serve as a realtime speech recognition endpoint. See [speech service and language setup](speech-language-setup.md#english) for examples, protocol requirements, and the meaning of **Service default** for languages. Activation, deployment fees, and local running costs depend on the service you use.

<a id="text-translation"></a>

## Independent text translation

**ASR + MT with OpenAI, Gemini or Azure OpenAI**, **xAI streaming recognition**, **Apple Speech** and **custom recognition** let you choose a separate text translator. Simultaneous translation and Grok Voice use their service's own translation.

Stop subtitles before changing modes. For OpenAI, Gemini and Azure, choose **Translation mode → ASR + MT** in the configuration. For xAI, choose **Streaming speech recognition (ASR)**.

Complete the **Speech recognition** section first, then choose a service under **Text translation**. When you select Grok, DeepL, DeepLX, ChatMock, or an OpenAI-compatible API, save its translation credentials separately. Mimi does not use the recognition key in place of a missing translation key.

<a id="grok-text-translation"></a>

### Grok text translation

1. In a configuration that supports independent text translation, select **xAI Grok** under **Text translation**. This choice works with xAI ASR and with other supported recognizers.
2. Enter an xAI API key and a Chat Completions model ID available to that key; the model field starts with `grok-4.3`. Mimi uses xAI's fixed text endpoint, so no service address is required.
3. Click **Save translation configuration**, then check text translation. The model and key are saved for this text service, independently of recognition. You can use an existing xAI key; a separate key per model is not required.

<a id="apple-translation"></a>

### Apple Translation

No service account, API key or text proxy is needed. This service requires a supported Apple silicon Mac running macOS 26 or later; the system supplies the actual supported languages.

1. Select **Apple Translation** under **Text translation** and save the configuration.
2. Choose an explicit recognition language and translation target. If the pair is not ready, click **Download or enable languages**, confirm in Apple’s interface, and wait for completion.
3. Once Mimi shows **Ready**, run the text translation check or start subtitles. Leaving Apple’s interface before downloading keeps the pair unready and allows retry.

Translation resources are separate from Apple Speech recognition resources; existing resources are reused. Selecting the service, checking connections and starting subtitles never initiate hidden downloads. Text translation stays on the Mac; cloud recognition still sends audio to the selected recognition service.

<a id="deepl"></a>

### DeepL

Links: [DeepL API plans](https://www.deepl.com/en/products/api) · [Account API Keys & Limits](https://app.deepl.com/your-account/keys) · [Official key guide](https://support.deepl.com/hc/en-us/articles/360020695820-API-key-for-DeepL-API)

1. Sign up for a **DeepL API** plan that suits your needs, then create or copy a key from API Keys & Limits in your account.
2. Select **DeepL** under **Text translation** in Mimi, enter the full **DeepL API key**, and save.
3. Run the text translation connection check. Mimi automatically selects the Free endpoint for keys ending in `:fx` and the Pro endpoint for other keys. No service address or model name is needed here.

If you cannot find a key, first confirm that you have an API plan. A subscription to the translation website or app is not an API plan. See [DeepL authentication](https://developers.deepl.com/docs/getting-started/auth) for endpoint rules, and check allowances and fees in your account.

<a id="deeplx"></a>

### DeepLX

Links: [Upstream DLX project (formerly DeepLX)](https://github.com/OwO-Network/DLX) · [Deployment guide](https://deeplx.owo.network/install/) · [API format](https://deeplx.owo.network/endpoints/free.html)

1. Deploy the service by following the upstream instructions, or obtain a service address and access token from your chosen provider.
2. Select **DeepLX** under **Text translation** and enter the service address. If the instance requires a Bearer token, enter it in **Access token (optional)**; otherwise leave it blank.
3. Save and check translation. Mimi appends `/translate` automatically and also accepts addresses that already end in `/translate`.

Local example: `http://127.0.0.1:1188/translate`. Use HTTPS for remote or LAN servers. Enter the token in its dedicated field, not in URL query parameters. DeepLX is an independent third-party service, not the official DeepL API; do not use an official DeepL API key as an instance token. Self-hosting does not mean the translation model runs locally. Costs and availability depend on the deployment and its upstream service.

<a id="chatmock"></a>

### ChatMock

Link: [ChatMock upstream project and installation instructions](https://github.com/RayBytes/ChatMock)

1. Install ChatMock by following its upstream instructions, **sign in to your account within ChatMock**, and start the service.
2. Select **ChatMock** under **Text translation** in Mimi. The default address for a service on the same computer is `http://127.0.0.1:8000/v1`.
3. Enter an actual model ID returned by the service's `/v1/models` endpoint. Leave Mimi's API key field blank if the service does not require Bearer authentication.
4. Save and check translation. For ChatMock on another computer or server, enter its HTTPS address.

Keep account sign-in inside ChatMock. **Do not enter a ChatGPT password or login token in Mimi.** A local address only means the interface is local; the models are still called online through the signed-in account. Account benefits, limits, and service availability depend on that account's actual status. The service must return final text; compatibility options include `--reasoning-compat legacy --reasoning-summary none`.

<a id="openai-compatible"></a>

### OpenAI-compatible API

Enable a text model with your chosen provider and obtain its **service address, model ID, and an API key if required**. Select **OpenAI-compatible API** under **Text translation** in Mimi, enter each value, and save.

**Quick setup** offers these 5 editable presets. A preset fills the service address and any example model; enter an available model ID where the field is blank.

After choosing a preset, **Get API key** opens its official key console and **Setup guide** explains activation and model selection. The nearby help gives the steps for that service. Local servers offer **Install and set up** instead; keyless services show **No API key needed**. Only clicking an action opens a page, and your unsaved fields remain in the editor.

| Service | Model setup |
| --- | --- |
| [OpenAI](https://developers.openai.com/api/docs/models/gpt-6-luna) | An example model is filled in; confirm it is enabled for your key. |
| [Google Gemini](https://ai.google.dev/gemini-api/docs/openai) | Enter a model ID available to your key. |
| [OpenRouter](https://openrouter.ai/docs/quickstart) | Enter the complete model slug, including its provider prefix. |
| [Ollama](https://docs.ollama.com/api/openai-compatibility) | Enter a downloaded model ID and start the local server. |
| [LM Studio](https://lmstudio.ai/docs/developer/openai-compat) | Enter the loaded server model ID and start the local server. |

A preset does not save or connect. Selecting a preset for a different destination clears the entered key and prevents reuse of the old saved key; enter the text service’s key if needed, then save and check translation. Start and load local model servers first. The entries configure compatible APIs; selecting one does not verify account access, availability or translation speed.

The endpoint must support non-streaming Chat Completions and return `choices[0].message.content`. The service address can be an API base path such as `/v1` or the full `/chat/completions` path. Mimi appends only `/chat/completions`; **it does not add `/v1` automatically**. For example, `https://example.com/v1` produces requests to `https://example.com/v1/chat/completions`. Use HTTPS for remote services; HTTP is allowed for loopback addresses. Addresses cannot contain a username, password, query parameters, or fragment.

<a id="original-only"></a>

### Original text only

In configurations that support independent text translation, enable **Skip translation** or choose **No translation (original only)** to stop text translation requests.

**Subtitle display → Original only** changes only what is displayed; it does not disable translation requests. To reduce translation calls, use Skip translation or No translation as described above. Cloud recognition usage continues to accrue.

<a id="troubleshooting"></a>

## Still not working?

| Problem | Check first |
| --- | --- |
| Authentication failure / 401 / 403 | Check that the key belongs to the correct product and is active, and that the project, account, region, and model permissions match |
| A key is saved, but the service reports that it is inactive or has insufficient quota | Confirm that you enabled the specific product described above; check trial expiry, resource-package eligibility, and postpaid activation |
| Model / deployment not found | Check model access for the account and region. Azure requires the actual deployment name; custom services require the actual model ID |
| Recognition produces original text but no translation | Check text translation separately. Confirm that Skip translation is off, No translation is not selected, and the target language is correct |
| Configuration saved, but no subtitles appear | Run the connection check, then play speech and start subtitles. Saving a configuration does not start audio capture |
| One particular language fails | Check the specific model and API's support in [speech and language setup](speech-language-setup.md#english). An available UI option does not mean your account has access |

If the problem continues, report it in [Issues](https://github.com/yuxino/mimi/issues) with your Mimi version, operating system, service name, language pair, and sanitized error details. For audio permissions and installation problems, see the [usage guide](usage.md).

<a id="current-models"></a>

## Current models and request paths

This table describes the desktop app's default and optional request paths. Model IDs help you check access and understand usage. Built-in recognition selects its model automatically; Azure deployment names and independent text models use their corresponding fields. Providers can update models under the same ID, and an ID alone does not guarantee recognition quality or support for a particular language.

| Desktop service | Models or APIs used for recognition / original text and translation | How to select them in Mimi |
| --- | --- | --- |
| Google Gemini — simultaneous translation | `gemini-3.5-live-translate-preview`; original and translated text come from the same Live session | Select Simultaneous translation; built-in model |
| Google Gemini — ASR + MT | Recognition: `gemini-3.5-transcribe-live`; text translation is configured separately | Select ASR + MT, then choose a text translator |
| OpenAI — simultaneous translation | Translation: `gpt-realtime-translate`; original transcription: `gpt-realtime-whisper` | Select Simultaneous translation; built-in models |
| OpenAI — ASR + MT | Recognition: `gpt-live-transcribe`; text translation is configured separately | Select ASR + MT, then choose a text translator |
| Azure OpenAI — simultaneous translation | Translation: your deployment of `gpt-realtime-translate`; original text: your compatible realtime transcription deployment | Enter both actual deployment names |
| Azure OpenAI — ASR + MT | Recognition: your realtime transcription deployment; text translation is configured separately | Enter the resource endpoint, transcription deployment and key, then choose a text translator |
| xAI ASR | Recognition: `grok-voice-transcribe-2.0`; text translation is configured separately | Select ASR, then choose a text service and save each stage’s key |
| xAI Grok Voice | `grok-voice-latest`; recognition and translation share one Voice session | Existing Voice configurations retain this mode |
| Apple Speech | macOS `SpeechTranscriber` with downloaded language packs; text translation is configured separately | Select a local language pack; there is no cloud model ID |
| Custom OpenAI Realtime recognition | Recognition uses the model ID you enter; text translation is configured separately | Enter the endpoint, model, and recognition key yourself |

In ASR + MT modes, recognition receives a continuous audio stream over WebSocket, while remote independent text translation sends recognized text over HTTP. Apple Translation runs locally. Changing text translation does not change the recognition model.

Model and routing references: [New and existing desktop configurations](../src-tauri/src/settings_store/mod.rs) · [Shared service selection](../shared/mimi-runtime/src/clients/translation/translation_client.rs) · [Current translation modes](../shared/mimi-runtime/src/core/services/configuration.rs) · [Shared recognizers](../shared/mimi-runtime/src/clients/recognition/recognition_client.rs) · [Provider protocols](../shared/mimi-runtime/src/core/protocols)

### Models used for independent text translation

| Text translation service | What Mimi selects |
| --- | --- |
| xAI Grok | Default `grok-4.3`; edit and save the model in the text translation service |
| Apple Translation | macOS Translation framework and downloaded system resources; no cloud model ID |
| DeepL | Official text translation API; Mimi does not specify `model_type` or a model ID |
| DeepLX | The `/translate` service at the configured address; Mimi does not select its upstream model |
| ChatMock / OpenAI-compatible API | The model ID you enter; there is no shared built-in default model |
| Skip translation / no translation | No text translation model is called |

Request references: [DeepL](../src-tauri/src/core/protocols/translation/deepl.rs) · [DeepLX](../src-tauri/src/core/protocols/translation/deeplx.rs) · [OpenAI-compatible text translation](../src-tauri/src/core/protocols/translation/openai_compatible.rs)

Once configured, [start subtitles](#setup). For audio permissions, subtitle display, and saved sessions, see the [usage guide](usage.md).

[Back to services](#services) · [Back to home](../README_EN.md)
