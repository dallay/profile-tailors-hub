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
    export async function post(_url, body) {
        sent.push(body);
        if (sent.length < 4) throw new TypeError('Response lost');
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
const { sent } = await import(requests);

test('creation retries reuse a key only for the same content in the same editor session', async () => {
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
