import assert from 'node:assert/strict';
import test from 'node:test';
import { escapeHeadText } from '../../resources/js/lib/head-text.ts';

test('workspace names remain title text instead of closing the title element', () => {
    assert.equal(
        escapeHeadText('Product & Ops </title> <section>'),
        'Product &amp; Ops &lt;/title&gt; &lt;section&gt;',
    );
});
