import assert from 'node:assert/strict';
import { test } from 'node:test';

const { searchTemplates } = await import('../../resources/js/features/ideas/domain/templates.ts');

const templates = [
    { title: 'Weekly recap', body: 'Three wins and one lesson' },
    { title: 'Launch thread', body: '1/ Café opening day' },
    { title: 'Customer story', description: 'After a call', body: 'How [name] saved time' },
];
const titles = (list) => list.map((template) => template.title);

test('an empty search keeps every template in its order', () => {
    assert.deepEqual(titles(searchTemplates(templates, '   ')), titles(templates));
});

test('a search matches every word in the name, description or text, ignoring case and accents', () => {
    assert.deepEqual(titles(searchTemplates(templates, 'cafe')), ['Launch thread']);
    assert.deepEqual(titles(searchTemplates(templates, 'WEEKLY lesson')), ['Weekly recap']);
    assert.deepEqual(titles(searchTemplates(templates, 'weekly launch')), []);
    assert.deepEqual(titles(searchTemplates(templates, 'call')), ['Customer story']);
});
