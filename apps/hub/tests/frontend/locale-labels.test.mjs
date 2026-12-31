import assert from 'node:assert/strict';
import { test } from 'node:test';

const { workspaceRoleLabel } = await import('../../resources/js/lib/workspace-roles.ts');
const { sequenceRunStatusKey } = await import('../../resources/js/lib/newsletter-labels.ts');

const identity = (key) => key;

test('workspaceRoleLabel resolves role translation keys and preserves unknown roles', () => {
    assert.equal(workspaceRoleLabel('owner', identity), 'common.workspaceRoles.owner');
    assert.equal(workspaceRoleLabel('member', identity), 'common.workspaceRoles.member');
    assert.equal(workspaceRoleLabel('custom', identity), 'custom');
    assert.equal(workspaceRoleLabel('toString', identity), 'toString');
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
