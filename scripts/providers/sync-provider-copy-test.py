#!/usr/bin/env python3
"""Guard shared copy ownership, locale coverage and check-only drift detection."""
import contextlib
import importlib.util
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPT = Path(__file__).with_name("sync-provider-copy.py")
SPEC = importlib.util.spec_from_file_location("provider_copy", SCRIPT)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
ROOT = SCRIPT.parents[2]


class SharedProviderCopyTest(unittest.TestCase):
    def test_checked_in_outputs_are_current(self):
        for path, expected in MODULE.generated_files().items():
            self.assertEqual(expected, path.read_text(encoding="utf-8"), str(path.relative_to(ROOT)))

    def test_every_locale_receives_desktop_copy_and_preset_help(self):
        source = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))
        outputs = MODULE.generated_files()
        desktop = {
            path.stem: json.loads(content.split("export const PROVIDER_COPY = ", 1)[1]
                                 .split(" as const;\n", 1)[0])
            for path, content in outputs.items() if path.parent == MODULE.TS_OUTPUT.with_suffix("")
        }
        self.assertNotIn("PROVIDER_COPY", outputs[MODULE.TS_OUTPUT])
        self.assertEqual(set(source["locales"]), set(desktop))
        for locale in source["locales"]:
            with self.subTest(locale=locale):
                self.assertEqual(set(source["entries"]), set(desktop[locale]))
                for preset in source["compatiblePresets"]:
                    self.assertIn(preset["setupHelpKey"], desktop[locale])

    def fixture(self, root):
        source = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))
        files = [MODULE.SOURCE, ROOT / "src/lib/i18n.ts"]
        files += [ROOT / f"src/lib/locales/{locale}.ts" for locale in source["locales"]]
        for original in files:
            target = root / original.relative_to(ROOT)
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(original.read_text(encoding="utf-8"), encoding="utf-8")
        return patch.multiple(MODULE, ROOT=root, SOURCE=root / "shared/provider-copy.json",
                              TS_OUTPUT=root / "src/lib/generated/providerCopy.ts")

    def test_generation_and_check_work_with_legacy_windows_locale(self):
        original_open = Path.open

        def legacy_open(path, mode="r", buffering=-1, encoding=None, errors=None, newline=None):
            if "b" not in mode and encoding is None:
                encoding = "cp1252"
            return original_open(path, mode, buffering, encoding, errors, newline)

        with patch.object(Path, "open", legacy_open), tempfile.TemporaryDirectory() as directory:
            with self.fixture(Path(directory)), contextlib.redirect_stdout(io.StringIO()):
                with patch("sys.argv", [str(SCRIPT)]):
                    self.assertEqual(0, MODULE.main())
                for path, expected in MODULE.generated_files().items():
                    self.assertEqual(expected, path.read_bytes().decode("utf-8").replace("\r\n", "\n"))
                with patch("sys.argv", [str(SCRIPT), "--check"]):
                    self.assertEqual(0, MODULE.main())

    def test_missing_translation_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.fixture(Path(directory)):
                data = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))
                del data["entries"]["providerOpenAIDescription"]["translations"]["ja"]
                MODULE.SOURCE.write_text(json.dumps(data), encoding="utf-8")
                with self.assertRaisesRegex(ValueError, "Missing or extra translations"):
                    MODULE.generated_files()

    def test_unknown_entry_fields_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.fixture(Path(directory)):
                data = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))
                data["entries"]["providerOpenAIDescription"]["androidResource"] = "guide_detail_openai"
                MODULE.SOURCE.write_text(json.dumps(data), encoding="utf-8")
                with self.assertRaisesRegex(ValueError, "Unknown copy fields"):
                    MODULE.generated_files()

    def test_locale_bindings_cannot_be_replaced_with_literals(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.fixture(Path(directory)):
                owner = MODULE.ROOT / "src/lib/locales/en.ts"
                original = owner.read_text(encoding="utf-8")
                owner.write_text(original.replace('PROVIDER_COPY.providerOpenAIDescription', '"Old text"'), encoding="utf-8")
                with self.assertRaisesRegex(ValueError, "Missing desktop binding"):
                    MODULE.generated_files()
                owner.write_text(original.replace('generated/providerCopy/en"', 'generated/providerCopy/ja"'), encoding="utf-8")
                with self.assertRaisesRegex(ValueError, "Missing desktop locale import"):
                    MODULE.generated_files()

    def test_check_detects_drift_without_overwriting_it(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.fixture(Path(directory)), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                with patch("sys.argv", [str(SCRIPT)]):
                    self.assertEqual(0, MODULE.main())
                with patch("sys.argv", [str(SCRIPT), "--check"]):
                    self.assertEqual(0, MODULE.main())
                    for output in (MODULE.TS_OUTPUT, MODULE.TS_OUTPUT.with_suffix("") / "en.ts"):
                        with self.subTest(output=output.name):
                            original = output.read_text(encoding="utf-8")
                            output.write_text("// stale\n", encoding="utf-8")
                            self.assertEqual(1, MODULE.main())
                            self.assertEqual("// stale\n", output.read_text(encoding="utf-8"))
                            output.write_text(original, encoding="utf-8")

    def test_compatible_presets_share_order_and_values(self):
        presets = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))["compatiblePresets"]
        outputs = MODULE.generated_files()
        ts = outputs[MODULE.TS_OUTPUT].split("export const OPENAI_COMPATIBLE_PRESETS = ", 1)[1]
        self.assertEqual(presets, json.loads(ts.split(" as const;\n", 1)[0]))

    def test_service_setups_share_order_and_values(self):
        setups = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))["serviceSetups"]
        outputs = MODULE.generated_files()
        ts = outputs[MODULE.TS_OUTPUT].split("export const SERVICE_SETUPS = ", 1)[1]
        self.assertEqual(setups, json.loads(ts.removesuffix(" as const;\n")))

    def test_service_setups_reject_unknown_fields_duplicates_and_unsafe_urls(self):
        data = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))
        setup = data["serviceSetups"][0]
        cases = [[], [setup, setup], [{**setup, "unexpected": "field"}],
                 [{**setup, "id": "not-an-id"}], [{**setup, "label": ""}]]
        for field in ("apiKeyUrl", "guideUrl"):
            for url in ("", "http://example.com", "https://localhost", "https://127.0.0.1",
                        "https://key@example.com", "https://example.com:8443", "javascript:alert(1)"):
                cases.append([{**setup, field: url}])
        for setups in cases:
            with self.subTest(setups=setups), self.assertRaisesRegex(ValueError, "[Ss]ervice setup"):
                MODULE.service_setups({**data, "serviceSetups": setups})

    def test_invalid_compatible_presets_are_rejected(self):
        data = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))
        preset = {**data["compatiblePresets"][0], "id": "synthetic", "label": "Synthetic", "endpoint": "https://example.com/v1", "model": ""}
        cases = [
            [preset, preset],
            [{**preset, "id": "not-an-id"}],
            [{**preset, "label": ""}],
            [{**preset, "model": "bad\nmodel"}],
            [{**preset, "model": "bad\u0085model"}],
            [{**preset, "model": " model "}],
            [{**preset, "model": "x" * 257}],
            [{**preset, "endpoint": "http://example.com/v1"}],
            [{**preset, "endpoint": "https://key@example.com/v1"}],
            [{**preset, "endpoint": "https://example.com/v1?key=synthetic"}],
            [{**preset, "endpoint": "https://example.com/v1#fragment"}],
            [{**preset, "endpoint": "https://example.com:invalid/v1"}],
            [{**preset, "unexpected": "field"}],
        ]
        for presets in cases:
            with self.subTest(presets=presets), self.assertRaisesRegex(ValueError, "compatible preset"):
                MODULE.compatible_presets({**data, "compatiblePresets": presets})
        self.assertEqual([preset], MODULE.compatible_presets({**data, "compatiblePresets": [preset]}))
        for endpoint in ("http://127.0.0.1:11434/v1", "http://[::1]:1234/v1"):
            local = {**preset, "endpoint": endpoint}
            self.assertEqual([local], MODULE.compatible_presets({**data, "compatiblePresets": [local]}))

    def test_setup_links_and_help_must_match_the_preset_kind(self):
        data = json.loads(MODULE.SOURCE.read_text(encoding="utf-8"))
        preset = data["compatiblePresets"][0]
        cases = [
            {**preset, "setupKind": "unknown"},
            {**preset, "apiKeyUrl": ""},
            {**preset, "setupKind": "keyless"},
            {**preset, "setupHelpKey": "missingHelp"},
            {**preset, "guideUrl": ""},
        ]
        for field in ("apiKeyUrl", "guideUrl"):
            for url in ("http://example.com", "https://localhost", "https://127.0.0.1", "https://127.1",
                        "https://0x7f.1", "https://[::1]", "https://10.0.0.1", "https://example.local",
                        "https://key@example.com", "https://example.com:invalid", "https://example.com:8443",
                        "https://example.com/line\nbreak", "javascript:alert(1)"):
                cases.append({**preset, field: url})
        for invalid in cases:
            with self.subTest(preset=invalid), self.assertRaisesRegex(ValueError, "compatible preset"):
                MODULE.compatible_presets({**data, "compatiblePresets": [invalid]})
        # Official consoles may route API-key screens with a query or fragment.
        linked = {**preset, "guideUrl": "https://example.com/guide?lang=zh#models"}
        self.assertEqual([linked], MODULE.compatible_presets({**data, "compatiblePresets": [linked]}))
        for kind in ("local", "keyless"):
            valid = {**preset, "setupKind": kind, "apiKeyUrl": ""}
            self.assertEqual([valid], MODULE.compatible_presets({**data, "compatiblePresets": [valid]}))


if __name__ == "__main__":
    unittest.main()
