import { expect } from "@playwright/test";
import { enroll } from "./pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

// Signs a new user up and returns their workspace and a sender for its LinkedIn Social endpoints.
export async function startSocial(page, user) {
  await enroll(page, user);
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();
  const csrf = (await page.context().cookies(base.origin)).find((cookie) => cookie.name === "XSRF-TOKEN");
  const headers = { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? "") };
  const send = async (path, options) => {
    const url = new URL(`/w/${workspace}/publishing/${path}?network=linkedin`, base).toString();
    const response = await page.request.post(url, { headers, maxRedirects: 0, ...options });
    expect(response.status(), path).toBeLessThan(400);
  };
  // Ideas live on their own board, outside Social.
  const idea = async (data) => {
    const response = await page.request.post(new URL(`/w/${workspace}/ideas`, base).toString(), { headers, data });
    expect(response.status(), "ideas").toBeLessThan(400);
  };
  return { workspace, send, idea };
}

// Posts JSON to a Social route as the signed-in user and returns the HTTP status.
export async function socialPost(page, path, data) {
  const csrf = (await page.context().cookies(base.origin)).find((cookie) => cookie.name === "XSRF-TOKEN");
  const response = await page.request.post(new URL(path, base).toString(), {
    headers: { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? "") },
    data,
    maxRedirects: 0,
  });
  return response.status();
}

export const socialVariants = [
  { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
  { name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" },
  { name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" },
  { name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es" },
];

export async function showVariant(page, variant, path) {
  await page.context().addCookies(
    ["language", "theme"].map((key) => ({ name: `pt_${key}`, value: variant[key], url: base.origin })),
  );
  await page.setViewportSize({ width: variant.width, height: variant.height });
  await page.goto(path);
  return variant.language === "en";
}

export async function captureVariant(page, name) {
  if (process.env.SAAS_SCREENSHOT_DIR) {
    await page.screenshot({ path: `${process.env.SAAS_SCREENSHOT_DIR}/${name}.png`, fullPage: true, animations: "disabled" });
  }
}

export async function localDateTime(page, offsetMinutes) {
  return page.evaluate((offset) => {
    const date = new Date();
    const weekday = date.getDay();
    date.setMinutes(date.getMinutes() + offset, 0, 0);
    const pad = (value) => String(value).padStart(2, "0");
    return {
      value: `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`,
      epoch: date.getTime(),
      crossesWeek: date.getDay() < weekday,
    };
  }, offsetMinutes);
}

/** Chooses when the composer sends the post: now, at the next free slot, or on a picked date. */
export async function chooseScheduleMode(page, mode, english = false) {
  const labels = {
    now: english ? "Publish now" : "Publicar ahora",
    next: english ? "Next free slot" : "Próximo hueco libre",
    custom: english ? "Pick a date" : "Elegir fecha",
  };
  await page.getByRole("button", { name: english ? /, choose when to publish$/ : /, elegir cuándo publicar$/ }).click();
  const option = page.getByRole("menuitemradio", { name: labels[mode], exact: true });
  // A picked date opens on its calendar; the other ways to send sit one step back.
  const more = page.getByRole("button", { name: english ? "More posting actions" : "Más opciones de publicación" });
  await expect(option.or(more)).toBeVisible();
  if (!(await option.isVisible())) await more.click();
  await option.click();
}

/** Moves the month view to the month of `day`, which may be the current one or the next. */
export async function showMonthOf(page, day, english) {
  const label = new Intl.DateTimeFormat(english ? "en-US" : "es-ES", { month: "long", year: "numeric", timeZone: "UTC" }).format(day);
  const period = page.getByTestId("calendar-period");
  // A month label names no days, so wait until the week label has gone.
  await expect(period).not.toHaveText(/\d+ –/);
  if ((await period.textContent())?.trim() !== label) {
    const windowLoaded = page.waitForResponse((response) => {
      if (response.request().method() !== "GET") return false;
      const url = new URL(response.url());
      return url.pathname.endsWith("/publishing") && url.searchParams.has("from") && url.searchParams.has("to");
    });
    await page.getByRole("button", { name: english ? "Next" : "Siguiente" }).click();
    await windowLoaded;
  }
  await expect(period).toHaveText(label);
}

export function schedulePicker(page, english = false) {
  return page.getByRole("group", { name: english ? "Schedule for" : "Programar para", exact: true });
}

/** Picks a wall time in the composer's date picker, switching it to an exact date first. */
export async function pickSchedule(page, value, english = false) {
  const picker = schedulePicker(page, english);
  if (!(await picker.isVisible())) {
    await chooseScheduleMode(page, "custom", english);
  } else {
    const trigger = picker.getByTestId("composer-when");
    if ((await trigger.getAttribute("aria-expanded")) !== "true") {
      await trigger.click();
    }
  }
  const cells = page.locator('[data-slot="calendar-cell-trigger"]:not([data-outside-view])');
  await expect(cells.first()).toBeVisible();
  const day = cells.and(page.locator(`[data-value="${value.slice(0, 10)}"]`));
  if (!(await day.count())) await page.locator('[data-slot="calendar-next-button"]').click();
  await day.click();
  await page.getByLabel(english ? "Time" : "Hora", { exact: true }).fill(value.slice(11, 16));
  await expect(picker).toHaveAttribute("data-value", value);
  await page.getByRole("button", { name: english ? "Done" : "Listo", exact: true }).click();
}
