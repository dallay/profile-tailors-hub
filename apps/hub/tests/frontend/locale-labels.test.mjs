import assert from 'node:assert/strict';
import { test } from 'node:test';

const { workspaceRoleLabel } = await import('../../resources/js/lib/workspace-roles.ts');
const { sequenceRunStatusLabel } = await import('../../resources/js/lib/newsletter-labels.ts');

const english = (en) => en;
const spanish = (_en, es) => es;

test('workspaceRoleLabel localizes owner and member in English and Spanish', () => {
    assert.equal(workspaceRoleLabel('owner', english), 'owner');
    assert.equal(workspaceRoleLabel('member', english), 'member');
    assert.equal(workspaceRoleLabel('custom', english), 'custom');

    assert.equal(workspaceRoleLabel('owner', spanish), 'propietario');
    assert.equal(workspaceRoleLabel('member', spanish), 'miembro');
    assert.equal(workspaceRoleLabel('custom', spanish), 'custom');
    assert.equal(workspaceRoleLabel('toString', spanish), 'toString');
});

test('sequenceRunStatusLabel localizes all sequence run statuses in English and Spanish', () => {
    const cases = [
        ['queued', 'Queued', 'En cola'],
        ['running', 'Running', 'En curso'],
        ['waiting', 'Waiting', 'En espera'],
        ['completed', 'Completed', 'Completada'],
        ['cancelled', 'Cancelled', 'Cancelada'],
        ['failed', 'Failed', 'Fallida'],
    ];

    for (const [status, en, es] of cases) {
        assert.equal(sequenceRunStatusLabel(status, english), en);
        assert.equal(sequenceRunStatusLabel(status, spanish), es);
    }

    assert.equal(sequenceRunStatusLabel('unknown', english), 'unknown');
    assert.equal(sequenceRunStatusLabel('toString', spanish), 'toString');
});
