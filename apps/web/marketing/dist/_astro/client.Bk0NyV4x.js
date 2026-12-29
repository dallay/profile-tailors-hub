import {
    _ as n,
    a as r,
    b as i,
    C as e,
    g as a,
    h as o,
    i as s,
    m as c,
    n as l,
    o as ee,
    p as u,
    S as t,
    s as d,
    t as te,
    v as f,
    w as ne,
    x as re,
    y as p,
} from "./runtime-core.esm-bundler.BPS3RDP9.js";

var m = void 0,
    h = typeof window < `u` && window.trustedTypes;
if (h)
    try {
        m = h.createPolicy(`vue`, {createHTML: (e) => e});
    } catch {
    }
var g = m ? (e) => m.createHTML(e) : (e) => e,
    ie = `http://www.w3.org/2000/svg`,
    _ = `http://www.w3.org/1998/Math/MathML`,
    v = typeof document < `u` ? document : null,
    y = v && v.createElement(`template`),
    b = {
        insert: (e, t, n) => {
            t.insertBefore(e, n || null);
        },
        remove: (e) => {
            let t = e.parentNode;
            t && t.removeChild(e);
        },
        createElement: (e, t, n, r) => {
            let i =
                t === `svg`
                    ? v.createElementNS(ie, e)
                    : t === `mathml`
                        ? v.createElementNS(_, e)
                        : n
                            ? v.createElement(e, {is: n})
                            : v.createElement(e);
            return (
                e === `select` && r && r.multiple != null && i.setAttribute(`multiple`, r.multiple), i
            );
        },
        createText: (e) => v.createTextNode(e),
        createComment: (e) => v.createComment(e),
        setText: (e, t) => {
            e.nodeValue = t;
        },
        setElementText: (e, t) => {
            e.textContent = t;
        },
        parentNode: (e) => e.parentNode,
        nextSibling: (e) => e.nextSibling,
        querySelector: (e) => v.querySelector(e),
        setScopeId(e, t) {
            e.setAttribute(t, ``);
        },
        insertStaticContent(e, t, n, r, i, a) {
            let o = n ? n.previousSibling : t.lastChild;
            if (i && (i === a || i.nextSibling))
                for (; t.insertBefore(i.cloneNode(!0), n), i !== a && (i = i.nextSibling);) ;
            else {
                y.innerHTML = g(r === `svg` ? `<svg>${e}</svg>` : r === `mathml` ? `<math>${e}</math>` : e);
                let i = y.content;
                if (r === `svg` || r === `mathml`) {
                    let e = i.firstChild;
                    for (; e.firstChild;) i.appendChild(e.firstChild);
                    i.removeChild(e);
                }
                t.insertBefore(i, n);
            }
            return [o ? o.nextSibling : t.firstChild, n ? n.previousSibling : t.lastChild];
        },
    },
    x = Symbol(`_vtc`);

function S(e, t, n) {
    let r = e[x];
    (r && (t = (t ? [t, ...r] : [...r]).join(` `)),
        t == null ? e.removeAttribute(`class`) : n ? e.setAttribute(`class`, t) : (e.className = t));
}

var C = Symbol(`_vod`),
    w = Symbol(`_vsh`),
    ae = Symbol(``),
    oe = /(?:^|;)\s*display\s*:/;

function se(t, n, r) {
    let i = t.style,
        a = e(r),
        o = !1;
    if (r && !a) {
        if (n) {
            if (e(n))
                for (let e of n.split(`;`)) {
                    let t = e.slice(0, e.indexOf(`:`)).trim();
                    r[t] ?? E(i, t, ``);
                }
            else for (let e in n) r[e] ?? E(i, e, ``);
        }
        for (let a in r) {
            a === `display` && (o = !0);
            let s = r[a];
            s == null ? E(i, a, ``) : A(t, a, !e(n) && n ? n[a] : void 0, s) || E(i, a, s);
        }
    } else if (a) {
        if (n !== r) {
            let e = i[ae];
            (e && (r += `;` + e), (i.cssText = r), (o = oe.test(r)));
        }
    } else n && t.removeAttribute(`style`);
    C in t && ((a && n === r) || (t[C] = o ? i.display : ``), t[w] && (i.display = `none`));
}

var T = /\s*!important$/;

function E(e, t, n) {
    if (f(n)) n.forEach((n) => E(e, t, n));
    else if (((n ??= ``), t.startsWith(`--`)))
        T.test(n) ? e.setProperty(t, n.replace(T, ``), `important`) : e.setProperty(t, n);
    else {
        let r = k(e, t);
        T.test(n) ? e.setProperty(a(r), n.replace(T, ``), `important`) : (e[r] = n);
    }
}

var D = [`Webkit`, `Moz`, `ms`],
    O = {};

function k(e, t) {
    let n = O[t];
    if (n) return n;
    let r = u(t);
    if (r !== `filter` && r in e) return (O[t] = r);
    r = c(r);
    for (let n = 0; n < D.length; n++) {
        let i = D[n] + r;
        if (i in e) return (O[t] = i);
    }
    return t;
}

function A(t, n, r, i) {
    return t.tagName === `TEXTAREA` && (n === `width` || n === `height`) && e(i) && r === i;
}

var j = `http://www.w3.org/1999/xlink`;

function M(e, r, i, a, o, s = t(r)) {
    a && r.startsWith(`xlink:`)
        ? i == null
            ? e.removeAttributeNS(j, r.slice(6, r.length))
            : e.setAttributeNS(j, r, i)
        : i == null || (s && !n(i))
            ? e.removeAttribute(r)
            : e.setAttribute(r, s ? `` : ne(i) ? String(i) : i);
}

function N(e, t, r, i, a) {
    if (t === `innerHTML` || t === `textContent`) {
        r != null && (e[t] = t === `innerHTML` ? g(r) : r);
        return;
    }
    let o = e.tagName;
    if (t === `value` && o !== `PROGRESS` && !o.includes(`-`)) {
        let n = o === `OPTION` ? e.getAttribute(`value`) || `` : e.value,
            i = r == null ? (e.type === `checkbox` ? `on` : ``) : String(r);
        ((n === i && `_value` in e) || (e.value = i), r ?? e.removeAttribute(t), (e._value = r));
        return;
    }
    let s = !1;
    if (r === `` || r == null) {
        let i = typeof e[t];
        i === `boolean`
            ? (r = n(r))
            : r == null && i === `string`
                ? ((r = ``), (s = !0))
                : i === `number` && ((r = 0), (s = !0));
    }
    try {
        e[t] = r;
    } catch {
    }
    s && e.removeAttribute(a || t);
}

function P(e, t, n, r) {
    e.addEventListener(t, n, r);
}

function F(e, t, n, r) {
    e.removeEventListener(t, n, r);
}

var I = Symbol(`_vei`);

function L(e, t, n, r, i = null) {
    let a = e[I] || (e[I] = {}),
        o = a[t];
    if (r && o) o.value = r;
    else {
        let [n, s] = B(t);
        r ? P(e, n, (a[t] = W(r, i)), s) : o && (F(e, n, o, s), (a[t] = void 0));
    }
}

var R = /(Once|Passive|Capture)$/,
    z = /^on:?(?:Once|Passive|Capture)$/;

function B(e) {
    let t, n;
    for (; (n = e.match(R)) && !z.test(e);)
        ((t ||= {}), (e = e.slice(0, e.length - n[1].length)), (t[n[1].toLowerCase()] = !0));
    return [e[2] === `:` ? e.slice(3) : a(e.slice(2)), t];
}

var V = 0,
    H = Promise.resolve(),
    U = () => (V ||= (H.then(() => (V = 0)), Date.now()));

function W(e, t) {
    let n = (e) => {
        if (!e._vts) e._vts = Date.now();
        else if (e._vts <= n.attached) return;
        let r = n.value;
        if (f(r)) {
            let n = e.stopImmediatePropagation;
            e.stopImmediatePropagation = () => {
                (n.call(e), (e._stopped = !0));
            };
            let i = r.slice(),
                a = [e];
            for (let n = 0; n < i.length && !e._stopped; n++) {
                let e = i[n];
                e && l(e, t, 5, a);
            }
        } else l(r, t, 5, [e]);
    };
    return ((n.value = e), (n.attached = U()), n);
}

var G = (e) =>
        e.charCodeAt(0) === 111 &&
        e.charCodeAt(1) === 110 &&
        e.charCodeAt(2) > 96 &&
        e.charCodeAt(2) < 123,
    K = (t, n, r, a, o, s) => {
        let c = o === `svg`;
        n === `class`
            ? S(t, a, c)
            : n === `style`
                ? se(t, r, a)
                : re(n)
                    ? i(n) || L(t, n, r, a, s)
                    : (
                        n[0] === `.`
                            ? ((n = n.slice(1)), 1)
                            : n[0] === `^`
                                ? ((n = n.slice(1)), 0)
                                : ce(t, n, a, c)
                    )
                        ? (N(t, n, a),
                        t.tagName.includes(`-`) ||
                        (n !== `value` && n !== `checked` && n !== `selected`) ||
                        M(t, n, a, c, s, n !== `value`))
                        : t._isVueCE && (le(t, n) || (t._def.__asyncLoader && (/[A-Z]/.test(n) || !e(a))))
                            ? N(t, u(n), a, s, n)
                            : (n === `true-value`
                                ? (t._trueValue = a)
                                : n === `false-value` && (t._falseValue = a),
                                M(t, n, a, c));
    };

function ce(t, n, r, i) {
    if (i) return !!(n === `innerHTML` || n === `textContent` || (n in t && G(n) && p(r)));
    if (
        n === `spellcheck` ||
        n === `draggable` ||
        n === `translate` ||
        n === `autocorrect` ||
        (n === `sandbox` && t.tagName === `IFRAME`) ||
        n === `form` ||
        (n === `list` && t.tagName === `INPUT`) ||
        (n === `type` && t.tagName === `TEXTAREA`)
    )
        return !1;
    if (n === `width` || n === `height`) {
        let e = t.tagName;
        if (e === `IMG` || e === `VIDEO` || e === `CANVAS` || e === `SOURCE`) return !1;
    }
    return G(n) && e(r) ? !1 : n in t;
}

function le(e, t) {
    let n = e._def.props;
    if (!n) return !1;
    let r = u(t);
    return Array.isArray(n) ? n.some((e) => u(e) === r) : Object.keys(n).some((e) => u(e) === r);
}

var q = o({patchProp: K}, b),
    J,
    Y = !1;

function ue() {
    return (J ||= r(q));
}

function X() {
    return ((J = Y ? J : s(q)), (Y = !0), J);
}

var de = (...e) => {
        let t = ue().createApp(...e),
            {mount: n} = t;
        return (
            (t.mount = (e) => {
                let r = Q(e);
                if (!r) return;
                let i = t._component;
                (p(i) || i.render || i.template || (i.template = r.innerHTML),
                r.nodeType === 1 && (r.textContent = ``));
                let a = n(r, !1, Z(r));
                return (
                    r instanceof Element && (r.removeAttribute(`v-cloak`), r.setAttribute(`data-v-app`, ``)),
                        a
                );
            }),
                t
        );
    },
    fe = (...e) => {
        let t = X().createApp(...e),
            {mount: n} = t;
        return (
            (t.mount = (e) => {
                let t = Q(e);
                if (t) return n(t, !0, Z(t));
            }),
                t
        );
    };

function Z(e) {
    if (e instanceof SVGElement) return `svg`;
    if (typeof MathMLElement == `function` && e instanceof MathMLElement) return `mathml`;
}

function Q(t) {
    return e(t) ? document.querySelector(t) : t;
}

async function pe(e) {
}

var me = ee({
        props: {value: String, name: String, hydrate: {type: Boolean, default: !0}},
        setup({name: e, value: t, hydrate: n}) {
            let r = t == null ? `` : String(t);
            if (!r) return () => null;
            let i = n ? `astro-slot` : `astro-static-slot`;
            return () => d(i, {name: e, innerHTML: r});
        },
    }),
    $ = new WeakMap(),
    he =
        (e) =>
            async (t, n, r, {client: i}) => {
                if (!e.hasAttribute(`ssr`)) return;
                let a = t.name ? `${t.name} Host` : void 0,
                    o = {};
                for (let [e, t] of Object.entries(r))
                    o[e] = () => d(me, {value: t, name: e === "default" ? void 0 : e});
                let s = i !== `only`,
                    c = s ? fe : de,
                    l = $.get(e);
                if (l) ((l.props = n), (l.slots = o), l.component.$forceUpdate());
                else {
                    l = {props: n, slots: o};
                    let r = c({
                        name: a,
                        render() {
                            let e = d(t, l.props, l.slots);
                            return ((l.component = this), ge(t.setup) && (e = d(te, null, e)), e);
                        },
                    });
                    ((r.config.idPrefix = e.getAttribute(`prefix`) ?? void 0),
                        await pe(r),
                        r.mount(e, s),
                        $.set(e, l),
                        e.addEventListener(`astro:unmount`, () => r.unmount(), {once: !0}));
                }
            };

function ge(e) {
    let t = e?.constructor;
    return t && t.name === `AsyncFunction`;
}

export {he as default};
