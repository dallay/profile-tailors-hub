import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

function template(page) {
    const source = readFileSync(
        new URL(`../../resources/js/modules/auth/presentation/pages/${page}.vue`, import.meta.url),
        'utf8',
    );
    const { descriptor, errors } = parse(source);
    assert.deepEqual(errors, []);
    return descriptor.template.content.replace(/\s+/g, ' ');
}

test('login submits credentials locally and hides signup when registration is closed', () => {
    const form = template('Login');
    assert.match(form, /action="\/login" method="post"/);
    assert.match(form, /autocomplete="current-password"/);
    assert.match(form, /v-if="registrationOpen"[\s\S]*href="\/register"/);
    // A full page load is required: Inertia's background request can't follow the provider redirect.
    assert.match(form, /<a :href="`\/auth\/\$\{provider\}\/redirect`"/);
});

test('registration sends invite token only for invitation-based signup', () => {
    const form = template('Register');
    assert.match(form, /action="\/register" method="post"/);
    assert.match(form, /v-if="inviteToken" type="hidden" name="invite_token"/);
    assert.match(form, /name="password_confirmation"/);
    assert.match(form, /:readonly="Boolean\(inviteEmail\)"/);
});

test('verification resend and logout both use POST', () => {
    const form = template('VerifyEmail');
    assert.match(form, /action="\/email\/verification-notification" method="post"/);
    assert.match(form, /action="\/logout" method="post"/);
});

test('password recovery uses local form actions and sends the reset token in the request body', () => {
    assert.match(template('ForgotPassword'), /action="\/forgot-password" method="post"/);
    const form = template('ResetPassword');
    assert.match(form, /action="\/reset-password" method="post"/);
    assert.match(form, /type="hidden" name="token" :value="token"/);
    assert.match(form, /name="password_confirmation"/);
});
