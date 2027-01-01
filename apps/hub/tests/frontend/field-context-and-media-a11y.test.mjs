import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';
import { computed, createRenderer, defineComponent, h, inject, nextTick, provide, ref, useId, watchEffect } from 'vue';
import {
    createFieldContext,
    FIELD_CONTEXT_KEY,
    mergeDescribedBy,
    useFieldDescribedBy,
} from '../../resources/js/components/ui/field/context.ts';

function source(path) {
    const file = readFileSync(new URL(path, import.meta.url), 'utf8');
    if (String(path).endsWith('.vue')) assert.deepEqual(parse(file).errors, []);
    return file;
}

/** Minimal in-memory Vue renderer for testing provide/inject, watchEffect cleanup, and attributes. */
function mountInMemory(rootComponent) {
    const createNode = (tag) => ({
        tag,
        props: {},
        children: [],
        parent: null,
        text: '',
    });

    const { createApp } = createRenderer({
        patchProp(el, key, _prevValue, nextValue) {
            if (nextValue === undefined || nextValue === null) {
                delete el.props[key];
            } else {
                el.props[key] = nextValue;
            }
        },
        insert(child, parent, anchor) {
            child.parent = parent;
            const index = anchor ? parent.children.indexOf(anchor) : -1;
            if (index >= 0) {
                parent.children.splice(index, 0, child);
            } else {
                parent.children.push(child);
            }
        },
        remove(child) {
            if (!child.parent) return;
            const index = child.parent.children.indexOf(child);
            if (index >= 0) child.parent.children.splice(index, 1);
            child.parent = null;
        },
        createElement: createNode,
        createText: (text) => ({ tag: '#text', props: {}, children: [], parent: null, text }),
        createComment: (text) => ({ tag: '#comment', props: {}, children: [], parent: null, text }),
        setText(node, text) {
            node.text = text;
        },
        setElementText(el, text) {
            el.children = [];
            el.text = text;
        },
        parentNode: (node) => node.parent,
        nextSibling(node) {
            if (!node.parent) return null;
            const index = node.parent.children.indexOf(node);
            return index >= 0 ? (node.parent.children[index + 1] ?? null) : null;
        },
    });

    const root = createNode('root');
    const app = createApp(rootComponent);
    app.mount(root);

    function findAll(predicate, node = root, acc = []) {
        if (predicate(node)) acc.push(node);
        for (const child of node.children) findAll(predicate, child, acc);
        return acc;
    }

    return { root, app, findAll };
}

test('field context merges, deduplicates, and cleans up error and description IDs', () => {
    const ctx = createFieldContext('field-1');

    assert.equal(ctx.errorId, 'field-1-error');
    assert.equal(ctx.descriptionId, 'field-1-description');
    assert.equal(mergeDescribedBy(undefined, ctx.errorIds.value, ctx.descriptionIds.value), undefined);

    ctx.registerDescription(ctx.descriptionId);
    assert.equal(mergeDescribedBy(undefined, ctx.errorIds.value, ctx.descriptionIds.value), 'field-1-description');

    ctx.registerError(ctx.errorId);
    assert.equal(
        mergeDescribedBy(undefined, ctx.errorIds.value, ctx.descriptionIds.value),
        'field-1-error field-1-description',
    );

    // Explicit caller-supplied IDs deduplicate cleanly (e.g., PublishingPreferences.vue).
    ctx.registerError('posting-time-zone-error');
    ctx.registerDescription('posting-time-zone-help');
    assert.equal(
        mergeDescribedBy(
            'posting-time-zone-error posting-time-zone-help',
            ['posting-time-zone-error'],
            ['posting-time-zone-help'],
        ),
        'posting-time-zone-error posting-time-zone-help',
    );

    // Reference-counted unregister removes IDs only when all registrations are gone.
    ctx.registerError(ctx.errorId);
    ctx.unregisterError(ctx.errorId);
    assert.ok(ctx.errorIds.value.includes('field-1-error'));
    ctx.unregisterError(ctx.errorId);
    assert.ok(!ctx.errorIds.value.includes('field-1-error'));
});

test('nested Field contexts isolate errors and dynamic error toggling omits dangling aria-describedby', async () => {
    const TestField = defineComponent({
        setup(_props, { slots }) {
            provide(FIELD_CONTEXT_KEY, createFieldContext(useId()));
            return () => h('fieldset', { 'data-slot': 'field' }, slots.default?.());
        },
    });

    const TestInput = defineComponent({
        props: {
            id: { type: String, required: true },
            explicitDescribedBy: { type: String, default: undefined },
        },
        setup(props) {
            const describedBy = useFieldDescribedBy(() => props.explicitDescribedBy);
            return () => h('input', { id: props.id, 'aria-describedby': describedBy.value });
        },
    });

    const TestError = defineComponent({
        props: {
            id: { type: String, default: undefined },
            message: { type: String, default: '' },
        },
        setup(props) {
            const ctx = inject(FIELD_CONTEXT_KEY, null);
            const resolvedId = computed(() => props.id ?? ctx?.errorId);
            const isRendered = computed(() => Boolean(props.message));
            watchEffect((onCleanup) => {
                if (!ctx || !isRendered.value || !resolvedId.value) return;
                const id = resolvedId.value;
                ctx.registerError(id);
                onCleanup(() => ctx.unregisterError(id));
            });
            return () => (isRendered.value ? h('div', { id: resolvedId.value, role: 'alert' }, props.message) : null);
        },
    });

    const TestDescription = defineComponent({
        props: { id: { type: String, default: undefined } },
        setup(props, { slots }) {
            const ctx = inject(FIELD_CONTEXT_KEY, null);
            const resolvedId = computed(() => props.id ?? ctx?.descriptionId);
            watchEffect((onCleanup) => {
                if (!ctx || !resolvedId.value) return;
                const id = resolvedId.value;
                ctx.registerDescription(id);
                onCleanup(() => ctx.unregisterDescription(id));
            });
            return () => h('p', { id: resolvedId.value, 'data-slot': 'field-description' }, slots.default?.());
        },
    });

    const outerError = ref('');
    const innerError = ref('');
    const prefError = ref('');

    const { findAll, app } = mountInMemory(
        defineComponent({
            setup() {
                return () =>
                    h('div', [
                        // Outer field with nested inner field (mirrors NewsletterAppearance.vue)
                        h(TestField, null, {
                            default: () => [
                                h(TestField, null, {
                                    default: () => [
                                        h(TestInput, { id: 'inner-input' }),
                                        innerError.value ? h(TestError, { message: innerError.value }) : null,
                                    ],
                                }),
                                outerError.value ? h(TestError, { message: outerError.value }) : null,
                            ],
                        }),
                        // Explicit IDs + explicit aria-describedby (mirrors PublishingPreferences.vue)
                        h(TestField, null, {
                            default: () => [
                                h(TestInput, {
                                    id: 'pref-input',
                                    explicitDescribedBy: prefError.value
                                        ? 'posting-time-zone-error'
                                        : 'posting-time-zone-help',
                                }),
                                h(TestDescription, { id: 'posting-time-zone-help' }, { default: () => 'Help' }),
                                prefError.value
                                    ? h(TestError, { id: 'posting-time-zone-error', message: prefError.value })
                                    : null,
                            ],
                        }),
                    ]);
            },
        }),
    );

    const byId = (id) => findAll((node) => node.props.id === id)[0];

    // Valid field with no description omits aria-describedby.
    assert.equal(byId('inner-input').props['aria-describedby'], undefined);

    // Outer error must NOT leak onto inner nested Field's input.
    outerError.value = 'Outer accent error';
    await nextTick();
    assert.equal(byId('inner-input').props['aria-describedby'], undefined);

    // Inner error links inner input to inner FieldError's exact id.
    innerError.value = 'Inner field error';
    await nextTick();
    const innerDescribedBy = byId('inner-input').props['aria-describedby'];
    assert.ok(innerDescribedBy, 'inner input should link to its rendered FieldError');
    const matchingErrorNode = byId(innerDescribedBy);
    assert.ok(matchingErrorNode, 'aria-describedby must reference an existing DOM node');
    assert.equal(matchingErrorNode.props.role, 'alert');

    // Clearing inner error removes aria-describedby cleanly (no dangling ID).
    innerError.value = '';
    await nextTick();
    assert.equal(byId('inner-input').props['aria-describedby'], undefined);

    // PublishingPreferences-style explicit IDs deduplicate cleanly in both valid and error states.
    assert.equal(byId('pref-input').props['aria-describedby'], 'posting-time-zone-help');
    prefError.value = 'Invalid time zone';
    await nextTick();
    assert.equal(byId('pref-input').props['aria-describedby'], 'posting-time-zone-error posting-time-zone-help');

    app.unmount();
});

test('shared field and control primitives wire FieldContext and aria-describedby', () => {
    const field = source('../../resources/js/components/ui/field/Field.vue');
    const fieldError = source('../../resources/js/components/ui/field/FieldError.vue');
    const fieldDescription = source('../../resources/js/components/ui/field/FieldDescription.vue');
    const input = source('../../resources/js/components/ui/input/Input.vue');
    const textarea = source('../../resources/js/components/ui/textarea/Textarea.vue');
    const nativeSelect = source('../../resources/js/components/ui/native-select/NativeSelect.vue');

    assert.match(field, /provide\(FIELD_CONTEXT_KEY,\s*createFieldContext\(useId\(\)\)\)/);
    assert.match(fieldError, /:id="resolvedId"/);
    assert.match(fieldError, /fieldContext\.registerError\(id\)/);
    assert.match(fieldError, /fieldContext\.unregisterError\(id\)/);
    assert.match(fieldDescription, /:id="resolvedId"/);
    assert.match(fieldDescription, /fieldContext\.registerDescription\(id\)/);
    assert.match(fieldDescription, /fieldContext\.unregisterDescription\(id\)/);

    for (const control of [input, textarea, nativeSelect]) {
        assert.match(control, /useFieldDescribedBy/);
        assert.match(control, /:aria-describedby="describedBy"/);
    }
});

test('newsletter domain, sending, and posts forms use shared field primitives with aria-invalid', () => {
    const domains = source('../../resources/js/components/newsletters/NewsletterDomains.vue');
    const sending = source('../../resources/js/components/newsletters/NewsletterSending.vue');
    const posts = source('../../resources/js/components/newsletters/NewsletterPosts.vue');

    assert.doesNotMatch(domains, /<select\b/);
    assert.match(
        domains,
        /<NativeSelect[\s\S]*?id="newsletter-domain-region"[\s\S]*?:aria-invalid="Boolean\(errors\.region\)"/,
    );

    assert.doesNotMatch(sending, /<select\b/);
    assert.match(
        sending,
        /<NativeSelect[\s\S]*?id="sender-domain"[\s\S]*?:aria-invalid="Boolean\(errors\.domain_id\)"/,
    );

    assert.doesNotMatch(posts, /<input\b/);
    assert.doesNotMatch(posts, /<textarea\b/);
    assert.match(
        posts,
        /<Field\b[\s\S]*?<FieldLabel[\s\S]*?<Input[\s\S]*?:aria-invalid="Boolean\(campaignForm\.errors\.subject\)"[\s\S]*?<FieldError/,
    );
    assert.match(
        posts,
        /<Field\b[\s\S]*?<FieldLabel[\s\S]*?<Textarea[\s\S]*?:aria-invalid="Boolean\(campaignBodyError \|\| campaignForm\.errors\.body\)"[\s\S]*?<FieldError/,
    );
});

test('MediaLibrary removes the hidden file input from the tab order and drops peer focus classes', () => {
    const mediaLibrary = source('../../resources/js/modules/social/presentation/components/MediaLibrary.vue');

    assert.match(mediaLibrary, /<input[\s\S]*?:id="uploadInputId"[\s\S]*?tabindex="-1"[\s\S]*?type="file"/);
    assert.doesNotMatch(mediaLibrary, /\bsr-only peer\b/);
    assert.doesNotMatch(mediaLibrary, /peer-focus-visible:/);
});

test('MediaPickerDialog gives every Unsplash photo tile a non-empty accessible name and hides the order badge', () => {
    const picker = source('../../resources/js/shared/components/MediaPickerDialog.vue');

    assert.match(picker, /function photoLabel\(photo: StockPhoto\): string/);
    assert.match(picker, /photo\.description\?\.trim\(\)/);
    assert.match(picker, /t\('common\.media\.picker\.photoBy'/);
    assert.match(picker, /t\('common\.media\.picker\.unsplashPhoto'\)/);
    assert.match(picker, /<img :src="photo\.thumb" alt="" class="size-full object-cover" loading="lazy" \/>/);
    assert.match(picker, /<span class="sr-only">\{\{ photoLabel\(photo\) \}\}<\/span>/);
    assert.match(
        picker,
        /v-else-if="imported\[photo\.id\] && order\(imported\[photo\.id\]\) !== null"\s+aria-hidden="true"/,
    );
});
