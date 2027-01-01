import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const { blockerText, itemCount, keptSummary, movedSummary, statusText } =
    await import('../../resources/js/modules/social/domain/transfers.ts');

const catalogs = Object.fromEntries(
    ['en', 'es'].map((locale) => [
        locale,
        JSON.parse(
            readFileSync(
                new URL(`../../resources/js/modules/social/presentation/i18n/${locale}.json`, import.meta.url),
                'utf8',
            ),
        ),
    ]),
);

/** Reads a message the way vue-i18n does for these files: `{name}` params and two-form plurals. */
function read(locale, { key, params = {}, count }) {
    const message = key
        .replace(/^social\./, '')
        .split('.')
        .reduce((node, part) => node?.[part], catalogs[locale]);
    assert.equal(typeof message, 'string', `${locale}: ${key} must exist`);
    const forms = message.split(' | ');
    const form = count === undefined || forms.length === 1 ? forms[0] : forms[count === 1 ? 0 : forms.length - 1];
    return form.replace(/\{(\w+)\}/g, (_, name) => String(params[name]));
}

const both = (message) => [read('en', message), read('es', message)];
const joined = (messages, separator) =>
    ['en', 'es'].map((locale) => messages.map((message) => read(locale, message)).join(separator));

test('every blocker the server reports reads as words in English and Spanish', () => {
    for (const code of ['posts_need_images', 'images_used_elsewhere', 'nothing_to_share', 'author_left']) {
        for (const count of [0, 1, 3]) {
            const message = blockerText({ code, count });
            assert.ok(message, `${code} ${count}`);
            const [english, spanish] = both(message);
            assert.ok(english && !english.includes('_') && !english.includes('undefined'), `${code} ${count}`);
            assert.ok(spanish && spanish !== english && !spanish.includes('undefined'), `${code} ${count}`);
        }
    }
    assert.deepEqual(both(blockerText({ code: 'posts_need_images', count: 3 })), [
        '3 posts use a private image you did not select. Select images too.',
        '3 publicaciones usan una imagen privada que no seleccionaste. Selecciona también las imágenes.',
    ]);
    assert.equal(blockerText({ code: 'unknown', count: 1 }), undefined);
});

test('the summary counts each kind that moves and agrees in number', () => {
    assert.deepEqual(joined(movedSummary({ posts: 2, ideas: 1, media: 0 }), ' · '), [
        '2 posts · 1 idea',
        '2 publicaciones · 1 idea',
    ]);
    assert.deepEqual(joined(movedSummary({ posts: 0, ideas: 0, media: 1 }), ' · '), ['1 image', '1 imagen']);
    assert.deepEqual(joined(movedSummary({ posts: 0, ideas: 0, media: 0 }), ' · '), ['Nothing', 'Nada']);
});

test('every request status has a label', () => {
    for (const status of ['pending', 'rejected', 'cancelled', 'applied', 'undone']) {
        const [english, spanish] = both(statusText(status));
        assert.ok(english && spanish, status);
    }
});

test('undo names what stays shared and what is gone, and nothing when all goes back', () => {
    const none = { restore_posts: 2, restore_media: 1, kept_posts: 0, kept_media: 0, missing: 0, blockers: [] };
    assert.equal(keptSummary(none), undefined);
    assert.deepEqual(joined(keptSummary({ ...none, kept_posts: 1, missing: 2 }), ' '), [
        '1 item was changed since and stays shared. 2 items no longer exist.',
        '1 elemento cambió desde entonces y sigue compartido. 2 elementos ya no existen.',
    ]);
    assert.deepEqual(joined(keptSummary({ ...none, kept_media: 3 }), ' '), [
        '3 items were changed since and stay shared.',
        '3 elementos cambiaron desde entonces y siguen compartidos.',
    ]);
});

test('a count that mixes posts, ideas and images names items', () => {
    assert.deepEqual(both(itemCount(1)), ['1 item', '1 elemento']);
    assert.deepEqual(both(itemCount(3)), ['3 items', '3 elementos']);
});
