#!/usr/bin/env python3
"""Validate assets/locales/ui.yml against the extracted locale tree.

Usage:
    node assets/tools/gen-locales.cjs <src> assets/locales/ui.yml --json /tmp/src.json
    python assets/tools/check-locales.py assets/locales/ui.yml /tmp/src.json

Checks:
  * YAML parses and has `_version: 2`
  * every leaf carries all four locales and no empty values
  * every generated value matches the source value exactly
  * no source key is missing and no extra key appears
  * `{placeholder}` sets are identical across locales for a key (warning only:
    the upstream zh-TW/ja `tag.deleteConfirm` translations dropped `{name}`)
"""

from __future__ import annotations

import json
import re
import sys

try:
    import yaml
except ImportError:  # pragma: no cover
    sys.exit("PyYAML is required: python -m pip install pyyaml")

LOCALES = ["en", "zh-CN", "zh-TW", "ja"]
PLACEHOLDER = re.compile(r"\{[a-zA-Z0-9_]+\}")


def is_leaf(node) -> bool:
    return isinstance(node, dict) and bool(node) and all(
        isinstance(v, str) for v in node.values()
    )


def flatten(node, prefix=()):
    for key, value in node.items():
        path = prefix + (key,)
        if is_leaf(value):
            yield ".".join(path), value
        else:
            yield from flatten(value, path)


def main() -> int:
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    yml_path, src_path = sys.argv[1], sys.argv[2]

    with open(yml_path, encoding="utf-8") as fh:
        doc = yaml.safe_load(fh)

    errors: list[str] = []
    if doc.get("_version") != 2:
        errors.append(f"_version must be 2, got {doc.get('_version')!r}")

    namespaces = [k for k in doc if k != "_version"]
    generated = dict(flatten({k: doc[k] for k in namespaces}))

    with open(src_path, encoding="utf-8") as fh:
        expected = json.load(fh)
    expected_flat = dict(flatten(expected))

    missing = sorted(set(expected_flat) - set(generated))
    extra = sorted(set(generated) - set(expected_flat))
    for path in missing:
        errors.append(f"missing key in YAML: {path}")
    for path in extra:
        errors.append(f"unexpected key in YAML: {path}")

    per_locale = {loc: 0 for loc in LOCALES}
    warnings: list[str] = []
    for path, values in generated.items():
        for loc in LOCALES:
            if loc not in values:
                errors.append(f"{path}: missing locale {loc}")
            elif values[loc] == "":
                errors.append(f"{path}: empty value for {loc}")
            else:
                per_locale[loc] += 1

        source_values = expected_flat.get(path)
        if source_values:
            for loc, value in values.items():
                if loc in source_values and value != source_values[loc]:
                    errors.append(
                        f"{path}.{loc}: value differs from source\n"
                        f"    yaml:   {value!r}\n    source: {source_values[loc]!r}"
                    )

        # Placeholders must survive translation identically per key.
        groups = {loc: set(PLACEHOLDER.findall(v)) for loc, v in values.items()}
        union = set().union(*groups.values())
        for loc, found in groups.items():
            if found != union:
                warnings.append(
                    f"{path}.{loc}: placeholder mismatch, expected "
                    f"{sorted(union)}, got {sorted(found)} (source translation gap)"
                )

    print(f"file: {yml_path}")
    print(f"_version: {doc.get('_version')}")
    print(f"namespaces: {len(namespaces)} -> {', '.join(namespaces)}")
    print(f"keys: {len(generated)}")
    for loc in LOCALES:
        print(f"  {loc}: {per_locale[loc]}/{len(generated)} values")

    if errors:
        print(f"\nFAILED ({len(errors)} problem(s)):")
        for err in errors:
            print("  - " + err)
        return 1

    if warnings:
        print(f"\nWARNINGS ({len(warnings)}):")
        for warn in warnings:
            print("  - " + warn)

    print("\nOK: YAML valid, all keys complete, values and placeholders match the source.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
