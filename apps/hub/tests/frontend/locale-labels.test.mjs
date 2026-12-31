import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const { workspaceRoleLabel } = await import('../../resources/js/lib/workspace-roles.ts');
const { sequenceRunStatusKey } = await import('../../resources/js/lib/newsletter-labels.ts');

const english = JSON.parse(
    readFileSync(new URL('../../resources/js/shared/i18n/messages/en.json', import.meta.url), 'utf8'),
);
const spanish = JSON.parse(
    readFileSync(new URL('../../resources/js/shared/i18n/messages/es.json', import.meta.url), 'utf8'),
);
const translator = (messages) => (key) =>
    key
        .split('.')
        .slice(1)
        .reduce((value, part) => value?.[part], messages);

test('workspaceRoleLabel localizes workspace roles and preserves unknown roles', () => {
    assert.equal(workspaceRoleLabel('owner', translator(english)), 'owner');
    assert.equal(workspaceRoleLabel('member', translator(english)), 'member');
    assert.equal(workspaceRoleLabel('owner', translator(spanish)), 'propietario');
    assert.equal(workspaceRoleLabel('member', translator(spanish)), 'miembro');
    assert.equal(workspaceRoleLabel('custom', translator(spanish)), 'custom');
    assert.equal(workspaceRoleLabel('toString', translator(spanish)), 'toString');
});

test('sequenceRunStatusKey resolves every known status and preserves unknown statuses', () => {
    const cases = [
        ['queued', 'newsletters.workflows.status.queued'],
        ['running', 'newsletters.workflows.status.running'],
        ['waiting', 'newsletters.workflows.status.waiting'],
        ['completed', 'newsletters.workflows.status.completed'],
        ['cancelled', 'newsletters.workflows.status.cancelled'],
        ['failed', 'newsletters.workflows.status.failed'],
    ];

    for (const [status, key] of cases) {
        assert.equal(sequenceRunStatusKey(status), key);
    }

    assert.equal(sequenceRunStatusKey('unknown'), 'unknown');
    assert.equal(sequenceRunStatusKey('toString'), 'toString');
});
