import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { enroll, makeWorkspace, password } from './fixtures/saas.mjs';

const base = new URL(process.env.SAAS_SMOKE_URL);

async function signOut(page) {
    await page.getByRole('button', { name: 'Open account menu' }).click();
    await page.getByRole('menuitem', { name: 'Sign out' }).click();
}

test('two accounts share an invited workspace without leaking the owner’s private space', async ({ browser }) => {
    const ownerContext = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const memberContext = await browser.newContext({ viewport: { width: 390, height: 844 } });
    try {
        const owner = await ownerContext.newPage();
        const member = await memberContext.newPage();
        await enroll(owner, { name: 'Workspace Owner', email: 'owner@example.test' });
        const privatePath = await makeWorkspace(owner, 'Private Space');
        const sharedPath = await makeWorkspace(owner, 'Shared Space');

        await owner.getByRole('tab', { name: 'Invitations' }).click();
        await owner.getByLabel('Invite email').fill('member@example.test');
        await owner.getByRole('button', { name: 'Generate invitation link' }).click();
        const inviteInput = owner.getByLabel('Copy this link now.');
        await expect(inviteInput).toBeVisible();
        const invite = new URL(await inviteInput.inputValue());
        expect(invite.origin).toBe(base.origin);
        expect(invite.hash).toMatch(/^#invite=[a-f0-9]{64}$/);

        await enroll(member, { name: 'Invited Member', email: 'member@example.test', invite: invite.href });
        await member.goto('/workspaces');
        await expect(member.getByText('Shared Space', { exact: false })).toBeVisible();
        await expect(member.getByText('Private Space', { exact: false })).toHaveCount(0);
        const foreignRead = await member.request.get(privatePath, { maxRedirects: 0 });
        const csrf = (await memberContext.cookies(base.origin)).find((cookie) => cookie.name === 'XSRF-TOKEN');
        expect(Boolean(csrf), 'browser CSRF cookie').toBe(true);
        const foreignSelect = await member.request.post(privatePath + '/select', {
            data: {},
            headers: { Accept: 'application/json', 'X-XSRF-TOKEN': decodeURIComponent(csrf.value) },
            maxRedirects: 0,
        });
        expect(foreignRead.status()).toBe(404);
        expect(foreignSelect.status()).toBe(404);

        const row = member.getByRole('row').filter({ hasText: 'Shared Space' });
        await row.getByRole('button', { name: 'Actions for Shared Space' }).click();
        await member.getByRole('menuitem', { name: 'Switch workspace' }).click();
        await expect(member).toHaveURL(new URL('/', base).href);
        await expect(member.getByRole('heading', { name: 'Invitations', exact: true })).toHaveCount(0);

        execFileSync(process.env.SAAS_SMOKE_BIN, ['outbox:dispatch'], { stdio: 'ignore' });
        await member.goto('/');
        await expect(member.getByRole('heading', { name: 'Shared Space' })).toBeVisible();
        await expect(member.getByText('Invitation accepted', { exact: true })).toBeVisible();
        await expect(member.getByText('Open invitations', { exact: true })).toHaveCount(0);

        await member.getByRole('button', { name: 'Toggle navigation' }).click();
        await member.getByRole('link', { name: 'Workspaces', exact: true }).click();
        await expect(member).toHaveURL(/\/workspaces$/);
        await expect(member.getByRole('row').filter({ hasText: 'Shared Space' })).toBeVisible();
        await expect.poll(() => member.evaluate(() => history.state?.page instanceof ArrayBuffer)).toBe(true);
        await member.getByRole('button', { name: 'Toggle navigation' }).click();
        await signOut(member);
        await expect(member).toHaveURL(/\/login$/);
        await member.goBack({ waitUntil: 'commit', timeout: 5000 });
        await expect(member).toHaveURL(/\/login$/);
        await expect(member.getByText('Shared Space', { exact: false })).toHaveCount(0);
        await member.goto(sharedPath);
        await expect(member).toHaveURL(/\/login$/);
    } finally {
        await memberContext.close();
        await ownerContext.close();
    }
});

test('password recovery changes the credential and refuses a second use of the reset link', async ({ page }) => {
    const email = 'recovery@example.test';
    const newPassword = 'second-smoke-password';
    await enroll(page, { name: 'Recovery User', email });
    await signOut(page);
    await expect(page).toHaveURL(/\/login$/);

    const logStart = readFileSync(process.env.SAAS_SMOKE_LOG).length;
    await page.getByRole('link', { name: 'Forgot your password?' }).click();
    await expect(page.getByRole('heading', { name: 'Reset your password' })).toBeVisible();
    await page.getByLabel('Email', { exact: true }).fill(email);
    await page.getByRole('button', { name: 'Send reset link' }).click();
    await expect(page.getByText('If that email has an account', { exact: false })).toBeVisible();

    let resetLink;
    await expect
        .poll(
            () => {
                const log = readFileSync(process.env.SAAS_SMOKE_LOG)
                    .subarray(logStart)
                    .toString()
                    .replaceAll('&amp;', '&');
                const candidates =
                    log.match(/http:\/\/127\.0\.0\.1:\d+\/reset-password\/[\w-]+\?email=[\w.%@+-]+/g) ?? [];
                resetLink = candidates.find((candidate) => {
                    const url = new URL(candidate);
                    return url.origin === base.origin && url.searchParams.get('email') === email;
                });
                return Boolean(resetLink);
            },
            { message: 'Reset link appears in the local test mailer' },
        )
        .toBe(true);

    const submitPassword = async (value) => {
        await page.getByLabel('New password', { exact: true }).fill(value);
        await page.getByLabel('Confirm new password', { exact: true }).fill(value);
        await page.getByRole('button', { name: 'Save new password' }).click();
    };
    await page.goto(resetLink);
    await submitPassword(newPassword);
    await expect(page).toHaveURL(/\/login$/);

    await page.goto(resetLink);
    await submitPassword('unauthorized-replay-password');
    await expect(page.getByRole('alert')).toContainText(/invalid|expired/i);

    await page.goto('/login');
    await page.getByLabel('Email', { exact: true }).fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Sign in', exact: true }).click();
    await expect(page.getByRole('alert')).toContainText(/credentials/i);
    await expect(page.getByLabel('Email', { exact: true })).toHaveValue(email);
    await expect(page.getByLabel('Password', { exact: true })).toHaveValue('');
    await page.getByLabel('Password', { exact: true }).fill(newPassword);
    await page.getByRole('button', { name: 'Sign in', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Personal workspace' })).toBeVisible();
});

test('official sidebar switches context and sample dashboard stays separate from live data', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await enroll(page, { name: 'Sidebar User', email: 'sidebar@example.test' });
    await page.goto('/');
    await page.getByRole('button', { name: 'Switch workspace' }).click();
    await expect(page.getByRole('menu')).toBeVisible();
    if (process.env.SAAS_SCREENSHOT_DIR)
        await page.screenshot({
            path: process.env.SAAS_SCREENSHOT_DIR + '/after-switcher.png',
            animations: 'disabled',
        });
    await expect(page.getByRole('menuitem', { name: 'Personal workspace' })).toBeVisible();
    await page.getByRole('menuitem', { name: 'Add workspace' }).click();
    const create = page.getByRole('dialog', { name: 'Create workspace' });
    await create.getByLabel('New workspace name').fill('Sidebar Studio');
    await create.getByRole('button', { name: 'Create workspace' }).click();
    await expect(page.getByRole('heading', { name: 'Sidebar Studio' })).toBeVisible();
    await page.getByRole('tab', { name: 'Members' }).click();
    await expect(page.getByRole('row').filter({ hasText: 'Sidebar User' })).toContainText('owner');
    if (process.env.SAAS_SCREENSHOT_DIR)
        await page.screenshot({
            path: process.env.SAAS_SCREENSHOT_DIR + '/after-settings.png',
            animations: 'disabled',
        });
    await page.getByRole('tab', { name: 'Danger zone' }).click();
    await page.getByRole('button', { name: 'Permanently delete workspace' }).click();
    const confirmation = page.getByRole('alertdialog');
    await expect(confirmation.getByLabel('Password confirmation')).toBeVisible();
    await confirmation.getByRole('button', { name: 'Cancel' }).click();
    await expect(page.getByRole('heading', { name: 'Sidebar Studio' })).toBeVisible();

    await page.getByRole('button', { name: 'Toggle navigation' }).click();
    await expect(page.locator('[data-slot="sidebar"][data-state="collapsed"]')).toBeVisible();
    await page.getByRole('button', { name: 'Switch workspace' }).click();
    await page.getByRole('menuitem', { name: 'Personal workspace' }).click();
    await expect(page.getByRole('heading', { name: 'Personal workspace' })).toBeVisible();
    await expect(page.getByText('Total Revenue')).toHaveCount(0);
    await page.getByRole('button', { name: 'Explore sample dashboard' }).click();
    await expect(page.getByText('Sample data', { exact: true })).toBeVisible();
    await expect(page.getByText('Total Revenue', { exact: true })).toBeVisible();
    await expect(page.getByRole('table')).toBeVisible();
    if (process.env.SAAS_SCREENSHOT_DIR)
        await page.screenshot({
            path: process.env.SAAS_SCREENSHOT_DIR + '/after-dashboard.png',
            fullPage: true,
            animations: 'disabled',
        });
    await page.getByRole('button', { name: 'Back to workspace overview' }).click();
    await expect(page.getByText('Total Revenue')).toHaveCount(0);
    await page.setViewportSize({ width: 390, height: 844 });
    await page.getByRole('button', { name: 'Toggle navigation' }).click();
    const mobileSidebar = page.getByRole('dialog', { name: 'Sidebar' });
    await mobileSidebar.getByRole('button', { name: 'Switch workspace' }).click();
    await expect(page.getByRole('menu')).toHaveAttribute('data-side', 'bottom');
    await page.getByRole('menuitem', { name: 'Sidebar Studio' }).click();
    await expect(page.getByRole('heading', { name: 'Sidebar Studio' })).toBeVisible();
    await expect(mobileSidebar).toHaveCount(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
