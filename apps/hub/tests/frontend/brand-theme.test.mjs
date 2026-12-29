import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const repo = new URL('../../../../', import.meta.url);
const read = (path) => readFileSync(new URL(path, repo));
const canonical = 'shared/assets/brand/';

test('both apps use the approved theme without changing the preset tokens', () => {
    const source = read('docs/brand/theme-source.css').toString();
    const runtime = read(canonical + 'theme.css').toString();
    assert.equal(runtime, source.replace(/^@import "tailwindcss";\n\n/, ''));
    for (const style of ['apps/hub/resources/css/app.css', 'apps/marketing/src/styles/global.css']) {
        const css = read(style).toString();
        assert.match(css, /shared\/assets\/brand\/theme\.css/);
        assert.match(css, /shared\/assets\/brand\/fonts\.css/);
        assert.match(css, /shared\/assets\/brand\/accessibility\.css/);
    }
});

test('public icons and PNG social cards match the canonical identity', () => {
    for (const name of [
        'favicon.svg',
        'favicon.ico',
        'apple-touch-icon.png',
        'icon-192.png',
        'icon-512.png',
        'icon-192-maskable.png',
        'icon-512-maskable.png',
    ]) {
        for (const path of ['apps/hub/public/', 'shared/assets/web/']) {
            assert.deepEqual(read(path + name), read(canonical + 'app/' + name));
        }
    }
    for (const locale of ['en', 'es']) {
        const png = read(`apps/marketing/public/og-${locale}.png`);
        assert.deepEqual(png, read(`${canonical}covers/og-${locale}.png`));
        assert.equal(png.readUInt32BE(16), 1200);
        assert.equal(png.readUInt32BE(20), 630);
    }
    const manifest = JSON.parse(read('apps/hub/public/manifest.webmanifest').toString());
    for (const icon of manifest.icons) {
        const png = read('apps/hub/public' + icon.src);
        const [width, height] = icon.sizes.split('x').map(Number);
        assert.equal(png.readUInt32BE(16), width);
        assert.equal(png.readUInt32BE(20), height);
    }
});
