import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

// The repository root: the conventions span the hub app, the shared package and the workflows.
const root = fileURLToPath(new URL('../../../../', import.meta.url));

/**
 * Raw forms that predate the Inertia-only rule. This list only shrinks: every entry must still
 * contain the number of raw forms it declares, so a converted form has to leave the list.
 */
const FORM_BASELINE = {
    'apps/hub/resources/js/components/dashboard/CreateWorkspaceDialog.vue': 1,
    'apps/hub/resources/js/components/newsletters/NewsletterPosts.vue': 1,
    'apps/hub/resources/js/components/newsletters/NewsletterSubscribers.vue': 1,
    'apps/hub/resources/js/pages/Links.vue': 1,
    'apps/hub/resources/js/pages/NewsletterPublic.vue': 1,
    'apps/hub/resources/js/pages/NewsletterUnsubscribe.vue': 1,
    'apps/hub/resources/js/pages/Workspaces/Index.vue': 1,
    'apps/hub/resources/js/pages/Workspaces/Settings.vue': 2,
};

/** No raw internal links are intentionally exempt from the Inertia `<Link>` rule. */
const LINK_BASELINE = {};

const DEPRECATED_TAILWIND_UTILITIES = ['bg-opacity-', 'flex-shrink-', 'flex-grow-'];

function walk(directory, extension, skipped = []) {
    const files = [];
    let entries = [];
    try {
        entries = readdirSync(join(root, directory), { withFileTypes: true });
    } catch {
        return files;
    }
    for (const entry of entries) {
        const path = join(directory, entry.name);
        if (skipped.some((name) => path.includes(name))) {
            continue;
        }
        if (entry.isDirectory()) {
            files.push(...walk(path, extension, skipped));
        } else if (entry.name.endsWith(extension)) {
            files.push(path);
        }
    }
    return files;
}

function read(relativePath) {
    return readFileSync(join(root, relativePath), 'utf8');
}

function appVueFiles() {
    return walk('apps/hub/resources/js', '.vue', ['apps/hub/resources/js/components/ui/']);
}

function countMatches(source, pattern) {
    return source.match(pattern)?.length ?? 0;
}

function rawFormCount(source) {
    return countMatches(source, /<form[\s>]/g);
}

function internalLinkCount(source) {
    const links = source.match(/<a\b[^>]*>/g) ?? [];
    return links.filter((link) => {
        const href = link.match(/href\s*=\s*(?:"([^"]*)"|'([^']*)')/);
        if (!href) {
            return false;
        }
        const value = href[1] ?? href[2] ?? '';
        return value.startsWith('/') || /(['"])\/[^'"]*\1/.test(value);
    }).length;
}

function conditionalClassCount(source) {
    return classBindings(source).filter((value) => hasTernary(value)).length;
}

/**
 * The value of every class attribute of a source. The value ends at the closing quote of the
 * attribute, so an expression that carries quoted strings is read whole.
 */
function classBindings(source) {
    const bindings = [];
    const pattern = /(?:^|[\s:(])class\s*=\s*["']/g;
    let match;

    while ((match = pattern.exec(source)) !== null) {
        const quote = match[0].at(-1);
        const start = match.index + match[0].length;
        const end = closingQuote(source, start, quote);
        if (end === -1) {
            continue;
        }
        bindings.push(source.slice(start, end));
        pattern.lastIndex = end;
    }

    return bindings;
}

function closingQuote(source, start, quote) {
    for (let index = start; index < source.length; index += 1) {
        if (source[index] === '\\') {
            index += 1;
            continue;
        }
        if (source[index] === quote) {
            return index;
        }
    }
    return -1;
}

/**
 * A ternary is a question mark that opens a branch. The optional chaining (`?.`) and the nullish
 * coalescing (`??`) are not conditionals.
 */
function hasTernary(value) {
    const expression = stripLiterals(value);
    for (let index = 0; index < expression.length; index += 1) {
        if (expression[index] !== '?') {
            continue;
        }
        const next = expression[index + 1];
        if (next === '?' || next === '.') {
            continue;
        }
        return true;
    }
    return false;
}

function stripLiterals(value) {
    let expression = '';
    let quote = null;

    for (let index = 0; index < value.length; index += 1) {
        const character = value[index];
        if (quote) {
            if (character === '\\') {
                index += 1;
                continue;
            }
            if (character === quote) {
                quote = null;
            }
            continue;
        }
        if (character === '"' || character === "'") {
            quote = character;
            continue;
        }
        expression += character;
    }

    return expression;
}

test('conventions::forms_use_inertia_form', () => {
    const found = new Map();
    for (const file of appVueFiles()) {
        const count = rawFormCount(read(file));
        if (count > 0) {
            found.set(file, count);
        }
    }

    assert.deepEqual(
        Object.fromEntries(found),
        FORM_BASELINE,
        'Raw <form> elements are only allowed for the entries in FORM_BASELINE, and every baselined file must keep the declared count.',
    );
});

test('detector::raw_form_count', () => {
    assert.equal(rawFormCount('<Form method="post" />'), 0);
    assert.equal(rawFormCount('<form class="grid gap-4"></form>'), 1);
});

test('conventions::internal_links_use_inertia_link', () => {
    const found = new Map();
    for (const file of appVueFiles()) {
        const count = internalLinkCount(read(file));
        if (count > 0) {
            found.set(file, count);
        }
    }

    assert.deepEqual(
        Object.fromEntries(found),
        LINK_BASELINE,
        'A raw <a> with an internal path must use the Inertia <Link> component, except for the entries in LINK_BASELINE.',
    );
});

test('detector::internal_link_count', () => {
    assert.equal(internalLinkCount('<a href="/workspaces">Workspaces</a>'), 1);
    assert.equal(internalLinkCount('<a :href="\'/newsletters/subscribe/\' + id">Open</a>'), 1);
    assert.equal(internalLinkCount('<a :href="address(link)">Open</a>'), 0);
    assert.equal(internalLinkCount('<a href="https://example.com">Open</a>'), 0);
});

test('conventions::conditional_classes_use_cn', () => {
    const violations = [];
    for (const file of appVueFiles()) {
        const count = conditionalClassCount(read(file));
        if (count > 0) {
            violations.push(`${file} has ${count} conditional class binding(s)`);
        }
    }

    assert.deepEqual(violations, [], 'A class binding must not contain a ternary; use cn() instead.');
});

test('detector::conditional_class_count', () => {
    assert.equal(conditionalClassCount(":class=\"open ? 'a' : 'b'\""), 1);
    assert.equal(conditionalClassCount(":class=\"status === 'active' ? 'on' : 'off'\""), 1);
    assert.equal(conditionalClassCount(':class="selected?.active"'), 0);
    assert.equal(conditionalClassCount(':class="cn(open && \'a\')"'), 0);
    assert.equal(conditionalClassCount('class="grid gap-4"'), 0);
});

test('conventions::tailwind_v4_tokens_only', () => {
    assert.equal(existsSync(join(root, 'apps/hub/tailwind.config.js')), false, 'Tailwind v4 has no tailwind.config.js');
    assert.equal(existsSync(join(root, 'apps/hub/tailwind.config.ts')), false, 'Tailwind v4 has no tailwind.config.ts');

    const stylesheets = readdirSync(join(root, 'apps/hub/resources/css')).filter((name) => name.endsWith('.css'));
    assert.deepEqual(stylesheets, ['app.css'], 'resources/css/app.css is the only stylesheet.');

    const css = read('apps/hub/resources/css/app.css');
    assert.ok(css.includes("@import 'tailwindcss'"), 'app.css imports Tailwind v4');
    assert.ok(css.includes('@theme'), 'app.css declares the v4 theme tokens');

    const deprecated = [];
    for (const file of [...walk('apps/hub/resources/js', '.vue'), ...walk('apps/hub/resources/css', '.css')]) {
        const source = read(file);
        for (const utility of DEPRECATED_TAILWIND_UTILITIES) {
            if (source.includes(utility)) {
                deprecated.push(`${file} uses ${utility}`);
            }
        }
    }

    assert.deepEqual(deprecated, [], 'Tailwind v3 utilities are not available in v4.');
});

/**
 * The dependencies that a shared module must not import. The patterns accept both quote styles, so
 * a double-quoted import does not slip through.
 */
const FORBIDDEN_SHARED_IMPORTS = [
    { pattern: /from\s+["']vue["']/, dependency: 'vue' },
    { pattern: /import\s+["']vue["']/, dependency: 'vue' },
    { pattern: /from\s+["']@\/[^"']*["']/, dependency: '@/…' },
    { pattern: /import\s+["']@\/[^"']*["']/, dependency: '@/…' },
    { pattern: /from\s+["']@inertiajs\/[^"']*["']/, dependency: '@inertiajs/…' },
    { pattern: /import\s+["']@inertiajs\/[^"']*["']/, dependency: '@inertiajs/…' },
];

/**
 * The framework dependencies that a source imports.
 */
function forbiddenSharedImports(source) {
    const found = [];
    for (const { pattern, dependency } of FORBIDDEN_SHARED_IMPORTS) {
        if (pattern.test(source) && !found.includes(dependency)) {
            found.push(dependency);
        }
    }
    return found;
}

test('conventions::shared_web_stays_framework_agnostic', () => {
    const forbidden = [];
    const files = walk('shared/web', '.ts', ['node_modules/', 'coverage/']).filter(
        (file) => !file.endsWith('.test.ts'),
    );

    for (const file of files) {
        for (const dependency of forbiddenSharedImports(read(file))) {
            forbidden.push(`${file} imports ${dependency}`);
        }
    }

    assert.deepEqual(forbidden, [], 'shared/web must not depend on the app framework.');

    const validations = files.filter((file) => file.startsWith('shared/web/validation/'));
    assert.ok(validations.length > 0, 'shared/web keeps validation modules');
    for (const file of validations) {
        assert.match(read(file), /from\s+["']zod["']/, `${file} validates with zod`);
    }
});

test('detector::forbidden_shared_imports', () => {
    assert.deepEqual(forbiddenSharedImports("import { ref } from 'vue';"), ['vue']);
    assert.deepEqual(forbiddenSharedImports('import { ref } from "vue";'), ['vue']);
    assert.deepEqual(forbiddenSharedImports('import { cn } from "@/lib/utils";'), ['@/…']);
    assert.deepEqual(forbiddenSharedImports("import { cn } from '@/lib/utils';"), ['@/…']);
    assert.deepEqual(forbiddenSharedImports('import { Link } from "@inertiajs/vue3";'), ['@inertiajs/…']);
    assert.deepEqual(forbiddenSharedImports("import { z } from 'zod';"), []);
});

/**
 * The page types its props when it declares them with a typed `defineProps`, either through the
 * generic form or through the runtime object form. An untyped array declaration declares nothing.
 */
function hasTypedProps(source) {
    const code = stripComments(source);
    const pattern = /defineProps\s*([<(])/g;
    let match;

    while ((match = pattern.exec(code)) !== null) {
        if (match[1] === '<') {
            return true;
        }
        const argument = code.slice(match.index + match[0].length).trimStart();
        if (argument.startsWith('{')) {
            return true;
        }
    }

    return false;
}

function stripComments(source) {
    return source
        .replace(/<!--[\s\S]*?-->/g, '')
        .replace(/\/\*[\s\S]*?\*\//g, '')
        .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('conventions::pages_type_their_props', () => {
    const missing = [];
    for (const file of walk('apps/hub/resources/js/pages', '.vue')) {
        if (!hasTypedProps(read(file))) {
            missing.push(relative(root, join(root, file)));
        }
    }

    assert.deepEqual(missing, [], 'Every page types its props with defineProps.');
});

test('detector::typed_props_declaration', () => {
    assert.equal(hasTypedProps('const props = defineProps<{ id: number }>();'), true);
    assert.equal(hasTypedProps('const props = defineProps({ id: { type: Number } });'), true);
    assert.equal(hasTypedProps("const props = defineProps(['posts']);"), false);
    assert.equal(hasTypedProps('// defineProps<{ id: number }>()'), false);
    assert.equal(hasTypedProps('<!-- defineProps<{ id: number }> -->'), false);
    assert.equal(hasTypedProps('const props = usePage().props;'), false);
});

/**
 * Internal env vars, test-harness names, and transport terms that must not leak into user-facing
 * Hub Vue files.
 */
const FORBIDDEN_UI_JARGON = [
    { pattern: /\bLINKS_PUBLIC_URL\b/, term: 'LINKS_PUBLIC_URL' },
    { pattern: /\bMAIL_FROM_NAME\b/, term: 'MAIL_FROM_NAME' },
    { pattern: /\bMAIL_FROM_ADDRESS\b/, term: 'MAIL_FROM_ADDRESS' },
    { pattern: /\bWireMock\b/, term: 'WireMock' },
    { pattern: /\bBYOK\b/, term: 'BYOK' },
    { pattern: /\bmailer\b/i, term: 'mailer' },
];

function jargonTerms(source) {
    const code = stripComments(source);
    const found = [];
    for (const { pattern, term } of FORBIDDEN_UI_JARGON) {
        if (pattern.test(code) && !found.includes(term)) {
            found.push(term);
        }
    }
    return found;
}

test('conventions::no_jargon_in_vue_files', () => {
    const violations = [];
    for (const file of walk('apps/hub/resources/js', '.vue')) {
        for (const term of jargonTerms(read(file))) {
            violations.push(`${file} exposes ${term}`);
        }
    }

    assert.deepEqual(
        violations,
        [],
        'Vue files must use plain user-facing copy instead of env vars, test-harness names, or transport jargon.',
    );
});

test('detector::jargon_terms', () => {
    assert.deepEqual(jargonTerms('<p>Set LINKS_PUBLIC_URL first.</p>'), ['LINKS_PUBLIC_URL']);
    assert.deepEqual(jargonTerms('<p>Uses MAIL_FROM_NAME and MAIL_FROM_ADDRESS.</p>'), [
        'MAIL_FROM_NAME',
        'MAIL_FROM_ADDRESS',
    ]);
    assert.deepEqual(jargonTerms('<Button>Run WireMock test</Button>'), ['WireMock']);
    assert.deepEqual(jargonTerms('<Button v-if="deliveryTarget === \'wiremock\'">Run test post</Button>'), []);
    assert.deepEqual(jargonTerms('<p>Uses BYOK or the app mailer.</p>'), ['BYOK', 'mailer']);
    assert.deepEqual(jargonTerms('<!-- WireMock BYOK mailer -->'), []);
});

function parseCallArguments(source, start) {
    const args = [];
    let current = '';
    let depth = 0;
    let quote = null;

    for (let index = start; index < source.length; index += 1) {
        const ch = source[index];
        if (quote) {
            current += ch;
            if (ch === '\\') {
                if (index + 1 < source.length) {
                    current += source[index + 1];
                    index += 1;
                }
                continue;
            }
            if (ch === quote) {
                quote = null;
            }
            continue;
        }
        if (ch === '"' || ch === "'" || ch === '`') {
            quote = ch;
            current += ch;
            continue;
        }
        if (ch === '(' || ch === '[' || ch === '{') {
            depth += 1;
            current += ch;
            continue;
        }
        if (ch === ')' || ch === ']' || ch === '}') {
            if (depth === 0) {
                if (ch === ')') {
                    args.push(current);
                    return args;
                }
                return null;
            }
            depth -= 1;
            current += ch;
            continue;
        }
        if (ch === ',' && depth === 0) {
            args.push(current);
            current = '';
            continue;
        }
        current += ch;
    }

    return null;
}

function identicalTranslationCalls(source) {
    const code = stripComments(source);
    const matches = [];
    const pattern = /(?:^|[^\w$.])t\s*\(/g;
    let match;

    while ((match = pattern.exec(code)) !== null) {
        const start = match.index + match[0].length;
        const args = parseCallArguments(code, start);
        if (!args) {
            continue;
        }
        const nonEmpty = args.map((arg) => arg.trim()).filter(Boolean);
        if (nonEmpty.length === 2 && nonEmpty[0] === nonEmpty[1]) {
            matches.push(`t(${nonEmpty[0]}, ${nonEmpty[1]})`);
        }
    }

    return matches;
}

test('conventions::no_identical_translation_calls', () => {
    const violations = [];
    for (const file of appVueFiles()) {
        for (const call of identicalTranslationCalls(read(file))) {
            violations.push(`${file} calls ${call}`);
        }
    }

    assert.deepEqual(
        violations,
        [],
        'Calls to t(en, es) must provide distinct localized values instead of repeating identical arguments.',
    );
});

test('detector::identical_translation_calls', () => {
    assert.deepEqual(identicalTranslationCalls('{{ t(run.status, run.status) }}'), ['t(run.status, run.status)']);
    assert.deepEqual(identicalTranslationCalls("{{ t('Submit', 'Submit') }}"), ["t('Submit', 'Submit')"]);
    assert.deepEqual(identicalTranslationCalls("{{ t(\n  'Submit',\n  'Submit',\n) }}"), ["t('Submit', 'Submit')"]);
    assert.deepEqual(identicalTranslationCalls("{{ t('Save, now', 'Guardar, ahora') }}"), []);
    assert.deepEqual(identicalTranslationCalls('{{ obj.t(x, x) }}'), []);
});

function importsVueI18n(source) {
    return /from\s+["']vue-i18n["']/.test(stripComments(source));
}

test('conventions::translated_pages_use_vue_i18n', () => {
    const missing = [];
    for (const file of walk('apps/hub/resources/js/pages', '.vue')) {
        const source = read(file);
        if (/(?<![\w$.])t\s*\(/.test(stripComments(source)) && !importsVueI18n(source)) {
            missing.push(relative(root, join(root, file)));
        }
    }

    assert.deepEqual(missing, [], 'Pages that translate copy must import useI18n from vue-i18n.');
});

test('detector::imports_vue_i18n', () => {
    assert.equal(importsVueI18n("import { useI18n } from 'vue-i18n';"), true);
    assert.equal(importsVueI18n('import { useI18n } from "vue-i18n";'), true);
    assert.equal(importsVueI18n("// import { useI18n } from 'vue-i18n';"), false);
    assert.equal(importsVueI18n("import { Button } from '@/components/ui/button';"), false);
});

function headWithoutTitle(source) {
    const templateMatch = source.match(/<template\b[^>]*>([\s\S]*)<\/template>/i);
    if (!templateMatch) {
        return false;
    }
    const template = templateMatch[1].replace(/<!--[\s\S]*?-->/g, '');
    if (!/<Head(?:\s|>|\/)/i.test(template)) {
        return false;
    }
    const pairedHeadPattern = /<Head(?:\s[^>]*)?>([\s\S]*?)<\/Head>/gi;
    let foundPaired = false;
    let match;
    while ((match = pairedHeadPattern.exec(template)) !== null) {
        foundPaired = true;
        if (!/<title(?:\s[^>]*)?>[\s\S]*?<\/title>/i.test(match[1])) {
            return true;
        }
    }
    const withoutPaired = template.replace(pairedHeadPattern, '');
    return !foundPaired || /<Head(?:\s[^>]*)?\/>/i.test(withoutPaired);
}

test('conventions::head_tags_include_title', () => {
    const violations = [];
    for (const file of appVueFiles()) {
        if (headWithoutTitle(read(file))) {
            violations.push(relative(root, join(root, file)));
        }
    }

    assert.deepEqual(
        violations,
        [],
        'Inertia <Head> tags must include an explicit <title> child element instead of self-closing <Head :title="..." />.',
    );
});

test('detector::head_without_title', () => {
    assert.equal(headWithoutTitle('<template><Head :title="title" /></template>'), true);
    assert.equal(headWithoutTitle('<template><Head><meta name="x" /></Head></template>'), true);
    assert.equal(headWithoutTitle('<template><Head><title>Page</title></Head></template>'), false);
    assert.equal(headWithoutTitle('<template><main>No head</main></template>'), false);
});
