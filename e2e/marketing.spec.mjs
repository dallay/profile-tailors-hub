import { test, expect } from '@playwright/test';

test('marketing waitlist submits a marketing request to the Hub', async ({ page }) => {
    await page.goto(process.env.MARKETING_SMOKE_URL);
    const form = page.locator('[data-waitlist-form]').first();
    await expect(form).toBeVisible();
    await form.locator('[data-waitlist-email]').fill('marketing@example.test');
    await form.locator('[data-waitlist-consent-marketing]').check();
    await form.locator('[data-waitlist-submit]').click();
    await expect(form.locator('[data-waitlist-success]')).toBeVisible();
});
