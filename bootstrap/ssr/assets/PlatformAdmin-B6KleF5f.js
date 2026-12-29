import {
    createBlock,
    createCommentVNode,
    createTextVNode,
    createVNode,
    defineComponent,
    Fragment,
    mergeProps,
    openBlock,
    ref,
    renderList,
    toDisplayString,
    unref,
    useSSRContext,
    withCtx,
} from "vue";
import {ssrInterpolate, ssrRenderComponent, ssrRenderList} from "vue/server-renderer";
import {router} from "@inertiajs/vue3";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {r as post} from "./workspace-requests-40ahzLnc.js";
import {t as WorkspaceShell_default} from "./WorkspaceShell-QCwadQ_a.js";
import {n as language, r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/PlatformAdmin.vue?vue&type=script&setup=true&lang.ts
var PlatformAdmin_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "PlatformAdmin",
    __ssrInlineRender: true,
    props: {
        waitlist: {},
        accounts: {},
        audit: {},
        deliveryHealth: {},
        csrfToken: {},
    },
    setup(__props) {
        const props = __props;
        const error = ref(""),
            busy = ref(false),
            tab = ref("waitlist");

        async function change(entry, action) {
            if (busy.value) return;
            if (
                action === "delete" &&
                !window.confirm(
                    t(
                        "Delete this waitlist entry and its consent record?",
                        "¿Eliminar esta solicitud y su registro de consentimiento?",
                    ),
                )
            )
                return;
            busy.value = true;
            error.value = "";
            try {
                await post("/platform/waitlist/" + entry.id, {action}, props.csrfToken);
                router.reload({only: ["waitlist", "audit"]});
            } catch {
                error.value = t(
                    "Could not update the entry. Refresh and try again.",
                    "No se pudo actualizar la solicitud. Actualiza e inténtalo de nuevo.",
                );
            } finally {
                busy.value = false;
            }
        }

        function tabLabel(value) {
            const label = {
                accounts: ["Accounts", "Cuentas"],
                audit: ["Audit", "Auditoría"],
                waitlist: ["Waitlist", "Lista de espera"],
                deliveries: ["Newsletter delivery", "Envíos de newsletters"],
            }[value];
            return label ? t(...label) : value;
        }

        function formatTime(value) {
            return value === null
                ? t("Not recorded", "Sin registro")
                : /* @__PURE__ */ new Date(value * 1e3).toLocaleString(language.value);
        }

        function statusLabel(value) {
            const label = {
                invited: ["Invited", "Invitado"],
                waiting: ["Waiting", "En espera"],
            }[value];
            return label ? t(...label) : value;
        }

        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    WorkspaceShell_default,
                    mergeProps(
                        {title: unref(t)("Platform administration", "Administración de plataforma")},
                        _attrs,
                    ),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    `<div${_scopeId}><h1 class="text-2xl font-semibold"${_scopeId}>${ssrInterpolate(unref(t)("Platform administration", "Administración de plataforma"))}</h1><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Review early access, accounts and operator activity.", "Revisa el acceso anticipado, las cuentas y la actividad de operadores."))}</p></div><div class="flex flex-wrap gap-2"${_scopeId}><!--[-->`,
                                );
                                ssrRenderList(["waitlist", "accounts", "audit", "deliveries"], (item) => {
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                key: item,
                                                variant: tab.value === item ? "default" : "outline",
                                                onClick: ($event) => (tab.value = item),
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push) _push(`${ssrInterpolate(tabLabel(item))}`);
                                                    else return [createTextVNode(toDisplayString(tabLabel(item)), 1)];
                                                }),
                                                _: 2,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                });
                                _push(`<!--]--></div>`);
                                if (error.value)
                                    _push(
                                        `<p role="alert" class="text-destructive"${_scopeId}>${ssrInterpolate(error.value)}</p>`,
                                    );
                                else _push(`<!---->`);
                                if (tab.value === "waitlist") {
                                    _push(`<div class="divide-y rounded-lg border"${_scopeId}>`);
                                    if (!__props.waitlist.length)
                                        _push(
                                            `<p class="p-6 text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("No waitlist entries yet.", "Todavía no hay solicitudes."))}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(`<!--[-->`);
                                    ssrRenderList(__props.waitlist, (entry) => {
                                        _push(
                                            `<div class="flex flex-wrap items-center justify-between gap-3 p-4"${_scopeId}><div class="min-w-0"${_scopeId}><p class="break-all font-medium"${_scopeId}>${ssrInterpolate(entry.email)}</p><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(statusLabel(entry.status))} · ${ssrInterpolate(entry.locale)} · ${ssrInterpolate(unref(t)("marketing", "marketing"))} ${ssrInterpolate(entry.marketing_consent ? unref(t)("allowed", "permitido") : unref(t)("not allowed", "no permitido"))} · ${ssrInterpolate(/* @__PURE__ */ new Date(entry.consented_at * 1e3).toLocaleDateString(unref(language)))}</p></div><div class="flex gap-2"${_scopeId}>`,
                                        );
                                        _push(
                                            ssrRenderComponent(
                                                unref(Button_default),
                                                {
                                                    size: "sm",
                                                    variant: "outline",
                                                    disabled: busy.value,
                                                    onClick: ($event) =>
                                                        change(entry, entry.status === "waiting" ? "invited" : "waiting"),
                                                },
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                            _push(
                                                                `${ssrInterpolate(entry.status === "waiting" ? unref(t)("Mark invited", "Marcar como invitado") : unref(t)("Mark waiting", "Marcar en espera"))}`,
                                                            );
                                                        else
                                                            return [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        entry.status === "waiting"
                                                                            ? unref(t)("Mark invited", "Marcar como invitado")
                                                                            : unref(t)("Mark waiting", "Marcar en espera"),
                                                                    ),
                                                                    1,
                                                                ),
                                                            ];
                                                    }),
                                                    _: 2,
                                                },
                                                _parent,
                                                _scopeId,
                                            ),
                                        );
                                        _push(
                                            ssrRenderComponent(
                                                unref(Button_default),
                                                {
                                                    size: "sm",
                                                    variant: "ghost",
                                                    disabled: busy.value,
                                                    onClick: ($event) => change(entry, "delete"),
                                                },
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push) _push(`${ssrInterpolate(unref(t)("Delete", "Eliminar"))}`);
                                                        else
                                                            return [
                                                                createTextVNode(toDisplayString(unref(t)("Delete", "Eliminar")), 1),
                                                            ];
                                                    }),
                                                    _: 2,
                                                },
                                                _parent,
                                                _scopeId,
                                            ),
                                        );
                                        _push(`</div></div>`);
                                    });
                                    _push(`<!--]--></div>`);
                                } else if (tab.value === "accounts") {
                                    _push(`<div class="divide-y rounded-lg border"${_scopeId}><!--[-->`);
                                    ssrRenderList(__props.accounts, (account) => {
                                        _push(
                                            `<div class="p-4"${_scopeId}><p class="font-medium"${_scopeId}>${ssrInterpolate(account.name)}</p><p class="break-all text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(account.email)} · ${ssrInterpolate(account.verified ? unref(t)("verified", "verificado") : unref(t)("unverified", "sin verificar"))}${ssrInterpolate(account.admin ? " · " + unref(t)("platform administrator", "administrador de plataforma") : "")}</p></div>`,
                                        );
                                    });
                                    _push(`<!--]--></div>`);
                                } else if (tab.value === "audit") {
                                    _push(`<div class="divide-y rounded-lg border"${_scopeId}>`);
                                    if (!__props.audit.length)
                                        _push(
                                            `<p class="p-6 text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("No activity yet.", "Todavía no hay actividad."))}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(`<!--[-->`);
                                    ssrRenderList(__props.audit, (event) => {
                                        _push(
                                            `<div class="p-4 text-sm"${_scopeId}>${ssrInterpolate(event.action)} · ${ssrInterpolate(/* @__PURE__ */ new Date(event.occurred_at * 1e3).toLocaleString())} · ${ssrInterpolate(event.actor_id ?? "CLI")} · ${ssrInterpolate(event.subject_id)}</div>`,
                                        );
                                    });
                                    _push(`<!--]--></div>`);
                                } else if (__props.deliveryHealth)
                                    _push(
                                        `<section class="space-y-4 rounded-lg border p-4" aria-labelledby="delivery-heading"${_scopeId}><div${_scopeId}><h2 id="delivery-heading" class="font-semibold"${_scopeId}>${ssrInterpolate(unref(t)("Newsletter delivery", "Envíos de newsletters"))}</h2><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Current delivery states across all workspaces. Refresh to update.", "Estados actuales de envío de todos los espacios. Actualiza para ver los cambios."))}</p></div><dl class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3"${_scopeId}><div${_scopeId}><dt${_scopeId}>${ssrInterpolate(unref(t)("Pending", "Pendientes"))}</dt><dd class="font-semibold"${_scopeId}>${ssrInterpolate(__props.deliveryHealth.pending)}</dd></div><div${_scopeId}><dt${_scopeId}>${ssrInterpolate(unref(t)("Sending", "Enviando"))}</dt><dd class="font-semibold"${_scopeId}>${ssrInterpolate(__props.deliveryHealth.sending)}</dd></div><div${_scopeId}><dt${_scopeId}>${ssrInterpolate(unref(t)("Sending over 5 minutes", "Enviando más de 5 minutos"))}</dt><dd class="font-semibold"${_scopeId}>${ssrInterpolate(__props.deliveryHealth.stale_sending)}</dd></div><div${_scopeId}><dt${_scopeId}>${ssrInterpolate(unref(t)("Uncertain", "Inciertos"))}</dt><dd class="font-semibold"${_scopeId}>${ssrInterpolate(__props.deliveryHealth.uncertain)}</dd></div><div${_scopeId}><dt${_scopeId}>${ssrInterpolate(unref(t)("Ambiguous matches", "Coincidencias ambiguas"))}</dt><dd class="font-semibold"${_scopeId}>${ssrInterpolate(__props.deliveryHealth.ambiguous)}</dd></div><div${_scopeId}><dt${_scopeId}>${ssrInterpolate(unref(t)("Failed", "Fallidos"))}</dt><dd class="font-semibold"${_scopeId}>${ssrInterpolate(__props.deliveryHealth.failed)}</dd></div><div${_scopeId}><dt${_scopeId}>${ssrInterpolate(unref(t)("Suppressed", "Suprimidos"))}</dt><dd class="font-semibold"${_scopeId}>${ssrInterpolate(__props.deliveryHealth.suppressed)}</dd></div></dl><dl class="space-y-1 text-sm"${_scopeId}><div${_scopeId}><dt class="inline"${_scopeId}>${ssrInterpolate(unref(t)("Oldest uncertain claim", "Envío incierto más antiguo"))}:</dt><dd class="inline"${_scopeId}>${ssrInterpolate(formatTime(__props.deliveryHealth.oldest_uncertain_claimed_at))}</dd></div><div${_scopeId}><dt class="inline"${_scopeId}>${ssrInterpolate(unref(t)("Last dispatch started", "Último despacho iniciado"))}:</dt><dd class="inline"${_scopeId}>${ssrInterpolate(formatTime(__props.deliveryHealth.last_started_at))}</dd></div><div${_scopeId}><dt class="inline"${_scopeId}>${ssrInterpolate(unref(t)("Last dispatch completed", "Último despacho completado"))}:</dt><dd class="inline"${_scopeId}>${ssrInterpolate(formatTime(__props.deliveryHealth.last_succeeded_at))}</dd></div><div${_scopeId}><dt class="inline"${_scopeId}>${ssrInterpolate(unref(t)("Last dispatch error", "Último error de despacho"))}:</dt><dd class="inline"${_scopeId}>${ssrInterpolate(formatTime(__props.deliveryHealth.last_failed_at))}</dd></div></dl><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("A completed dispatch does not mean every message was delivered. Never automatically resend an uncertain delivery.", "Un despacho completado no significa que se hayan entregado todos los mensajes. No reenvíes automáticamente una entrega incierta."))}</p></section>`,
                                    );
                                else
                                    _push(
                                        `<output class="rounded-lg border p-4 text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Newsletter delivery health is temporarily unavailable.", "La salud de los envíos no está disponible temporalmente."))}</output>`,
                                    );
                                if (tab.value === "waitlist")
                                    _push(
                                        `<p class="text-xs text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Showing the latest 200 records. Marking invited does not send an invitation.", "Se muestran los últimos 200 registros. Marcar como invitado no envía una invitación."))}</p>`,
                                    );
                                else _push(`<!---->`);
                            } else
                                return [
                                    createVNode("div", null, [
                                        createVNode(
                                            "h1",
                                            {class: "text-2xl font-semibold"},
                                            toDisplayString(
                                                unref(t)("Platform administration", "Administración de plataforma"),
                                            ),
                                            1,
                                        ),
                                        createVNode(
                                            "p",
                                            {class: "text-sm text-muted-foreground"},
                                            toDisplayString(
                                                unref(t)(
                                                    "Review early access, accounts and operator activity.",
                                                    "Revisa el acceso anticipado, las cuentas y la actividad de operadores.",
                                                ),
                                            ),
                                            1,
                                        ),
                                    ]),
                                    createVNode("div", {class: "flex flex-wrap gap-2"}, [
                                        (openBlock(),
                                            createBlock(
                                                Fragment,
                                                null,
                                                renderList(["waitlist", "accounts", "audit", "deliveries"], (item) => {
                                                    return createVNode(
                                                        unref(Button_default),
                                                        {
                                                            key: item,
                                                            variant: tab.value === item ? "default" : "outline",
                                                            onClick: ($event) => (tab.value = item),
                                                        },
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(toDisplayString(tabLabel(item)), 1),
                                                            ]),
                                                            _: 2,
                                                        },
                                                        1032,
                                                        ["variant", "onClick"],
                                                    );
                                                }),
                                                64,
                                            )),
                                    ]),
                                    error.value
                                        ? (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 0,
                                                    role: "alert",
                                                    class: "text-destructive",
                                                },
                                                toDisplayString(error.value),
                                                1,
                                            ))
                                        : createCommentVNode("", true),
                                    tab.value === "waitlist"
                                        ? (openBlock(),
                                            createBlock(
                                                "div",
                                                {
                                                    key: 1,
                                                    class: "divide-y rounded-lg border",
                                                },
                                                [
                                                    !__props.waitlist.length
                                                        ? (openBlock(),
                                                            createBlock(
                                                                "p",
                                                                {
                                                                    key: 0,
                                                                    class: "p-6 text-muted-foreground",
                                                                },
                                                                toDisplayString(
                                                                    unref(t)(
                                                                        "No waitlist entries yet.",
                                                                        "Todavía no hay solicitudes.",
                                                                    ),
                                                                ),
                                                                1,
                                                            ))
                                                        : createCommentVNode("", true),
                                                    (openBlock(true),
                                                        createBlock(
                                                            Fragment,
                                                            null,
                                                            renderList(__props.waitlist, (entry) => {
                                                                return (
                                                                    openBlock(),
                                                                        createBlock(
                                                                            "div",
                                                                            {
                                                                                key: entry.id,
                                                                                class: "flex flex-wrap items-center justify-between gap-3 p-4",
                                                                            },
                                                                            [
                                                                                createVNode("div", {class: "min-w-0"}, [
                                                                                    createVNode(
                                                                                        "p",
                                                                                        {class: "break-all font-medium"},
                                                                                        toDisplayString(entry.email),
                                                                                        1,
                                                                                    ),
                                                                                    createVNode(
                                                                                        "p",
                                                                                        {class: "text-sm text-muted-foreground"},
                                                                                        toDisplayString(statusLabel(entry.status)) +
                                                                                        " · " +
                                                                                        toDisplayString(entry.locale) +
                                                                                        " · " +
                                                                                        toDisplayString(unref(t)("marketing", "marketing")) +
                                                                                        " " +
                                                                                        toDisplayString(
                                                                                            entry.marketing_consent
                                                                                                ? unref(t)("allowed", "permitido")
                                                                                                : unref(t)("not allowed", "no permitido"),
                                                                                        ) +
                                                                                        " · " +
                                                                                        toDisplayString(
                                                                                            /* @__PURE__ */ new Date(
                                                                                                entry.consented_at * 1e3,
                                                                                            ).toLocaleDateString(unref(language)),
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                createVNode("div", {class: "flex gap-2"}, [
                                                                                    createVNode(
                                                                                        unref(Button_default),
                                                                                        {
                                                                                            size: "sm",
                                                                                            variant: "outline",
                                                                                            disabled: busy.value,
                                                                                            onClick: ($event) =>
                                                                                                change(
                                                                                                    entry,
                                                                                                    entry.status === "waiting" ? "invited" : "waiting",
                                                                                                ),
                                                                                        },
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        entry.status === "waiting"
                                                                                                            ? unref(t)("Mark invited", "Marcar como invitado")
                                                                                                            : unref(t)("Mark waiting", "Marcar en espera"),
                                                                                                    ),
                                                                                                    1,
                                                                                                ),
                                                                                            ]),
                                                                                            _: 2,
                                                                                        },
                                                                                        1032,
                                                                                        ["disabled", "onClick"],
                                                                                    ),
                                                                                    createVNode(
                                                                                        unref(Button_default),
                                                                                        {
                                                                                            size: "sm",
                                                                                            variant: "ghost",
                                                                                            disabled: busy.value,
                                                                                            onClick: ($event) => change(entry, "delete"),
                                                                                        },
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(unref(t)("Delete", "Eliminar")),
                                                                                                    1,
                                                                                                ),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        },
                                                                                        8,
                                                                                        ["disabled", "onClick"],
                                                                                    ),
                                                                                ]),
                                                                            ],
                                                                        )
                                                                );
                                                            }),
                                                            128,
                                                        )),
                                                ],
                                            ))
                                        : tab.value === "accounts"
                                            ? (openBlock(),
                                                createBlock(
                                                    "div",
                                                    {
                                                        key: 2,
                                                        class: "divide-y rounded-lg border",
                                                    },
                                                    [
                                                        (openBlock(true),
                                                            createBlock(
                                                                Fragment,
                                                                null,
                                                                renderList(__props.accounts, (account) => {
                                                                    return (
                                                                        openBlock(),
                                                                            createBlock(
                                                                                "div",
                                                                                {
                                                                                    key: account.id,
                                                                                    class: "p-4",
                                                                                },
                                                                                [
                                                                                    createVNode(
                                                                                        "p",
                                                                                        {class: "font-medium"},
                                                                                        toDisplayString(account.name),
                                                                                        1,
                                                                                    ),
                                                                                    createVNode(
                                                                                        "p",
                                                                                        {class: "break-all text-sm text-muted-foreground"},
                                                                                        toDisplayString(account.email) +
                                                                                        " · " +
                                                                                        toDisplayString(
                                                                                            account.verified
                                                                                                ? unref(t)("verified", "verificado")
                                                                                                : unref(t)("unverified", "sin verificar"),
                                                                                        ) +
                                                                                        toDisplayString(
                                                                                            account.admin
                                                                                                ? " · " +
                                                                                                unref(t)(
                                                                                                    "platform administrator",
                                                                                                    "administrador de plataforma",
                                                                                                )
                                                                                                : "",
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                ],
                                                                            )
                                                                    );
                                                                }),
                                                                128,
                                                            )),
                                                    ],
                                                ))
                                            : tab.value === "audit"
                                                ? (openBlock(),
                                                    createBlock(
                                                        "div",
                                                        {
                                                            key: 3,
                                                            class: "divide-y rounded-lg border",
                                                        },
                                                        [
                                                            !__props.audit.length
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 0,
                                                                            class: "p-6 text-muted-foreground",
                                                                        },
                                                                        toDisplayString(
                                                                            unref(t)("No activity yet.", "Todavía no hay actividad."),
                                                                        ),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            (openBlock(true),
                                                                createBlock(
                                                                    Fragment,
                                                                    null,
                                                                    renderList(__props.audit, (event) => {
                                                                        return (
                                                                            openBlock(),
                                                                                createBlock(
                                                                                    "div",
                                                                                    {
                                                                                        key: event.id,
                                                                                        class: "p-4 text-sm",
                                                                                    },
                                                                                    toDisplayString(event.action) +
                                                                                    " · " +
                                                                                    toDisplayString(
                                                                                        /* @__PURE__ */ new Date(
                                                                                            event.occurred_at * 1e3,
                                                                                        ).toLocaleString(),
                                                                                    ) +
                                                                                    " · " +
                                                                                    toDisplayString(event.actor_id ?? "CLI") +
                                                                                    " · " +
                                                                                    toDisplayString(event.subject_id),
                                                                                    1,
                                                                                )
                                                                        );
                                                                    }),
                                                                    128,
                                                                )),
                                                        ],
                                                    ))
                                                : __props.deliveryHealth
                                                    ? (openBlock(),
                                                        createBlock(
                                                            "section",
                                                            {
                                                                key: 4,
                                                                class: "space-y-4 rounded-lg border p-4",
                                                                "aria-labelledby": "delivery-heading",
                                                            },
                                                            [
                                                                createVNode("div", null, [
                                                                    createVNode(
                                                                        "h2",
                                                                        {
                                                                            id: "delivery-heading",
                                                                            class: "font-semibold",
                                                                        },
                                                                        toDisplayString(
                                                                            unref(t)("Newsletter delivery", "Envíos de newsletters"),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                    createVNode(
                                                                        "p",
                                                                        {class: "text-sm text-muted-foreground"},
                                                                        toDisplayString(
                                                                            unref(t)(
                                                                                "Current delivery states across all workspaces. Refresh to update.",
                                                                                "Estados actuales de envío de todos los espacios. Actualiza para ver los cambios.",
                                                                            ),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                ]),
                                                                createVNode(
                                                                    "dl",
                                                                    {class: "grid gap-3 sm:grid-cols-2 lg:grid-cols-3"},
                                                                    [
                                                                        createVNode("div", null, [
                                                                            createVNode(
                                                                                "dt",
                                                                                null,
                                                                                toDisplayString(unref(t)("Pending", "Pendientes")),
                                                                                1,
                                                                            ),
                                                                            createVNode(
                                                                                "dd",
                                                                                {class: "font-semibold"},
                                                                                toDisplayString(__props.deliveryHealth.pending),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        createVNode("div", null, [
                                                                            createVNode(
                                                                                "dt",
                                                                                null,
                                                                                toDisplayString(unref(t)("Sending", "Enviando")),
                                                                                1,
                                                                            ),
                                                                            createVNode(
                                                                                "dd",
                                                                                {class: "font-semibold"},
                                                                                toDisplayString(__props.deliveryHealth.sending),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        createVNode("div", null, [
                                                                            createVNode(
                                                                                "dt",
                                                                                null,
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "Sending over 5 minutes",
                                                                                        "Enviando más de 5 minutos",
                                                                                    ),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                            createVNode(
                                                                                "dd",
                                                                                {class: "font-semibold"},
                                                                                toDisplayString(__props.deliveryHealth.stale_sending),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        createVNode("div", null, [
                                                                            createVNode(
                                                                                "dt",
                                                                                null,
                                                                                toDisplayString(unref(t)("Uncertain", "Inciertos")),
                                                                                1,
                                                                            ),
                                                                            createVNode(
                                                                                "dd",
                                                                                {class: "font-semibold"},
                                                                                toDisplayString(__props.deliveryHealth.uncertain),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        createVNode("div", null, [
                                                                            createVNode(
                                                                                "dt",
                                                                                null,
                                                                                toDisplayString(
                                                                                    unref(t)("Ambiguous matches", "Coincidencias ambiguas"),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                            createVNode(
                                                                                "dd",
                                                                                {class: "font-semibold"},
                                                                                toDisplayString(__props.deliveryHealth.ambiguous),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        createVNode("div", null, [
                                                                            createVNode(
                                                                                "dt",
                                                                                null,
                                                                                toDisplayString(unref(t)("Failed", "Fallidos")),
                                                                                1,
                                                                            ),
                                                                            createVNode(
                                                                                "dd",
                                                                                {class: "font-semibold"},
                                                                                toDisplayString(__props.deliveryHealth.failed),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        createVNode("div", null, [
                                                                            createVNode(
                                                                                "dt",
                                                                                null,
                                                                                toDisplayString(unref(t)("Suppressed", "Suprimidos")),
                                                                                1,
                                                                            ),
                                                                            createVNode(
                                                                                "dd",
                                                                                {class: "font-semibold"},
                                                                                toDisplayString(__props.deliveryHealth.suppressed),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                    ],
                                                                ),
                                                                createVNode("dl", {class: "space-y-1 text-sm"}, [
                                                                    createVNode("div", null, [
                                                                        createVNode(
                                                                            "dt",
                                                                            {class: "inline"},
                                                                            toDisplayString(
                                                                                unref(t)(
                                                                                    "Oldest uncertain claim",
                                                                                    "Envío incierto más antiguo",
                                                                                ),
                                                                            ) + ":",
                                                                            1,
                                                                        ),
                                                                        createVNode(
                                                                            "dd",
                                                                            {class: "inline"},
                                                                            toDisplayString(
                                                                                formatTime(
                                                                                    __props.deliveryHealth.oldest_uncertain_claimed_at,
                                                                                ),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    createVNode("div", null, [
                                                                        createVNode(
                                                                            "dt",
                                                                            {class: "inline"},
                                                                            toDisplayString(
                                                                                unref(t)(
                                                                                    "Last dispatch started",
                                                                                    "Último despacho iniciado",
                                                                                ),
                                                                            ) + ":",
                                                                            1,
                                                                        ),
                                                                        createVNode(
                                                                            "dd",
                                                                            {class: "inline"},
                                                                            toDisplayString(
                                                                                formatTime(__props.deliveryHealth.last_started_at),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    createVNode("div", null, [
                                                                        createVNode(
                                                                            "dt",
                                                                            {class: "inline"},
                                                                            toDisplayString(
                                                                                unref(t)(
                                                                                    "Last dispatch completed",
                                                                                    "Último despacho completado",
                                                                                ),
                                                                            ) + ":",
                                                                            1,
                                                                        ),
                                                                        createVNode(
                                                                            "dd",
                                                                            {class: "inline"},
                                                                            toDisplayString(
                                                                                formatTime(__props.deliveryHealth.last_succeeded_at),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    createVNode("div", null, [
                                                                        createVNode(
                                                                            "dt",
                                                                            {class: "inline"},
                                                                            toDisplayString(
                                                                                unref(t)("Last dispatch error", "Último error de despacho"),
                                                                            ) + ":",
                                                                            1,
                                                                        ),
                                                                        createVNode(
                                                                            "dd",
                                                                            {class: "inline"},
                                                                            toDisplayString(
                                                                                formatTime(__props.deliveryHealth.last_failed_at),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                ]),
                                                                createVNode(
                                                                    "p",
                                                                    {class: "text-sm text-muted-foreground"},
                                                                    toDisplayString(
                                                                        unref(t)(
                                                                            "A completed dispatch does not mean every message was delivered. Never automatically resend an uncertain delivery.",
                                                                            "Un despacho completado no significa que se hayan entregado todos los mensajes. No reenvíes automáticamente una entrega incierta.",
                                                                        ),
                                                                    ),
                                                                    1,
                                                                ),
                                                            ],
                                                        ))
                                                    : (openBlock(),
                                                        createBlock(
                                                            "output",
                                                            {
                                                                key: 5,
                                                                class: "rounded-lg border p-4 text-sm text-muted-foreground",
                                                            },
                                                            toDisplayString(
                                                                unref(t)(
                                                                    "Newsletter delivery health is temporarily unavailable.",
                                                                    "La salud de los envíos no está disponible temporalmente.",
                                                                ),
                                                            ),
                                                            1,
                                                        )),
                                    tab.value === "waitlist"
                                        ? (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 6,
                                                    class: "text-xs text-muted-foreground",
                                                },
                                                toDisplayString(
                                                    unref(t)(
                                                        "Showing the latest 200 records. Marking invited does not send an invitation.",
                                                        "Se muestran los últimos 200 registros. Marcar como invitado no envía una invitación.",
                                                    ),
                                                ),
                                                1,
                                            ))
                                        : createCommentVNode("", true),
                                ];
                        }),
                        _: 1,
                    },
                    _parent,
                ),
            );
        };
    },
});
// resources/js/pages/PlatformAdmin.vue
var _sfc_setup = PlatformAdmin_vue_vue_type_script_setup_true_lang_default.setup;
PlatformAdmin_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/PlatformAdmin.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var PlatformAdmin_default = PlatformAdmin_vue_vue_type_script_setup_true_lang_default;
export {PlatformAdmin_default as default};

//# sourceMappingURL=PlatformAdmin-B6KleF5f.js.map
