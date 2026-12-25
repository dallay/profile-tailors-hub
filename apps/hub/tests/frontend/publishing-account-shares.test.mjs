import assert from 'node:assert/strict';
import { test } from 'node:test';

const { accountName, shareFailure, shareStatusText, waitingFor } =
    await import('../../resources/js/lib/publishing-account-shares.ts');

test('an account is named by its profile, or by its provider when the profile has no name', () => {
    assert.deepEqual(accountName({ provider: 'linkedin', displayName: 'Ana Pérez' }), ['Ana Pérez', 'Ana Pérez']);
    assert.deepEqual(accountName({ provider: 'threads', displayName: null }), ['Threads account', 'Cuenta de Threads']);
    assert.deepEqual(accountName({ provider: null, displayName: null }), [
        'A disconnected account',
        'Una cuenta desconectada',
    ]);
});

test('every request status reads as words in English and Spanish', () => {
    for (const status of ['pending', 'approved', 'rejected', 'withdrawn', 'cancelled']) {
        const [english, spanish] = shareStatusText(status);
        assert.ok(english && spanish && english !== spanish, status);
    }
});

test('only the reader’s own waiting request for that account counts', () => {
    const account = {
        id: 'a',
        provider: 'linkedin',
        displayName: null,
        visibility: 'private',
        mine: true,
        canShare: true,
    };
    const request = (overrides) => ({
        id: 'r',
        account: 'a',
        provider: 'linkedin',
        displayName: null,
        requester: 'Ana',
        mine: true,
        status: 'pending',
        requestedAt: 1,
        decidedAt: null,
        canDecide: false,
        canWithdraw: true,
        ...overrides,
    });
    assert.equal(waitingFor(account, [request({})]).id, 'r');
    assert.equal(waitingFor(account, [request({ status: 'rejected' })]), undefined);
    assert.equal(waitingFor(account, [request({ mine: false })]), undefined);
    assert.equal(waitingFor(account, [request({ account: 'b' })]), undefined);
});

test('a conflict, a refusal, a missing row and anything else each say what happened', () => {
    const answers = [409, 403, 404, 0, 500].map((status) => shareFailure(status));
    for (const [english, spanish] of answers) assert.ok(english && spanish && english !== spanish);
    assert.equal(new Set(answers.slice(0, 4).map(([english]) => english)).size, 4);
    assert.deepEqual(shareFailure(500), shareFailure(0));
});
