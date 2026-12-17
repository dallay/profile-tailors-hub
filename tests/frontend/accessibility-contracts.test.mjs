import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

function source(path) {
    const file = readFileSync(new URL(path, import.meta.url), 'utf8');
    assert.deepEqual(parse(file).errors, []);
    return file;
}

test('input group addon supports keyboard activation', () => {
    const addon = source('../../resources/js/components/ui/input-group/InputGroupAddon.vue');

    assert.match(addon, /tabindex="0"/);
    assert.match(addon, /@keydown\.enter\.space=/);
});

test('form control primitives expose IDs for label association', () => {
    const paths = [
        '../../resources/js/components/ui/input-group/InputGroupInput.vue',
        '../../resources/js/components/ui/input-group/InputGroupTextarea.vue',
        '../../resources/js/components/ui/native-select/NativeSelect.vue',
        '../../resources/js/components/ui/textarea/Textarea.vue',
    ];

    for (const path of paths) {
        assert.match(source(path), /:id=/, `${path} should bind an ID to its form control`);
    }
});

test('calendar month and year selectors have localized accessible names', () => {
    const calendar = source('../../resources/js/components/ui/calendar/Calendar.vue');

    assert.match(calendar, /t\('Month', 'Mes'\)/);
    assert.match(calendar, /t\('Year', 'Año'\)/);
});

test('hidden media upload input is associated with its visible label', () => {
    const mediaLibrary = source('../../resources/js/components/publishing/MediaLibrary.vue');

    assert.match(mediaLibrary, /:id="uploadInputId"/);
    assert.match(mediaLibrary, /:for="uploadInputId"/);
});
