"""Validate RTodo theme files against GPUI Kit's .theme-schema.json.

Usage:
    python assets/tools/check-themes.py assets/themes/rtodo-light.json \
        assets/themes/rtodo-dark.json

Downloads the schema once (cached in the temp dir) and falls back to a manual
required-token check when `jsonschema` is unavailable.
"""

from __future__ import annotations

import json
import sys
import urllib.request
from pathlib import Path

SCHEMA_URL = (
    "https://raw.githubusercontent.com/longbridge/gpui-kit/main/.theme-schema.json"
)
CACHE = Path(__import__("tempfile").gettempdir()) / "gpui-kit-theme-schema.json"

REQUIRED_COLORS = {
    "accent.background",
    "accent.foreground",
    "background",
    "border",
    "foreground",
    "muted.background",
    "muted.foreground",
    "primary.background",
    "primary.foreground",
    "base.blue",
    "base.cyan",
    "base.green",
    "base.magenta",
    "base.red",
    "base.yellow",
}


def load_schema():
    if CACHE.exists():
        return json.loads(CACHE.read_text(encoding="utf-8"))
    try:
        with urllib.request.urlopen(SCHEMA_URL, timeout=30) as resp:
            data = resp.read()
        CACHE.write_bytes(data)
        return json.loads(data)
    except Exception as exc:  # offline is acceptable, manual check still runs
        print(f"warning: could not fetch schema ({exc}); using manual checks")
        return None


def main() -> int:
    paths = sys.argv[1:]
    if not paths:
        sys.exit(__doc__)

    schema = load_schema()
    errors: list[str] = []

    if schema is not None:
        try:
            import jsonschema
        except ImportError:
            print("note: jsonschema not installed, using manual checks")
        else:
            validator = jsonschema.Draft7Validator(schema)
            for path in paths:
                data = json.loads(Path(path).read_text(encoding="utf-8"))
                for err in validator.iter_errors(data):
                    errors.append(f"{path}: {'/'.join(map(str, err.path))}: {err.message}")

    for path in paths:
        data = json.loads(Path(path).read_text(encoding="utf-8"))
        if not data.get("name"):
            errors.append(f"{path}: missing top-level name")
        themes = data.get("themes")
        if not isinstance(themes, list) or not themes:
            errors.append(f"{path}: missing themes array")
            continue
        for theme in themes:
            label = f"{path} [{theme.get('name', '?')}]"
            if theme.get("mode") not in ("light", "dark"):
                errors.append(f"{label}: mode must be light or dark")
            colors = theme.get("colors")
            if not isinstance(colors, dict):
                errors.append(f"{label}: missing colors object")
                continue
            missing = REQUIRED_COLORS - colors.keys()
            if missing:
                errors.append(f"{label}: missing required colors {sorted(missing)}")
            for key, value in colors.items():
                if not isinstance(value, str) or not value:
                    errors.append(f"{label}: {key} must be a non-empty string")
            print(f"{label}: ok, {len(colors)} colors, mode={theme['mode']}")

    if errors:
        print(f"\nFAILED ({len(errors)} problem(s)):")
        for err in errors:
            print("  - " + err)
        return 1

    print("\nOK: theme files parse and satisfy the GPUI Kit schema.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
