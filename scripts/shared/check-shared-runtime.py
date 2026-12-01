#!/usr/bin/env python3
"""Fail on known ways of growing a second desktop provider/translation runtime.

The desktop `core/` and `clients/` modules must stay re-exports of
`shared/mimi-runtime`. This is an architecture check, not a compiler. Native
capture, trust/proxy adaptation, lifecycle and rendering remain in src-tauri.
"""
import argparse
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[2]
# Comments are hidden so they cannot satisfy or trip a structural check.
LEXEMES = re.compile(
    r'"""[\s\S]*?"""|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\''
    r'|//[^\n]*|/\*[\s\S]*?\*/'
)


def code(text):
    def replace(match):
        token = match.group()
        if token.startswith(("//", "/*")):
            return "\n" * token.count("\n") + " "
        return token
    return LEXEMES.sub(replace, text)


def check(root=ROOT):
    root = Path(root)
    errors = []

    def read(relative):
        path = root / relative
        if not path.is_file():
            errors.append(f"missing architecture input: {relative}")
            return ""
        return path.read_text(encoding="utf-8")

    def require(condition, message):
        if not condition:
            errors.append(message)

    # A desktop facade cannot grow a local function or point to another module.
    runtime = root / "shared/mimi-runtime/src"
    desktop = root / "src-tauri/src"
    candidates = set()
    read("src-tauri/src/core/mod.rs")
    for directory in ("clients", "core"):
        for path in (desktop / directory).rglob("*.rs"):
            relative = path.relative_to(desktop)
            shared = runtime / relative
            shared_only = directory == "clients" or relative.parts[:2] == ("core", "protocols")
            if path.name == "mod.rs":
                body = code(path.read_text(encoding="utf-8"))
                declarations = re.findall(r"(?:pub\s+)?mod\s+(\w+)\s*;", body)
                rest = re.sub(r"#\[(?:cfg|allow)\([^\]]*\)\]|(?:pub\s+)?mod\s+\w+\s*;", "", body)
                message = ("desktop core module list cannot redirect shared facades or contain implementation"
                           if directory == "core" else "desktop module list contains implementation")
                require(not rest.strip(), f"{message}: {relative.as_posix()}")
                if shared_only:
                    for name in declarations:
                        require((shared.parent / f"{name}.rs").is_file()
                                or (shared.parent / name / "mod.rs").is_file(),
                                f"desktop module has no shared implementation: {relative.as_posix()}::{name}")
            elif shared_only:
                require(shared.is_file(), f"desktop module has no shared implementation: {relative.as_posix()}")
                candidates.add(relative)
            elif shared.is_file():
                # Other core files may be native adapters; matching portable
                # files must remain shared facades.
                candidates.add(relative)
    candidates.add(Path("audio/send_pipeline.rs"))
    candidates.add(Path("session_history.rs"))
    require(bool(candidates - {Path("audio/send_pipeline.rs")}), "desktop shared facades are missing")
    for relative in sorted(candidates):
        body = code(read(f"src-tauri/src/{relative.as_posix()}"))
        body = re.sub(r"#\[allow\(unused_imports\)\]", "", body)
        module = "::".join(relative.with_suffix("").parts)
        expected = f"pub use mimi_runtime::{module}::*;"
        require(re.sub(r"\s+", "", body) == re.sub(r"\s+", "", expected),
                f"desktop facade must only re-export shared code: {relative.as_posix()}")

    for manifest, dependencies in {
        "src-tauri/Cargo.toml": {"mimi-core": "../shared/mimi-core", "mimi-runtime": "../shared/mimi-runtime"},
        "shared/mimi-runtime/Cargo.toml": {"mimi-core": "../mimi-core"},
    }.items():
        text = read(manifest)
        section = re.search(r"(?ms)^\[dependencies\]\s*\n(.*?)(?=^\[|\Z)", text)
        for name, source in dependencies.items():
            entry = re.search(rf"(?m)^{re.escape(name)}\s*=\s*\{{([^}}]*)\}}", section[1] if section else "")
            require(bool(entry and re.search(rf'\bpath\s*=\s*"{re.escape(source)}"', entry[1])),
                    f"builds must use repository shared source: {manifest}: {name}")

    shared_check = read("scripts/shared/check-shared-core.sh")
    require(all(re.search(rf'(?m)^"\$python_command" -B scripts/shared/{filename}\s*$', shared_check)
                for filename in ("check-shared-runtime.py", "check-shared-runtime-test.py")),
            "canonical shared check must run architecture verification and its rejection tests")
    ci = read(".github/workflows/ci.yml")
    require(all(re.search(rf'(?m)^\s+python3 -B scripts/shared/{filename}\s*$', ci)
                for filename in ("check-shared-runtime.py", "check-shared-runtime-test.py")),
            "CI must verify shared runtime architecture even for frontend-only changes")
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    errors = check(args.root)
    if errors:
        for error in errors:
            print(f"shared runtime boundary: {error}", file=sys.stderr)
        return 1
    print("Shared runtime architecture verified (desktop facades, shared sources and check gates).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
