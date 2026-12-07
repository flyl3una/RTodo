# Locales

`ui.yml` is the application locale file for the GPUI rewrite. It is consumed by
[`rust-i18n`](https://github.com/longbridge/rust-i18n) 4.2 and lives next to the
GPUI Kit component overrides.

Register it once at the crate root, before `gpui_kit::init(cx)`:

```rust
rust_i18n::i18n!("assets/locales", fallback = "en");
```

Look up application copy with `rust_i18n::t!("common.save")`. GPUI Kit component
strings are separate: put overrides under the `gpui_component` namespace and call
`rust_i18n::extend!(gpui_component)`.

## Format

Per-key locale maps, `_version: 2`:

```yaml
_version: 2
common:
  save:
    en: Save
    zh-CN: 保存
    zh-TW: 儲存
    ja: 保存
```

Namespaces are preserved from the original Vue app: `common`, `nav`, `todo`,
`status`, `priority`, `tag`, `group`, `step`, `languages`, `validation`, `date`,
`stats`, `attachment`, `icon`, `color`, `filter`, `view`, `settings`, `messages`,
`placeholder`, `fileTypes`, `techStack`.

### Locale codes

| Original Vue locale | Key in `ui.yml` |
| ------------------- | --------------- |
| `en-US`             | `en`            |
| `zh-CN`             | `zh-CN`         |
| `zh-TW`             | `zh-TW`         |
| `ja-JP`             | `ja`            |

`en`/`ja` are used instead of `en-US`/`ja-JP` because `rust-i18n` resolves a
locale by progressively stripping subtags: `set_locale("en-US")` finds the `en`
values, but `set_locale("en")` would not find `en-US`. Callers may pass the
original codes and still resolve correctly.

Interpolation placeholders (`{title}`, `{name}`, `{size}`, `{maxSize}`, `{min}`,
`{max}`, `{version}`) are preserved verbatim from the Vue app. Note that
`rust-i18n`'s built-in `t!` interpolation expects `%{name}`, not `{name}`. Two
options:

1. Generate the `%{...}` form directly:

   ```bash
   node assets/tools/gen-locales.cjs ../rtodo/frontend/src/locales \
     assets/locales/ui.yml --percent-placeholders
   ```

   This only rewrites `{name}` tokens; the placeholder names are unchanged.

2. Keep `{...}` and format at the call boundary.

Do not translate inside placeholders.

## Regenerating

`ui.yml` is generated; do not hand-edit it. The generator reads the old Vue i18n
objects with Node's `vm`, strips `//` comments and `export default`, and merges
all languages into the per-key layout.

```powershell
# from the rtodo2 repository root
node assets/tools/gen-locales.cjs `
  ../rtodo/frontend/src/locales `
  assets/locales/ui.yml
```

```bash
node assets/tools/gen-locales.cjs ../rtodo/frontend/src/locales assets/locales/ui.yml
```

The generator prints source key counts and the key-set differences between
languages. Add `--json <path>` to write the merged tree for validation.

### Validate

```bash
node assets/tools/gen-locales.cjs ../rtodo/frontend/src/locales \
  assets/locales/ui.yml --json /tmp/rtodo-locales.json
python assets/tools/check-locales.py assets/locales/ui.yml /tmp/rtodo-locales.json
```

`check-locales.py` requires PyYAML and verifies: YAML parses, `_version: 2`,
all four locales have a non-empty value for every key, values match the source
exactly, no key was added or dropped, and placeholder sets agree per key.

## Fallback policy

The old Vue files had drifted, so the union of all keys is kept (428 keys,
22 namespaces). A value missing in a locale is filled in this order:

1. `zh-CN` value
2. `en` value
3. first available value

Filled values are Chinese (or English when zh-CN is also missing), not new
translations. Key counts from the last generation:

| Locale | Source keys | Notes |
| ------ | ----------- | ----- |
| `zh-CN` | 427 | plus `tag.tagNameTooLong`, filled |
| `zh-TW` | 349 | 79 keys filled from zh-CN, 1 from another locale |
| `en`    | 424 | 3 keys filled from zh-CN, `tag.tagNameTooLong` from zh-TW |
| `ja`    | 338 | 90 keys filled from zh-CN, 1 from another locale |

Missing translations are concentrated in the newer `attachment`, `settings`
logging, and `messages` data-path/logging sections; zh-TW and ja predate them.
Those strings will display in Simplified Chinese until translated. To improve
them, edit this file directly (or add the key to the source Vue files and
regenerate), then re-run the validator.

Known upstream placeholder gaps: `tag.deleteConfirm` in `zh-TW` and `ja` omits
`{name}` (the Simplified/English versions include it). The validator reports
this as a warning; the generated text matches the source translation.

`tag.tagNameTooLong` exists only in the old `zh-TW`/`ja` files and is not
referenced by the Vue code. It is kept for completeness; its `en` value falls
back to the Traditional Chinese string. Delete the key in the generator's input
if it is truly dead.

## Verification results

Last generation:

- `en` 428/428, `zh-CN` 428/428, `zh-TW` 428/428, `ja` 428/428 values
- 428 keys, 22 namespaces, `_version: 2`
- No missing keys, no empty values, no unexpected keys
- Values round-trip exactly, including `\n` line breaks in
  `messages.tauriEnvironmentError`
- 2 placeholder warnings, both from the upstream zh-TW/ja
  `tag.deleteConfirm` strings

## Adding a locale

Add the locale to `LOCALES` in `assets/tools/gen-locales.cjs` (source file and
output key), add `zh-CN` to the new source file if it is a partial translation,
regenerate, and add the code to the app's language picker. Keys missing from the
new locale are filled from zh-CN automatically.
