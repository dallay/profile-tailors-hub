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
import {Link, router} from "@inertiajs/vue3";
import {
    m as Alert_default,
    p as AlertDescription_default,
    t as WorkspaceShell_default,
} from "./WorkspaceShell-QCwadQ_a.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {
    a as CardContent_default,
    i as CardDescription_default,
    n as CardHeader_default,
    s as Card_default,
    t as CardTitle_default,
} from "./card-B8FGPQNu.js";
import {
    a as Empty_default,
    i as EmptyDescription_default,
    r as EmptyHeader_default,
    t as EmptyTitle_default,
} from "./empty-b5aHQr8O.js";
import {
    a as TableBody_default,
    i as TableCell_default,
    n as TableHead_default,
    o as Table_default,
    r as TableRow_default,
    t as TableHeader_default,
} from "./table-YU1JDJb3.js";
import {n as message, r as post} from "./workspace-requests-40ahzLnc.js";
import {r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Workspaces/Archived.vue?vue&type=script&setup=true&lang.ts
var Archived_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Archived",
    __ssrInlineRender: true,
    props: {
        archivedWorkspaces: {},
        csrfToken: {},
    },
    setup(__props) {
        const props = __props;
        const busy = ref(false);
        const error = ref("");

        async function restore(id) {
            if (busy.value) return;
            busy.value = true;
            error.value = "";
            try {
                const result = await post(
                    "/workspaces/" + id + "/actions",
                    {action: "restore"},
                    props.csrfToken,
                );
                if (result.next) router.visit(result.next);
            } catch (reason) {
                error.value = message(reason);
            } finally {
                busy.value = false;
            }
        }

        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    WorkspaceShell_default,
                    mergeProps({title: unref(t)("Archived workspaces", "Espacios archivados")}, _attrs),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    `<div class="flex flex-wrap items-center justify-between gap-3"${_scopeId}><h1 class="text-2xl font-semibold tracking-tight"${_scopeId}>${ssrInterpolate(unref(t)("Archived workspaces", "Espacios archivados"))}</h1>`,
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
                                                            {href: "/workspaces"},
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            `${ssrInterpolate(unref(t)("All workspaces", "Todos los espacios"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("All workspaces", "Todos los espacios"),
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
                                                            {href: "/workspaces"},
                                                            {
                                                                default: withCtx(() => [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)("All workspaces", "Todos los espacios"),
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
                                _push(`</div>`);
                                if (error.value)
                                    _push(
                                        ssrRenderComponent(
                                            unref(Alert_default),
                                            {variant: "destructive"},
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(AlertDescription_default),
                                                                null,
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) _push(`${ssrInterpolate(error.value)}`);
                                                                        else return [createTextVNode(toDisplayString(error.value), 1)];
                                                                    }),
                                                                    _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    else
                                                        return [
                                                            createVNode(unref(AlertDescription_default), null, {
                                                                default: withCtx(() => [
                                                                    createTextVNode(toDisplayString(error.value), 1),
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
                                else _push(`<!---->`);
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
                                                                                                `${ssrInterpolate(unref(t)("Recover a workspace", "Recuperar un espacio"))}`,
                                                                                            );
                                                                                        else
                                                                                            return [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "Recover a workspace",
                                                                                                            "Recuperar un espacio",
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
                                                                                                `${ssrInterpolate(unref(t)("An empty workspace can be restored for 30 days.", "Puedes restaurar un espacio vacío durante 30 días."))}`,
                                                                                            );
                                                                                        else
                                                                                            return [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "An empty workspace can be restored for 30 days.",
                                                                                                            "Puedes restaurar un espacio vacío durante 30 días.",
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
                                                                                            unref(t)(
                                                                                                "Recover a workspace",
                                                                                                "Recuperar un espacio",
                                                                                            ),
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
                                                                                                "An empty workspace can be restored for 30 days.",
                                                                                                "Puedes restaurar un espacio vacío durante 30 días.",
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
                                                                        if (__props.archivedWorkspaces.length)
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
                                                                                                                                                                            `${ssrInterpolate(unref(t)("Workspace", "Espacio de trabajo"))}`,
                                                                                                                                                                        );
                                                                                                                                                                    else
                                                                                                                                                                        return [
                                                                                                                                                                            createTextVNode(
                                                                                                                                                                                toDisplayString(
                                                                                                                                                                                    unref(t)(
                                                                                                                                                                                        "Workspace",
                                                                                                                                                                                        "Espacio de trabajo",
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
                                                                                                                                                        {class: "text-right"},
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
                                                                                                                                                                            `${ssrInterpolate(unref(t)("Actions", "Acciones"))}`,
                                                                                                                                                                        );
                                                                                                                                                                    else
                                                                                                                                                                        return [
                                                                                                                                                                            createTextVNode(
                                                                                                                                                                                toDisplayString(
                                                                                                                                                                                    unref(t)(
                                                                                                                                                                                        "Actions",
                                                                                                                                                                                        "Acciones",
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
                                                                                                                                                                                "Workspace",
                                                                                                                                                                                "Espacio de trabajo",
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
                                                                                                                                                        {class: "text-right"},
                                                                                                                                                        {
                                                                                                                                                            default: withCtx(
                                                                                                                                                                () => [
                                                                                                                                                                    createTextVNode(
                                                                                                                                                                        toDisplayString(
                                                                                                                                                                            unref(t)(
                                                                                                                                                                                "Actions",
                                                                                                                                                                                "Acciones",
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
                                                                                                                                                                "Workspace",
                                                                                                                                                                "Espacio de trabajo",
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
                                                                                                                                            {class: "text-right"},
                                                                                                                                            {
                                                                                                                                                default: withCtx(() => [
                                                                                                                                                    createTextVNode(
                                                                                                                                                        toDisplayString(
                                                                                                                                                            unref(t)(
                                                                                                                                                                "Actions",
                                                                                                                                                                "Acciones",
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
                                                                                                                            __props.archivedWorkspaces,
                                                                                                                            (space) => {
                                                                                                                                _push(
                                                                                                                                    ssrRenderComponent(
                                                                                                                                        unref(TableRow_default),
                                                                                                                                        {key: space.id},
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
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        (
                                                                                                                                                                            _,
                                                                                                                                                                            _push,
                                                                                                                                                                            _parent,
                                                                                                                                                                            _scopeId,
                                                                                                                                                                        ) => {
                                                                                                                                                                            if (_push)
                                                                                                                                                                                _push(
                                                                                                                                                                                    `${ssrInterpolate(space.name)}`,
                                                                                                                                                                                );
                                                                                                                                                                            else
                                                                                                                                                                                return [
                                                                                                                                                                                    createTextVNode(
                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                            space.name,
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
                                                                                                                                                                        "text-right",
                                                                                                                                                                },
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
                                                                                                                                                                                    ssrRenderComponent(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            Button_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        {
                                                                                                                                                                                            variant:
                                                                                                                                                                                                "outline",
                                                                                                                                                                                            size: "sm",
                                                                                                                                                                                            disabled:
                                                                                                                                                                                            busy.value,
                                                                                                                                                                                            onClick:
                                                                                                                                                                                                (
                                                                                                                                                                                                    $event,
                                                                                                                                                                                                ) =>
                                                                                                                                                                                                    restore(
                                                                                                                                                                                                        space.id,
                                                                                                                                                                                                    ),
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
                                                                                                                                                                                                        if (
                                                                                                                                                                                                            _push
                                                                                                                                                                                                        )
                                                                                                                                                                                                            _push(
                                                                                                                                                                                                                `${ssrInterpolate(unref(t)("Restore", "Restaurar"))}`,
                                                                                                                                                                                                            );
                                                                                                                                                                                                        else
                                                                                                                                                                                                            return [
                                                                                                                                                                                                                createTextVNode(
                                                                                                                                                                                                                    toDisplayString(
                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                            t,
                                                                                                                                                                                                                        )(
                                                                                                                                                                                                                            "Restore",
                                                                                                                                                                                                                            "Restaurar",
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
                                                                                                                                                                            else
                                                                                                                                                                                return [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            Button_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        {
                                                                                                                                                                                            variant:
                                                                                                                                                                                                "outline",
                                                                                                                                                                                            size: "sm",
                                                                                                                                                                                            disabled:
                                                                                                                                                                                            busy.value,
                                                                                                                                                                                            onClick:
                                                                                                                                                                                                (
                                                                                                                                                                                                    $event,
                                                                                                                                                                                                ) =>
                                                                                                                                                                                                    restore(
                                                                                                                                                                                                        space.id,
                                                                                                                                                                                                    ),
                                                                                                                                                                                        },
                                                                                                                                                                                        {
                                                                                                                                                                                            default:
                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                    () => [
                                                                                                                                                                                                        createTextVNode(
                                                                                                                                                                                                            toDisplayString(
                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                    t,
                                                                                                                                                                                                                )(
                                                                                                                                                                                                                    "Restore",
                                                                                                                                                                                                                    "Restaurar",
                                                                                                                                                                                                                ),
                                                                                                                                                                                                            ),
                                                                                                                                                                                                            1,
                                                                                                                                                                                                        ),
                                                                                                                                                                                                    ],
                                                                                                                                                                                                ),
                                                                                                                                                                                            _: 1,
                                                                                                                                                                                        },
                                                                                                                                                                                        8,
                                                                                                                                                                                        [
                                                                                                                                                                                            "disabled",
                                                                                                                                                                                            "onClick",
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
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createTextVNode(
                                                                                                                                                                                toDisplayString(
                                                                                                                                                                                    space.name,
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
                                                                                                                                                                        "text-right",
                                                                                                                                                                },
                                                                                                                                                                {
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createVNode(
                                                                                                                                                                                unref(
                                                                                                                                                                                    Button_default,
                                                                                                                                                                                ),
                                                                                                                                                                                {
                                                                                                                                                                                    variant:
                                                                                                                                                                                        "outline",
                                                                                                                                                                                    size: "sm",
                                                                                                                                                                                    disabled:
                                                                                                                                                                                    busy.value,
                                                                                                                                                                                    onClick: (
                                                                                                                                                                                        $event,
                                                                                                                                                                                    ) =>
                                                                                                                                                                                        restore(
                                                                                                                                                                                            space.id,
                                                                                                                                                                                        ),
                                                                                                                                                                                },
                                                                                                                                                                                {
                                                                                                                                                                                    default:
                                                                                                                                                                                        withCtx(
                                                                                                                                                                                            () => [
                                                                                                                                                                                                createTextVNode(
                                                                                                                                                                                                    toDisplayString(
                                                                                                                                                                                                        unref(
                                                                                                                                                                                                            t,
                                                                                                                                                                                                        )(
                                                                                                                                                                                                            "Restore",
                                                                                                                                                                                                            "Restaurar",
                                                                                                                                                                                                        ),
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    1,
                                                                                                                                                                                                ),
                                                                                                                                                                                            ],
                                                                                                                                                                                        ),
                                                                                                                                                                                    _: 1,
                                                                                                                                                                                },
                                                                                                                                                                                8,
                                                                                                                                                                                [
                                                                                                                                                                                    "disabled",
                                                                                                                                                                                    "onClick",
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
                                                                                                                                        __props.archivedWorkspaces,
                                                                                                                                        (space) => {
                                                                                                                                            return (
                                                                                                                                                openBlock(),
                                                                                                                                                    createBlock(
                                                                                                                                                        unref(TableRow_default),
                                                                                                                                                        {key: space.id},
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
                                                                                                                                                                                        space.name,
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
                                                                                                                                                                        class: "text-right",
                                                                                                                                                                    },
                                                                                                                                                                    {
                                                                                                                                                                        default: withCtx(
                                                                                                                                                                            () => [
                                                                                                                                                                                createVNode(
                                                                                                                                                                                    unref(
                                                                                                                                                                                        Button_default,
                                                                                                                                                                                    ),
                                                                                                                                                                                    {
                                                                                                                                                                                        variant:
                                                                                                                                                                                            "outline",
                                                                                                                                                                                        size: "sm",
                                                                                                                                                                                        disabled:
                                                                                                                                                                                        busy.value,
                                                                                                                                                                                        onClick: (
                                                                                                                                                                                            $event,
                                                                                                                                                                                        ) =>
                                                                                                                                                                                            restore(
                                                                                                                                                                                                space.id,
                                                                                                                                                                                            ),
                                                                                                                                                                                    },
                                                                                                                                                                                    {
                                                                                                                                                                                        default:
                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                () => [
                                                                                                                                                                                                    createTextVNode(
                                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                t,
                                                                                                                                                                                                            )(
                                                                                                                                                                                                                "Restore",
                                                                                                                                                                                                                "Restaurar",
                                                                                                                                                                                                            ),
                                                                                                                                                                                                        ),
                                                                                                                                                                                                        1,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                ],
                                                                                                                                                                                            ),
                                                                                                                                                                                        _: 1,
                                                                                                                                                                                    },
                                                                                                                                                                                    8,
                                                                                                                                                                                    [
                                                                                                                                                                                        "disabled",
                                                                                                                                                                                        "onClick",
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
                                                                                                                                            "Workspace",
                                                                                                                                            "Espacio de trabajo",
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
                                                                                                                        {class: "text-right"},
                                                                                                                        {
                                                                                                                            default: withCtx(() => [
                                                                                                                                createTextVNode(
                                                                                                                                    toDisplayString(
                                                                                                                                        unref(t)("Actions", "Acciones"),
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
                                                                                                                        __props.archivedWorkspaces,
                                                                                                                        (space) => {
                                                                                                                            return (
                                                                                                                                openBlock(),
                                                                                                                                    createBlock(
                                                                                                                                        unref(TableRow_default),
                                                                                                                                        {key: space.id},
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createVNode(
                                                                                                                                                    unref(TableCell_default),
                                                                                                                                                    null,
                                                                                                                                                    {
                                                                                                                                                        default: withCtx(() => [
                                                                                                                                                            createTextVNode(
                                                                                                                                                                toDisplayString(
                                                                                                                                                                    space.name,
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
                                                                                                                                                    {class: "text-right"},
                                                                                                                                                    {
                                                                                                                                                        default: withCtx(() => [
                                                                                                                                                            createVNode(
                                                                                                                                                                unref(Button_default),
                                                                                                                                                                {
                                                                                                                                                                    variant: "outline",
                                                                                                                                                                    size: "sm",
                                                                                                                                                                    disabled: busy.value,
                                                                                                                                                                    onClick: ($event) =>
                                                                                                                                                                        restore(space.id),
                                                                                                                                                                },
                                                                                                                                                                {
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createTextVNode(
                                                                                                                                                                                toDisplayString(
                                                                                                                                                                                    unref(t)(
                                                                                                                                                                                        "Restore",
                                                                                                                                                                                        "Restaurar",
                                                                                                                                                                                    ),
                                                                                                                                                                                ),
                                                                                                                                                                                1,
                                                                                                                                                                            ),
                                                                                                                                                                        ],
                                                                                                                                                                    ),
                                                                                                                                                                    _: 1,
                                                                                                                                                                },
                                                                                                                                                                8,
                                                                                                                                                                ["disabled", "onClick"],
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
                                                                                ssrRenderComponent(
                                                                                    unref(Empty_default),
                                                                                    null,
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    ssrRenderComponent(
                                                                                                        unref(EmptyHeader_default),
                                                                                                        null,
                                                                                                        {
                                                                                                            default: withCtx(
                                                                                                                (_, _push, _parent, _scopeId) => {
                                                                                                                    if (_push) {
                                                                                                                        _push(
                                                                                                                            ssrRenderComponent(
                                                                                                                                unref(EmptyTitle_default),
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
                                                                                                                                                    `${ssrInterpolate(unref(t)("No recoverable workspaces", "No hay espacios para recuperar"))}`,
                                                                                                                                                );
                                                                                                                                            else
                                                                                                                                                return [
                                                                                                                                                    createTextVNode(
                                                                                                                                                        toDisplayString(
                                                                                                                                                            unref(t)(
                                                                                                                                                                "No recoverable workspaces",
                                                                                                                                                                "No hay espacios para recuperar",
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
                                                                                                                                unref(EmptyDescription_default),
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
                                                                                                                                                    `${ssrInterpolate(unref(t)("Archived workspaces you can restore will appear here.", "Aquí aparecerán los espacios archivados que puedes restaurar."))}`,
                                                                                                                                                );
                                                                                                                                            else
                                                                                                                                                return [
                                                                                                                                                    createTextVNode(
                                                                                                                                                        toDisplayString(
                                                                                                                                                            unref(t)(
                                                                                                                                                                "Archived workspaces you can restore will appear here.",
                                                                                                                                                                "Aquí aparecerán los espacios archivados que puedes restaurar.",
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
                                                                                                                                unref(EmptyTitle_default),
                                                                                                                                null,
                                                                                                                                {
                                                                                                                                    default: withCtx(() => [
                                                                                                                                        createTextVNode(
                                                                                                                                            toDisplayString(
                                                                                                                                                unref(t)(
                                                                                                                                                    "No recoverable workspaces",
                                                                                                                                                    "No hay espacios para recuperar",
                                                                                                                                                ),
                                                                                                                                            ),
                                                                                                                                            1,
                                                                                                                                        ),
                                                                                                                                    ]),
                                                                                                                                    _: 1,
                                                                                                                                },
                                                                                                                            ),
                                                                                                                            createVNode(
                                                                                                                                unref(EmptyDescription_default),
                                                                                                                                null,
                                                                                                                                {
                                                                                                                                    default: withCtx(() => [
                                                                                                                                        createTextVNode(
                                                                                                                                            toDisplayString(
                                                                                                                                                unref(t)(
                                                                                                                                                    "Archived workspaces you can restore will appear here.",
                                                                                                                                                    "Aquí aparecerán los espacios archivados que puedes restaurar.",
                                                                                                                                                ),
                                                                                                                                            ),
                                                                                                                                            1,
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
                                                                                            else
                                                                                                return [
                                                                                                    createVNode(unref(EmptyHeader_default), null, {
                                                                                                        default: withCtx(() => [
                                                                                                            createVNode(unref(EmptyTitle_default), null, {
                                                                                                                default: withCtx(() => [
                                                                                                                    createTextVNode(
                                                                                                                        toDisplayString(
                                                                                                                            unref(t)(
                                                                                                                                "No recoverable workspaces",
                                                                                                                                "No hay espacios para recuperar",
                                                                                                                            ),
                                                                                                                        ),
                                                                                                                        1,
                                                                                                                    ),
                                                                                                                ]),
                                                                                                                _: 1,
                                                                                                            }),
                                                                                                            createVNode(
                                                                                                                unref(EmptyDescription_default),
                                                                                                                null,
                                                                                                                {
                                                                                                                    default: withCtx(() => [
                                                                                                                        createTextVNode(
                                                                                                                            toDisplayString(
                                                                                                                                unref(t)(
                                                                                                                                    "Archived workspaces you can restore will appear here.",
                                                                                                                                    "Aquí aparecerán los espacios archivados que puedes restaurar.",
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
                                                                                                    }),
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
                                                                            __props.archivedWorkspaces.length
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
                                                                                                                                        "Workspace",
                                                                                                                                        "Espacio de trabajo",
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
                                                                                                                    {class: "text-right"},
                                                                                                                    {
                                                                                                                        default: withCtx(() => [
                                                                                                                            createTextVNode(
                                                                                                                                toDisplayString(
                                                                                                                                    unref(t)("Actions", "Acciones"),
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
                                                                                                                    __props.archivedWorkspaces,
                                                                                                                    (space) => {
                                                                                                                        return (
                                                                                                                            openBlock(),
                                                                                                                                createBlock(
                                                                                                                                    unref(TableRow_default),
                                                                                                                                    {key: space.id},
                                                                                                                                    {
                                                                                                                                        default: withCtx(() => [
                                                                                                                                            createVNode(
                                                                                                                                                unref(TableCell_default),
                                                                                                                                                null,
                                                                                                                                                {
                                                                                                                                                    default: withCtx(() => [
                                                                                                                                                        createTextVNode(
                                                                                                                                                            toDisplayString(
                                                                                                                                                                space.name,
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
                                                                                                                                                {class: "text-right"},
                                                                                                                                                {
                                                                                                                                                    default: withCtx(() => [
                                                                                                                                                        createVNode(
                                                                                                                                                            unref(Button_default),
                                                                                                                                                            {
                                                                                                                                                                variant: "outline",
                                                                                                                                                                size: "sm",
                                                                                                                                                                disabled: busy.value,
                                                                                                                                                                onClick: ($event) =>
                                                                                                                                                                    restore(space.id),
                                                                                                                                                            },
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(() => [
                                                                                                                                                                    createTextVNode(
                                                                                                                                                                        toDisplayString(
                                                                                                                                                                            unref(t)(
                                                                                                                                                                                "Restore",
                                                                                                                                                                                "Restaurar",
                                                                                                                                                                            ),
                                                                                                                                                                        ),
                                                                                                                                                                        1,
                                                                                                                                                                    ),
                                                                                                                                                                ]),
                                                                                                                                                                _: 1,
                                                                                                                                                            },
                                                                                                                                                            8,
                                                                                                                                                            ["disabled", "onClick"],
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
                                                                                        unref(Empty_default),
                                                                                        {key: 1},
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createVNode(unref(EmptyHeader_default), null, {
                                                                                                    default: withCtx(() => [
                                                                                                        createVNode(unref(EmptyTitle_default), null, {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)(
                                                                                                                            "No recoverable workspaces",
                                                                                                                            "No hay espacios para recuperar",
                                                                                                                        ),
                                                                                                                    ),
                                                                                                                    1,
                                                                                                                ),
                                                                                                            ]),
                                                                                                            _: 1,
                                                                                                        }),
                                                                                                        createVNode(
                                                                                                            unref(EmptyDescription_default),
                                                                                                            null,
                                                                                                            {
                                                                                                                default: withCtx(() => [
                                                                                                                    createTextVNode(
                                                                                                                        toDisplayString(
                                                                                                                            unref(t)(
                                                                                                                                "Archived workspaces you can restore will appear here.",
                                                                                                                                "Aquí aparecerán los espacios archivados que puedes restaurar.",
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
                                                                                                }),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        },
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
                                                                                unref(t)("Recover a workspace", "Recuperar un espacio"),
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
                                                                                    "An empty workspace can be restored for 30 days.",
                                                                                    "Puedes restaurar un espacio vacío durante 30 días.",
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
                                                                __props.archivedWorkspaces.length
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
                                                                                                                    unref(t)(
                                                                                                                        "Workspace",
                                                                                                                        "Espacio de trabajo",
                                                                                                                    ),
                                                                                                                ),
                                                                                                                1,
                                                                                                            ),
                                                                                                        ]),
                                                                                                        _: 1,
                                                                                                    }),
                                                                                                    createVNode(
                                                                                                        unref(TableHead_default),
                                                                                                        {class: "text-right"},
                                                                                                        {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)("Actions", "Acciones"),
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
                                                                                                    renderList(__props.archivedWorkspaces, (space) => {
                                                                                                        return (
                                                                                                            openBlock(),
                                                                                                                createBlock(
                                                                                                                    unref(TableRow_default),
                                                                                                                    {key: space.id},
                                                                                                                    {
                                                                                                                        default: withCtx(() => [
                                                                                                                            createVNode(
                                                                                                                                unref(TableCell_default),
                                                                                                                                null,
                                                                                                                                {
                                                                                                                                    default: withCtx(() => [
                                                                                                                                        createTextVNode(
                                                                                                                                            toDisplayString(space.name),
                                                                                                                                            1,
                                                                                                                                        ),
                                                                                                                                    ]),
                                                                                                                                    _: 2,
                                                                                                                                },
                                                                                                                                1024,
                                                                                                                            ),
                                                                                                                            createVNode(
                                                                                                                                unref(TableCell_default),
                                                                                                                                {class: "text-right"},
                                                                                                                                {
                                                                                                                                    default: withCtx(() => [
                                                                                                                                        createVNode(
                                                                                                                                            unref(Button_default),
                                                                                                                                            {
                                                                                                                                                variant: "outline",
                                                                                                                                                size: "sm",
                                                                                                                                                disabled: busy.value,
                                                                                                                                                onClick: ($event) =>
                                                                                                                                                    restore(space.id),
                                                                                                                                            },
                                                                                                                                            {
                                                                                                                                                default: withCtx(() => [
                                                                                                                                                    createTextVNode(
                                                                                                                                                        toDisplayString(
                                                                                                                                                            unref(t)(
                                                                                                                                                                "Restore",
                                                                                                                                                                "Restaurar",
                                                                                                                                                            ),
                                                                                                                                                        ),
                                                                                                                                                        1,
                                                                                                                                                    ),
                                                                                                                                                ]),
                                                                                                                                                _: 1,
                                                                                                                                            },
                                                                                                                                            8,
                                                                                                                                            ["disabled", "onClick"],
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
                                                                                                    }),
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
                                                                            unref(Empty_default),
                                                                            {key: 1},
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createVNode(unref(EmptyHeader_default), null, {
                                                                                        default: withCtx(() => [
                                                                                            createVNode(unref(EmptyTitle_default), null, {
                                                                                                default: withCtx(() => [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)(
                                                                                                                "No recoverable workspaces",
                                                                                                                "No hay espacios para recuperar",
                                                                                                            ),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ]),
                                                                                                _: 1,
                                                                                            }),
                                                                                            createVNode(unref(EmptyDescription_default), null, {
                                                                                                default: withCtx(() => [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)(
                                                                                                                "Archived workspaces you can restore will appear here.",
                                                                                                                "Aquí aparecerán los espacios archivados que puedes restaurar.",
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
                                                                                ]),
                                                                                _: 1,
                                                                            },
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
                            } else
                                return [
                                    createVNode(
                                        "div",
                                        {class: "flex flex-wrap items-center justify-between gap-3"},
                                        [
                                            createVNode(
                                                "h1",
                                                {class: "text-2xl font-semibold tracking-tight"},
                                                toDisplayString(unref(t)("Archived workspaces", "Espacios archivados")),
                                                1,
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
                                                            {href: "/workspaces"},
                                                            {
                                                                default: withCtx(() => [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)("All workspaces", "Todos los espacios"),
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
                                    ),
                                    error.value
                                        ? (openBlock(),
                                            createBlock(
                                                unref(Alert_default),
                                                {
                                                    key: 0,
                                                    variant: "destructive",
                                                },
                                                {
                                                    default: withCtx(() => [
                                                        createVNode(unref(AlertDescription_default), null, {
                                                            default: withCtx(() => [
                                                                createTextVNode(toDisplayString(error.value), 1),
                                                            ]),
                                                            _: 1,
                                                        }),
                                                    ]),
                                                    _: 1,
                                                },
                                            ))
                                        : createCommentVNode("", true),
                                    createVNode(unref(Card_default), null, {
                                        default: withCtx(() => [
                                            createVNode(unref(CardHeader_default), null, {
                                                default: withCtx(() => [
                                                    createVNode(unref(CardTitle_default), null, {
                                                        default: withCtx(() => [
                                                            createTextVNode(
                                                                toDisplayString(
                                                                    unref(t)("Recover a workspace", "Recuperar un espacio"),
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
                                                                        "An empty workspace can be restored for 30 days.",
                                                                        "Puedes restaurar un espacio vacío durante 30 días.",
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
                                                    __props.archivedWorkspaces.length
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
                                                                                                        unref(t)("Workspace", "Espacio de trabajo"),
                                                                                                    ),
                                                                                                    1,
                                                                                                ),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        }),
                                                                                        createVNode(
                                                                                            unref(TableHead_default),
                                                                                            {class: "text-right"},
                                                                                            {
                                                                                                default: withCtx(() => [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Actions", "Acciones"),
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
                                                                                        renderList(__props.archivedWorkspaces, (space) => {
                                                                                            return (
                                                                                                openBlock(),
                                                                                                    createBlock(
                                                                                                        unref(TableRow_default),
                                                                                                        {key: space.id},
                                                                                                        {
                                                                                                            default: withCtx(() => [
                                                                                                                createVNode(
                                                                                                                    unref(TableCell_default),
                                                                                                                    null,
                                                                                                                    {
                                                                                                                        default: withCtx(() => [
                                                                                                                            createTextVNode(
                                                                                                                                toDisplayString(space.name),
                                                                                                                                1,
                                                                                                                            ),
                                                                                                                        ]),
                                                                                                                        _: 2,
                                                                                                                    },
                                                                                                                    1024,
                                                                                                                ),
                                                                                                                createVNode(
                                                                                                                    unref(TableCell_default),
                                                                                                                    {class: "text-right"},
                                                                                                                    {
                                                                                                                        default: withCtx(() => [
                                                                                                                            createVNode(
                                                                                                                                unref(Button_default),
                                                                                                                                {
                                                                                                                                    variant: "outline",
                                                                                                                                    size: "sm",
                                                                                                                                    disabled: busy.value,
                                                                                                                                    onClick: ($event) =>
                                                                                                                                        restore(space.id),
                                                                                                                                },
                                                                                                                                {
                                                                                                                                    default: withCtx(() => [
                                                                                                                                        createTextVNode(
                                                                                                                                            toDisplayString(
                                                                                                                                                unref(t)(
                                                                                                                                                    "Restore",
                                                                                                                                                    "Restaurar",
                                                                                                                                                ),
                                                                                                                                            ),
                                                                                                                                            1,
                                                                                                                                        ),
                                                                                                                                    ]),
                                                                                                                                    _: 1,
                                                                                                                                },
                                                                                                                                8,
                                                                                                                                ["disabled", "onClick"],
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
                                                                                        }),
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
                                                                unref(Empty_default),
                                                                {key: 1},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(EmptyHeader_default), null, {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(EmptyTitle_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "No recoverable workspaces",
                                                                                                    "No hay espacios para recuperar",
                                                                                                ),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                }),
                                                                                createVNode(unref(EmptyDescription_default), null, {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "Archived workspaces you can restore will appear here.",
                                                                                                    "Aquí aparecerán los espacios archivados que puedes restaurar.",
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
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            )),
                                                ]),
                                                _: 1,
                                            }),
                                        ]),
                                        _: 1,
                                    }),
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
// resources/js/pages/Workspaces/Archived.vue
var _sfc_setup = Archived_vue_vue_type_script_setup_true_lang_default.setup;
Archived_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Workspaces/Archived.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Archived_default = Archived_vue_vue_type_script_setup_true_lang_default;
export {Archived_default as default};

//# sourceMappingURL=Archived-BAg-9Clr.js.map
