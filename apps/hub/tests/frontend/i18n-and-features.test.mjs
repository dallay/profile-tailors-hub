import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const { LOCALES } = await import('../../resources/js/shared/i18n/locales.ts');
const { collectMessages } = await import('../../resources/js/shared/i18n/messages.ts');
const { pagePath } = await import('../../resources/js/shared/pages.ts');

const root = fileURLToPath(new URL('../../resources/js/', import.meta.url));
const featuresDir = join(root, 'features');
const FEATURE_FOLDERS = ['components', 'composables', 'domain', 'i18n', 'pages'];

function sourceFiles(dir = root, includeUi = false) {
    return readdirSync(dir).flatMap((name) => {
        const path = join(dir, name);
        if (statSync(path).isDirectory()) return name === 'ui' && !includeUi ? [] : sourceFiles(path, includeUi);
        return /\.(vue|ts)$/.test(name) ? [path] : [];
    });
}

function messageFiles() {
    const files = {};
    const dirs = [join(root, 'shared/i18n/messages')];
    if (existsSync(featuresDir)) {
        for (const feature of readdirSync(featuresDir)) dirs.push(join(featuresDir, feature, 'i18n'));
    }
    for (const dir of dirs.filter(existsSync)) {
        for (const name of readdirSync(dir)) {
            const path = join(dir, name);
            files['/' + relative(root, path)] = { default: JSON.parse(readFileSync(path, 'utf8')) };
        }
    }
    return files;
}

function keys(tree, prefix = '') {
    return Object.entries(tree).flatMap(([key, value]) =>
        typeof value === 'string' ? [prefix + key] : keys(value, `${prefix}${key}.`),
    );
}

function lookup(tree, key) {
    return key.split('.').reduce((node, part) => (node && typeof node === 'object' ? node[part] : undefined), tree);
}

const messages = collectMessages(messageFiles(), LOCALES);

function translationKeys(source) {
    const name = /\{\s*[^}]*?\bt\s*:\s*(\w+)[^}]*\}\s*=\s*useI18n\(/.exec(source)?.[1] ?? 't';
    return [
        ...source.matchAll(new RegExp(`\\b${name.replaceAll('$', '\\$')}\\(\\s*'([^'\\\\]*)'`, 'g')),
        ...source.matchAll(/<I18nT\b[^>]*\skeypath="([^"]*)"/g),
    ].map(([, key]) => key);
}

test('conventions::every_locale_has_the_same_message_keys', () => {
    const english = keys(messages.en).sort();
    for (const locale of LOCALES) {
        assert.deepEqual(keys(messages[locale]).sort(), english, `${locale} must translate exactly the English keys`);
        for (const key of english) {
            const value = lookup(messages[locale], key);
            assert.ok(typeof value === 'string' && value.trim(), `${locale}: ${key} is empty`);
        }
    }
});

test('conventions::every_message_folder_has_a_file_per_locale', () => {
    const folders = [join(root, 'shared/i18n/messages')];
    if (existsSync(featuresDir)) {
        for (const feature of readdirSync(featuresDir)) {
            if (existsSync(join(featuresDir, feature, 'i18n'))) folders.push(join(featuresDir, feature, 'i18n'));
        }
    }
    for (const folder of folders) {
        assert.deepEqual(
            readdirSync(folder).sort(),
            LOCALES.map((locale) => `${locale}.json`).sort(),
            `${relative(root, folder)} needs exactly one file per shipped locale`,
        );
    }
});

test('conventions::message_keys_used_in_code_exist', () => {
    const missing = [];
    for (const file of sourceFiles(root, true)) {
        const source = readFileSync(file, 'utf8');
        if (!/from\s*["']vue-i18n["']/.test(source)) continue;
        for (const key of translationKeys(source)) {
            if (typeof lookup(messages.en, key) !== 'string') missing.push(`${relative(root, file)}: ${key}`);
        }
    }
    assert.deepEqual(missing, [], 'Every t() key and <I18nT keypath> must exist in the message files.');
});

test('detector::message_keys_used_with_aliased_translator', () => {
    const source = `import { useI18n } from "vue-i18n"; const { t: tr, locale } = useI18n(); tr('links.domains.created');`;
    assert.deepEqual(translationKeys(source), ['links.domains.created']);
});

test('conventions::root_view_ships_the_same_locales', () => {
    const view = readFileSync(new URL('../../resources/views/app.html', import.meta.url), 'utf8');
    const declared = /const locales = \[([^\]]*)\]/.exec(view)?.[1];
    assert.ok(declared, 'resources/views/app.html must declare its locales once');
    assert.deepEqual(
        [...declared.matchAll(/'([a-z]{2})'/g)].map((match) => match[1]),
        [...LOCALES],
        'The root view and shared/i18n/locales.ts must list the same languages.',
    );
});

/** Imports of the removed bilingual locale helper. */
function legacyImport(source) {
    const names = /import \{([^}]*)\} from '(?:@\/lib|\.\.?(?:\/\.\.)*\/lib|\.)\/locale'/.exec(source)?.[1];
    return Boolean(names && /(?:^|,)\s*t(?:\s+as\s+[A-Za-z_$][\w$]*)?\s*(?:,|$)/.test(names));
}

function legacyCalls(source) {
    const names = /import \{([^}]*)\} from '(?:@\/lib|\.\.?(?:\/\.\.)*\/lib|\.)\/locale'/.exec(source)?.[1];
    const local = names && /(?:^|,)\s*t(?:\s+as\s+([A-Za-z_$][\w$]*))?\s*(?:,|$)/.exec(names);
    if (!local) return 0;
    const name = (local[1] ?? 't').replaceAll('$', '\\$');
    return [...source.matchAll(new RegExp(`(?<![\\w$.])${name}\\(`, 'g'))].length;
}

test('conventions::no_legacy_inline_translations', () => {
    const legacy = [];
    for (const file of sourceFiles(root, true)) {
        const source = readFileSync(file, 'utf8');
        if (legacyImport(source) || legacyCalls(source)) legacy.push(relative(root, file));
    }
    assert.deepEqual(legacy, [], 'New copy goes in a locale catalog; do not import the legacy locale helper.');
});

test('conventions::features_hold_only_known_folders', () => {
    if (!existsSync(featuresDir)) return;
    for (const feature of readdirSync(featuresDir)) {
        assert.match(feature, /^[a-z][a-z-]*$/, `features/${feature} must be a lowercase domain name`);
        const unknown = readdirSync(join(featuresDir, feature)).filter((name) => !FEATURE_FOLDERS.includes(name));
        assert.deepEqual(unknown, [], `features/${feature} may only contain ${FEATURE_FOLDERS.join(', ')}`);
    }
});

/** The features a file imports from, whether through the `@/` alias or a relative path. */
function importedFeatures(file, source = readFileSync(file, 'utf8')) {
    const specifiers = [...source.matchAll(/(?:from|import)\s*\(?\s*'([^']+)'/g)].map((match) => match[1]);
    return specifiers.flatMap((specifier) => {
        let target;
        if (specifier.startsWith('@/')) target = join(root, specifier.slice(2));
        else if (specifier.startsWith('.')) target = resolve(dirname(file), specifier);
        else return [];
        const inside = relative(featuresDir, target);
        return inside.startsWith('..') ? [] : [inside.split(sep)[0]];
    });
}

test('conventions::features_do_not_import_each_other', () => {
    if (!existsSync(featuresDir)) return;
    const crossings = [];
    for (const feature of readdirSync(featuresDir)) {
        for (const file of sourceFiles(join(featuresDir, feature))) {
            for (const other of importedFeatures(file)) {
                if (other !== feature) crossings.push(`${relative(root, file)} imports features/${other}`);
            }
        }
    }
    assert.deepEqual(crossings, [], 'A feature reaches another only through shared/; move what both need there.');
});

test('detector::page_path', () => {
    assert.equal(pagePath('auth/Login'), 'features/auth/pages/Login.vue');
    assert.equal(pagePath('social/posts/Edit'), 'features/social/pages/posts/Edit.vue');
    assert.equal(pagePath('Publishing'), 'pages/Publishing.vue');
    assert.equal(pagePath('Workspaces/Settings'), 'pages/Workspaces/Settings.vue');
});

test('detector::collect_messages_reads_vite_glob_keys', () => {
    const file = (value) => ({ default: { greeting: value } });
    const collected = collectMessages(
        {
            '/resources/js/features/auth/i18n/en.json': file('Hi'),
            '/resources/js/features/auth/i18n/es.json': file('Hola'),
            '/resources/js/shared/i18n/messages/en.json': file('Hello'),
            '/resources/js/shared/i18n/messages/es.json': file('Buenas'),
        },
        LOCALES,
    );
    assert.equal(collected.es.auth.greeting, 'Hola');
    assert.equal(collected.en.common.greeting, 'Hello');
    assert.throws(() => collectMessages({ './messages/en.json': file('Hi') }, LOCALES), /Unexpected message file/);
});

test('conventions::message_globs_match_collect_messages', () => {
    const index = readFileSync(join(root, 'shared/i18n/index.ts'), 'utf8');
    const globs = /import\.meta\.glob<[^>]*>\(\s*\[([^\]]*)\]/.exec(index)?.[1];
    assert.ok(globs, 'shared/i18n/index.ts must glob its message files');
    const patterns = [...globs.matchAll(/'([^']+)'/g)].map((match) => match[1]);
    for (const required of ['/resources/js/features/*/i18n/*.json', '/resources/js/shared/i18n/messages/*.json']) {
        assert.ok(patterns.includes(required), `shared/i18n/index.ts must load ${required}`);
    }
    for (const pattern of patterns) {
        assert.match(pattern, /^\/resources\/js\//, `${pattern} must be root-relative so its keys name the feature`);
    }
});

test('detector::legacy_calls', () => {
    assert.equal(legacyCalls("import { t } from '@/lib/locale';\nt('a', 'b'); t('c', 'd');"), 2);
    assert.equal(legacyCalls("import { language, t } from '@/lib/locale';\nt('a', 'b');"), 1);
    assert.equal(legacyCalls("import { useI18n } from 'vue-i18n';\nt('auth.signIn');"), 0);
    assert.equal(legacyCalls("import { t as legacyT } from '@/lib/locale';\nlegacyT('a', 'b'); legacyT('c', 'd');"), 2);
    assert.equal(legacyCalls("import { setLanguage } from '@/lib/locale';\nformat('a');"), 0);
});

test('detector::imported_features', () => {
    const file = join(featuresDir, 'auth/pages/Login.vue');
    const probe = (source) => importedFeatures(file, source);
    assert.deepEqual(probe("import X from '@/features/social/components/X.vue';"), ['social']);
    assert.deepEqual(probe("import X from '../../social/components/X.vue';"), ['social']);
    assert.deepEqual(probe("import X from '../components/AuthCard.vue';"), ['auth']);
    assert.deepEqual(probe("import X from '@/shared/pages';"), []);
});
