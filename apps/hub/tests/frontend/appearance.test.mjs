import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

const template = readFileSync(new URL('../../resources/views/app.html', import.meta.url), 'utf8');
const css = readFileSync(new URL('../../resources/css/app.css', import.meta.url), 'utf8');

function firstPaint({ preference, language, cookie = '', languages = ['en-US'], systemDark, denyStorage }) {
    const classes = new Set();
    const root = {
        classList: { toggle: (name, enabled) => (enabled ? classes.add(name) : classes.delete(name)) },
        dataset: {},
        style: {},
        lang: 'en',
    };
    const storage = {
        getItem(key) {
            if (denyStorage) throw new Error('Storage unavailable');
            return key === 'theme' ? preference : language;
        },
    };
    const media = (query) => ({ matches: query === '(prefers-color-scheme: dark)' && systemDark });
    runInNewContext(template.match(/<script[^>]*>([\s\S]*?)<\/script>/)[1], {
        document: { documentElement: root, cookie },
        navigator: { languages, language: languages[0] },
        localStorage: storage,
        matchMedia: media,
        window: { localStorage: storage, matchMedia: media },
    });
    return { dark: classes.has('dark'), scheme: root.style.colorScheme, language: root.lang };
}

test('first paint uses saved preferences, then supported browser language and system appearance', () => {
    assert.deepEqual(firstPaint({ systemDark: true, languages: ['es-MX'] }), {
        dark: true,
        scheme: 'dark',
        language: 'es',
    });
    assert.deepEqual(firstPaint({ systemDark: true, preference: 'light', language: 'es' }), {
        dark: false,
        scheme: 'light',
        language: 'es',
    });
    assert.deepEqual(
        firstPaint({
            systemDark: false,
            cookie: 'pt_language=en; pt_theme=dark',
            languages: ['es-ES'],
            denyStorage: true,
        }),
        { dark: true, scheme: 'dark', language: 'en' },
    );
    assert.deepEqual(
        firstPaint({
            systemDark: true,
            preference: 'light',
            language: 'es',
            cookie: 'pt_language=en; pt_theme=system',
        }),
        { dark: true, scheme: 'dark', language: 'en' },
    );
    assert.deepEqual(
        firstPaint({
            systemDark: false,
            cookie: 'pt_language=other; pt_theme=other',
            languages: ['fr-FR', 'es-ES'],
        }),
        { dark: false, scheme: 'light', language: 'es' },
    );
    assert.equal(firstPaint({ languages: ['ja-JP', 'fr-FR'] }).language, 'en');
});

test('the theme animation reveals the incoming snapshot from the top', () => {
    assert.match(css, /data-theme-transition[^}]*::view-transition-new\(root\)[^}]*theme-wipe/s);
    assert.match(css, /@keyframes theme-wipe\s*\{\s*from\s*\{\s*clip-path: inset\(0 0 100% 0\)/);
    assert.match(css, /prefers-reduced-motion: reduce/);
});
