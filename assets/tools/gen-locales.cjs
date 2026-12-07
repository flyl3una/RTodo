// Extract Vue i18n locale objects from the old Tauri/Vue frontend and emit
// rust-i18n 4.2 YAML for the GPUI rewrite.
//
// Usage:
//   node assets/tools/gen-locales.cjs <src-dir> <out-file>
//
// The source files are `export default { ... };` object literals. We strip
// comment lines and the `export default` keyword, evaluate the literal with
// `vm`, then merge all four languages into one tree where every leaf is a
// `{ locale: value }` map:
//
//   _version: 2
//   common:
//     save:
//       en: Save
//       zh-CN: 保存
//
// Key sets in the Vue files have drifted (for example `tag.tagNameTooLong`
// exists in zh-TW/ja but not zh-CN). The generated file keeps the union of all
// keys. A value missing in a locale falls back to zh-CN, then to `en`, then to
// the first available value, so no key is dropped and nothing is blank.

const fs = require('fs');
const path = require('path');
const vm = require('vm');

const SRC_DIR = process.argv[2];
const OUT_FILE = process.argv[3];

if (!SRC_DIR || !OUT_FILE) {
  console.error('usage: node assets/tools/gen-locales.cjs <src-dir> <out-file>');
  process.exit(1);
}

// Source locale file -> rust-i18n locale key.
// `en`/`ja` are used (not `en-US`/`ja-JP`) because rust-i18n resolves a
// locale by progressively stripping subtags: set_locale("en-US") finds "en",
// but set_locale("en") would not find "en-US".
const LOCALES = [
  ['zh-CN', 'zh-CN'],
  ['zh-TW', 'zh-TW'],
  ['en-US', 'en'],
  ['ja-JP', 'ja'],
];

const LOCALE_ORDER = ['en', 'zh-CN', 'zh-TW', 'ja'];

function loadLocale(file) {
  const full = path.join(SRC_DIR, file + '.ts');
  let text = fs.readFileSync(full, 'utf8').replace(/^\uFEFF/, '');

  // Locale files only use `//` comments outside of string literals, so a
  // line-oriented strip is safe here.
  text = text
    .split(/\r?\n/)
    .filter((line) => !/^\s*\/\//.test(line))
    .join('\n');

  text = text.replace(/export\s+default\s+/, 'return ');

  const sandbox = {};
  vm.createContext(sandbox);
  return vm.runInContext('(function(){' + text + '})()', sandbox, {
    filename: file + '.ts',
  });
}

function isPlainObject(v) {
  return v !== null && typeof v === 'object' && !Array.isArray(v);
}

// ---- Collect every key path and its per-language values ------------------

const data = {};
const seen = {}; // locale -> Set of dot-joined key paths
const namespaces = {}; // locale -> source namespace count

for (const [file, locale] of LOCALES) {
  const obj = loadLocale(file);
  const keys = new Set();
  namespaces[locale] = Object.keys(obj).length;

  for (const [ns, entries] of Object.entries(obj)) {
    if (!isPlainObject(entries)) {
      throw new Error(`${file}: namespace "${ns}" is not an object`);
    }
    for (const [key, value] of Object.entries(entries)) {
      if (typeof value !== 'string') {
        throw new Error(`${file}: ${ns}.${key} is ${typeof value}, expected string`);
      }
      const keyPath = [ns, key];
      keys.add(keyPath.join('.'));
      writeValue(data, keyPath, locale, value);
    }
  }
  seen[locale] = keys;
}

function writeValue(root, keyPath, locale, value) {
  let node = root;
  for (const k of keyPath.slice(0, -1)) {
    if (!Object.prototype.hasOwnProperty.call(node, k)) node[k] = {};
    node = node[k];
  }
  const leaf = keyPath[keyPath.length - 1];
  if (!Object.prototype.hasOwnProperty.call(node, leaf)) node[leaf] = {};
  const holder = node[leaf];
  if (Object.prototype.hasOwnProperty.call(holder, locale)) {
    throw new Error(`duplicate key ${keyPath.join('.')} for ${locale}`);
  }
  holder[locale] = value;
}

function isLeaf(node) {
  return (
    isPlainObject(node) &&
    Object.keys(node).length > 0 &&
    Object.keys(node).every((k) => typeof node[k] === 'string')
  );
}

// ---- Fill gaps without dropping keys -------------------------------------

const missing = {};
for (const [, locale] of LOCALES) {
  if (locale === 'zh-CN') continue;
  missing[locale] = [];
}

walkLeaves(data, []);
function walkLeaves(node, prefix) {
  if (isLeaf(node)) {
    // Prefer zh-CN; fall back to en, then any value already present.
    const fallback =
      node['zh-CN'] !== undefined
        ? node['zh-CN']
        : node['en'] !== undefined
          ? node['en']
          : Object.values(node)[0];
    for (const locale of LOCALE_ORDER) {
      if (node[locale] === undefined) {
        node[locale] = fallback;
        if (missing[locale]) missing[locale].push(prefix.join('.'));
      }
    }
    return;
  }
  for (const [k, v] of Object.entries(node)) walkLeaves(v, prefix.concat(k));
}

// ---- Optional rust-i18n interpolation syntax -----------------------------
// rust-i18n's `t!` macro interpolates `%{name}`. The old Vue strings use
// `{name}`. Pass --percent-placeholders to emit the `%{...}` form instead.
if (process.argv.includes('--percent-placeholders')) {
  for (const [, values] of flattenLeaves(data)) {
    for (const locale of Object.keys(values)) {
      values[locale] = values[locale].replace(
        /\{([A-Za-z0-9_]+)\}/g,
        '%{$1}'
      );
    }
  }
}

function* flattenLeaves(node, prefix = []) {
  if (isLeaf(node)) {
    yield [prefix.join('.'), node];
    return;
  }
  for (const [k, v] of Object.entries(node)) yield* flattenLeaves(v, prefix.concat(k));
}

// ---- YAML emitter --------------------------------------------------------

const RESERVED = new Set(['true', 'false', 'null', 'yes', 'no', 'on', 'off', '~', '']);
const INDICATOR_START = /^[-?:,[\]{}#&*!|>'"%@`]/;
const NEEDS_ESCAPE = /[\x00-\x1F\x7F]/;

function emitString(s) {
  if (
    s === '' ||
    RESERVED.has(s.toLowerCase()) ||
    /^\d+(\.\d+)?$/.test(s) || // keep numbers as strings
    NEEDS_ESCAPE.test(s) ||
    INDICATOR_START.test(s) ||
    /^\s|\s$/.test(s) ||
    s.includes(': ') ||
    s.includes(' #') ||
    s.endsWith(':')
  ) {
    // JSON string escapes are a subset of YAML double-quoted escapes.
    return JSON.stringify(s);
  }
  return s;
}

function emitKey(k) {
  return !RESERVED.has(k.toLowerCase()) && !INDICATOR_START.test(k) && !NEEDS_ESCAPE.test(k)
    ? k
    : JSON.stringify(k);
}

function emit(node, indent, lines) {
  const pad = '  '.repeat(indent);
  for (const [k, v] of Object.entries(node)) {
    if (isLeaf(v)) {
      lines.push(`${pad}${emitKey(k)}:`);
      for (const locale of LOCALE_ORDER) {
        if (v[locale] !== undefined) {
          lines.push(`${pad}  ${locale}: ${emitString(v[locale])}`);
        }
      }
    } else {
      lines.push(`${pad}${emitKey(k)}:`);
      emit(v, indent + 1, lines);
    }
  }
}

const lines = [
  '# Generated by assets/tools/gen-locales.cjs — do not edit by hand.',
  '# Regenerate: node assets/tools/gen-locales.cjs \\',
  '#   <rtodo>/frontend/src/locales assets/locales/ui.yml',
  '#',
  '# rust-i18n 4.2 format. Locale keys: en (en-US), zh-CN, zh-TW, ja (ja-JP).',
  '_version: 2',
];
emit(data, 0, lines);
fs.writeFileSync(OUT_FILE, lines.join('\n') + '\n', 'utf8');

// Optional machine-readable dump used by tools/check-locales.py.
const jsonIndex = process.argv.indexOf('--json');
if (jsonIndex !== -1 && process.argv[jsonIndex + 1]) {
  fs.writeFileSync(process.argv[jsonIndex + 1], JSON.stringify(data, null, 2) + '\n', 'utf8');
}

// ---- Report --------------------------------------------------------------

const allKeys = new Set();
for (const locale of Object.keys(seen)) for (const k of seen[locale]) allKeys.add(k);

function reportDiff(base, other) {
  const out = [];
  for (const k of allKeys) {
    if (base.has(k) && !other.has(k)) out.push(k);
  }
  return out;
}

console.log('source key counts:');
for (const [, locale] of LOCALES) {
  console.log(`  ${locale}: ${seen[locale].size} keys, ${namespaces[locale]} namespaces`);
}
console.log(`union: ${allKeys.size} keys, ${Object.keys(data).length} namespaces`);

console.log('keys present in zh-CN but missing elsewhere:');
for (const [, locale] of LOCALES) {
  if (locale === 'zh-CN') continue;
  const diff = reportDiff(seen['zh-CN'], seen[locale]);
  console.log(`  ${locale}: ${diff.length}`);
  if (diff.length) console.log('    ' + diff.join('\n    '));
}

console.log('keys missing from zh-CN (kept, fallback used):');
for (const [, locale] of LOCALES) {
  if (locale === 'zh-CN') continue;
  const diff = reportDiff(seen[locale], seen['zh-CN']);
  console.log(`  ${locale}: ${diff.length}`);
  if (diff.length) console.log('    ' + diff.join('\n    '));
}

for (const [locale, list] of Object.entries(missing)) {
  console.log(`filled from fallback in ${locale}: ${list.length}`);
}
