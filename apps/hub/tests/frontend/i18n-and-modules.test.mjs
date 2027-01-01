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
        if (inside.startsWith('..')) return { specifier, package: false, path: appPath(target) };
        const [module, layer] = inside.split(sep);
        return { specifier, package: false, module, layer, path: appPath(target) };
    });
}

/** The file an import resolves to, relative to resources/js with `/` separators. */
function appPath(target) {
    const file =
        [target, `${target}.ts`, `${target}.vue`, join(target, 'index.ts')].find(
            (candidate) => existsSync(candidate) && statSync(candidate).isFile(),
        ) ?? target;
    return relative(root, file).split(sep).join('/');
}

/** Code outside any module that is not the shadcn-vue primitives: the legacy pages/, components/ and lib/. */
function isLegacy(path) {
    return /^(?:pages|components|lib)\//.test(path) && !path.startsWith('components/ui/');
}

/**
 * The differences between the violations found and a baseline that only shrinks: a path missing
 * from the baseline, above its count or below its count fails.
 */
function ratchetProblems(found, baseline, advice) {
    const problems = [];
    for (const [path, count] of found) {
        const allowed = baseline[path] ?? 0;
        if (count > allowed) problems.push(`${path}: ${count} where the baseline allows ${allowed}. ${advice}`);
    }
    for (const [path, allowed] of Object.entries(baseline)) {
        const count = found.get(path) ?? 0;
        if (count < allowed)
            problems.push(`${path}: ${count} left but the baseline says ${allowed}; lower the entry (remove it at 0).`);
    }
    return problems;
}

const MODULES_DOC = 'docs/architecture/frontend-modules.md';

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

/**
 * Application files that still reach legacy code outside any module, counted by import. Phase 2
 * of docs/architecture/frontend-modules.md moves that code behind infrastructure adapters. This
 * list only shrinks.
 */
const APPLICATION_LEGACY_IMPORT_BASELINE = {
    'modules/ideas/application/useFeeds.ts': 1,
    'modules/ideas/application/useIdeaBoard.ts': 1,
    'modules/ideas/application/useRequestErrors.ts': 1,
    'modules/ideas/application/useTemplates.ts': 1,
    'modules/social/application/useCalendarPeriod.ts': 1,
    'modules/social/application/useChannelConnection.ts': 2,
    'modules/social/application/usePostComposer.ts': 3,
    'modules/social/application/useProfileRefresh.ts': 1,
    'modules/social/application/usePublishingNavigation.ts': 1,
    'modules/social/application/usePublishingView.ts': 1,
};

function legacyImportCount(file, source) {
    return imports(file, source).filter((target) => !target.package && !target.module && isLegacy(target.path)).length;
}

/** Presentation code outside any module: the shadcn-vue primitives and shared components. */
function isSharedPresentation(path) {
    return /^(?:components\/ui|shared\/components)\//.test(path);
}

test('conventions::layers_depend_only_inward', () => {
    const wrong = [];
    const legacy = new Map();
    for (const { file, module, layer } of moduleFiles()) {
        for (const target of imports(file)) {
            if (target.module === module && LAYERS.indexOf(target.layer) > LAYERS.indexOf(layer)) {
                wrong.push(`${relative(root, file)} (${layer}) imports its module's ${target.layer}`);
            }
        }
        if (layer === 'application') {
            for (const target of imports(file)) {
                if (!target.package && !target.module && isSharedPresentation(target.path)) {
                    wrong.push(`${relative(root, file)} (application) imports the presentation code ${target.path}`);
                }
            }
            const count = legacyImportCount(file, readFileSync(file, 'utf8'));
            if (count > 0) legacy.set(relative(root, file).split(sep).join('/'), count);
        }
    }
    assert.deepEqual(
        wrong,
        [],
        'Domain knows no other layer; application knows only domain; presentation may use all three.',
    );
    const problems = ratchetProblems(
        legacy,
        APPLICATION_LEGACY_IMPORT_BASELINE,
        "An application file uses only its domain: declare a port in the domain and implement it in the module's infrastructure instead of importing @/lib, @/components or @/pages.",
    );
    assert.deepEqual(problems, [], `${problems.join('\n')}\nConvention: ${MODULES_DOC}`);
});

test('detector::application_legacy_imports', () => {
    const file = join(modulesDir, 'ideas/application/useIdeas.ts');
    assert.equal(legacyImportCount(file, "import { post } from '@/lib/workspace-requests';"), 1);
    assert.equal(legacyImportCount(file, "import X from '../../../components/ActionAlert.vue';"), 1);
    assert.equal(legacyImportCount(file, "import { Button } from '@/components/ui/button';"), 0);
    assert.equal(legacyImportCount(file, "import { board } from '../domain/board';"), 0);
    assert.equal(legacyImportCount(file, "import { ref } from 'vue';"), 0);
});

/**
 * Legacy files that several modules import, with the number of modules. They move to shared/ as
 * those modules are reworked. This list only shrinks.
 */
const SHARED_LEGACY_BASELINE = {
    'components/ActionAlert.vue': 2,
    'components/ActionEmptyState.vue': 2,
    'components/ConfirmActionDialog.vue': 2,
    'components/auth/SocialProviderIcon.vue': 2,
    'lib/utils.ts': 3,
    'lib/workspace-requests.ts': 3,
    'pages/Workspaces/WorkspaceShell.vue': 2,
};

/** For every legacy file, the modules that import it directly. */
function legacyImporters(
    files = moduleFiles().map(({ file, module }) => ({ file, module, source: readFileSync(file, 'utf8') })),
) {
    const importers = new Map();
    for (const { file, module, source } of files) {
        for (const target of imports(file, source)) {
            if (target.package || target.module || !isLegacy(target.path)) continue;
            importers.set(target.path, new Set([...(importers.get(target.path) ?? []), module]));
        }
    }
    return new Map(
        [...importers].filter(([, modules]) => modules.size >= 2).map(([path, modules]) => [path, modules.size]),
    );
}

test('conventions::code_shared_by_two_modules_lives_in_shared', () => {
    const problems = ratchetProblems(
        legacyImporters(),
        SHARED_LEGACY_BASELINE,
        'Code that two modules import moves to resources/js/shared/ (in the matching layer); a module never depends on legacy pages/, components/ or lib/ code that another module also uses.',
    );
    assert.deepEqual(problems, [], `${problems.join('\n')}\nConvention: .agents/AGENTS.md`);
});

test('detector::legacy_importers', () => {
    const at = (path) => join(modulesDir, path);
    const files = [
        {
            file: at('auth/presentation/pages/Login.vue'),
            module: 'auth',
            source: "import X from '@/components/ActionAlert.vue';",
        },
        {
            file: at('social/presentation/pages/Publishing.vue'),
            module: 'social',
            source: "import X from '@/components/ActionAlert.vue';",
        },
        { file: at('social/application/useX.ts'), module: 'social', source: "import { cn } from '@/lib/utils';" },
        {
            file: at('ideas/application/useY.ts'),
            module: 'ideas',
            source: "import { Button } from '@/components/ui/button';",
        },
    ];
    assert.deepEqual(Object.fromEntries(legacyImporters(files)), { 'components/ActionAlert.vue': 2 });
});

test('detector::shared_presentation', () => {
    assert.equal(isSharedPresentation('components/ui/button/Button.vue'), true);
    assert.equal(isSharedPresentation('shared/components/MediaPickerDialog.vue'), true);
    assert.equal(isSharedPresentation('shared/media.ts'), false);
    assert.equal(isSharedPresentation('components/ActionAlert.vue'), false);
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
