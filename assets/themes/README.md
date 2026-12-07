# Themes

`rtodo-light.json` and `rtodo-dark.json` are GPUI Kit theme sets. Each file
contains one entry in the top-level `themes` array; load both into the global
theme before `gpui_kit::init(cx)` and switch by name (`RTodo Light`,
`RTodo Dark`).

## Schema

The schema is
[`.theme-schema.json`](https://github.com/longbridge/gpui-kit/blob/main/.theme-schema.json)
in the GPUI Kit repository. Top level:

```json
{
  "$schema": "https://github.com/longbridge/gpui-kit/raw/refs/heads/main/.theme-schema.json",
  "name": "RTodo",
  "themes": [
    {
      "name": "RTodo Light",
      "mode": "light",
      "font.size": 14,
      "radius": 4,
      "radius.lg": 8,
      "colors": { "...": "#RRGGBB" }
    }
  ]
}
```

- `name` and `themes` are required at the top level.
- Each theme requires `name`, `mode` (`light` | `dark`), and `colors`.
- Optional theme keys used here: `font.size` (base rem; GPUI Kit defaults to
  16), `radius` (default 6), `radius.lg` (default 8), `window.radius`, `shadow`,
  `font.family`, `mono_font.size`, `mono_font.family`.
- The schema requires these colors in every theme:
  `accent.background`, `accent.foreground`, `background`, `border`,
  `foreground`, `muted.background`, `muted.foreground`, `primary.background`,
  `primary.foreground`, `base.blue`, `base.cyan`, `base.green`, `base.magenta`,
  `base.red`, `base.yellow`.
- Colors are hex strings (`#RGB`, `#RRGGBB`, `#RRGGBBAA`) or gradients
  (`linear-gradient(...)`, as used by several built-in themes). These files use
  flat hex values only.

Full token list: 112 colors in `ThemeConfigColors` (`primary.hover.background`,
`list.active.background`, `sidebar.*`, `table.*`, `chart.*`, `overlay`, etc.).
Only the tokens RTodo needs are set; GPUI Kit falls back to its defaults for the
rest.

## Palette

Based on Element Plus:

| Role | Light | Dark |
| ---- | ----- | ---- |
| primary | `#409EFF` | `#409EFF` |
| background | `#FFFFFF` | `#141414` |
| foreground | `#303133` | `#E5EAF3` |
| muted foreground | `#909399` | `#A3A6AD` |
| border | `#DCDFE6` | `#4C4D4F` |
| success | `#67C23A` | `#67C23A` |
| warning | `#E6A23C` | `#E6A23C` |
| danger | `#F56C6C` | `#F56C6C` |
| info | `#909399` | `#909399` |

`accent.background` is the Element Plus hover fill (`#ECF5FF` light,
`#262727` dark); accent text stays on the primary blue. `radius: 4` matches
Element Plus's base radius, and `font.size: 14` matches its 14px body text.

## Validate

```bash
python - <<'PY'
import json
for path in ("assets/themes/rtodo-light.json", "assets/themes/rtodo-dark.json"):
    data = json.load(open(path, encoding="utf-8"))
    required = {
        "accent.background", "accent.foreground", "background", "border",
        "foreground", "muted.background", "muted.foreground",
        "primary.background", "primary.foreground", "base.blue", "base.cyan",
        "base.green", "base.magenta", "base.red", "base.yellow",
    }
    for theme in data["themes"]:
        missing = required - theme["colors"].keys()
        assert not missing, (path, theme["name"], missing)
    print(path, "ok", len(data["themes"][0]["colors"]), "colors")
PY
```

If GPUI Kit renames or adds required tokens, compare against
`crates/component/src/theme.rs` in the GPUI Kit repository and add the new keys;
unknown keys are ignored by the loader.
