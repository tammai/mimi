# Shared service copy

Service capability descriptions, setup prerequisites and OpenAI-compatible
presets for the desktop UI are maintained in
[`shared/provider-copy.json`](../../shared/provider-copy.json). Every desktop UI
language (vi, en, ja, de, ko, fr, th, ru) must be updated together.

After editing, run:

```sh
python3 -B scripts/providers/sync-provider-copy.py
python3 -B scripts/providers/sync-provider-copy.py --check
```

Per-language copy is generated to `src/lib/generated/providerCopy/<locale>.ts`;
`src/lib/generated/providerCopy.ts` holds only the shared presets and service
setup metadata. Do not edit generated files directly, and do not copy the same
sentence back into a locale file.

Each locale module imports only its own service copy; the UI reads the current
language through `I18N.provider`, so metadata consumers must not import every
language. The check rejects missing translations, unknown entry fields, wrong
locale imports, lost `desktopSetting` bindings and stale generated output.

`compatiblePresets` holds the name, address and example model of OpenAI-compatible
text services. The model may be empty, for the user to fill in a model they
have enabled or downloaded. A preset only changes the editor draft; it does not
create a protocol, save or connect. The generator also validates preset fields
and address restrictions. Service capability is still decided by the shared Rust
runtime.

Each preset also maintains `apiKeyUrl`, `guideUrl`, `setupKind` and
`setupHelpKey`. The help explains where to create a key, how to fill in the
model and any region or product restrictions. Cloud services offer Get API key
and a setup guide, local servers offer install instructions, and keyless
services state that no key is needed. Settings opens only the fixed official
HTTPS page from this catalog, and only after a click; it never opens the
editable API address, and choosing a preset never navigates, saves or checks a
connection. Fixed query parameters and fragments of official consoles may stay;
they are not translation API addresses.

`serviceSetups` holds the credential entry points of built-in speech services
and the independent DeepL/xAI text services, generated as `SERVICE_SETUPS`. When
adding a service, check the speech configuration, independent text
configuration and compatible presets together. Azure starts at its resource
console. Custom endpoints whose key issuer is unknown get no guessed official
entry; local and keyless services keep their own setup help.

When maintaining presets, cross-check the shared protocol contracts and the
services' setup documentation for omissions; the number of presets is not the
supported range. Multi-line copy uses `\n` escapes in JSON strings; do not write
`\\n`, which displays literally. Desktop-only interaction copy such as recording
permissions, system settings paths, navigation and save feedback stays in the
locale files.

The README and service setup guide own entry points, ordering and links, and do
not duplicate the UI help text. When a service capability changes, confirm the
shared runtime and desktop entry first, then update this catalog; successful
generation does not mean the real service or native UI has been accepted.
