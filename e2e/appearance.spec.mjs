import { expect, test } from '@playwright/test';
import { enroll } from './fixtures/saas.mjs';

test('auth pages inherit browser language and system theme without showing controls', async ({ browser, baseURL }) => {
    const context = await browser.newContext({ baseURL, locale: 'es-ES', colorScheme: 'dark' });
    try {
        const page = await context.newPage();
        for (const [path, heading] of [
            ['/login', /Iniciar sesión/],
            ['/register', /Crear una cuenta/],
            ['/forgot-password', /contraseña/i],
        ]) {
            await page.goto(path);
            await expect(page.getByRole('heading', { name: heading })).toBeVisible();
            await expect(page.locator('html')).toHaveAttribute('lang', 'es');
            await expect(page.locator('html')).toHaveClass(/\bdark\b/);
            await expect(page.getByRole('button', { name: 'Cambiar tema' })).toHaveCount(0);
            await expect(page.getByLabel('ES, Español', { exact: true })).toHaveCount(0);
        }
        await page.emulateMedia({ colorScheme: 'light' });
        await expect(page.locator('html')).not.toHaveClass(/\bdark\b/);
    } finally {
        await context.close();
    }
});

test('landing preferences reach auth even when local storage is on a different origin', async ({
    browser,
    baseURL,
}) => {
    const context = await browser.newContext({ baseURL, locale: 'es-ES', colorScheme: 'dark' });
    try {
        const page = await context.newPage();
        await page.setViewportSize({ width: 390, height: 844 });
        await page.goto(process.env.MARKETING_SMOKE_URL);
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
        const selector = page.getByLabel('Theme', { exact: true });
        await selector.selectOption('light');
        await page.goto('/login');
        await expect(page.getByRole('heading', { name: 'Sign in' })).toBeVisible();
        await expect(page.locator('html')).not.toHaveClass(/\bdark\b/);
        expect(await page.evaluate(() => localStorage.getItem('theme'))).toBeNull();

        await page.goto(process.env.MARKETING_SMOKE_URL);
        await page.getByRole('link', { name: /ES/ }).filter({ hasText: /^ES$/ }).click();
        await expect(page.locator('html')).toHaveAttribute('lang', 'es');
        await page.getByLabel('Tema', { exact: true }).selectOption('system');
        await page.emulateMedia({ colorScheme: 'light' });
        await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
        await page.emulateMedia({ colorScheme: 'dark' });
        await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
        await page.goto('/register');
        await expect(page.getByRole('heading', { name: 'Crear una cuenta' })).toBeVisible();
        await expect(page.locator('html')).toHaveClass(/\bdark\b/);
    } finally {
        await context.close();
    }
});

test('theme changes reveal the new view from the top without affecting language changes', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'light', reducedMotion: 'no-preference' });
    await enroll(page, { name: 'Theme Preview', email: 'theme-preview@example.test' });
    await page.evaluate(() => {
        const original = document.startViewTransition.bind(document);
        window.themeTransitionCalls = 0;
        document.startViewTransition = (...args) => {
            window.themeTransitionCalls += 1;
            return original(...args);
        };
        document.addEventListener('animationstart', (event) => {
            if (event.pseudoElement === '::view-transition-new(root)') {
                document.documentElement.dataset.observedThemeWipe = event.animationName;
            }
        });
    });
    const root = page.locator('html');
    await page.getByRole('button', { name: 'Change theme' }).click();
    await page.getByRole('menuitemradio', { name: 'Dark' }).click();
    await expect(root).toHaveAttribute('data-observed-theme-wipe', 'theme-wipe');
    await expect(root).not.toHaveAttribute('data-theme-transition');
    await page.getByLabel('ES, Español', { exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Espacios de trabajo' })).toBeVisible();
    expect(await page.evaluate(() => window.themeTransitionCalls)).toBe(1);
    await page.reload();
    await expect(root).toHaveAttribute('lang', 'es');
    await expect(root).toHaveClass(/dark/);
    await page.emulateMedia({ colorScheme: 'light', reducedMotion: 'reduce' });
    await page.getByRole('button', { name: 'Cambiar tema' }).click();
    await page.getByRole('menuitemradio', { name: 'Sistema' }).click();
    await expect(root).not.toHaveClass(/dark/);
    await page.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' });
    await expect(root).toHaveClass(/dark/);
});
