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

/** Every folder of Inertia pages: the legacy `pages/` and each module's `presentation/pages/`. */
function pageFiles() {
    const modules = 'apps/hub/resources/js/modules';
    const modulePages = existsSync(join(root, modules))
        ? readdirSync(join(root, modules)).flatMap((module) => walk(`${modules}/${module}/presentation/pages`, '.vue'))
        : [];
    return [...walk('apps/hub/resources/js/pages', '.vue'), ...modulePages];
}

test('conventions::pages_type_their_props', () => {
    const missing = [];
    for (const file of pageFiles()) {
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

// --- Frontend rules from AGENTS.md, the inertia-frontend skill and the shadcn-vue skill -----------

const AGENTS_DOC = '.agents/AGENTS.md';
const INERTIA_DOC = '.agents/skills/inertia-frontend/SKILL.md';
const SHADCN_DOC = '.agents/skills/shadcn-vue/SKILL.md';

/** The app's own Vue and TypeScript files: everything under resources/js but the shadcn-vue primitives. */
function appSourceFiles() {
    const skipped = ['apps/hub/resources/js/components/ui/'];
    return [...walk('apps/hub/resources/js', '.vue', skipped), ...walk('apps/hub/resources/js', '.ts', skipped)];
}

/** The markup of a Vue file, without HTML comments. A TypeScript file has none. */
function templateOf(source) {
    const start = source.search(/<template[\s>]/);
    if (start === -1) {
        return '';
    }
    const end = source.lastIndexOf('</template>');
    return source.slice(start, end === -1 ? undefined : end).replace(/<!--[\s\S]*?-->/g, '');
}

/** The script of a Vue file, or the whole TypeScript file, without comments. */
function scriptOf(source) {
    if (!/<template[\s>]|<script[\s>]/.test(source)) {
        return stripComments(source);
    }
    const blocks = [...source.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/g)].map((match) => match[1]);
    return stripComments(blocks.join('\n'));
}

/** What a class rule reads: the markup and the script, comments removed. */
function codeOf(source) {
    return `${templateOf(source)}\n${scriptOf(source)}`;
}

/**
 * Every opening tag with one of the given names. The tag ends at the first `>` outside a quoted
 * attribute value, so an arrow function in a binding does not end it early.
 */
function openingTags(markup, names) {
    const tags = [];
    const pattern = new RegExp(`<(${names})(?=[\\s/>])`, 'g');
    let match;

    while ((match = pattern.exec(markup)) !== null) {
        const end = tagEnd(markup, pattern.lastIndex);
        if (end === -1) {
            break;
        }
        tags.push({
            name: match[1],
            attributes: markup.slice(pattern.lastIndex, end),
            end: end + 1,
            selfClosing: markup[end - 1] === '/',
        });
        pattern.lastIndex = end + 1;
    }

    return tags;
}

function tagEnd(markup, start) {
    let quote = null;
    for (let index = start; index < markup.length; index += 1) {
        const character = markup[index];
        if (quote) {
            if (character === quote) {
                quote = null;
            }
        } else if (character === '"' || character === "'") {
            quote = character;
        } else if (character === '>') {
            return index;
        }
    }
    return -1;
}

/** The class tokens of a class list or a class binding expression. */
function classTokens(value) {
    return value.match(/[^\s'"`,(){}]+/g) ?? [];
}

/** The class lists of a file: its class attributes and the string literals of its script. */
function classLists(source) {
    const literals = [...scriptOf(source).matchAll(/'([^'\\\n]*)'|"([^"\\\n]*)"|`([^`]*)`/g)].map(
        (match) => match[1] ?? match[2] ?? match[3],
    );
    return [...classBindings(templateOf(source)), ...literals];
}

function variantAndUtility(token) {
    const match = /^((?:[^:]+:)*)(.*)$/.exec(token);
    return { variants: match[1], utility: match[2] };
}

function countPerFile(files, counter) {
    const found = new Map();
    for (const file of files) {
        const count = counter(read(file));
        if (count > 0) {
            found.set(file, count);
        }
    }
    return found;
}

/**
 * The differences between the violations found and a baseline that only shrinks. A file missing
 * from the baseline, a file above its count and a file below its count all fail, so a fix has to
 * lower its entry in the same change.
 */
function ratchetProblems(found, baseline, advice) {
    const problems = [];
    for (const [file, count] of found) {
        const allowed = baseline[file] ?? 0;
        if (count > allowed) {
            problems.push(`${file} has ${count} violation(s) where the baseline allows ${allowed}. ${advice}`);
        }
    }
    for (const [file, allowed] of Object.entries(baseline)) {
        const count = found.get(file) ?? 0;
        if (count < allowed) {
            problems.push(
                `${file} has ${count} violation(s) left but the baseline says ${allowed}: lower its entry to ${count}, or remove it at 0. The baseline only shrinks.`,
            );
        }
    }
    return problems;
}

function assertRatchet(found, baseline, advice, convention) {
    const problems = ratchetProblems(found, baseline, advice);
    assert.deepEqual(problems, [], `${problems.join('\n')}\nConvention: ${convention}`);
}

function assertNone(found, advice, convention) {
    assertRatchet(found, {}, advice, convention);
}

test('detector::ratchet_problems', () => {
    const found = new Map([['a.vue', 2]]);
    assert.deepEqual(ratchetProblems(found, { 'a.vue': 2 }, 'fix'), []);
    assert.equal(ratchetProblems(found, {}, 'fix').length, 1, 'a new file fails');
    assert.equal(ratchetProblems(found, { 'a.vue': 1 }, 'fix').length, 1, 'a higher count fails');
    assert.equal(ratchetProblems(found, { 'a.vue': 3 }, 'fix').length, 1, 'a lower count must lower the entry');
    assert.equal(ratchetProblems(new Map(), { 'a.vue': 1 }, 'fix').length, 1, 'a fixed file leaves the list');
});

// 1. Legacy folders ---------------------------------------------------------------------------------

const { LEGACY_FOLDER_FILES } = await import('./baselines/legacy-folders.mjs');

function legacyFolderFiles() {
    const skipped = ['apps/hub/resources/js/components/ui/'];
    return ['pages', 'components', 'lib'].flatMap((folder) =>
        ['.vue', '.ts', '.js'].flatMap((extension) => walk(`apps/hub/resources/js/${folder}`, extension, skipped)),
    );
}

function legacyFolderProblems(present, frozen) {
    const problems = [];
    for (const file of present) {
        if (!frozen.includes(file)) {
            problems.push(
                `${file} is new code in a legacy folder. Put it in its domain's resources/js/modules/<module>/ layer, or in resources/js/shared/ when several modules use it.`,
            );
        }
    }
    for (const file of frozen) {
        if (!present.includes(file)) {
            problems.push(`${file} no longer exists: remove it from LEGACY_FOLDER_FILES.`);
        }
    }
    return problems;
}

test('conventions::new_code_stays_out_of_legacy_folders', () => {
    const problems = legacyFolderProblems(legacyFolderFiles(), LEGACY_FOLDER_FILES);
    assert.deepEqual(problems, [], `${problems.join('\n')}\nConvention: ${AGENTS_DOC}`);
});

test('detector::legacy_folder_problems', () => {
    assert.deepEqual(legacyFolderProblems(['lib/a.ts'], ['lib/a.ts']), []);
    assert.equal(legacyFolderProblems(['lib/a.ts', 'lib/new.ts'], ['lib/a.ts']).length, 1);
    assert.equal(legacyFolderProblems([], ['lib/a.ts']).length, 1);
});

// 3. Raw controls -----------------------------------------------------------------------------------

/** Native controls that predate the rule. This list only shrinks. */
const RAW_CONTROL_BASELINE = {
    'apps/hub/resources/js/components/newsletters/NewsletterPosts.vue': 1,
    'apps/hub/resources/js/components/newsletters/NewsletterSubscriberImport.vue': 5,
    'apps/hub/resources/js/components/newsletters/NewsletterSubscribers.vue': 3,
    'apps/hub/resources/js/modules/auth/presentation/components/AuthField.vue': 1,
    'apps/hub/resources/js/modules/ideas/presentation/components/IdeaCard.vue': 1,
    'apps/hub/resources/js/modules/ideas/presentation/components/TemplateCard.vue': 1,
    'apps/hub/resources/js/modules/social/presentation/components/CalendarPostBody.vue': 1,
    'apps/hub/resources/js/modules/social/presentation/components/CalendarPostReschedule.vue': 1,
    'apps/hub/resources/js/modules/social/presentation/components/ComposerChannelPicker.vue': 1,
    'apps/hub/resources/js/modules/social/presentation/components/ComposerChannelSummary.vue': 1,
    'apps/hub/resources/js/modules/social/presentation/components/ComposerWhenPicker.vue': 2,
    'apps/hub/resources/js/modules/social/presentation/components/MediaLibrary.vue': 2,
    'apps/hub/resources/js/modules/social/presentation/components/MonthDayCell.vue': 1,
    'apps/hub/resources/js/modules/social/presentation/components/PublishingPostCard.vue': 2,
    'apps/hub/resources/js/modules/social/presentation/components/PublishingQueue.vue': 1,
    'apps/hub/resources/js/modules/social/presentation/components/PublishingWeekCalendar.vue': 2,
    'apps/hub/resources/js/modules/social/presentation/components/SidebarChannels.vue': 1,
    'apps/hub/resources/js/pages/Links.vue': 6,
    'apps/hub/resources/js/pages/NewsletterPublic.vue': 2,
    'apps/hub/resources/js/pages/Newsletters.vue': 1,
    'apps/hub/resources/js/shared/components/MediaAttachments.vue': 2,
    'apps/hub/resources/js/shared/components/MediaPickerDialog.vue': 3,
};

function rawControlCount(source) {
    return openingTags(templateOf(source), 'button|input|select|textarea').filter(
        ({ name, attributes }) => !(name === 'input' && /(?:^|\s)type\s*=\s*["']hidden["']/.test(attributes)),
    ).length;
}

test('conventions::use_ui_components_instead_of_raw_controls', () => {
    assertRatchet(
        countPerFile(appVueFiles(), rawControlCount),
        RAW_CONTROL_BASELINE,
        'Use Button, Input, NativeSelect/Select, Textarea, Checkbox or Switch from @/components/ui instead of a raw <button>, <input>, <select> or <textarea>; a hidden input may stay.',
        INERTIA_DOC,
    );
});

test('detector::raw_control_count', () => {
    assert.equal(rawControlCount('<template><button type="button">Go</button></template>'), 1);
    assert.equal(rawControlCount('<template><input v-model="x" @keyup="() => go()" /></template>'), 1);
    assert.equal(rawControlCount('<template><select></select><textarea /></template>'), 2);
    assert.equal(rawControlCount('<template><input type="hidden" name="token" :value="t" /></template>'), 0);
    assert.equal(rawControlCount('<template><Button>Go</Button><Input /></template>'), 0);
    assert.equal(rawControlCount('<template><!-- <button>Go</button> --></template>'), 0);
});

// 4. reka-ui stays behind components/ui -------------------------------------------------------------

function rekaValueImportCount(source) {
    const imports = [
        ...scriptOf(source).matchAll(/import\s+([^'";]*?)\s*from\s*['"]reka-ui['"]|import\s*['"]reka-ui['"]/g),
    ];
    return imports.filter(([, clause]) => {
        if (clause === undefined) {
            return true;
        }
        if (/^type\s/.test(clause)) {
            return false;
        }
        const named = /^\{([^}]*)\}$/.exec(clause.trim())?.[1];
        const items = named
            ?.split(',')
            .map((item) => item.trim())
            .filter(Boolean);
        return !(items && items.length > 0 && items.every((item) => /^type\s/.test(item)));
    }).length;
}

test('conventions::ui_primitives_stay_in_components_ui', () => {
    assertNone(
        countPerFile(appSourceFiles(), rekaValueImportCount),
        'Import the shadcn-vue wrapper from @/components/ui/<component> instead of reka-ui; add the component with the shadcn-vue CLI if it is missing. `import type` from reka-ui is fine.',
        AGENTS_DOC,
    );
});

test('detector::reka_value_import_count', () => {
    assert.equal(rekaValueImportCount("import { DialogRoot } from 'reka-ui';"), 1);
    assert.equal(rekaValueImportCount("import { useForwardProps, type DateValue } from 'reka-ui';"), 1);
    assert.equal(rekaValueImportCount("import type { DateValue } from 'reka-ui';"), 0);
    assert.equal(rekaValueImportCount("import { type DateValue } from 'reka-ui';"), 0);
    assert.equal(rekaValueImportCount("// import { DialogRoot } from 'reka-ui';"), 0);
});

// 5–9. Tailwind class rules -------------------------------------------------------------------------

/** `space-*` utilities that predate the rule. This list only shrinks. */
const SPACE_UTILITY_BASELINE = {
    'apps/hub/resources/js/pages/Feedback.vue': 1,
    'apps/hub/resources/js/pages/PlatformAdmin.vue': 2,
};

function spaceUtilityCount(source) {
    return countMatches(codeOf(source), /(?<![\w-])-?space-[xy]-(?!reverse)/g);
}

test('conventions::no_space_utilities', () => {
    assertRatchet(
        countPerFile(appSourceFiles(), spaceUtilityCount),
        SPACE_UTILITY_BASELINE,
        'Replace space-x-*/space-y-* with flex + gap-* (flex flex-col gap-* for a vertical stack).',
        SHADCN_DOC,
    );
});

test('detector::space_utility_count', () => {
    assert.equal(spaceUtilityCount('<template><div class="space-y-4"></div></template>'), 1);
    assert.equal(spaceUtilityCount('<template><div class="md:space-x-2"></div></template>'), 1);
    assert.equal(spaceUtilityCount('<template><div class="flex flex-col gap-4"></div></template>'), 0);
    assert.equal(spaceUtilityCount('<template><div class="whitespace-nowrap"></div></template>'), 0);
});

/** Values that also exist as a `size-*` utility. */
const SIZE_VALUE = /^(?:\d+(?:\.\d+)?|\d+\/\d+|px|full|auto|min|max|fit|\[[^\]]+\])$/;

function equalDimensionCount(source) {
    let count = 0;
    for (const list of classLists(source)) {
        const axes = new Map();
        for (const token of classTokens(list)) {
            const { variants, utility } = variantAndUtility(token);
            const match = /^([wh])-(.+)$/.exec(utility);
            if (match && SIZE_VALUE.test(match[2])) {
                const key = `${variants}${match[2]}`;
                axes.set(key, (axes.get(key) ?? '') + match[1]);
            }
        }
        count += [...axes.values()].filter((axis) => axis.includes('w') && axis.includes('h')).length;
    }
    return count;
}

test('conventions::size_utility_for_equal_dimensions', () => {
    assertNone(
        countPerFile(appSourceFiles(), equalDimensionCount),
        'Replace a matching w-N h-N pair with size-N.',
        SHADCN_DOC,
    );
});

test('detector::equal_dimension_count', () => {
    assert.equal(equalDimensionCount('<template><span class="h-4 w-4"></span></template>'), 1);
    assert.equal(equalDimensionCount("<template><span :class=\"cn('w-10', open && 'h-10')\"></span></template>"), 1);
    assert.equal(equalDimensionCount("<script setup>const icon = 'w-[18px] h-[18px]';</script>"), 1);
    assert.equal(equalDimensionCount('<template><span class="size-4"></span></template>'), 0);
    assert.equal(equalDimensionCount('<template><span class="h-4 w-6 max-w-4"></span></template>'), 0);
    assert.equal(equalDimensionCount('<template><span class="md:w-4 h-4"></span></template>'), 0);
});

function manualTruncateCount(source) {
    let count = 0;
    for (const list of classLists(source)) {
        const byVariant = new Map();
        for (const token of classTokens(list)) {
            const { variants, utility } = variantAndUtility(token);
            byVariant.set(variants, [...(byVariant.get(variants) ?? []), utility]);
        }
        for (const utilities of byVariant.values()) {
            if (['overflow-hidden', 'text-ellipsis', 'whitespace-nowrap'].every((name) => utilities.includes(name))) {
                count += 1;
            }
        }
    }
    return count;
}

test('conventions::truncate_shorthand', () => {
    assertNone(
        countPerFile(appSourceFiles(), manualTruncateCount),
        'Replace overflow-hidden text-ellipsis whitespace-nowrap with truncate.',
        SHADCN_DOC,
    );
});

test('detector::manual_truncate_count', () => {
    assert.equal(
        manualTruncateCount('<template><p class="overflow-hidden text-ellipsis whitespace-nowrap"></p></template>'),
        1,
    );
    assert.equal(manualTruncateCount('<template><p class="truncate"></p></template>'), 0);
    assert.equal(manualTruncateCount('<template><p class="overflow-hidden whitespace-nowrap"></p></template>'), 0);
});

/** Manual `dark:` colours that predate the rule. This list only shrinks. */
const DARK_OVERRIDE_BASELINE = {
    'apps/hub/resources/js/modules/ideas/domain/board.ts': 8,
    'apps/hub/resources/js/modules/social/presentation/components/ComposerEditor.vue': 1,
    'apps/hub/resources/js/pages/NewsletterCampaignReview.vue': 8,
};

/**
 * A `dark:` variant on a colour utility. Sizes, widths, sides and alignments (`dark:text-sm`,
 * `dark:border-0`) are not colours.
 */
const DARK_COLOR_OVERRIDE =
    /(?<![\w-])dark:(?:[\w-]+:)*!?(?:bg|text|border|ring|from|to|via|fill|stroke)-(?!\d|[xytblrse](?:-|\b)|(?:xs|sm|base|lg|\d?xl|left|center|right|justify|start|end|inset|solid|dashed|dotted|double|none)\b)/g;

function darkOverrideCount(source) {
    return countMatches(codeOf(source), DARK_COLOR_OVERRIDE);
}

test('conventions::no_manual_dark_color_overrides', () => {
    assertRatchet(
        countPerFile(appSourceFiles(), darkOverrideCount),
        DARK_OVERRIDE_BASELINE,
        'Drop the dark: colour override and use a semantic token (bg-background, text-muted-foreground, border-border, …) that already adapts to dark mode.',
        SHADCN_DOC,
    );
});

test('detector::dark_override_count', () => {
    assert.equal(darkOverrideCount('<template><p class="dark:text-amber-300"></p></template>'), 1);
    assert.equal(darkOverrideCount('<template><p class="dark:hover:bg-sky-950/40"></p></template>'), 1);
    assert.equal(darkOverrideCount("<script setup>const tone = 'dark:border-amber-700';</script>"), 1);
    assert.equal(darkOverrideCount('<template><p class="dark:text-sm dark:border-0"></p></template>'), 0);
    assert.equal(darkOverrideCount('<template><p class="text-muted-foreground"></p></template>'), 0);
});

/** Palette colours that predate the rule. This list only shrinks. */
const PALETTE_COLOR_BASELINE = {
    'apps/hub/resources/js/modules/ideas/domain/board.ts': 24,
    'apps/hub/resources/js/pages/NewsletterCampaignReview.vue': 16,
};

/**
 * A Tailwind palette colour. `black` and `white` are left out on purpose: a scrim such as
 * `bg-black/50` or a contrast overlay has no semantic token.
 */
const PALETTE_COLOR =
    /(?<![\w-])(?:bg|text|border|ring|fill|stroke|from|to|via|outline|decoration|divide|placeholder|caret|accent|shadow)-(?:slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-\d{2,3}\b/g;

function paletteColorCount(source) {
    return countMatches(codeOf(source), PALETTE_COLOR);
}

test('conventions::semantic_colors_only', () => {
    assertRatchet(
        countPerFile(appSourceFiles(), paletteColorCount),
        PALETTE_COLOR_BASELINE,
        'Use a semantic colour (bg-primary, text-muted-foreground, bg-destructive, …) or a theme token from resources/css/app.css instead of a Tailwind palette colour such as bg-blue-500.',
        SHADCN_DOC,
    );
});

test('detector::palette_color_count', () => {
    assert.equal(paletteColorCount('<template><p class="bg-blue-500 text-amber-900"></p></template>'), 2);
    assert.equal(paletteColorCount('<template><p class="hover:border-sky-300/50"></p></template>'), 1);
    assert.equal(paletteColorCount('<template><div class="bg-black/50 text-white"></div></template>'), 0);
    assert.equal(paletteColorCount('<template><p class="bg-primary text-muted-foreground"></p></template>'), 0);
});

// 10–14. Component composition ----------------------------------------------------------------------

const OVERLAY_CONTENT =
    '(?:Dialog|AlertDialog|Sheet|Drawer|Popover|DropdownMenu|Select|Tooltip|HoverCard|ContextMenu)Content';

function overlayZIndexCount(source) {
    return openingTags(templateOf(source), OVERLAY_CONTENT).filter(({ attributes }) =>
        classBindings(attributes).some((value) =>
            classTokens(value).some((token) => /^!?-?z-/.test(variantAndUtility(token).utility)),
        ),
    ).length;
}

test('conventions::overlays_skip_manual_z_index', () => {
    assertNone(
        countPerFile(appVueFiles(), overlayZIndexCount),
        'Remove the z-* class from the overlay content; Dialog, Sheet, Popover and the other overlays stack themselves.',
        SHADCN_DOC,
    );
});

test('detector::overlay_z_index_count', () => {
    assert.equal(
        overlayZIndexCount('<template><DialogContent class="z-50 sm:max-w-md"></DialogContent></template>'),
        1,
    );
    assert.equal(overlayZIndexCount('<template><PopoverContent :class="cn(\'z-[60]\')" /></template>'), 1);
    assert.equal(overlayZIndexCount('<template><DialogContent class="sm:max-w-md"></DialogContent></template>'), 0);
    assert.equal(overlayZIndexCount('<template><div class="z-10"></div></template>'), 0);
});

function legacyFormImportCount(source) {
    return countMatches(scriptOf(source), /(?:from|import)\s*\(?\s*['"]@\/components\/ui\/form(?:\/[^'"]*)?['"]/g);
}

test('conventions::no_legacy_form_components', () => {
    assertNone(
        countPerFile(appSourceFiles(), legacyFormImportCount),
        'Build the form with Inertia <Form> or useForm and the Field, FieldGroup and FieldError components instead of the legacy @/components/ui/form components.',
        SHADCN_DOC,
    );
});

test('detector::legacy_form_import_count', () => {
    assert.equal(legacyFormImportCount("import { FormField } from '@/components/ui/form';"), 1);
    assert.equal(legacyFormImportCount("import { Field } from '@/components/ui/field';"), 0);
});

function loadingButtonCount(source) {
    return openingTags(templateOf(source), 'Button').filter(({ attributes }) =>
        /(?:^|\s)(?::|v-bind:)?(?:is-pending|isPending|is-loading|isLoading|loading)(?=[\s=/]|$)/.test(
            attributeNames(attributes),
        ),
    ).length;
}

/** The attributes of a tag with their values blanked, so an expression cannot pass for a name. */
function attributeNames(attributes) {
    return attributes.replace(/"[^"]*"|'[^']*'/g, '""');
}

test('conventions::buttons_have_no_loading_props', () => {
    assertNone(
        countPerFile(appVueFiles(), loadingButtonCount),
        'Button has no loading prop: render a Spinner inside it and set :disabled while the request runs.',
        SHADCN_DOC,
    );
});

test('detector::loading_button_count', () => {
    assert.equal(loadingButtonCount('<template><Button :loading="busy">Save</Button></template>'), 1);
    assert.equal(loadingButtonCount('<template><Button is-pending>Save</Button></template>'), 1);
    assert.equal(loadingButtonCount('<template><Button :disabled="busy"><Spinner />Save</Button></template>'), 0);
    assert.equal(loadingButtonCount('<template><Button :disabled="busy || loading">Save</Button></template>'), 0);
});

/**
 * Hand-made separators that predate the rule. This list only shrinks. The week calendar draws its
 * current-time marker as a bordered, absolutely positioned div.
 */
const HANDMADE_SEPARATOR_BASELINE = {
    'apps/hub/resources/js/modules/social/presentation/components/PublishingWeekCalendar.vue': 1,
};

function handmadeSeparatorOrSkeletonCount(source) {
    const markup = templateOf(source);
    const rules = openingTags(markup, 'hr').length;
    const lines = [...markup.matchAll(/<div\b((?:[^>"']|"[^"]*"|'[^']*')*?)\s*(?:\/>|>\s*<\/div>)/g)].filter(
        ([, attributes]) =>
            classBindings(attributes).some((value) =>
                classTokens(value).some((token) => /^border-[tb](?:-\d+)?$/.test(variantAndUtility(token).utility)),
            ),
    ).length;
    return rules + lines + countMatches(codeOf(source), /(?<![\w-])animate-pulse\b/g);
}

test('conventions::separators_and_skeletons_from_ui', () => {
    assertRatchet(
        countPerFile(appSourceFiles(), handmadeSeparatorOrSkeletonCount),
        HANDMADE_SEPARATOR_BASELINE,
        'Use Separator from @/components/ui/separator instead of <hr> or an empty bordered <div>, and Skeleton from @/components/ui/skeleton instead of animate-pulse.',
        SHADCN_DOC,
    );
});

test('detector::handmade_separator_or_skeleton_count', () => {
    assert.equal(handmadeSeparatorOrSkeletonCount('<template><hr class="my-4" /></template>'), 1);
    assert.equal(handmadeSeparatorOrSkeletonCount('<template><div class="border-t"></div></template>'), 1);
    assert.equal(handmadeSeparatorOrSkeletonCount('<template><div class="my-2 border-b" /></template>'), 1);
    assert.equal(handmadeSeparatorOrSkeletonCount('<template><div class="h-4 animate-pulse"></div></template>'), 1);
    assert.equal(handmadeSeparatorOrSkeletonCount('<template><div class="border-t pt-4"><p>x</p></div></template>'), 0);
    assert.equal(handmadeSeparatorOrSkeletonCount('<template><Separator /><Skeleton class="h-4" /></template>'), 0);
});

/** Sized icons inside buttons that predate the rule. This list only shrinks. */
const SIZED_BUTTON_ICON_BASELINE = {
    'apps/hub/resources/js/components/dashboard/WorkspaceTour.vue': 1,
};

function lucideIcons(source) {
    return [...scriptOf(source).matchAll(/import\s*\{([^}]*)\}\s*from\s*['"]@lucide\/vue['"]/g)].flatMap(([, names]) =>
        names
            .split(',')
            .map((name) => name.trim().replace(/^type\s+/, ''))
            .filter(Boolean)
            .map((name) => name.split(/\s+as\s+/).at(-1)),
    );
}

/** The inner markup of every outermost `<Button>…</Button>`. */
function buttonBodies(markup) {
    const bodies = [];
    const pattern = /<Button(?=[\s/>])|<\/Button>/g;
    let depth = 0;
    let start = -1;
    let match;

    while ((match = pattern.exec(markup)) !== null) {
        if (match[0] === '</Button>') {
            depth -= 1;
            if (depth === 0 && start !== -1) {
                bodies.push(markup.slice(start, match.index));
                start = -1;
            }
            continue;
        }
        const end = tagEnd(markup, pattern.lastIndex);
        if (end === -1 || markup[end - 1] === '/') {
            continue;
        }
        depth += 1;
        if (depth === 1) {
            start = end + 1;
        }
        pattern.lastIndex = end + 1;
    }

    return bodies;
}

function sizedButtonIconCount(source) {
    const icons = lucideIcons(source);
    if (icons.length === 0) {
        return 0;
    }
    return buttonBodies(templateOf(source))
        .flatMap((body) => openingTags(body, icons.join('|')))
        .filter(({ attributes }) =>
            classBindings(attributes).some((value) =>
                classTokens(value).some((token) => /^(?:size|w|h)-/.test(variantAndUtility(token).utility)),
            ),
        ).length;
}

test('conventions::icons_in_buttons_carry_no_size_classes', () => {
    assertRatchet(
        countPerFile(appVueFiles(), sizedButtonIconCount),
        SIZED_BUTTON_ICON_BASELINE,
        'Remove size-*/w-*/h-* from the icon inside the Button; Button sizes its icons itself.',
        SHADCN_DOC,
    );
});

test('detector::sized_button_icon_count', () => {
    const script = "<script setup>import { Plus, X as Close } from '@lucide/vue';</script>";
    assert.equal(sizedButtonIconCount(`${script}<template><Button><Plus class="size-4" />Add</Button></template>`), 1);
    assert.equal(sizedButtonIconCount(`${script}<template><Button><Close class="h-4 w-4" /></Button></template>`), 1);
    assert.equal(
        sizedButtonIconCount(`${script}<template><Button><Plus data-icon="inline-start" />Add</Button></template>`),
        0,
    );
    assert.equal(sizedButtonIconCount(`${script}<template><Plus class="size-4" /><Button>Add</Button></template>`), 0);
});

// 15. Request errors --------------------------------------------------------------------------------

/** Files that still show the untranslated `message()` of workspace-requests. This list only shrinks. */
const UNTRANSLATED_REQUEST_ERROR_BASELINE = {
    'apps/hub/resources/js/components/dashboard/CreateWorkspaceDialog.vue': 1,
    'apps/hub/resources/js/components/dashboard/DashboardSidebar.vue': 1,
    'apps/hub/resources/js/modules/auth/presentation/pages/Register.vue': 1,
    'apps/hub/resources/js/pages/Links.vue': 1,
    'apps/hub/resources/js/pages/Workspaces/Archived.vue': 1,
    'apps/hub/resources/js/pages/Workspaces/Index.vue': 1,
    'apps/hub/resources/js/pages/Workspaces/Settings.vue': 1,
};

function untranslatedRequestErrorCount(source) {
    return [...scriptOf(source).matchAll(/import\s*\{([^}]*)\}\s*from\s*['"]([^'"]+)['"]/g)].filter(
        ([, names, specifier]) =>
            /(?:^@\/lib|(?:^|\/)lib|^\.)\/workspace-requests(?:\.ts)?$/.test(specifier) &&
            /(?:^|,)\s*message(?:\s+as\s+[\w$]+)?\s*(?:,|$)/.test(names),
    ).length;
}

test('conventions::request_errors_are_translated', () => {
    assertRatchet(
        countPerFile(appSourceFiles(), untranslatedRequestErrorCount),
        UNTRANSLATED_REQUEST_ERROR_BASELINE,
        'message() from @/lib/workspace-requests returns hard-coded English. Show request errors through the translated helpers in @/lib/request-errors (or modules/ideas/application/useRequestErrors.ts inside the ideas module) instead.',
        AGENTS_DOC,
    );
});

test('detector::untranslated_request_error_count', () => {
    assert.equal(untranslatedRequestErrorCount("import { message, post } from '@/lib/workspace-requests';"), 1);
    assert.equal(untranslatedRequestErrorCount("import { message as text } from '../../lib/workspace-requests';"), 1);
    assert.equal(untranslatedRequestErrorCount("import { post, RequestError } from '@/lib/workspace-requests';"), 0);
    assert.equal(untranslatedRequestErrorCount("import { message } from '@/lib/other';"), 0);
});

const FRONTEND_MODULES_DOC = 'docs/architecture/frontend-modules.md';

/**
 * Raw fetch() calls that predate the rule: server calls belong to a module's infrastructure/
 * adapter. This list only shrinks: lower or remove an entry when its file moves the call behind an
 * adapter.
 */
const RAW_FETCH_BASELINE = {
    'apps/hub/resources/js/components/newsletters/NewsletterSubscriberImport.vue': 4,
    'apps/hub/resources/js/components/newsletters/workspace.ts': 1,
    'apps/hub/resources/js/lib/workspace-requests.ts': 1,
    'apps/hub/resources/js/modules/ideas/application/useIdeaBoard.ts': 1,
    'apps/hub/resources/js/modules/social/presentation/components/MediaLibrary.vue': 2,
    'apps/hub/resources/js/modules/social/presentation/components/MediaMergeDialog.vue': 1,
    'apps/hub/resources/js/shared/components/MediaPickerDialog.vue': 2,
    'apps/hub/resources/js/shared/media.ts': 1,
};

function rawFetchCount(source) {
    return [...stripComments(scriptOf(source)).matchAll(/(?<![.\w$])fetch\s*\(/g)].length;
}

test('conventions::server_calls_live_in_infrastructure', () => {
    const files = appSourceFiles().filter((file) => !/\/(?:modules\/[^/]+|shared)\/infrastructure\//.test(file));
    assertRatchet(
        countPerFile(files, rawFetchCount),
        RAW_FETCH_BASELINE,
        'Call the server from an adapter in modules/<module>/infrastructure/ (or shared/infrastructure/) and use it from application/, instead of a raw fetch() that repeats the CSRF header, Accept header and error handling.',
        FRONTEND_MODULES_DOC,
    );
});

test('detector::raw_fetch_count', () => {
    assert.equal(rawFetchCount("const response = await fetch('/media', { method: 'POST' });"), 1);
    assert.equal(rawFetchCount('<script setup lang="ts">\nawait fetch(url);\n</script>'), 1);
    assert.equal(rawFetchCount('// fetch(url)\nrouter.reload();\nqueryClient.fetch(key);\nrefetch();'), 0);
});
