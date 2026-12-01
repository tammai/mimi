# Localized README images

The public README uses a matching image for each language: UI labels and translated subtitles follow the reader’s language. English shows Japanese speech translated into English; other locales show English speech translated into that locale. Do not reuse a localized image in another language’s posts.

## Regenerate

```sh
npm run readme:images
npm run readme:images -- --locale en
npm run readme:images -- --check
```

Requires the repository’s supported Node version, installed npm dependencies, and Chrome or Chromium. Set `MIMI_DOCS_BROWSER` to the executable if it is not in a standard location. Generation bundles only the documentation fixture, uses an isolated headless browser over a pipe, and removes its temporary files and browser profile on exit. It starts no server, reads no `.env`, and downloads no browser or dependencies. Font rendering depends on the host; macOS has the fonts used for the committed images. On Linux, install fonts covering CJK, Thai and Cyrillic before rendering.

The command writes `readme-preview-<locale>.webp`, updates only the marked image blocks in the registered READMEs, and records image hashes, UI source revision and whether the UI had local changes in `readme-images.json`. `--check` checks locale coverage, image hashes and Markdown references; it does not prove images still match later UI edits. Rerender after changing the overlay.

## Add a language

1. Ensure Mimi’s UI already supports the language in `src/lib/i18n.ts`.
2. Add an entry to [locales.json](../../scripts/frontend/readme-images/locales.json): UI/source/target language codes, three original fictional lines and their translations, localized alt text, and the README paths. Use a different source language from the translation language.
3. Add the localized README with one `<!-- mimi-preview:start -->` / `<!-- mimi-preview:end -->` block where its image belongs. Update the README language navigation as appropriate.
4. Run `npm run readme:images`, inspect the output for glyphs, wrapping and readable subtitles, then run `npm run readme:images -- --check` and `git diff --check`.

The check rejects missing artwork configurations for new UI languages or new localized READMEs. Generation verifies the actual UI language codes, all three subtitle pairs and vertical clipping before saving an image. Long translations may require adjusting the shared fixture dimensions or font size; do not alter product components to fit promotional material.

## Sources and boundaries

- `readme-background.png` is the cat-figurine imagegen illustration from 2026-12-01 (1672 × 941). It is reused unchanged.
- [stage.html](../../scripts/frontend/readme-images/stage.html) composes that background with a 760 × 300 logical-pixel overlay at 1.28 scale, in a 1920 × 1080 frame.
- [overlay.html](../../scripts/frontend/readme-images/overlay.html) imports Mimi’s actual `OverlayWindow`, embedded controls, styles and localization. Native calls are stubbed and allowlisted; external requests are blocked. No product component or internal style is modified.
- Captions are fictional dialogue, not a live recognition run. The image does not measure native capture, provider connectivity or latency. No personal audio, transcripts, API credentials or recording session is used. History and audio saving remain off; latency is unavailable rather than invented.
- The retired video, poster and obsolete tour documentation have been removed. Do not re-add the old demo links or their explanatory paragraph to READMEs. A future video should be recorded anew from the current app, with matching UI/caption language and documented recording boundaries.

## Illustration prompt

Use case: stylized-concept.
Asset type: one high-resolution 16:9 landscape background illustration for Mimi, a live audio translation and subtitle app. Generate a polished cat-figurine scene. No interface or text: the genuine subtitle window will be placed over the quiet LEFT side afterward.
Scene: a warm, sunlit butter-yellow studio gradient with a long soft coral shadow cast diagonally down and left. Keep the setting clean and tactile, with no props or detail competing with the interface.
Subject: Mimi, a rounded black-and-white cartoon cat figurine. It has a glossy black cap marking, an off-white face and body, tall pink inner ears, a heart-shaped coral-pink nose and large gentle dark eyes. The cat sits calmly, facing the viewer with a welcoming expression. No second character.
Composition: full-bleed 16:9 landscape. Place the cat in the far RIGHT 35%, with the head near 76% width and 33% height. Do not crop the ears or body. The LEFT 57% must remain quiet and object-free for the real subtitle popup at x=3% to 55%, y=38% to 76%. Keep the scene airy with natural breathing room.
Style: premium softly lit 3D figurine render, minimal, cheerful and tactile.
Text: none. No logos, text, subtitles, fake UI, screen, decorative arrow, watermark or border. Highest available image quality, landscape 16:9.
