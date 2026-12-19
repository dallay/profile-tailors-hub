import { expect, test } from '@playwright/test';

test('appearance follows the system and keeps explicit themes and language on reload', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' });
    await page.goto('/login');
    const root = page.locator('html');
    await expect(root).toHaveClass(/\bdark\b/);
    await page.getByRole('button', { name: 'Change theme' }).click();
    await expect(page.getByRole('menuitemradio', { name: 'System' })).toHaveAttribute('aria-checked', 'true');
    await page.getByRole('menuitemradio', { name: 'Light' }).click();
    await expect(root).not.toHaveClass(/\bdark\b/);
    await expect(root).not.toHaveAttribute('data-theme-transition');

    await page.getByLabel('ES, Español', { exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Iniciar sesión' })).toBeVisible();
    await expect(root).toHaveAttribute('lang', 'es');
    await page.reload();
    await expect(root).not.toHaveClass(/\bdark\b/);
    await expect(root).toHaveAttribute('lang', 'es');
    await expect(page.getByRole('heading', { name: 'Iniciar sesión' })).toBeVisible();

    await page.getByRole('button', { name: 'Cambiar tema' }).click();
    await page.getByRole('menuitemradio', { name: 'Oscuro' }).click();
    await page.emulateMedia({ colorScheme: 'light', reducedMotion: 'reduce' });
    await expect(root).toHaveClass(/\bdark\b/);
    await page.getByRole('button', { name: 'Cambiar tema' }).click();
    await page.getByRole('menuitemradio', { name: 'Sistema' }).click();
    await expect(root).not.toHaveClass(/\bdark\b/);
    await page.emulateMedia({ colorScheme: 'dark' });
    await expect(root).toHaveClass(/\bdark\b/);
});

test('theme changes reveal the new view from the top without affecting language changes', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'light', reducedMotion: 'no-preference' });
    await page.goto('/login');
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
    await expect(page.getByRole('heading', { name: 'Iniciar sesión' })).toBeVisible();
    expect(await page.evaluate(() => window.themeTransitionCalls)).toBe(1);
});
