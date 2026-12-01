#!/usr/bin/env python3
"""Mutate real architecture inputs to prove known forks fail the check."""
import importlib.util
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest import mock


spec = importlib.util.spec_from_file_location("shared_runtime_guard", Path(__file__).with_name("check-shared-runtime.py"))
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)


class SharedRuntimeBoundaryTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        for directory in ("src-tauri/src/clients", "src-tauri/src/core", "shared/mimi-runtime/src"):
            shutil.copytree(guard.ROOT / directory, self.root / directory)
        for filename in ("src-tauri/src/audio/send_pipeline.rs", "src-tauri/src/session_history.rs", "src-tauri/Cargo.toml",
                         "shared/mimi-runtime/Cargo.toml", ".github/workflows/ci.yml",
                         "scripts/shared/check-shared-core.sh"):
            target = self.root / filename
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(guard.ROOT / filename, target)

    def edit(self, filename, transform):
        path = self.root / filename
        original = path.read_text(encoding="utf-8")
        changed = transform(original)
        self.assertNotEqual(changed, original, f"architecture mutation did not edit {filename}")
        path.write_text(changed, encoding="utf-8")

    def add(self, filename, text):
        path = self.root / filename
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def rejected(self, message):
        self.assertTrue(any(message in error for error in guard.check(self.root)), message)

    def test_current_repository_passes(self):
        self.assertEqual(guard.check(), [])

    def test_utf8_inputs_and_mutations_work_with_a_legacy_windows_locale(self):
        original_open = Path.open

        def legacy_locale_open(path, mode="r", buffering=-1, encoding=None,
                               errors=None, newline=None):
            if "b" not in mode and encoding is None:
                encoding = "cp1252"
            return original_open(path, mode, buffering, encoding, errors, newline)

        with mock.patch.object(Path, "open", legacy_locale_open):
            self.edit("src-tauri/src/clients/pipeline/high_quality_client.rs",
                      lambda text: text + "\n// 日本語の字幕・中文\n")
            self.assertEqual(guard.check(self.root), [])
            self.edit("src-tauri/src/clients/pipeline/high_quality_client.rs",
                      lambda text: text + "\nfn local_deadline() -> u64 { 60 }\n")
            self.rejected("desktop facade must only re-export shared code")

    def test_desktop_client_cannot_gain_local_business_logic(self):
        self.edit("src-tauri/src/clients/pipeline/high_quality_client.rs", lambda text: text + "\nfn local_deadline() -> u64 { 60 }\n")
        self.rejected("desktop facade must only re-export shared code")

    def test_desktop_controller_cannot_be_reimplemented(self):
        self.edit("src-tauri/src/core/lifecycle/session.rs", lambda _: "pub struct TranslationSessionController;\n")
        self.rejected("desktop facade must only re-export shared code: core/lifecycle/session.rs")

    def test_session_file_persistence_cannot_be_reimplemented_on_desktop(self):
        self.edit("src-tauri/src/session_history.rs", lambda text: text + "\nfn save_caption() {}\n")
        self.rejected("desktop facade must only re-export shared code: session_history.rs")

    def test_desktop_facade_cannot_redirect_to_another_client(self):
        self.edit("src-tauri/src/clients/recognition/custom_speech_client.rs",
                  lambda text: text.replace("custom_speech_client", "recognition_client"))
        self.rejected("desktop facade must only re-export shared code")

    def test_new_desktop_client_needs_shared_implementation(self):
        self.add("src-tauri/src/clients/new_provider.rs", "pub fn translate() {}\n")
        self.rejected("desktop module has no shared implementation")

    def test_module_list_cannot_hide_an_implementation_or_path_override(self):
        self.edit("src-tauri/src/clients/mod.rs",
                  lambda text: text.replace("pub mod recognition;", '#[path = "../other.rs"]\npub mod recognition;'))
        # Path overrides cannot redirect an otherwise valid facade to local code.
        self.rejected("desktop module list")

    def test_core_module_list_cannot_redirect_the_shared_controller(self):
        self.edit("src-tauri/src/core/mod.rs", lambda text: text.replace("pub mod lifecycle;", '#[path = "local_lifecycle.rs"]\npub mod lifecycle;'))
        self.rejected("desktop core module list")

    def test_nested_client_module_list_cannot_redirect_a_shared_facade(self):
        self.edit("src-tauri/src/clients/recognition/mod.rs",
                  lambda text: text.replace("pub mod custom_speech_client;",
                                            '#[path = "local_speech.rs"]\npub mod custom_speech_client;'))
        self.rejected("desktop module list contains implementation: clients/recognition/mod.rs")

    def test_nested_client_module_list_cannot_hide_an_implementation(self):
        self.edit("src-tauri/src/clients/pipeline/mod.rs",
                  lambda text: text + "\nfn local_deadline() -> u64 { 60 }\n")
        self.rejected("desktop module list contains implementation: clients/pipeline/mod.rs")

    def test_nested_core_module_list_cannot_redirect_the_shared_controller(self):
        self.edit("src-tauri/src/core/lifecycle/mod.rs",
                  lambda text: text.replace("pub mod session;", '#[path = "local_session.rs"]\npub mod session;'))
        self.rejected("desktop core module list cannot redirect shared facades or contain implementation: core/lifecycle/mod.rs")

    def test_nested_core_module_list_cannot_hide_an_implementation(self):
        self.edit("src-tauri/src/core/lifecycle/mod.rs",
                  lambda text: text + "\npub mod local_policy { pub fn should_retry() -> bool { true } }\n")
        self.rejected("desktop core module list cannot redirect shared facades or contain implementation: core/lifecycle/mod.rs")

    def test_native_only_core_module_list_cannot_hide_logic_or_path_overrides(self):
        path = self.root / "src-tauri/src/core/ui/mod.rs"
        original = path.read_text(encoding="utf-8")
        for mutation in ('#[path = "local_layout.rs"]\npub mod overlay_layout;',
                         "pub fn translate() {}"):
            with self.subTest(mutation=mutation):
                path.write_text(original + "\n" + mutation + "\n", encoding="utf-8")
                self.rejected("desktop core module list cannot redirect shared facades or contain implementation: core/ui/mod.rs")
                path.write_text(original, encoding="utf-8")

    def test_shared_changes_are_allowed_without_desktop_copy(self):
        self.edit("shared/mimi-runtime/src/clients/pipeline/high_quality_client.rs", lambda text: text + "\nfn changed_shared_policy() {}\n")
        self.assertEqual(guard.check(self.root), [])

    def test_builds_cannot_switch_to_an_external_runtime_version(self):
        self.edit("src-tauri/Cargo.toml", lambda text: text.replace('path = "../shared/mimi-runtime"', 'version = "0.1"'))
        self.rejected("builds must use repository shared source")

    def test_build_and_ci_gates_cannot_be_removed(self):
        for filename, transform, message in (
            ("scripts/shared/check-shared-core.sh", lambda text: text.replace("scripts/shared/check-shared-runtime-test.py", "unused.py"), "canonical shared check"),
            (".github/workflows/ci.yml", lambda text: text.replace("scripts/shared/check-shared-runtime.py", "unused.py"), "CI must verify"),
        ):
            with self.subTest(filename=filename):
                path = self.root / filename
                original = path.read_text(encoding="utf-8")
                self.edit(filename, transform)
                self.rejected(message)
                path.write_text(original, encoding="utf-8")


if __name__ == "__main__":
    unittest.main()
