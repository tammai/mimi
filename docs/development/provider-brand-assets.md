# Provider brand assets

Retrieved from official sites on 2026-10-02 and 2026-10-03. Assets are bundled locally in
`src/assets/providers`; service settings never fetch icons at runtime.
`ProviderIcon` uses a 32 px image inside a 32 or 36 px container and preserves
each image's aspect ratio and brand colors. Marks identify the selected service;
their ownership remains with the respective providers.

| Provider | Local asset | Official source | Preparation |
| --- | --- | --- | --- |
| OpenAI | `openai-black.svg`, `openai-white.svg` | [Brand guidelines](https://openai.com/brand/), [official logo ZIP](https://cdn.openai.com/brand/OpenAI-Logos-2025.zip) | Unmodified monoblossom SVGs; choose the provided white version in dark settings. |
| Gemini | `gemini.svg` | [Official Gemini site](https://gemini.google.com/), [official SVG](https://www.gstatic.com/lamda/images/gemini_sparkle_aurora_33f86dc0c0257da337c63.svg) | Unmodified SVG, including its embedded raster artwork. |
| Azure | `azure.svg` | [Microsoft shared media index](https://learn.microsoft.com/static/media/index.html), [official SVG](https://learn.microsoft.com/static/media/product/azure/azure.svg) | Unmodified Azure brand symbol; avoids the general Microsoft favicon. |
| xAI | `xai.png` | [Official API console](https://console.x.ai/), [official favicon](https://console.x.ai/favicon.ico) | Lossless ICO to PNG conversion, original 32 px pixels. Uses the API console's xAI mark. |
| DeepL | `deepl-blue.svg`, `deepl-white.svg` | [Official press brand assets](https://www.deepl.com/en/press), [official logo ZIP](https://assets.ctfassets.net/pplyeawnfzc7/2vv9U6WXbhq7TteXDBMIAf/6da6c10c83676960468a3a8b58956757/DeepL_Official_Logo_-20250707T082253Z-1-001.zip) | Extracted the original symbol path from the digital RGB blue and white SVGs; omitted the wordmark, preserved path geometry and original fills. Choose the supplied white version in dark settings. |
| DeepLX adapter | `deeplx.svg` | [Legacy official documentation site](https://deeplx.owo.network/), [published header logo](https://deeplx.owo.network/logo.svg) | Cropped transparent viewBox padding to match the visible size of the DeepL mark; original paths, fills and aspect ratio are preserved. A white backing in dark settings keeps the original black artwork visible without recoloring it. |
| Apple Speech | `apple-black.svg`, `apple-white.svg` | [Apple homepage](https://www.apple.com/) global navigation Apple SVG, retrieved 2026-10-05 | Original navigation symbol path, unchanged geometry. Cropped empty navigation padding in the viewBox; explicit black/white fills reproduce the monochrome navigation mark in light/dark themes. Desktop macOS capability only. |

The DeepLX asset identifies Mimi's existing legacy adapter using the mark
published by its documentation site. It repeats DeepL's symbol; this does not
claim an independently designed mark or affiliation with DeepL. The
[current upstream repository](https://github.com/OwO-Network/DLX) was renamed
to DLX and removed DeepL branding; this asset does not identify that newer brand.

ChatMock and OpenAI-compatible text translation use the neutral Lucide `Languages` glyph.
Compatibility identifies an API format, not OpenAI ownership or affiliation.

The compatible route's Quick setup picker identifies concrete text services with
their own marks in both the selected value and every dropdown row. Custom keeps
the neutral language glyph. `TextTranslationPresetIcon` reuses existing company
marks where appropriate and bundles first-party artwork documented in
[provider notices](../../src/assets/providers/NOTICE.md). Supplied
OpenRouter and LM Studio variants keep their original colors and proportions.
Static blue/color marks are not inverted. Black Ollama artwork
uses a white surface in dark settings to preserve their original appearance.
These are UI assets only: preset selection, credential ownership, model IDs and
network behavior are unchanged.

Recognition and text translation call sites resolve their service separately.

Theme selection uses inherited `--provider-light-display`,
`--provider-dark-display`, and `--provider-backing-background` properties.
Portalled service menus copy these properties from their trigger so their
artwork keeps the settings window's selected theme outside its DOM ancestor.

## Selecting and reviewing a mark

Prefer the product's official brand download, then artwork actually published
by its official site or repository. A third-party icon name or resemblance does
not prove that a file is the current official product mark. Record the exact
first-party source and any conversion; distinguish a publisher mark from a
product mark. Do not substitute a related app/model just because it shares a
company. If no suitable product glyph is verified, use the official publisher
mark and document that choice. Do not invent a logo and call it official.

Inspect the actual bundled result at its small display size in light and dark
settings, both selected and in the dropdown. Normalize only empty padding when
necessary; keep the paths, proportions and source colors. Use supplied dark
artwork or a neutral backing for contrast instead of inverting color assets.
