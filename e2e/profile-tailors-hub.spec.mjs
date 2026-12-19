import AxeBuilder from '@axe-core/playwright';
import { execFileSync } from 'node:child_process';
import { expect, test } from '@playwright/test';
import { enroll, logOffsets, logSince, makeWorkspace, password } from './fixtures/saas.mjs';

const base = new URL(process.env.SAAS_SMOKE_URL);

async function signOut(page) {
    await page.getByRole('button', { name: 'Open account menu' }).click();
    await page.getByRole('menuitem', { name: 'Sign out' }).click();
}

async function localDateTime(page, offsetMinutes) {
    return page.evaluate((offset) => {
        const date = new Date();
        date.setMinutes(date.getMinutes() + offset, 0, 0);
        const pad = (value) => String(value).padStart(2, '0');
        return {
            value: `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`,
            epoch: date.getTime(),
        };
    }, offsetMinutes);
}

test('two accounts share an invited workspace without leaking the owner’s private space', async ({ browser }) => {
    test.setTimeout(150_000);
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

        execFileSync(process.env.SAAS_SMOKE_BIN, ['outbox:dispatch'], { cwd: 'apps/hub', stdio: 'ignore' });
        await member.goto('/');
        await expect(member.getByRole('heading', { name: 'Shared Space' })).toBeVisible();
        await expect(member.getByText('Invitation accepted', { exact: true })).toBeVisible();
        await expect(member.getByText('Open invitations', { exact: true })).toHaveCount(0);

        await member.setViewportSize({ width: 1280, height: 900 });
        await member.getByRole('link', { name: 'Publishing', exact: true }).click();
        await expect(member.getByRole('heading', { name: 'My posts on LinkedIn' })).toBeVisible();
        await expect(member.getByRole('heading', { name: 'No posts yet' })).toBeVisible();
        await expect(member.getByText('Save a draft before connecting your profile.')).toBeVisible();
        const lightA11y = await new AxeBuilder({ page: member }).analyze();
        expect(lightA11y.violations).toEqual([]);

        await member.getByRole('button', { name: 'Language: EN', exact: true }).click();
        await member.getByRole('menuitemradio', { name: 'Español ES', exact: true }).click();
        await expect(member.locator('html')).toHaveAttribute('lang', 'es');
        await expect(member.getByRole('heading', { name: 'Aún no hay publicaciones' })).toBeVisible();
        await member.getByRole('button', { name: 'Cambiar tema' }).click();
        await member.getByRole('menuitemradio', { name: 'Oscuro' }).click();
        await expect(member.locator('html')).toHaveClass(/dark/);
        await expect(member.getByRole('menu')).toBeHidden();
        const darkA11y = await new AxeBuilder({ page: member }).analyze();
        expect(darkA11y.violations).toEqual([]);

        await member.getByRole('button', { name: 'Conectar simulador' }).click();
        await expect(member.getByRole('button', { name: 'Desconectar' })).toBeVisible();
        await member.getByRole('button', { name: 'Nueva publicación' }).click();
        await member.getByLabel('Texto', { exact: true }).fill('Borrador inicial');
        await member.getByRole('button', { name: 'Guardar borrador' }).click();
        const draft = member.getByRole('button', { name: /Borrador inicial/ });
        await expect(draft).toBeVisible();
        await draft.click();
        await member.getByLabel('Texto', { exact: true }).fill('Publicación editada para LinkedIn');
        const past = await localDateTime(member, -2);
        await member.getByLabel('Programar para').fill(past.value);
        await member.getByRole('button', { name: 'Programar', exact: true }).click();
        await expect(member.getByRole('alert')).toContainText('Elige una hora futura sin ambigüedad.');

        const scheduled = await localDateTime(member, 1);
        await member.getByLabel('Programar para').fill(scheduled.value);
        await member.getByRole('button', { name: 'Programar', exact: true }).click();
        const calendarEntry = member.getByRole('button', { name: /Publicación editada para LinkedIn/ });
        await expect(calendarEntry).toBeVisible();
        await member.getByRole('button', { name: 'Semana', exact: true }).click();
        const weekCalendar = member.getByRole('region', { name: 'Calendario semanal de publicaciones' });
        await expect(weekCalendar.getByRole('rowheader')).toHaveCount(24);
        await expect(weekCalendar.locator('[role="columnheader"]')).toHaveCount(8);
        await expect(weekCalendar.locator('[role="columnheader"][aria-current="date"]')).toHaveCount(1);
        await expect(calendarEntry).toBeVisible();
        await expect(calendarEntry.locator('xpath=..').locator('[data-calendar-slot]')).toHaveAttribute(
            'data-calendar-slot',
            `${scheduled.value.slice(0, 10)}-${Number(scheduled.value.slice(11, 13))}`,
        );
        if (process.env.SAAS_SCREENSHOT_DIR)
            await member.screenshot({
                path: `${process.env.SAAS_SCREENSHOT_DIR}/publishing-calendar.png`,
                animations: 'disabled',
            });
        await member.getByRole('button', { name: 'Siguiente', exact: true }).click();
        const nextWeekSlot = weekCalendar.locator('[data-calendar-slot][tabindex="0"]');
        await expect(nextWeekSlot).toBeEnabled();
        const nextSlot = /^([\d-]+)-(\d{1,2})$/.exec((await nextWeekSlot.getAttribute('data-calendar-slot')) ?? '');
        expect(nextSlot).not.toBeNull();
        await nextWeekSlot.click();
        await expect(member.getByLabel('Programar para')).toHaveValue(
            `${nextSlot[1]}T${String(nextSlot[2]).padStart(2, '0')}:00`,
        );
        await member.keyboard.press('Escape');
        await member.getByRole('button', { name: 'Anterior', exact: true }).click();
        await expect(calendarEntry).toBeVisible();
        await expect(member.getByRole('button', { name: 'Nueva publicación' })).toBeVisible();
        expect(await member.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(1280);
        await member.setViewportSize({ width: 390, height: 844 });
        expect(await member.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
        await member.setViewportSize({ width: 1280, height: 900 });

        await member.waitForTimeout(Math.max(0, scheduled.epoch - Date.now() + 1000));
        await expect
            .poll(
                async () => {
                    await member.reload();
                    return member.getByText(/simulated:\d+/).count();
                },
                { timeout: 65_000, intervals: [1000] },
            )
            .toBeGreaterThan(0);
        await expect(member.getByText('Publicada', { exact: true })).toBeVisible();
        await expect(member.getByText(/simulated:\d+/)).toBeVisible();

        await member.getByRole('button', { name: 'Idioma: ES', exact: true }).click();
        await member.getByRole('menuitemradio', { name: 'English EN', exact: true }).click();
        await member.getByRole('button', { name: 'Change theme' }).click();
        await member.getByRole('menuitemradio', { name: 'Light' }).click();
        await member.setViewportSize({ width: 390, height: 844 });
        await member.goto('/');

        await expect(member.getByRole('button', { name: 'Change theme' })).toBeVisible();
        await expect(member.getByRole('button', { name: 'Language: EN', exact: true })).toBeVisible();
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

    const logStart = logOffsets();
    await page.getByRole('link', { name: 'Forgot your password?' }).click();
    await expect(page.getByRole('heading', { name: 'Reset your password' })).toBeVisible();
    await page.getByLabel('Email', { exact: true }).fill(email);
    await page.getByRole('button', { name: 'Send reset link' }).click();
    await expect(page.getByText('If that email has an account', { exact: false })).toBeVisible();

    let resetLink;
    await expect
        .poll(
            () => {
                const log = logSince(logStart);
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
    await page.waitForLoadState('networkidle');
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
    await page.getByRole('link', { name: 'Margindrop', exact: true }).click();
    await expect(page.getByText('The Margindrop connection has not been configured.')).toBeVisible();
    await page.route('**/w/*/newsletters**', async (route) => {
        const request = route.request();
        const url = new URL(request.url());
        if (
            request.method() !== 'GET' ||
            request.headers()['x-inertia'] !== 'true' ||
            !url.pathname.endsWith('/newsletters')
        ) {
            return route.continue();
        }

        const response = await route.fetch();
        const pageData = await response.json();
        const subscribers = pageData.props.subscribers;
        if (url.searchParams.get('subscribers_page') === '2') {
            subscribers.data = [
                {
                    id: 987654,
                    email: 'subscriber-page-two@example.test',
                    status: 'subscribed',
                    consent_source: 'E2E fixture',
                    consented_at: 0,
                },
            ];
            subscribers.previous_page_url = `${url.pathname}?subscribers_page=1&campaigns_page=1&tab=subscribers`;
            subscribers.next_page_url = null;
        } else {
            subscribers.current_page = 1;
            subscribers.next_page_url = `${url.pathname}?subscribers_page=2&campaigns_page=1&tab=subscribers`;
        }
        const headers = response.headers();
        delete headers['content-length'];
        delete headers['content-encoding'];
        await route.fulfill({ status: response.status(), headers, body: JSON.stringify(pageData) });
    });
    await page.getByRole('link', { name: 'Newsletters', exact: true }).click();
    await page.getByRole('button', { name: 'Subscribers', exact: true }).click();
    await page.getByRole('link', { name: 'More subscribers' }).click();
    await expect(page.getByText('subscriber-page-two@example.test')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Subscribers', exact: true })).toHaveAttribute(
        'data-variant',
        'default',
    );
    await expect(page).toHaveURL(/subscribers_page=2.*tab=subscribers/);
    await page.getByRole('link', { name: 'Previous subscribers' }).click();
    await expect(page.getByRole('link', { name: 'More subscribers' })).toBeVisible();
    await page.getByRole('button', { name: 'Campaigns', exact: true }).click();
    let releaseCampaignRequest;
    let campaignRequestStarted;
    const campaignRequestStart = new Promise((resolve) => {
        campaignRequestStarted = resolve;
    });
    const campaignRequestGate = new Promise((resolve) => {
        releaseCampaignRequest = resolve;
    });
    await page.route('**/newsletters/campaigns**', async (route) => {
        campaignRequestStarted();
        await campaignRequestGate;
        await route.continue();
    });
    await page.getByLabel('Subject').fill('A new beginning');
    await page.getByLabel('Content').fill('Our first draft.');
    await page.getByRole('button', { name: 'Save draft' }).click();
    await campaignRequestStart;
    try {
        await expect(page.getByLabel('Subject')).toBeDisabled();
        await expect(page.getByRole('button', { name: 'Subscribers', exact: true })).toBeDisabled();
    } finally {
        releaseCampaignRequest();
    }
    await expect(page.getByRole('button', { name: /A new beginning/ })).toBeVisible();
    await expect(page.getByRole('status')).toContainText('Draft saved.');
    await page.unroute('**/newsletters/campaigns**');
    await page.getByRole('button', { name: 'Subscribers', exact: true }).click();
    await page.getByLabel('Email', { exact: true }).fill('newsletter@example.test');
    await page.getByLabel('Consent evidence').fill('Signup form, December 2026');
    await page.getByLabel('I have permission to send this person newsletters.').check();
    let releaseSubscriberRequest;
    let subscriberRequestStarted;
    const subscriberRequestStart = new Promise((resolve) => {
        subscriberRequestStarted = resolve;
    });
    const subscriberRequestGate = new Promise((resolve) => {
        releaseSubscriberRequest = resolve;
    });
    await page.route('**/newsletters/subscribers**', async (route) => {
        subscriberRequestStarted();
        await subscriberRequestGate;
        await route.continue();
    });
    await page.getByRole('button', { name: 'Add subscriber' }).click();
    await subscriberRequestStart;
    try {
        await expect(page.getByLabel('Email', { exact: true })).toBeDisabled();
        await expect(page.getByLabel('Consent evidence')).toBeDisabled();
        await expect(page.getByLabel('I have permission to send this person newsletters.')).toBeDisabled();
    } finally {
        releaseSubscriberRequest();
    }
    await expect(page.getByText('newsletter@example.test')).toBeVisible();
    await expect(page.getByRole('status')).toContainText('Subscriber added.');
    await page.unroute('**/newsletters/subscribers**');
    await expect(page.getByLabel('Email', { exact: true })).toHaveValue('');
    await page.getByLabel('Email', { exact: true }).fill('newsletter@example.test');
    await page.getByLabel('Consent evidence').fill('Duplicate submission');
    await page.getByLabel('I have permission to send this person newsletters.').check();
    await page.getByRole('button', { name: 'Add subscriber' }).click();
    await expect(page.getByRole('alert')).toContainText('Already exists');
    await expect(page.getByLabel('Consent evidence')).toHaveValue('Duplicate submission');
    await expect(page.getByLabel('I have permission to send this person newsletters.')).toBeChecked();
    await page.getByRole('button', { name: 'Record unsubscribe' }).click();
    await expect(page.getByText(/Unsubscribed/)).toBeVisible();
    const newsletterPath = new URL(page.url()).pathname;
    await page.goto('/newsletters/subscribe/' + newsletterPath.split('/')[2]);
    await page.getByLabel('Email', { exact: true }).fill('public-news@example.test');
    await page.getByLabel('I agree to receive this newsletter.').check();
    await page.getByRole('button', { name: 'Subscribe', exact: true }).click();
    await expect(page.getByRole('status')).toContainText('confirmation email');
    await page.goto(newsletterPath);
    await page.getByRole('button', { name: /A new beginning/ }).click();
    page.once('dialog', (dialog) => dialog.accept());
    await page.getByRole('button', { name: 'Send campaign' }).click();
    await expect(page.getByRole('button', { name: /A new beginning/ })).toContainText('Queued');

    await page.getByRole('link', { name: 'Links', exact: true }).click();
    await page.getByRole('button', { name: 'Create link' }).click();
    await page.getByLabel('Short name').fill('Testing Link');
    await page.getByLabel('Destination URL').fill('https://example.com/hello');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expect(page.getByText('https://example.com/hello')).toBeVisible();
    await page.getByRole('button', { name: 'Create link' }).click();
    await page.getByLabel('Short name').fill('Testing Link');
    await page.getByLabel('Destination URL').fill('https://example.com/hello');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expect(page.getByRole('alert')).toHaveText('This short name is already in use. Choose another.');
    await page.getByRole('button', { name: 'Close' }).click();
    const shortUrl = process.env.LINKS_PUBLIC_URL + '/testing-link';
    const response = await page.request.get(shortUrl, { maxRedirects: 0 });
    expect(response.status()).toBe(302);
    expect(response.headers().location).toBe('https://example.com/hello');
    await page.reload();
    await expect(page.getByText(/1 visit/)).toBeVisible();
    await page.getByRole('button', { name: 'Edit testing-link' }).click();
    await page.getByRole('button', { name: 'Archive' }).click();
    await expect(page.getByText(/Archived/)).toBeVisible();
    expect((await page.request.get(shortUrl, { maxRedirects: 0 })).status()).toBe(404);
    await page.goto('/');

    const personalPublishingLink = page.getByRole('link', { name: 'Publishing', exact: true });
    const personalPublishingPath = await personalPublishingLink.getAttribute('href');
    expect(personalPublishingPath).toMatch(/^\/w\/\d+\/publishing$/);
    await expect(page.getByRole('link', { name: 'Create a publication' })).toHaveAttribute(
        'href',
        personalPublishingPath,
    );
    await personalPublishingLink.focus();
    await page.keyboard.press('Enter');
    await expect(page).toHaveURL(new URL(personalPublishingPath, base).href);
    await expect(page.getByRole('heading', { name: 'My posts on LinkedIn' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Publishing', exact: true })).toHaveAttribute('data-active', 'true');
    await expect(page.getByRole('link', { name: 'Threads', exact: true })).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Ideas', exact: true })).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Media', exact: true })).toHaveCount(0);
    await page.reload();
    await expect(page.getByRole('heading', { name: 'My posts on LinkedIn' })).toBeVisible();
    await page.goBack();
    await expect(page).toHaveURL(base.origin + '/');
    await page.goto(personalPublishingPath);
    await expect(page.getByRole('heading', { name: 'My posts on LinkedIn' })).toBeVisible();
    await page.goBack();
    await expect(page).toHaveURL(base.origin + '/');

    await page.setViewportSize({ width: 390, height: 844 });
    await page.getByRole('button', { name: 'Toggle navigation' }).click();
    const mobileSidebar = page.getByRole('dialog', { name: 'Sidebar' });
    await mobileSidebar.getByRole('button', { name: 'Switch workspace' }).click();
    await expect(page.getByRole('menu')).toHaveAttribute('data-side', 'bottom');
    await page.getByRole('menuitem', { name: 'Sidebar Studio' }).click();
    await expect(page.getByRole('heading', { name: 'Sidebar Studio' })).toBeVisible();
    await expect(mobileSidebar).toHaveCount(0);
    await page.getByRole('button', { name: 'Toggle navigation' }).click();
    const studioPublishingLink = mobileSidebar.getByRole('link', { name: 'Publishing', exact: true });
    const studioPublishingPath = await studioPublishingLink.getAttribute('href');
    expect(studioPublishingPath).toMatch(/^\/w\/\d+\/publishing$/);
    expect(studioPublishingPath).not.toBe(personalPublishingPath);
    await studioPublishingLink.click();
    await expect(mobileSidebar).toHaveCount(0);
    await expect(page).toHaveURL(new URL(studioPublishingPath, base).href);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
    await page.goto('/workspaces');
    await page.setViewportSize({ width: 1280, height: 900 });

    await page.getByRole('button', { name: 'Language: EN', exact: true }).press('Enter');
    const spanish = page.getByRole('menuitemradio', { name: 'Español ES', exact: true });
    await expect(spanish).toBeVisible();
    await page.keyboard.press('End');
    await expect(spanish).toBeFocused();
    await page.keyboard.press('Enter');

    await expect(page.locator('html')).toHaveAttribute('lang', 'es');
    await expect(page.getByRole('heading', { name: 'Espacios de trabajo' })).toBeVisible();
    await page.getByRole('button', { name: 'Cambiar tema' }).click();
    await page.getByRole('menuitemradio', { name: 'Oscuro' }).click();
    await expect(page.locator('html')).toHaveClass(/dark/);

    const palette = await page.getByRole('button', { name: 'Nuevo espacio de trabajo' }).evaluate((element) => {
        const rgb = (value) =>
            value
                .match(/[\d.]+/g)
                .slice(0, 3)
                .map(Number);
        const luminance = (value) => {
            const channels = rgb(value).map((channel) => {
                const normalized = channel / 255;
                return normalized <= 0.04045 ? normalized / 12.92 : ((normalized + 0.055) / 1.055) ** 2.4;
            });
            return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722;
        };
        const style = getComputedStyle(element);
        const colors = [luminance(style.backgroundColor), luminance(style.color)].sort((a, b) => b - a);
        return {
            contrast: (colors[0] + 0.05) / (colors[1] + 0.05),
            foreground: style.color,
            background: style.backgroundColor,
        };
    });
    expect(palette.contrast, JSON.stringify(palette)).toBeGreaterThanOrEqual(4.5);

    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('lang', 'es');
    await expect(page.locator('html')).toHaveClass(/dark/);
    await expect(page.getByRole('heading', { name: 'Espacios de trabajo' })).toBeVisible();
});
