import {
    computed,
    createBlock,
    createCommentVNode,
    createTextVNode,
    createVNode,
    defineAsyncComponent,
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
import {ssrInterpolate, ssrRenderAttr, ssrRenderComponent, ssrRenderList,} from "vue/server-renderer";
import {Link} from "@inertiajs/vue3";
import {t as Badge_default} from "./badge-7rz90_qd.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {
    a as CardContent_default,
    i as CardDescription_default,
    n as CardHeader_default,
    r as CardFooter_default,
    s as Card_default,
    t as CardTitle_default,
} from "./card-B8FGPQNu.js";
import {
    a as TableBody_default,
    i as TableCell_default,
    n as TableHead_default,
    o as Table_default,
    r as TableRow_default,
    t as TableHeader_default,
} from "./table-YU1JDJb3.js";
import {t as WorkspaceShell_default} from "./WorkspaceShell-QCwadQ_a.js";
import {n as language, r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Dashboard.vue?vue&type=script&setup=true&lang.ts
var Dashboard_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Dashboard",
    __ssrInlineRender: true,
    props: {
        platformAdmin: {type: Boolean},
        activeWorkspace: {},
        overview: {},
    },
    setup(__props) {
        const DashboardExample = defineAsyncComponent(() => import("./DashboardExample-DFWhFPhj.js"));
        const showExample = ref(false);
        const props = __props;
        const actions = {
            subscriber_added: ["Newsletter subscriber added", "Suscriptor de boletín añadido"],
            subscriber_unsubscribed: ["Newsletter unsubscribe recorded", "Baja de boletín registrada"],
            newsletter_draft_saved: ["Newsletter draft saved", "Borrador de boletín guardado"],
            created: ["Workspace created", "Espacio de trabajo creado"],
            renamed: ["Workspace renamed", "Nombre del espacio actualizado"],
            member_removed: ["Member removed", "Miembro eliminado"],
            ownership_transferred: ["Ownership transferred", "Propiedad transferida"],
            member_left: ["Member left the workspace", "Miembro salió del espacio"],
            archived: ["Workspace archived", "Espacio archivado"],
            recovered: ["Workspace restored", "Espacio restaurado"],
            invitation_issued: ["Invitation created", "Invitación creada"],
            invitation_accepted: ["Invitation accepted", "Invitación aceptada"],
            invitation_revoked: ["Invitation revoked", "Invitación revocada"],
            account_registered: ["Personal workspace provisioned", "Espacio personal creado"],
        };
        const dateFormat = computed(
            () =>
                new Intl.DateTimeFormat(language.value, {
                    dateStyle: "medium",
                    timeStyle: "short",
                }),
        );

        function formatActivityTime(timestamp) {
            return dateFormat.value.format(/* @__PURE__ */ new Date(timestamp * 1e3));
        }

        function activityLabel(action) {
            const labels = actions[action];
            return labels ? t(...labels) : t("Workspace activity", "Actividad del espacio");
        }

        function workspaceUrl() {
            return "/workspaces/" + props.activeWorkspace.id;
        }

        function publishingUrl() {
            return "/w/" + props.activeWorkspace.id + "/publishing";
        }

        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    WorkspaceShell_default,
                    mergeProps(
                        {
                            title: showExample.value
                                ? unref(t)("Sample dashboard", "Panel de ejemplo")
                                : unref(t)("Workspace overview", "Resumen del espacio"),
                        },
                        _attrs,
                    ),
                    {
                        toolbar: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                if (__props.platformAdmin)
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                "as-child": "",
                                                variant: "outline",
                                                size: "sm",
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(Link),
                                                                {href: "/platform"},
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push)
                                                                            _push(
                                                                                `${ssrInterpolate(unref(t)("Platform admin", "Administración de plataforma"))}`,
                                                                            );
                                                                        else
                                                                            return [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)(
                                                                                            "Platform admin",
                                                                                            "Administración de plataforma",
                                                                                        ),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    else
                                                        return [
                                                            createVNode(
                                                                unref(Link),
                                                                {href: "/platform"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("Platform admin", "Administración de plataforma"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                else _push(`<!---->`);
                                if (showExample.value)
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                variant: "outline",
                                                size: "sm",
                                                onClick: ($event) => (showExample.value = false),
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            `${ssrInterpolate(unref(t)("Back to workspace overview", "Volver al resumen del espacio"))}`,
                                                        );
                                                    else
                                                        return [
                                                            createTextVNode(
                                                                toDisplayString(
                                                                    unref(t)(
                                                                        "Back to workspace overview",
                                                                        "Volver al resumen del espacio",
                                                                    ),
                                                                ),
                                                                1,
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                else
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                variant: "outline",
                                                size: "sm",
                                                onClick: ($event) => (showExample.value = true),
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            `${ssrInterpolate(unref(t)("Explore sample dashboard", "Explorar panel de ejemplo"))}`,
                                                        );
                                                    else
                                                        return [
                                                            createTextVNode(
                                                                toDisplayString(
                                                                    unref(t)("Explore sample dashboard", "Explorar panel de ejemplo"),
                                                                ),
                                                                1,
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                            } else
                                return [
                                    __props.platformAdmin
                                        ? (openBlock(),
                                            createBlock(
                                                unref(Button_default),
                                                {
                                                    key: 0,
                                                    "as-child": "",
                                                    variant: "outline",
                                                    size: "sm",
                                                },
                                                {
                                                    default: withCtx(() => [
                                                        createVNode(
                                                            unref(Link),
                                                            {href: "/platform"},
                                                            {
                                                                default: withCtx(() => [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)("Platform admin", "Administración de plataforma"),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                ]),
                                                                _: 1,
                                                            },
                                                        ),
                                                    ]),
                                                    _: 1,
                                                },
                                            ))
                                        : createCommentVNode("", true),
                                    showExample.value
                                        ? (openBlock(),
                                            createBlock(
                                                unref(Button_default),
                                                {
                                                    key: 1,
                                                    variant: "outline",
                                                    size: "sm",
                                                    onClick: ($event) => (showExample.value = false),
                                                },
                                                {
                                                    default: withCtx(() => [
                                                        createTextVNode(
                                                            toDisplayString(
                                                                unref(t)(
                                                                    "Back to workspace overview",
                                                                    "Volver al resumen del espacio",
                                                                ),
                                                            ),
                                                            1,
                                                        ),
                                                    ]),
                                                    _: 1,
                                                },
                                                8,
                                                ["onClick"],
                                            ))
                                        : (openBlock(),
                                            createBlock(
                                                unref(Button_default),
                                                {
                                                    key: 2,
                                                    variant: "outline",
                                                    size: "sm",
                                                    onClick: ($event) => (showExample.value = true),
                                                },
                                                {
                                                    default: withCtx(() => [
                                                        createTextVNode(
                                                            toDisplayString(
                                                                unref(t)("Explore sample dashboard", "Explorar panel de ejemplo"),
                                                            ),
                                                            1,
                                                        ),
                                                    ]),
                                                    _: 1,
                                                },
                                                8,
                                                ["onClick"],
                                            )),
                                ];
                        }),
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                if (showExample.value) {
                                    _push(`<!--[--><div class="flex flex-col items-start gap-2"${_scopeId}>`);
                                    _push(
                                        ssrRenderComponent(
                                            unref(Badge_default),
                                            {variant: "secondary"},
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(`${ssrInterpolate(unref(t)("Sample data", "Datos de ejemplo"))}`);
                                                    else
                                                        return [
                                                            createTextVNode(
                                                                toDisplayString(unref(t)("Sample data", "Datos de ejemplo")),
                                                                1,
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    _push(
                                        `<h1 class="text-2xl font-semibold tracking-tight"${_scopeId}>${ssrInterpolate(unref(t)("Sample dashboard", "Panel de ejemplo"))}</h1><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Explore Dashboard-01 with example data. Changes here are not saved to your workspace.", "Explora Dashboard-01 con datos de ejemplo. Los cambios no se guardan en tu espacio de trabajo."))}</p></div>`,
                                    );
                                    _push(ssrRenderComponent(unref(DashboardExample), null, null, _parent, _scopeId));
                                    _push(`<!--]-->`);
                                } else {
                                    _push(
                                        `<!--[--><div class="flex flex-wrap items-start justify-between gap-4"${_scopeId}><div class="flex min-w-0 flex-col gap-1"${_scopeId}><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Current workspace", "Espacio actual"))}</p><h1 class="text-2xl font-semibold break-words"${_scopeId}>${ssrInterpolate(__props.activeWorkspace.name)}</h1></div><div class="flex flex-wrap gap-2"${_scopeId}>`,
                                    );
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {"as-child": ""},
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(Link),
                                                                {href: publishingUrl()},
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push)
                                                                            _push(
                                                                                `${ssrInterpolate(unref(t)("Create a publication", "Crear publicación"))}`,
                                                                            );
                                                                        else
                                                                            return [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("Create a publication", "Crear publicación"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    else
                                                        return [
                                                            createVNode(
                                                                unref(Link),
                                                                {href: publishingUrl()},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("Create a publication", "Crear publicación"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                                8,
                                                                ["href"],
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                "as-child": "",
                                                variant: "outline",
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(Link),
                                                                {href: workspaceUrl()},
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push)
                                                                            _push(
                                                                                `${ssrInterpolate(unref(t)("Workspace settings", "Configuración del espacio"))}`,
                                                                            );
                                                                        else
                                                                            return [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)(
                                                                                            "Workspace settings",
                                                                                            "Configuración del espacio",
                                                                                        ),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    else
                                                        return [
                                                            createVNode(
                                                                unref(Link),
                                                                {href: workspaceUrl()},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("Workspace settings", "Configuración del espacio"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                                8,
                                                                ["href"],
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    _push(
                                        `</div></div><section${ssrRenderAttr("aria-label", unref(t)("Workspace metrics", "Métricas del espacio"))} class="grid min-w-0 gap-4 @lg/main:grid-cols-2 @4xl/main:grid-cols-4"${_scopeId}>`,
                                    );
                                    _push(
                                        ssrRenderComponent(
                                            unref(Card_default),
                                            {class: "bg-gradient-to-t from-primary/5 to-card"},
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push) {
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardHeader_default),
                                                                null,
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) {
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(CardDescription_default),
                                                                                    null,
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Members", "Miembros"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Members", "Miembros"),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl tabular-nums"},
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(__props.overview.memberCount)}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(__props.overview.memberCount),
                                                                                                        1,
                                                                                                    ),
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                        } else
                                                                            return [
                                                                                createVNode(unref(CardDescription_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(unref(t)("Members", "Miembros")),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl tabular-nums"},
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(__props.overview.memberCount),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardFooter_default),
                                                                {class: "text-sm text-muted-foreground"},
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push)
                                                                            _push(
                                                                                `${ssrInterpolate(unref(t)("People with access", "Personas con acceso"))}`,
                                                                            );
                                                                        else
                                                                            return [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("People with access", "Personas con acceso"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    } else
                                                        return [
                                                            createVNode(unref(CardHeader_default), null, {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(CardDescription_default), null, {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(unref(t)("Members", "Miembros")),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                    createVNode(
                                                                        unref(CardTitle_default),
                                                                        {class: "text-3xl tabular-nums"},
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(__props.overview.memberCount),
                                                                                    1,
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                    ),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                            createVNode(
                                                                unref(CardFooter_default),
                                                                {class: "text-sm text-muted-foreground"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("People with access", "Personas con acceso"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    if (__props.overview.pendingInvites !== null)
                                        _push(
                                            ssrRenderComponent(
                                                unref(Card_default),
                                                {class: "bg-gradient-to-t from-primary/5 to-card"},
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push) {
                                                            _push(
                                                                ssrRenderComponent(
                                                                    unref(CardHeader_default),
                                                                    null,
                                                                    {
                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                            if (_push) {
                                                                                _push(
                                                                                    ssrRenderComponent(
                                                                                        unref(CardDescription_default),
                                                                                        null,
                                                                                        {
                                                                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                                if (_push)
                                                                                                    _push(
                                                                                                        `${ssrInterpolate(unref(t)("Open invitations", "Invitaciones pendientes"))}`,
                                                                                                    );
                                                                                                else
                                                                                                    return [
                                                                                                        createTextVNode(
                                                                                                            toDisplayString(
                                                                                                                unref(t)(
                                                                                                                    "Open invitations",
                                                                                                                    "Invitaciones pendientes",
                                                                                                                ),
                                                                                                            ),
                                                                                                            1,
                                                                                                        ),
                                                                                                    ];
                                                                                            }),
                                                                                            _: 1,
                                                                                        },
                                                                                        _parent,
                                                                                        _scopeId,
                                                                                    ),
                                                                                );
                                                                                _push(
                                                                                    ssrRenderComponent(
                                                                                        unref(CardTitle_default),
                                                                                        {class: "text-3xl tabular-nums"},
                                                                                        {
                                                                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                                if (_push)
                                                                                                    _push(
                                                                                                        `${ssrInterpolate(__props.overview.pendingInvites)}`,
                                                                                                    );
                                                                                                else
                                                                                                    return [
                                                                                                        createTextVNode(
                                                                                                            toDisplayString(
                                                                                                                __props.overview.pendingInvites,
                                                                                                            ),
                                                                                                            1,
                                                                                                        ),
                                                                                                    ];
                                                                                            }),
                                                                                            _: 1,
                                                                                        },
                                                                                        _parent,
                                                                                        _scopeId,
                                                                                    ),
                                                                                );
                                                                            } else
                                                                                return [
                                                                                    createVNode(unref(CardDescription_default), null, {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    unref(t)(
                                                                                                        "Open invitations",
                                                                                                        "Invitaciones pendientes",
                                                                                                    ),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    }),
                                                                                    createVNode(
                                                                                        unref(CardTitle_default),
                                                                                        {class: "text-3xl tabular-nums"},
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(__props.overview.pendingInvites),
                                                                                                    1,
                                                                                                ),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        },
                                                                                    ),
                                                                                ];
                                                                        }),
                                                                        _: 1,
                                                                    },
                                                                    _parent,
                                                                    _scopeId,
                                                                ),
                                                            );
                                                            _push(
                                                                ssrRenderComponent(
                                                                    unref(CardFooter_default),
                                                                    {class: "text-sm text-muted-foreground"},
                                                                    {
                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                            if (_push)
                                                                                _push(
                                                                                    `${ssrInterpolate(unref(t)("Waiting for a response", "Esperando respuesta"))}`,
                                                                                );
                                                                            else
                                                                                return [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)(
                                                                                                "Waiting for a response",
                                                                                                "Esperando respuesta",
                                                                                            ),
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                ];
                                                                        }),
                                                                        _: 1,
                                                                    },
                                                                    _parent,
                                                                    _scopeId,
                                                                ),
                                                            );
                                                        } else
                                                            return [
                                                                createVNode(unref(CardHeader_default), null, {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(CardDescription_default), null, {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("Open invitations", "Invitaciones pendientes"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        }),
                                                                        createVNode(
                                                                            unref(CardTitle_default),
                                                                            {class: "text-3xl tabular-nums"},
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(__props.overview.pendingInvites),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                _: 1,
                                                                            },
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                }),
                                                                createVNode(
                                                                    unref(CardFooter_default),
                                                                    {class: "text-sm text-muted-foreground"},
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Waiting for a response", "Esperando respuesta"),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    },
                                                                ),
                                                            ];
                                                    }),
                                                    _: 1,
                                                },
                                                _parent,
                                                _scopeId,
                                            ),
                                        );
                                    else _push(`<!---->`);
                                    _push(
                                        ssrRenderComponent(
                                            unref(Card_default),
                                            {class: "bg-gradient-to-t from-primary/5 to-card"},
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push) {
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardHeader_default),
                                                                null,
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) {
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(CardDescription_default),
                                                                                    null,
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Recent events", "Eventos recientes"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)(
                                                                                                                "Recent events",
                                                                                                                "Eventos recientes",
                                                                                                            ),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl tabular-nums"},
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(__props.overview.recentActivity.length)}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            __props.overview.recentActivity.length,
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                        } else
                                                                            return [
                                                                                createVNode(unref(CardDescription_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)("Recent events", "Eventos recientes"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl tabular-nums"},
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    __props.overview.recentActivity.length,
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardFooter_default),
                                                                {class: "text-sm text-muted-foreground"},
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push)
                                                                            _push(
                                                                                `${ssrInterpolate(unref(t)("Activity shown below", "Actividad más abajo"))}`,
                                                                            );
                                                                        else
                                                                            return [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("Activity shown below", "Actividad más abajo"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    } else
                                                        return [
                                                            createVNode(unref(CardHeader_default), null, {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(CardDescription_default), null, {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Recent events", "Eventos recientes"),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                    createVNode(
                                                                        unref(CardTitle_default),
                                                                        {class: "text-3xl tabular-nums"},
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(__props.overview.recentActivity.length),
                                                                                    1,
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                    ),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                            createVNode(
                                                                unref(CardFooter_default),
                                                                {class: "text-sm text-muted-foreground"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("Activity shown below", "Actividad más abajo"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    _push(
                                        ssrRenderComponent(
                                            unref(Card_default),
                                            {class: "bg-gradient-to-t from-primary/5 to-card"},
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push) {
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardHeader_default),
                                                                null,
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) {
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(CardDescription_default),
                                                                                    null,
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Your role", "Tu rol"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Your role", "Tu rol"),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl capitalize"},
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(__props.activeWorkspace.role === "owner" ? unref(t)("Owner", "Propietario") : unref(t)("Member", "Miembro"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            __props.activeWorkspace.role === "owner"
                                                                                                                ? unref(t)("Owner", "Propietario")
                                                                                                                : unref(t)("Member", "Miembro"),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                        } else
                                                                            return [
                                                                                createVNode(unref(CardDescription_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(unref(t)("Your role", "Tu rol")),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl capitalize"},
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    __props.activeWorkspace.role === "owner"
                                                                                                        ? unref(t)("Owner", "Propietario")
                                                                                                        : unref(t)("Member", "Miembro"),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardFooter_default),
                                                                {class: "text-sm text-muted-foreground"},
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push)
                                                                            _push(
                                                                                `${ssrInterpolate(unref(t)("In this workspace", "En este espacio"))}`,
                                                                            );
                                                                        else
                                                                            return [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("In this workspace", "En este espacio"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    } else
                                                        return [
                                                            createVNode(unref(CardHeader_default), null, {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(CardDescription_default), null, {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(unref(t)("Your role", "Tu rol")),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                    createVNode(
                                                                        unref(CardTitle_default),
                                                                        {class: "text-3xl capitalize"},
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        __props.activeWorkspace.role === "owner"
                                                                                            ? unref(t)("Owner", "Propietario")
                                                                                            : unref(t)("Member", "Miembro"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                    ),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                            createVNode(
                                                                unref(CardFooter_default),
                                                                {class: "text-sm text-muted-foreground"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("In this workspace", "En este espacio"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    _push(`</section>`);
                                    _push(
                                        ssrRenderComponent(
                                            unref(Card_default),
                                            null,
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push) {
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardHeader_default),
                                                                null,
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) {
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(CardTitle_default),
                                                                                    null,
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Recent activity", "Actividad reciente"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)(
                                                                                                                "Recent activity",
                                                                                                                "Actividad reciente",
                                                                                                            ),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(CardDescription_default),
                                                                                    null,
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Events from this workspace only", "Solo eventos de este espacio"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)(
                                                                                                                "Events from this workspace only",
                                                                                                                "Solo eventos de este espacio",
                                                                                                            ),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                        } else
                                                                            return [
                                                                                createVNode(unref(CardTitle_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)("Recent activity", "Actividad reciente"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(unref(CardDescription_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "Events from this workspace only",
                                                                                                    "Solo eventos de este espacio",
                                                                                                ),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardContent_default),
                                                                null,
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) {
                                                                            if (__props.overview.recentActivity.length)
                                                                                _push(
                                                                                    ssrRenderComponent(
                                                                                        unref(Table_default),
                                                                                        null,
                                                                                        {
                                                                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                                if (_push) {
                                                                                                    _push(
                                                                                                        ssrRenderComponent(
                                                                                                            unref(TableHeader_default),
                                                                                                            null,
                                                                                                            {
                                                                                                                default: withCtx(
                                                                                                                    (_, _push, _parent, _scopeId) => {
                                                                                                                        if (_push)
                                                                                                                            _push(
                                                                                                                                ssrRenderComponent(
                                                                                                                                    unref(TableRow_default),
                                                                                                                                    null,
                                                                                                                                    {
                                                                                                                                        default: withCtx(
                                                                                                                                            (
                                                                                                                                                _,
                                                                                                                                                _push,
                                                                                                                                                _parent,
                                                                                                                                                _scopeId,
                                                                                                                                            ) => {
                                                                                                                                                if (_push) {
                                                                                                                                                    _push(
                                                                                                                                                        ssrRenderComponent(
                                                                                                                                                            unref(
                                                                                                                                                                TableHead_default,
                                                                                                                                                            ),
                                                                                                                                                            null,
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(
                                                                                                                                                                    (
                                                                                                                                                                        _,
                                                                                                                                                                        _push,
                                                                                                                                                                        _parent,
                                                                                                                                                                        _scopeId,
                                                                                                                                                                    ) => {
                                                                                                                                                                        if (_push)
                                                                                                                                                                            _push(
                                                                                                                                                                                `${ssrInterpolate(unref(t)("Activity", "Actividad"))}`,
                                                                                                                                                                            );
                                                                                                                                                                        else
                                                                                                                                                                            return [
                                                                                                                                                                                createTextVNode(
                                                                                                                                                                                    toDisplayString(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            t,
                                                                                                                                                                                        )(
                                                                                                                                                                                            "Activity",
                                                                                                                                                                                            "Actividad",
                                                                                                                                                                                        ),
                                                                                                                                                                                    ),
                                                                                                                                                                                    1,
                                                                                                                                                                                ),
                                                                                                                                                                            ];
                                                                                                                                                                    },
                                                                                                                                                                ),
                                                                                                                                                                _: 1,
                                                                                                                                                            },
                                                                                                                                                            _parent,
                                                                                                                                                            _scopeId,
                                                                                                                                                        ),
                                                                                                                                                    );
                                                                                                                                                    _push(
                                                                                                                                                        ssrRenderComponent(
                                                                                                                                                            unref(
                                                                                                                                                                TableHead_default,
                                                                                                                                                            ),
                                                                                                                                                            null,
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(
                                                                                                                                                                    (
                                                                                                                                                                        _,
                                                                                                                                                                        _push,
                                                                                                                                                                        _parent,
                                                                                                                                                                        _scopeId,
                                                                                                                                                                    ) => {
                                                                                                                                                                        if (_push)
                                                                                                                                                                            _push(
                                                                                                                                                                                `${ssrInterpolate(unref(t)("Time", "Hora"))}`,
                                                                                                                                                                            );
                                                                                                                                                                        else
                                                                                                                                                                            return [
                                                                                                                                                                                createTextVNode(
                                                                                                                                                                                    toDisplayString(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            t,
                                                                                                                                                                                        )(
                                                                                                                                                                                            "Time",
                                                                                                                                                                                            "Hora",
                                                                                                                                                                                        ),
                                                                                                                                                                                    ),
                                                                                                                                                                                    1,
                                                                                                                                                                                ),
                                                                                                                                                                            ];
                                                                                                                                                                    },
                                                                                                                                                                ),
                                                                                                                                                                _: 1,
                                                                                                                                                            },
                                                                                                                                                            _parent,
                                                                                                                                                            _scopeId,
                                                                                                                                                        ),
                                                                                                                                                    );
                                                                                                                                                } else
                                                                                                                                                    return [
                                                                                                                                                        createVNode(
                                                                                                                                                            unref(
                                                                                                                                                                TableHead_default,
                                                                                                                                                            ),
                                                                                                                                                            null,
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(
                                                                                                                                                                    () => [
                                                                                                                                                                        createTextVNode(
                                                                                                                                                                            toDisplayString(
                                                                                                                                                                                unref(t)(
                                                                                                                                                                                    "Activity",
                                                                                                                                                                                    "Actividad",
                                                                                                                                                                                ),
                                                                                                                                                                            ),
                                                                                                                                                                            1,
                                                                                                                                                                        ),
                                                                                                                                                                    ],
                                                                                                                                                                ),
                                                                                                                                                                _: 1,
                                                                                                                                                            },
                                                                                                                                                        ),
                                                                                                                                                        createVNode(
                                                                                                                                                            unref(
                                                                                                                                                                TableHead_default,
                                                                                                                                                            ),
                                                                                                                                                            null,
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(
                                                                                                                                                                    () => [
                                                                                                                                                                        createTextVNode(
                                                                                                                                                                            toDisplayString(
                                                                                                                                                                                unref(t)(
                                                                                                                                                                                    "Time",
                                                                                                                                                                                    "Hora",
                                                                                                                                                                                ),
                                                                                                                                                                            ),
                                                                                                                                                                            1,
                                                                                                                                                                        ),
                                                                                                                                                                    ],
                                                                                                                                                                ),
                                                                                                                                                                _: 1,
                                                                                                                                                            },
                                                                                                                                                        ),
                                                                                                                                                    ];
                                                                                                                                            },
                                                                                                                                        ),
                                                                                                                                        _: 1,
                                                                                                                                    },
                                                                                                                                    _parent,
                                                                                                                                    _scopeId,
                                                                                                                                ),
                                                                                                                            );
                                                                                                                        else
                                                                                                                            return [
                                                                                                                                createVNode(
                                                                                                                                    unref(TableRow_default),
                                                                                                                                    null,
                                                                                                                                    {
                                                                                                                                        default: withCtx(() => [
                                                                                                                                            createVNode(
                                                                                                                                                unref(TableHead_default),
                                                                                                                                                null,
                                                                                                                                                {
                                                                                                                                                    default: withCtx(() => [
                                                                                                                                                        createTextVNode(
                                                                                                                                                            toDisplayString(
                                                                                                                                                                unref(t)(
                                                                                                                                                                    "Activity",
                                                                                                                                                                    "Actividad",
                                                                                                                                                                ),
                                                                                                                                                            ),
                                                                                                                                                            1,
                                                                                                                                                        ),
                                                                                                                                                    ]),
                                                                                                                                                    _: 1,
                                                                                                                                                },
                                                                                                                                            ),
                                                                                                                                            createVNode(
                                                                                                                                                unref(TableHead_default),
                                                                                                                                                null,
                                                                                                                                                {
                                                                                                                                                    default: withCtx(() => [
                                                                                                                                                        createTextVNode(
                                                                                                                                                            toDisplayString(
                                                                                                                                                                unref(t)(
                                                                                                                                                                    "Time",
                                                                                                                                                                    "Hora",
                                                                                                                                                                ),
                                                                                                                                                            ),
                                                                                                                                                            1,
                                                                                                                                                        ),
                                                                                                                                                    ]),
                                                                                                                                                    _: 1,
                                                                                                                                                },
                                                                                                                                            ),
                                                                                                                                        ]),
                                                                                                                                        _: 1,
                                                                                                                                    },
                                                                                                                                ),
                                                                                                                            ];
                                                                                                                    },
                                                                                                                ),
                                                                                                                _: 1,
                                                                                                            },
                                                                                                            _parent,
                                                                                                            _scopeId,
                                                                                                        ),
                                                                                                    );
                                                                                                    _push(
                                                                                                        ssrRenderComponent(
                                                                                                            unref(TableBody_default),
                                                                                                            null,
                                                                                                            {
                                                                                                                default: withCtx(
                                                                                                                    (_, _push, _parent, _scopeId) => {
                                                                                                                        if (_push) {
                                                                                                                            _push(`<!--[-->`);
                                                                                                                            ssrRenderList(
                                                                                                                                __props.overview.recentActivity,
                                                                                                                                (event) => {
                                                                                                                                    _push(
                                                                                                                                        ssrRenderComponent(
                                                                                                                                            unref(TableRow_default),
                                                                                                                                            {key: event.eventId},
                                                                                                                                            {
                                                                                                                                                default: withCtx(
                                                                                                                                                    (
                                                                                                                                                        _,
                                                                                                                                                        _push,
                                                                                                                                                        _parent,
                                                                                                                                                        _scopeId,
                                                                                                                                                    ) => {
                                                                                                                                                        if (_push) {
                                                                                                                                                            _push(
                                                                                                                                                                ssrRenderComponent(
                                                                                                                                                                    unref(
                                                                                                                                                                        TableCell_default,
                                                                                                                                                                    ),
                                                                                                                                                                    null,
                                                                                                                                                                    {
                                                                                                                                                                        default:
                                                                                                                                                                            withCtx(
                                                                                                                                                                                (
                                                                                                                                                                                    _,
                                                                                                                                                                                    _push,
                                                                                                                                                                                    _parent,
                                                                                                                                                                                    _scopeId,
                                                                                                                                                                                ) => {
                                                                                                                                                                                    if (_push)
                                                                                                                                                                                        _push(
                                                                                                                                                                                            `${ssrInterpolate(activityLabel(event.action))}`,
                                                                                                                                                                                        );
                                                                                                                                                                                    else
                                                                                                                                                                                        return [
                                                                                                                                                                                            createTextVNode(
                                                                                                                                                                                                toDisplayString(
                                                                                                                                                                                                    activityLabel(
                                                                                                                                                                                                        event.action,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                ),
                                                                                                                                                                                                1,
                                                                                                                                                                                            ),
                                                                                                                                                                                        ];
                                                                                                                                                                                },
                                                                                                                                                                            ),
                                                                                                                                                                        _: 2,
                                                                                                                                                                    },
                                                                                                                                                                    _parent,
                                                                                                                                                                    _scopeId,
                                                                                                                                                                ),
                                                                                                                                                            );
                                                                                                                                                            _push(
                                                                                                                                                                ssrRenderComponent(
                                                                                                                                                                    unref(
                                                                                                                                                                        TableCell_default,
                                                                                                                                                                    ),
                                                                                                                                                                    {
                                                                                                                                                                        class:
                                                                                                                                                                            "text-muted-foreground",
                                                                                                                                                                    },
                                                                                                                                                                    {
                                                                                                                                                                        default:
                                                                                                                                                                            withCtx(
                                                                                                                                                                                (
                                                                                                                                                                                    _,
                                                                                                                                                                                    _push,
                                                                                                                                                                                    _parent,
                                                                                                                                                                                    _scopeId,
                                                                                                                                                                                ) => {
                                                                                                                                                                                    if (_push)
                                                                                                                                                                                        _push(
                                                                                                                                                                                            `<time${ssrRenderAttr("datetime", /* @__PURE__ */ new Date(event.occurredAt * 1e3).toISOString())}${_scopeId}>${ssrInterpolate(formatActivityTime(event.occurredAt))}</time>`,
                                                                                                                                                                                        );
                                                                                                                                                                                    else
                                                                                                                                                                                        return [
                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                "time",
                                                                                                                                                                                                {
                                                                                                                                                                                                    datetime:
                                                                                                                                                                                                    /* @__PURE__ */ new Date(
                                                                                                                                                                                                        event.occurredAt *
                                                                                                                                                                                                        1e3,
                                                                                                                                                                                                    ).toISOString(),
                                                                                                                                                                                                },
                                                                                                                                                                                                toDisplayString(
                                                                                                                                                                                                    formatActivityTime(
                                                                                                                                                                                                        event.occurredAt,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                ),
                                                                                                                                                                                                9,
                                                                                                                                                                                                [
                                                                                                                                                                                                    "datetime",
                                                                                                                                                                                                ],
                                                                                                                                                                                            ),
                                                                                                                                                                                        ];
                                                                                                                                                                                },
                                                                                                                                                                            ),
                                                                                                                                                                        _: 2,
                                                                                                                                                                    },
                                                                                                                                                                    _parent,
                                                                                                                                                                    _scopeId,
                                                                                                                                                                ),
                                                                                                                                                            );
                                                                                                                                                        } else
                                                                                                                                                            return [
                                                                                                                                                                createVNode(
                                                                                                                                                                    unref(
                                                                                                                                                                        TableCell_default,
                                                                                                                                                                    ),
                                                                                                                                                                    null,
                                                                                                                                                                    {
                                                                                                                                                                        default:
                                                                                                                                                                            withCtx(
                                                                                                                                                                                () => [
                                                                                                                                                                                    createTextVNode(
                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                            activityLabel(
                                                                                                                                                                                                event.action,
                                                                                                                                                                                            ),
                                                                                                                                                                                        ),
                                                                                                                                                                                        1,
                                                                                                                                                                                    ),
                                                                                                                                                                                ],
                                                                                                                                                                            ),
                                                                                                                                                                        _: 2,
                                                                                                                                                                    },
                                                                                                                                                                    1024,
                                                                                                                                                                ),
                                                                                                                                                                createVNode(
                                                                                                                                                                    unref(
                                                                                                                                                                        TableCell_default,
                                                                                                                                                                    ),
                                                                                                                                                                    {
                                                                                                                                                                        class:
                                                                                                                                                                            "text-muted-foreground",
                                                                                                                                                                    },
                                                                                                                                                                    {
                                                                                                                                                                        default:
                                                                                                                                                                            withCtx(
                                                                                                                                                                                () => [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        "time",
                                                                                                                                                                                        {
                                                                                                                                                                                            datetime:
                                                                                                                                                                                            /* @__PURE__ */ new Date(
                                                                                                                                                                                                event.occurredAt *
                                                                                                                                                                                                1e3,
                                                                                                                                                                                            ).toISOString(),
                                                                                                                                                                                        },
                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                            formatActivityTime(
                                                                                                                                                                                                event.occurredAt,
                                                                                                                                                                                            ),
                                                                                                                                                                                        ),
                                                                                                                                                                                        9,
                                                                                                                                                                                        [
                                                                                                                                                                                            "datetime",
                                                                                                                                                                                        ],
                                                                                                                                                                                    ),
                                                                                                                                                                                ],
                                                                                                                                                                            ),
                                                                                                                                                                        _: 2,
                                                                                                                                                                    },
                                                                                                                                                                    1024,
                                                                                                                                                                ),
                                                                                                                                                            ];
                                                                                                                                                    },
                                                                                                                                                ),
                                                                                                                                                _: 2,
                                                                                                                                            },
                                                                                                                                            _parent,
                                                                                                                                            _scopeId,
                                                                                                                                        ),
                                                                                                                                    );
                                                                                                                                },
                                                                                                                            );
                                                                                                                            _push(`<!--]-->`);
                                                                                                                        } else
                                                                                                                            return [
                                                                                                                                (openBlock(true),
                                                                                                                                    createBlock(
                                                                                                                                        Fragment,
                                                                                                                                        null,
                                                                                                                                        renderList(
                                                                                                                                            __props.overview.recentActivity,
                                                                                                                                            (event) => {
                                                                                                                                                return (
                                                                                                                                                    openBlock(),
                                                                                                                                                        createBlock(
                                                                                                                                                            unref(TableRow_default),
                                                                                                                                                            {key: event.eventId},
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(() => [
                                                                                                                                                                    createVNode(
                                                                                                                                                                        unref(
                                                                                                                                                                            TableCell_default,
                                                                                                                                                                        ),
                                                                                                                                                                        null,
                                                                                                                                                                        {
                                                                                                                                                                            default: withCtx(
                                                                                                                                                                                () => [
                                                                                                                                                                                    createTextVNode(
                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                            activityLabel(
                                                                                                                                                                                                event.action,
                                                                                                                                                                                            ),
                                                                                                                                                                                        ),
                                                                                                                                                                                        1,
                                                                                                                                                                                    ),
                                                                                                                                                                                ],
                                                                                                                                                                            ),
                                                                                                                                                                            _: 2,
                                                                                                                                                                        },
                                                                                                                                                                        1024,
                                                                                                                                                                    ),
                                                                                                                                                                    createVNode(
                                                                                                                                                                        unref(
                                                                                                                                                                            TableCell_default,
                                                                                                                                                                        ),
                                                                                                                                                                        {
                                                                                                                                                                            class:
                                                                                                                                                                                "text-muted-foreground",
                                                                                                                                                                        },
                                                                                                                                                                        {
                                                                                                                                                                            default: withCtx(
                                                                                                                                                                                () => [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        "time",
                                                                                                                                                                                        {
                                                                                                                                                                                            datetime:
                                                                                                                                                                                            /* @__PURE__ */ new Date(
                                                                                                                                                                                                event.occurredAt *
                                                                                                                                                                                                1e3,
                                                                                                                                                                                            ).toISOString(),
                                                                                                                                                                                        },
                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                            formatActivityTime(
                                                                                                                                                                                                event.occurredAt,
                                                                                                                                                                                            ),
                                                                                                                                                                                        ),
                                                                                                                                                                                        9,
                                                                                                                                                                                        [
                                                                                                                                                                                            "datetime",
                                                                                                                                                                                        ],
                                                                                                                                                                                    ),
                                                                                                                                                                                ],
                                                                                                                                                                            ),
                                                                                                                                                                            _: 2,
                                                                                                                                                                        },
                                                                                                                                                                        1024,
                                                                                                                                                                    ),
                                                                                                                                                                ]),
                                                                                                                                                                _: 2,
                                                                                                                                                            },
                                                                                                                                                            1024,
                                                                                                                                                        )
                                                                                                                                                );
                                                                                                                                            },
                                                                                                                                        ),
                                                                                                                                        128,
                                                                                                                                    )),
                                                                                                                            ];
                                                                                                                    },
                                                                                                                ),
                                                                                                                _: 1,
                                                                                                            },
                                                                                                            _parent,
                                                                                                            _scopeId,
                                                                                                        ),
                                                                                                    );
                                                                                                } else
                                                                                                    return [
                                                                                                        createVNode(unref(TableHeader_default), null, {
                                                                                                            default: withCtx(() => [
                                                                                                                createVNode(unref(TableRow_default), null, {
                                                                                                                    default: withCtx(() => [
                                                                                                                        createVNode(
                                                                                                                            unref(TableHead_default),
                                                                                                                            null,
                                                                                                                            {
                                                                                                                                default: withCtx(() => [
                                                                                                                                    createTextVNode(
                                                                                                                                        toDisplayString(
                                                                                                                                            unref(t)(
                                                                                                                                                "Activity",
                                                                                                                                                "Actividad",
                                                                                                                                            ),
                                                                                                                                        ),
                                                                                                                                        1,
                                                                                                                                    ),
                                                                                                                                ]),
                                                                                                                                _: 1,
                                                                                                                            },
                                                                                                                        ),
                                                                                                                        createVNode(
                                                                                                                            unref(TableHead_default),
                                                                                                                            null,
                                                                                                                            {
                                                                                                                                default: withCtx(() => [
                                                                                                                                    createTextVNode(
                                                                                                                                        toDisplayString(
                                                                                                                                            unref(t)("Time", "Hora"),
                                                                                                                                        ),
                                                                                                                                        1,
                                                                                                                                    ),
                                                                                                                                ]),
                                                                                                                                _: 1,
                                                                                                                            },
                                                                                                                        ),
                                                                                                                    ]),
                                                                                                                    _: 1,
                                                                                                                }),
                                                                                                            ]),
                                                                                                            _: 1,
                                                                                                        }),
                                                                                                        createVNode(unref(TableBody_default), null, {
                                                                                                            default: withCtx(() => [
                                                                                                                (openBlock(true),
                                                                                                                    createBlock(
                                                                                                                        Fragment,
                                                                                                                        null,
                                                                                                                        renderList(
                                                                                                                            __props.overview.recentActivity,
                                                                                                                            (event) => {
                                                                                                                                return (
                                                                                                                                    openBlock(),
                                                                                                                                        createBlock(
                                                                                                                                            unref(TableRow_default),
                                                                                                                                            {key: event.eventId},
                                                                                                                                            {
                                                                                                                                                default: withCtx(() => [
                                                                                                                                                    createVNode(
                                                                                                                                                        unref(TableCell_default),
                                                                                                                                                        null,
                                                                                                                                                        {
                                                                                                                                                            default: withCtx(() => [
                                                                                                                                                                createTextVNode(
                                                                                                                                                                    toDisplayString(
                                                                                                                                                                        activityLabel(
                                                                                                                                                                            event.action,
                                                                                                                                                                        ),
                                                                                                                                                                    ),
                                                                                                                                                                    1,
                                                                                                                                                                ),
                                                                                                                                                            ]),
                                                                                                                                                            _: 2,
                                                                                                                                                        },
                                                                                                                                                        1024,
                                                                                                                                                    ),
                                                                                                                                                    createVNode(
                                                                                                                                                        unref(TableCell_default),
                                                                                                                                                        {
                                                                                                                                                            class:
                                                                                                                                                                "text-muted-foreground",
                                                                                                                                                        },
                                                                                                                                                        {
                                                                                                                                                            default: withCtx(() => [
                                                                                                                                                                createVNode(
                                                                                                                                                                    "time",
                                                                                                                                                                    {
                                                                                                                                                                        datetime:
                                                                                                                                                                        /* @__PURE__ */ new Date(
                                                                                                                                                                            event.occurredAt *
                                                                                                                                                                            1e3,
                                                                                                                                                                        ).toISOString(),
                                                                                                                                                                    },
                                                                                                                                                                    toDisplayString(
                                                                                                                                                                        formatActivityTime(
                                                                                                                                                                            event.occurredAt,
                                                                                                                                                                        ),
                                                                                                                                                                    ),
                                                                                                                                                                    9,
                                                                                                                                                                    ["datetime"],
                                                                                                                                                                ),
                                                                                                                                                            ]),
                                                                                                                                                            _: 2,
                                                                                                                                                        },
                                                                                                                                                        1024,
                                                                                                                                                    ),
                                                                                                                                                ]),
                                                                                                                                                _: 2,
                                                                                                                                            },
                                                                                                                                            1024,
                                                                                                                                        )
                                                                                                                                );
                                                                                                                            },
                                                                                                                        ),
                                                                                                                        128,
                                                                                                                    )),
                                                                                                            ]),
                                                                                                            _: 1,
                                                                                                        }),
                                                                                                    ];
                                                                                            }),
                                                                                            _: 1,
                                                                                        },
                                                                                        _parent,
                                                                                        _scopeId,
                                                                                    ),
                                                                                );
                                                                            else
                                                                                _push(
                                                                                    `<p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("No activity yet. New changes appear when events are processed.", "Todavía no hay actividad. Los cambios aparecerán al procesarse los eventos."))}</p>`,
                                                                                );
                                                                        } else
                                                                            return [
                                                                                __props.overview.recentActivity.length
                                                                                    ? (openBlock(),
                                                                                        createBlock(
                                                                                            unref(Table_default),
                                                                                            {key: 0},
                                                                                            {
                                                                                                default: withCtx(() => [
                                                                                                    createVNode(unref(TableHeader_default), null, {
                                                                                                        default: withCtx(() => [
                                                                                                            createVNode(unref(TableRow_default), null, {
                                                                                                                default: withCtx(() => [
                                                                                                                    createVNode(
                                                                                                                        unref(TableHead_default),
                                                                                                                        null,
                                                                                                                        {
                                                                                                                            default: withCtx(() => [
                                                                                                                                createTextVNode(
                                                                                                                                    toDisplayString(
                                                                                                                                        unref(t)(
                                                                                                                                            "Activity",
                                                                                                                                            "Actividad",
                                                                                                                                        ),
                                                                                                                                    ),
                                                                                                                                    1,
                                                                                                                                ),
                                                                                                                            ]),
                                                                                                                            _: 1,
                                                                                                                        },
                                                                                                                    ),
                                                                                                                    createVNode(
                                                                                                                        unref(TableHead_default),
                                                                                                                        null,
                                                                                                                        {
                                                                                                                            default: withCtx(() => [
                                                                                                                                createTextVNode(
                                                                                                                                    toDisplayString(
                                                                                                                                        unref(t)("Time", "Hora"),
                                                                                                                                    ),
                                                                                                                                    1,
                                                                                                                                ),
                                                                                                                            ]),
                                                                                                                            _: 1,
                                                                                                                        },
                                                                                                                    ),
                                                                                                                ]),
                                                                                                                _: 1,
                                                                                                            }),
                                                                                                        ]),
                                                                                                        _: 1,
                                                                                                    }),
                                                                                                    createVNode(unref(TableBody_default), null, {
                                                                                                        default: withCtx(() => [
                                                                                                            (openBlock(true),
                                                                                                                createBlock(
                                                                                                                    Fragment,
                                                                                                                    null,
                                                                                                                    renderList(
                                                                                                                        __props.overview.recentActivity,
                                                                                                                        (event) => {
                                                                                                                            return (
                                                                                                                                openBlock(),
                                                                                                                                    createBlock(
                                                                                                                                        unref(TableRow_default),
                                                                                                                                        {key: event.eventId},
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createVNode(
                                                                                                                                                    unref(TableCell_default),
                                                                                                                                                    null,
                                                                                                                                                    {
                                                                                                                                                        default: withCtx(() => [
                                                                                                                                                            createTextVNode(
                                                                                                                                                                toDisplayString(
                                                                                                                                                                    activityLabel(
                                                                                                                                                                        event.action,
                                                                                                                                                                    ),
                                                                                                                                                                ),
                                                                                                                                                                1,
                                                                                                                                                            ),
                                                                                                                                                        ]),
                                                                                                                                                        _: 2,
                                                                                                                                                    },
                                                                                                                                                    1024,
                                                                                                                                                ),
                                                                                                                                                createVNode(
                                                                                                                                                    unref(TableCell_default),
                                                                                                                                                    {
                                                                                                                                                        class:
                                                                                                                                                            "text-muted-foreground",
                                                                                                                                                    },
                                                                                                                                                    {
                                                                                                                                                        default: withCtx(() => [
                                                                                                                                                            createVNode(
                                                                                                                                                                "time",
                                                                                                                                                                {
                                                                                                                                                                    datetime:
                                                                                                                                                                    /* @__PURE__ */ new Date(
                                                                                                                                                                        event.occurredAt *
                                                                                                                                                                        1e3,
                                                                                                                                                                    ).toISOString(),
                                                                                                                                                                },
                                                                                                                                                                toDisplayString(
                                                                                                                                                                    formatActivityTime(
                                                                                                                                                                        event.occurredAt,
                                                                                                                                                                    ),
                                                                                                                                                                ),
                                                                                                                                                                9,
                                                                                                                                                                ["datetime"],
                                                                                                                                                            ),
                                                                                                                                                        ]),
                                                                                                                                                        _: 2,
                                                                                                                                                    },
                                                                                                                                                    1024,
                                                                                                                                                ),
                                                                                                                                            ]),
                                                                                                                                            _: 2,
                                                                                                                                        },
                                                                                                                                        1024,
                                                                                                                                    )
                                                                                                                            );
                                                                                                                        },
                                                                                                                    ),
                                                                                                                    128,
                                                                                                                )),
                                                                                                        ]),
                                                                                                        _: 1,
                                                                                                    }),
                                                                                                ]),
                                                                                                _: 1,
                                                                                            },
                                                                                        ))
                                                                                    : (openBlock(),
                                                                                        createBlock(
                                                                                            "p",
                                                                                            {
                                                                                                key: 1,
                                                                                                class: "text-sm text-muted-foreground",
                                                                                            },
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "No activity yet. New changes appear when events are processed.",
                                                                                                    "Todavía no hay actividad. Los cambios aparecerán al procesarse los eventos.",
                                                                                                ),
                                                                                            ),
                                                                                            1,
                                                                                        )),
                                                                            ];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    } else
                                                        return [
                                                            createVNode(unref(CardHeader_default), null, {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(CardTitle_default), null, {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Recent activity", "Actividad reciente"),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                    createVNode(unref(CardDescription_default), null, {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "Events from this workspace only",
                                                                                        "Solo eventos de este espacio",
                                                                                    ),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                            createVNode(unref(CardContent_default), null, {
                                                                default: withCtx(() => [
                                                                    __props.overview.recentActivity.length
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Table_default),
                                                                                {key: 0},
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createVNode(unref(TableHeader_default), null, {
                                                                                            default: withCtx(() => [
                                                                                                createVNode(unref(TableRow_default), null, {
                                                                                                    default: withCtx(() => [
                                                                                                        createVNode(unref(TableHead_default), null, {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)("Activity", "Actividad"),
                                                                                                                    ),
                                                                                                                    1,
                                                                                                                ),
                                                                                                            ]),
                                                                                                            _: 1,
                                                                                                        }),
                                                                                                        createVNode(unref(TableHead_default), null, {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(unref(t)("Time", "Hora")),
                                                                                                                    1,
                                                                                                                ),
                                                                                                            ]),
                                                                                                            _: 1,
                                                                                                        }),
                                                                                                    ]),
                                                                                                    _: 1,
                                                                                                }),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        }),
                                                                                        createVNode(unref(TableBody_default), null, {
                                                                                            default: withCtx(() => [
                                                                                                (openBlock(true),
                                                                                                    createBlock(
                                                                                                        Fragment,
                                                                                                        null,
                                                                                                        renderList(
                                                                                                            __props.overview.recentActivity,
                                                                                                            (event) => {
                                                                                                                return (
                                                                                                                    openBlock(),
                                                                                                                        createBlock(
                                                                                                                            unref(TableRow_default),
                                                                                                                            {key: event.eventId},
                                                                                                                            {
                                                                                                                                default: withCtx(() => [
                                                                                                                                    createVNode(
                                                                                                                                        unref(TableCell_default),
                                                                                                                                        null,
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createTextVNode(
                                                                                                                                                    toDisplayString(
                                                                                                                                                        activityLabel(event.action),
                                                                                                                                                    ),
                                                                                                                                                    1,
                                                                                                                                                ),
                                                                                                                                            ]),
                                                                                                                                            _: 2,
                                                                                                                                        },
                                                                                                                                        1024,
                                                                                                                                    ),
                                                                                                                                    createVNode(
                                                                                                                                        unref(TableCell_default),
                                                                                                                                        {class: "text-muted-foreground"},
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createVNode(
                                                                                                                                                    "time",
                                                                                                                                                    {
                                                                                                                                                        datetime:
                                                                                                                                                        /* @__PURE__ */ new Date(
                                                                                                                                                            event.occurredAt * 1e3,
                                                                                                                                                        ).toISOString(),
                                                                                                                                                    },
                                                                                                                                                    toDisplayString(
                                                                                                                                                        formatActivityTime(
                                                                                                                                                            event.occurredAt,
                                                                                                                                                        ),
                                                                                                                                                    ),
                                                                                                                                                    9,
                                                                                                                                                    ["datetime"],
                                                                                                                                                ),
                                                                                                                                            ]),
                                                                                                                                            _: 2,
                                                                                                                                        },
                                                                                                                                        1024,
                                                                                                                                    ),
                                                                                                                                ]),
                                                                                                                                _: 2,
                                                                                                                            },
                                                                                                                            1024,
                                                                                                                        )
                                                                                                                );
                                                                                                            },
                                                                                                        ),
                                                                                                        128,
                                                                                                    )),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        }),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                            ))
                                                                        : (openBlock(),
                                                                            createBlock(
                                                                                "p",
                                                                                {
                                                                                    key: 1,
                                                                                    class: "text-sm text-muted-foreground",
                                                                                },
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "No activity yet. New changes appear when events are processed.",
                                                                                        "Todavía no hay actividad. Los cambios aparecerán al procesarse los eventos.",
                                                                                    ),
                                                                                ),
                                                                                1,
                                                                            )),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                        ];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    _push(`<!--]-->`);
                                }
                            } else
                                return [
                                    showExample.value
                                        ? (openBlock(),
                                            createBlock(
                                                Fragment,
                                                {key: 0},
                                                [
                                                    createVNode("div", {class: "flex flex-col items-start gap-2"}, [
                                                        createVNode(
                                                            unref(Badge_default),
                                                            {variant: "secondary"},
                                                            {
                                                                default: withCtx(() => [
                                                                    createTextVNode(
                                                                        toDisplayString(unref(t)("Sample data", "Datos de ejemplo")),
                                                                        1,
                                                                    ),
                                                                ]),
                                                                _: 1,
                                                            },
                                                        ),
                                                        createVNode(
                                                            "h1",
                                                            {class: "text-2xl font-semibold tracking-tight"},
                                                            toDisplayString(unref(t)("Sample dashboard", "Panel de ejemplo")),
                                                            1,
                                                        ),
                                                        createVNode(
                                                            "p",
                                                            {class: "text-sm text-muted-foreground"},
                                                            toDisplayString(
                                                                unref(t)(
                                                                    "Explore Dashboard-01 with example data. Changes here are not saved to your workspace.",
                                                                    "Explora Dashboard-01 con datos de ejemplo. Los cambios no se guardan en tu espacio de trabajo.",
                                                                ),
                                                            ),
                                                            1,
                                                        ),
                                                    ]),
                                                    createVNode(unref(DashboardExample)),
                                                ],
                                                64,
                                            ))
                                        : (openBlock(),
                                            createBlock(
                                                Fragment,
                                                {key: 1},
                                                [
                                                    createVNode(
                                                        "div",
                                                        {class: "flex flex-wrap items-start justify-between gap-4"},
                                                        [
                                                            createVNode("div", {class: "flex min-w-0 flex-col gap-1"}, [
                                                                createVNode(
                                                                    "p",
                                                                    {class: "text-sm text-muted-foreground"},
                                                                    toDisplayString(unref(t)("Current workspace", "Espacio actual")),
                                                                    1,
                                                                ),
                                                                createVNode(
                                                                    "h1",
                                                                    {class: "text-2xl font-semibold break-words"},
                                                                    toDisplayString(__props.activeWorkspace.name),
                                                                    1,
                                                                ),
                                                            ]),
                                                            createVNode("div", {class: "flex flex-wrap gap-2"}, [
                                                                createVNode(
                                                                    unref(Button_default),
                                                                    {"as-child": ""},
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createVNode(
                                                                                unref(Link),
                                                                                {href: publishingUrl()},
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "Create a publication",
                                                                                                    "Crear publicación",
                                                                                                ),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["href"],
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    },
                                                                ),
                                                                createVNode(
                                                                    unref(Button_default),
                                                                    {
                                                                        "as-child": "",
                                                                        variant: "outline",
                                                                    },
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createVNode(
                                                                                unref(Link),
                                                                                {href: workspaceUrl()},
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "Workspace settings",
                                                                                                    "Configuración del espacio",
                                                                                                ),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["href"],
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    },
                                                                ),
                                                            ]),
                                                        ],
                                                    ),
                                                    createVNode(
                                                        "section",
                                                        {
                                                            "aria-label": unref(t)("Workspace metrics", "Métricas del espacio"),
                                                            class:
                                                                "grid min-w-0 gap-4 @lg/main:grid-cols-2 @4xl/main:grid-cols-4",
                                                        },
                                                        [
                                                            createVNode(
                                                                unref(Card_default),
                                                                {class: "bg-gradient-to-t from-primary/5 to-card"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(CardHeader_default), null, {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(CardDescription_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(unref(t)("Members", "Miembros")),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl tabular-nums"},
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(__props.overview.memberCount),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        }),
                                                                        createVNode(
                                                                            unref(CardFooter_default),
                                                                            {class: "text-sm text-muted-foreground"},
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("People with access", "Personas con acceso"),
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                _: 1,
                                                                            },
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                            __props.overview.pendingInvites !== null
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        unref(Card_default),
                                                                        {
                                                                            key: 0,
                                                                            class: "bg-gradient-to-t from-primary/5 to-card",
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(CardHeader_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createVNode(unref(CardDescription_default), null, {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "Open invitations",
                                                                                                            "Invitaciones pendientes",
                                                                                                        ),
                                                                                                    ),
                                                                                                    1,
                                                                                                ),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        }),
                                                                                        createVNode(
                                                                                            unref(CardTitle_default),
                                                                                            {class: "text-3xl tabular-nums"},
                                                                                            {
                                                                                                default: withCtx(() => [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            __props.overview.pendingInvites,
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ]),
                                                                                                _: 1,
                                                                                            },
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(
                                                                                    unref(CardFooter_default),
                                                                                    {class: "text-sm text-muted-foreground"},
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    unref(t)(
                                                                                                        "Waiting for a response",
                                                                                                        "Esperando respuesta",
                                                                                                    ),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            createVNode(
                                                                unref(Card_default),
                                                                {class: "bg-gradient-to-t from-primary/5 to-card"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(CardHeader_default), null, {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(CardDescription_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)("Recent events", "Eventos recientes"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl tabular-nums"},
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    __props.overview.recentActivity.length,
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        }),
                                                                        createVNode(
                                                                            unref(CardFooter_default),
                                                                            {class: "text-sm text-muted-foreground"},
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)(
                                                                                                "Activity shown below",
                                                                                                "Actividad más abajo",
                                                                                            ),
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                _: 1,
                                                                            },
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                            createVNode(
                                                                unref(Card_default),
                                                                {class: "bg-gradient-to-t from-primary/5 to-card"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(CardHeader_default), null, {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(CardDescription_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(unref(t)("Your role", "Tu rol")),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(
                                                                                    unref(CardTitle_default),
                                                                                    {class: "text-3xl capitalize"},
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    __props.activeWorkspace.role === "owner"
                                                                                                        ? unref(t)("Owner", "Propietario")
                                                                                                        : unref(t)("Member", "Miembro"),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        }),
                                                                        createVNode(
                                                                            unref(CardFooter_default),
                                                                            {class: "text-sm text-muted-foreground"},
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("In this workspace", "En este espacio"),
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                _: 1,
                                                                            },
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                        ],
                                                        8,
                                                        ["aria-label"],
                                                    ),
                                                    createVNode(unref(Card_default), null, {
                                                        default: withCtx(() => [
                                                            createVNode(unref(CardHeader_default), null, {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(CardTitle_default), null, {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Recent activity", "Actividad reciente"),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                    createVNode(unref(CardDescription_default), null, {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "Events from this workspace only",
                                                                                        "Solo eventos de este espacio",
                                                                                    ),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                            createVNode(unref(CardContent_default), null, {
                                                                default: withCtx(() => [
                                                                    __props.overview.recentActivity.length
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Table_default),
                                                                                {key: 0},
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createVNode(unref(TableHeader_default), null, {
                                                                                            default: withCtx(() => [
                                                                                                createVNode(unref(TableRow_default), null, {
                                                                                                    default: withCtx(() => [
                                                                                                        createVNode(unref(TableHead_default), null, {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)("Activity", "Actividad"),
                                                                                                                    ),
                                                                                                                    1,
                                                                                                                ),
                                                                                                            ]),
                                                                                                            _: 1,
                                                                                                        }),
                                                                                                        createVNode(unref(TableHead_default), null, {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(unref(t)("Time", "Hora")),
                                                                                                                    1,
                                                                                                                ),
                                                                                                            ]),
                                                                                                            _: 1,
                                                                                                        }),
                                                                                                    ]),
                                                                                                    _: 1,
                                                                                                }),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        }),
                                                                                        createVNode(unref(TableBody_default), null, {
                                                                                            default: withCtx(() => [
                                                                                                (openBlock(true),
                                                                                                    createBlock(
                                                                                                        Fragment,
                                                                                                        null,
                                                                                                        renderList(
                                                                                                            __props.overview.recentActivity,
                                                                                                            (event) => {
                                                                                                                return (
                                                                                                                    openBlock(),
                                                                                                                        createBlock(
                                                                                                                            unref(TableRow_default),
                                                                                                                            {key: event.eventId},
                                                                                                                            {
                                                                                                                                default: withCtx(() => [
                                                                                                                                    createVNode(
                                                                                                                                        unref(TableCell_default),
                                                                                                                                        null,
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createTextVNode(
                                                                                                                                                    toDisplayString(
                                                                                                                                                        activityLabel(event.action),
                                                                                                                                                    ),
                                                                                                                                                    1,
                                                                                                                                                ),
                                                                                                                                            ]),
                                                                                                                                            _: 2,
                                                                                                                                        },
                                                                                                                                        1024,
                                                                                                                                    ),
                                                                                                                                    createVNode(
                                                                                                                                        unref(TableCell_default),
                                                                                                                                        {class: "text-muted-foreground"},
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createVNode(
                                                                                                                                                    "time",
                                                                                                                                                    {
                                                                                                                                                        datetime:
                                                                                                                                                        /* @__PURE__ */ new Date(
                                                                                                                                                            event.occurredAt * 1e3,
                                                                                                                                                        ).toISOString(),
                                                                                                                                                    },
                                                                                                                                                    toDisplayString(
                                                                                                                                                        formatActivityTime(
                                                                                                                                                            event.occurredAt,
                                                                                                                                                        ),
                                                                                                                                                    ),
                                                                                                                                                    9,
                                                                                                                                                    ["datetime"],
                                                                                                                                                ),
                                                                                                                                            ]),
                                                                                                                                            _: 2,
                                                                                                                                        },
                                                                                                                                        1024,
                                                                                                                                    ),
                                                                                                                                ]),
                                                                                                                                _: 2,
                                                                                                                            },
                                                                                                                            1024,
                                                                                                                        )
                                                                                                                );
                                                                                                            },
                                                                                                        ),
                                                                                                        128,
                                                                                                    )),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        }),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                            ))
                                                                        : (openBlock(),
                                                                            createBlock(
                                                                                "p",
                                                                                {
                                                                                    key: 1,
                                                                                    class: "text-sm text-muted-foreground",
                                                                                },
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "No activity yet. New changes appear when events are processed.",
                                                                                        "Todavía no hay actividad. Los cambios aparecerán al procesarse los eventos.",
                                                                                    ),
                                                                                ),
                                                                                1,
                                                                            )),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                        ]),
                                                        _: 1,
                                                    }),
                                                ],
                                                64,
                                            )),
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
// resources/js/pages/Dashboard.vue
var _sfc_setup = Dashboard_vue_vue_type_script_setup_true_lang_default.setup;
Dashboard_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Dashboard.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Dashboard_default = Dashboard_vue_vue_type_script_setup_true_lang_default;
export {Dashboard_default as default};

//# sourceMappingURL=Dashboard-V-ftO7Yo.js.map
