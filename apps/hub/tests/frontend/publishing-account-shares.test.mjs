import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const {
    accountName,
    boundAccountId,
    channelAccount,
    membersRule,
    postAccount,
    shareFailure,
    shareStatusText,
    switchNotice,
    waitingFor,
} = await import('../../resources/js/features/social/domain/account-shares.ts');

const catalogs = Object.fromEntries(
    ['en', 'es'].map((locale) => [
        locale,
        JSON.parse(
            readFileSync(new URL(`../../resources/js/features/social/i18n/${locale}.json`, import.meta.url), 'utf8'),
        ),
    ]),
);

/** Reads a message the way vue-i18n does for these files: `{name}` params, no plurals. */
function read(locale, { key, params = {} }) {
    const message = key
        .replace(/^social\./, '')
        .split('.')
        .reduce((node, part) => node?.[part], catalogs[locale]);
    assert.equal(typeof message, 'string', `${locale}: ${key} must exist`);
    return message.replace(/\{(\w+)\}/g, (_, name) => String(params[name]));
}

const both = (message) => [read('en', message), read('es', message)];

test('an account is named by its profile, or by its provider when the profile has no name', () => {
    assert.deepEqual(both(accountName({ provider: 'linkedin', displayName: 'Ana Pérez' })), ['Ana Pérez', 'Ana Pérez']);
    assert.deepEqual(both(accountName({ provider: 'threads', displayName: null })), [
        'Threads account',
        'Cuenta de Threads',
    ]);
    assert.deepEqual(both(accountName({ provider: null, displayName: null })), [
        'A disconnected account',
        'Una cuenta desconectada',
    ]);
});

test('every request status reads as words in English and Spanish', () => {
    for (const status of ['pending', 'approved', 'rejected', 'withdrawn', 'cancelled']) {
        const [english, spanish] = both(shareStatusText(status));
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
    const answers = [409, 403, 404, 0, 500].map((status) => both(shareFailure(status)));
    for (const [english, spanish] of answers) assert.ok(english && spanish && english !== spanish);
    assert.equal(new Set(answers.slice(0, 4).map(([english]) => english)).size, 4);
    assert.deepEqual(answers[4], answers[3]);
});

test('the switch reads as a rule for members and as a notice for the owner, in both languages', () => {
    for (const on of [true, false]) {
        const [english, spanish] = both(membersRule(on));
        assert.ok(english && spanish && english !== spanish);
    }
    assert.notDeepEqual(both(membersRule(true)), both(membersRule(false)));
    assert.deepEqual(both(switchNotice(true, 'LinkedIn account')), [
        'Members can now publish through LinkedIn account.',
        'Los miembros ya pueden publicar a través de LinkedIn account.',
    ]);
    const [english, spanish] = both(switchNotice(false, 'Cuenta de LinkedIn'));
    assert.match(english, /^Only owners can publish through Cuenta de LinkedIn now\. .*will not be sent\.$/);
    assert.match(spanish, /Cuenta de LinkedIn.*no se enviarán\.$/);
});

test('a channel posts through the account the server marked, and a scheduled post keeps its own', () => {
    const own = { id: 'own', provider: 'linkedin', mine: true, visibility: 'private', posting: false };
    const shared = { id: 'shared', provider: 'linkedin', mine: false, visibility: 'workspace', posting: true };
    const threads = { id: 'threads', provider: 'threads', mine: true, visibility: 'private', posting: true };
    const accounts = [own, shared, threads];

    assert.equal(channelAccount(accounts, 'linkedin'), shared);
    assert.equal(channelAccount(accounts, 'threads'), threads);
    assert.equal(channelAccount([own], 'linkedin'), undefined, 'nothing marked: not connected');

    assert.equal(postAccount(accounts, { network: 'linkedin', mine: false, account_id: 'own' }), own);
    assert.equal(postAccount(accounts, { network: 'linkedin', mine: true, account_id: null }), shared);
    assert.equal(postAccount(accounts, { network: 'linkedin', mine: false }), undefined, "a teammate's draft");
    assert.equal(postAccount(accounts, { network: 'linkedin', mine: false, account_id: 'gone' }), undefined);
});

test('a cancelled delivery can drop an obsolete binding without changing pending deliveries', () => {
    const previous = { id: 'previous', visibility: 'workspace' };
    const replacement = { id: 'replacement', visibility: 'private' };
    const entry = { account_id: previous.id, state: 'cancelled', mine: true };
    assert.equal(boundAccountId([replacement], entry), null);
    assert.equal(boundAccountId([previous, replacement], entry), previous.id);
    assert.equal(boundAccountId([replacement], { ...entry, state: 'scheduled' }), previous.id);
    assert.equal(boundAccountId([{ ...previous, visibility: 'private' }], { ...entry, mine: false }), null);
});

test('stopping sharing has its words in every locale', () => {
    for (const locale of ['en', 'es']) {
        for (const key of ['action', 'title', 'description', 'confirm', 'keep']) {
            read(locale, { key: `social.accountSharing.stop.${key}`, params: { name: 'Ada' } });
        }
        read(locale, { key: 'social.accountSharing.notice.unshared' });
        read(locale, { key: 'social.accountSharing.failure.unshareConflict' });
        read(locale, { key: 'social.preferences.ownerOnly' });
    }
});
