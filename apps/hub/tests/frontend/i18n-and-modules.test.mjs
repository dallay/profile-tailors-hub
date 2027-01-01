import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const { LOCALES } = await import('../../resources/js/shared/i18n/locales.ts');
const { collectMessages } = await import('../../resources/js/shared/i18n/messages.ts');
const { pagePath } = await import('../../resources/js/shared/pages.ts');

const root = fileURLToPath(new URL('../../resources/js/', import.meta.url));
const modulesDir = join(root, 'modules');
/** A module's layers, innermost first; see docs/architecture/frontend-modules.md. */
const LAYERS = ['domain', 'application', 'infrastructure', 'presentation'];
const PRESENTATION_FOLDERS = ['components', 'i18n', 'pages'];
/**
 * Packages a domain file may import. The domain is plain TypeScript; a library belongs behind an
 * adapter in infrastructure. This list may only shrink.
 */
const DOMAIN_PACKAGE_EXCEPTIONS = {
    // Social's calendar math runs on the same date values the calendar components use.
    '@internationalized/date': ['modules/social/domain/calendar.ts'],
};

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
    if (existsSync(modulesDir)) {
        for (const module of readdirSync(modulesDir)) dirs.push(join(modulesDir, module, 'presentation/i18n'));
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
    if (existsSync(modulesDir)) {
        for (const module of readdirSync(modulesDir)) {
            const i18n = join(modulesDir, module, 'presentation/i18n');
            if (existsSync(i18n)) folders.push(i18n);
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

test('conventions::modules_hold_only_their_layers', () => {
    if (!existsSync(modulesDir)) return;
    for (const module of readdirSync(modulesDir)) {
        assert.match(module, /^[a-z][a-z-]*$/, `modules/${module} must be a lowercase domain name`);
        const unknown = readdirSync(join(modulesDir, module)).filter((name) => !LAYERS.includes(name));
        assert.deepEqual(unknown, [], `modules/${module} may only contain ${LAYERS.join(', ')}`);
        const presentation = join(modulesDir, module, 'presentation');
        if (!existsSync(presentation)) continue;
        const loose = readdirSync(presentation).filter((name) => !PRESENTATION_FOLDERS.includes(name));
        assert.deepEqual(
            loose,
            [],
            `modules/${module}/presentation may only contain ${PRESENTATION_FOLDERS.join(', ')}`,
        );
    }
});

/** What a file imports: each specifier with, for app code, its module and layer. */
function imports(file, source = readFileSync(file, 'utf8')) {
    const specifiers = [...source.matchAll(/(?:from|import)\s*\(?\s*'([^']+)'/g)].map((match) => match[1]);
    return specifiers.map((specifier) => {
        let target;
        if (specifier.startsWith('@/')) target = join(root, specifier.slice(2));
        else if (specifier.startsWith('.')) target = resolve(dirname(file), specifier);
        else return { specifier, package: true };
        const inside = relative(modulesDir, target);
        if (inside.startsWith('..')) return { specifier, package: false };
        const [module, layer] = inside.split(sep);
        return { specifier, package: false, module, layer };
    });
}

function moduleFiles() {
    if (!existsSync(modulesDir)) return [];
    return readdirSync(modulesDir).flatMap((module) =>
        LAYERS.flatMap((layer) => {
            const dir = join(modulesDir, module, layer);
            return existsSync(dir) ? sourceFiles(dir).map((file) => ({ file, module, layer })) : [];
        }),
    );
}

test('conventions::modules_do_not_import_each_other', () => {
    const crossings = [];
    for (const { file, module } of moduleFiles()) {
        for (const target of imports(file)) {
            if (target.module && target.module !== module) {
                crossings.push(`${relative(root, file)} imports modules/${target.module}`);
            }
        }
    }
    assert.deepEqual(crossings, [], 'A module reaches another only through shared/; move what both need there.');
});

test('conventions::layers_depend_only_inward', () => {
    const wrong = [];
    for (const { file, module, layer } of moduleFiles()) {
        for (const target of imports(file)) {
            if (target.module === module && LAYERS.indexOf(target.layer) > LAYERS.indexOf(layer)) {
                wrong.push(`${relative(root, file)} (${layer}) imports its module's ${target.layer}`);
            }
        }
    }
    assert.deepEqual(
        wrong,
        [],
        'Domain knows no other layer; application knows only domain; presentation may use all three.',
    );
});

test('conventions::domain_stays_plain_typescript', () => {
    const impure = [];
    for (const { file, layer } of moduleFiles()) {
        if (layer !== 'domain') continue;
        const path = relative(root, file).split(sep).join('/');
        if (!path.endsWith('.ts')) impure.push(`${path} is not a TypeScript module`);
        for (const target of imports(file)) {
            const allowed = DOMAIN_PACKAGE_EXCEPTIONS[target.specifier]?.includes(path);
            if (target.package && !allowed) impure.push(`${path} imports the package ${target.specifier}`);
            if (!target.package && !target.module)
                impure.push(`${path} imports ${target.specifier} from outside its module`);
        }
    }
    assert.deepEqual(
        impure,
        [],
        'Domain code is plain TypeScript; put a library or browser API behind an adapter in infrastructure.',
    );
});

test('conventions::domain_package_exceptions_still_apply', () => {
    for (const [name, paths] of Object.entries(DOMAIN_PACKAGE_EXCEPTIONS)) {
        for (const path of paths) {
            const source = existsSync(join(root, path)) ? readFileSync(join(root, path), 'utf8') : '';
            assert.ok(source.includes(`'${name}'`), `${path} no longer imports ${name}: remove the exception`);
        }
    }
});

test('detector::page_path', () => {
    assert.equal(pagePath('auth/Login'), 'modules/auth/presentation/pages/Login.vue');
    assert.equal(pagePath('social/posts/Edit'), 'modules/social/presentation/pages/posts/Edit.vue');
    assert.equal(pagePath('Publishing'), 'pages/Publishing.vue');
    assert.equal(pagePath('Workspaces/Settings'), 'pages/Workspaces/Settings.vue');
});

test('detector::collect_messages_reads_vite_glob_keys', () => {
    const file = (value) => ({ default: { greeting: value } });
    const collected = collectMessages(
        {
            '/resources/js/modules/auth/presentation/i18n/en.json': file('Hi'),
            '/resources/js/modules/auth/presentation/i18n/es.json': file('Hola'),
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
    for (const required of [
        '/resources/js/modules/*/presentation/i18n/*.json',
        '/resources/js/shared/i18n/messages/*.json',
    ]) {
        assert.ok(patterns.includes(required), `shared/i18n/index.ts must load ${required}`);
    }
    for (const pattern of patterns) {
        assert.match(pattern, /^\/resources\/js\//, `${pattern} must be root-relative so its keys name the module`);
    }
});

test('detector::legacy_calls', () => {
    assert.equal(legacyCalls("import { t } from '@/lib/locale';\nt('a', 'b'); t('c', 'd');"), 2);
    assert.equal(legacyCalls("import { language, t } from '@/lib/locale';\nt('a', 'b');"), 1);
    assert.equal(legacyCalls("import { useI18n } from 'vue-i18n';\nt('auth.signIn');"), 0);
    assert.equal(legacyCalls("import { t as legacyT } from '@/lib/locale';\nlegacyT('a', 'b'); legacyT('c', 'd');"), 2);
    assert.equal(legacyCalls("import { setLanguage } from '@/lib/locale';\nformat('a');"), 0);
});

test('detector::imports', () => {
    const file = join(modulesDir, 'auth/presentation/pages/Login.vue');
    const probe = (source) =>
        imports(file, source).map(({ module, layer, package: pkg }) =>
            pkg ? 'package' : module ? `${module}/${layer}` : 'app',
        );
    assert.deepEqual(probe("import X from '@/modules/social/presentation/components/X.vue';"), ['social/presentation']);
    assert.deepEqual(probe("import X from '../../../social/domain/x';"), ['social/domain']);
    assert.deepEqual(probe("import X from '../components/AuthCard.vue';"), ['auth/presentation']);
    assert.deepEqual(probe("import X from '@/shared/pages';"), ['app']);
    assert.deepEqual(probe("import { ref } from 'vue';"), ['package']);
});
