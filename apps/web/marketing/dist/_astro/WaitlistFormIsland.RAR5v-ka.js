import {c as e, d as t, f as n, l as r, o as i, r as a, u as o,} from "./runtime-core.esm-bundler.BPS3RDP9.js";

var s = [
    `utm_source`,
    `utm_medium`,
    `utm_campaign`,
    `utm_content`,
    `utm_term`,
    `referrer`,
    `page_path`,
    `user_agent_family`,
    `consent_version`,
];

function c(e) {
    let t = {
            email: e.email.trim(),
            source: e.source ?? `marketing-site`,
            formId: e.formId ?? `waitlist-hero`,
            locale: e.locale ?? `en`,
            consent: {earlyAccess: e.consent.earlyAccess, marketing: e.consent.marketing},
        },
        n = l(e.metadata);
    return (n && (t.metadata = n), t);
}

function l(e) {
    if (!e) return;
    let t = {},
        n = 0;
    for (let r of s) {
        let i = e[r];
        i !== void 0 && ((t[r] = i), (n += 1));
    }
    return n === 0 ? void 0 : t;
}

var u = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

function d(e) {
    let t = e.trim();
    return t.length === 0 || t.length > 320 ? !1 : u.test(t);
}

async function f(e) {
    if (e.share)
        try {
            return (await e.share({title: e.title, url: e.url}), `shared`);
        } catch (e) {
            if (e instanceof DOMException && e.name === `AbortError`) throw e;
        }
    if (!e.writeText) throw Error(`share-unavailable`);
    return (await e.writeText(e.url), `copied`);
}

function p(e) {
    let t = e.dataset.waitlistShareUrl,
        n = e.dataset.waitlistShareTitle,
        r = e.dataset.waitlistShareCopied;
    if (!t || !n || !r) throw Error(`waitlist-share-attributes-missing`);
    return {url: t, title: n, copied: r};
}

function m(e, t, n) {
    let r = e.textContent ?? ``,
        i = () => {
            let i =
                    n?.share ?? (typeof navigator.share == `function` ? (e) => navigator.share(e) : void 0),
                a = n?.writeText ?? navigator.clipboard?.writeText.bind(navigator.clipboard);
            f({url: t.url, title: t.title, share: i, writeText: a})
                .then((n) => {
                    n === `copied` && (e.textContent = t.copied);
                })
                .catch(() => {
                    e.textContent = r;
                });
        };
    return (e.addEventListener(`click`, i), () => e.removeEventListener(`click`, i));
}

var h = `hidden`;

function g(e) {
    let t = e;
    for (; t.endsWith(`/`);) t = t.slice(0, -1);
    return t;
}

function _() {
    let e = new URLSearchParams(window.location.search),
        t = e.get(`utm_source`),
        n = e.get(`utm_medium`),
        r = e.get(`utm_campaign`),
        i = {};
    (t && (i.utm_source = t), n && (i.utm_medium = n), r && (i.utm_campaign = r));
    let a = window.location.pathname;
    return (a && (i.page_path = a), i);
}

function v(e) {
    let t = {
        validEmail: `Please enter a valid email.`,
        tooManyRequests: `Too many requests. Try again in a minute.`,
        genericError: `Could not register you. Please try again.`,
        success: `You're on the list.`,
    };
    try {
        let n = e.dataset.waitlistMessages;
        return n ? JSON.parse(n) : t;
    } catch {
        return t;
    }
}

function y(e) {
    let t = e.querySelector(`[data-waitlist-email]`),
        n = e.querySelector(`[data-waitlist-consent-marketing]`),
        r = e.querySelector(`[data-waitlist-error]`),
        i = e.querySelector(`[data-waitlist-success]`),
        a = e.querySelector(`[data-waitlist-submit]`),
        o = e.querySelector(`[data-waitlist-share]`);
    if (!t || !n || !r || !i || !a) return;
    let s = o ? m(o, p(e)) : void 0,
        l = e.dataset.waitlistKey ?? `profile-tailors-launch`,
        u = e.dataset.waitlistSource ?? `marketing-site`,
        f = e.dataset.waitlistFormId ?? `waitlist-hero`,
        y = e.dataset.waitlistLocale ?? `en`,
        b = v(e),
        x = async (o) => {
            o.preventDefault();
            let s = t.value ?? ``;
            if (!d(s)) {
                (t.setAttribute(`aria-invalid`, `true`),
                    (r.textContent = b.validEmail),
                    r.classList.remove(h),
                    i.classList.add(h),
                    t.focus());
                return;
            }
            (t.removeAttribute(`aria-invalid`), r.classList.add(h), (a.disabled = !0));
            let p = c({
                    email: s,
                    source: u,
                    formId: f,
                    locale: y,
                    consent: {earlyAccess: !0, marketing: n.checked},
                    metadata: _(),
                }),
                m = g(e.dataset.waitlistApiBase ?? ``),
                v = m
                    ? `${m}/api/waitlists/${encodeURIComponent(l)}/entries`
                    : `/api/waitlists/${encodeURIComponent(l)}/entries`;
            try {
                let t = await fetch(v, {
                    method: `POST`,
                    headers: {"content-type": `application/json`},
                    body: JSON.stringify(p),
                });
                if (t.status === 429) {
                    ((r.textContent = b.tooManyRequests), r.classList.remove(h), i.classList.add(h));
                    return;
                }
                if (!t.ok && t.status >= 400) {
                    ((r.textContent = b.genericError), r.classList.remove(h), i.classList.add(h));
                    return;
                }
                (i.classList.remove(h), r.classList.add(h), e.reset());
            } catch {
                ((r.textContent = b.genericError), r.classList.remove(h), i.classList.add(h));
            } finally {
                a.disabled = !1;
            }
        };
    return (
        e.addEventListener(`submit`, x),
            () => {
                (e.removeEventListener(`submit`, x), s?.());
            }
    );
}

function b(t) {
    let n;
    (r(() => {
        let e = t.value?.querySelector(`[data-waitlist-form]`);
        e && ((n = y(e)), n && (e.dataset.waitlistReady = `true`));
    }),
        e(() => {
            (n?.(),
                t.value?.querySelector(`[data-waitlist-form]`)?.removeAttribute(`data-waitlist-ready`));
        }));
}

var x = (e, t) => {
        let n = e.__vccOpts || e;
        for (let [e, r] of t) n[e] = r;
        return n;
    },
    S = i({
        __name: `WaitlistFormIsland`,
        setup(e, {expose: t}) {
            t();
            let r = n(`root`);
            b(r);
            let i = {root: r};
            return (Object.defineProperty(i, "__isScriptSetup", {enumerable: !1, value: !0}), i);
        },
    }),
    C = {ref: `root`, class: `contents`};

function w(e, n, r, i, s, c) {
    return (o(), a(`div`, C, [t(e.$slots, `default`)], 512));
}

var T = x(S, [[`render`, w]]);
export {T as default};
