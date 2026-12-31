import assert from 'node:assert/strict';
import { registerHooks } from 'node:module';
import { test } from 'node:test';
import { ref } from 'vue';

const app = new URL('../../resources/js/', import.meta.url);
const composable = new URL('features/ideas/composables/useIdeaBoard.ts', app);
const stub = (source) => `data:text/javascript,${encodeURIComponent(source)}`;
const requests = stub(`
    export class RequestError extends Error {}
    export const sent = [];
    export const paths = [];
    let failing = () => false;
    export function failWhen(rule) {
        failing = rule;
    }
    export async function post(url, body) {
        sent.push(body);
        paths.push(url);
        if (failing(url)) throw new TypeError('Response lost');
    }
`);
const imports = {
    '@inertiajs/vue3': stub('export const router = { reload({ onSuccess, onFinish }) { onSuccess(); onFinish(); } };'),
    'vue-i18n': stub('export const useI18n = () => ({ t: (key) => key });'),
    '@/features/ideas/domain/board': new URL('features/ideas/domain/board.ts', app).href,
    '@/lib/workspace-requests': requests,
    '@/features/ideas/composables/useRequestErrors': stub(
        'export const useRequestErrors = () => ({ explain: () => "failed" });',
    ),
};
const hooks = registerHooks({
    resolve(specifier, context, next) {
        if (context.parentURL === composable.href && Object.hasOwn(imports, specifier)) {
            return { url: imports[specifier], shortCircuit: true };
        }
        return next(specifier, context);
    },
});
const { useIdeaBoard } = await import(composable.href);
hooks.deregister();
const { sent, paths, failWhen } = await import(requests);

test('creation retries reuse a key only for the same content in the same editor session', async () => {
    sent.length = 0;
    failWhen(() => sent.length < 4);
    const { save } = useIdeaBoard(ref('workspace'), ref({ ideas: [] }), ref('csrf'));
    const draft = { title: 'First idea', body: '', tagIds: [] };
    assert.equal(await save(null, draft, 1), false);
    assert.equal(await save(null, { ...draft, tagIds: [] }, 1), false);
    const changed = { ...draft, body: 'New notes' };
    assert.equal(await save(null, changed, 1), false);
    assert.equal(await save(null, changed, 2), true);

    const [first, retry, edited, reopened] = sent;
    assert.ok(first.request_key);
    assert.deepEqual(retry, first);
    assert.equal(edited.body, 'New notes');
    assert.equal(new Set([first.request_key, edited.request_key, reopened.request_key]).size, 3);
});

test('an edit that also moves sends the move first, so a failed move saves nothing and a retry can finish', async () => {
    sent.length = 0;
    paths.length = 0;
    const { save } = useIdeaBoard(ref('workspace'), ref({ ideas: [] }), ref('csrf'));
    const edit = { title: 'Edited', body: '', tagIds: [], mediaIds: [], groupId: 'done', revision: 3 };

    failWhen((url) => url.endsWith('/placement'));
    assert.equal(await save('idea', edit, 1), false);
    assert.deepEqual(paths, ['/w/workspace/ideas/idea/placement']);

    failWhen(() => false);
    assert.equal(await save('idea', edit, 1), true);
    assert.deepEqual(paths.slice(1), ['/w/workspace/ideas/idea/placement', '/w/workspace/ideas/idea']);
    assert.equal(sent.at(-1).revision, 3);
});
