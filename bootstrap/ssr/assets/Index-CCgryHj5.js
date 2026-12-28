import {
    computed,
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
    withModifiers,
} from "vue";
import {ssrInterpolate, ssrRenderComponent, ssrRenderList} from "vue/server-renderer";
import {Link, router} from "@inertiajs/vue3";
import {Archive, Ellipsis, Plus, UsersRound} from "@lucide/vue";
import {
    _ as DropdownMenuGroup_default,
    a as FieldLabel_default,
    g as DropdownMenuItem_default,
    h as DropdownMenuTrigger_default,
    i as Input_default,
    m as Alert_default,
    o as Field_default,
    p as AlertDescription_default,
    r as CreateWorkspaceDialog_default,
    s as DialogTrigger_default,
    t as WorkspaceShell_default,
    v as DropdownMenuContent_default,
    y as DropdownMenu_default,
} from "./WorkspaceShell-QCwadQ_a.js";
import {t as Badge_default} from "./badge-7rz90_qd.js";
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
    n as EmptyMedia_default,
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
// resources/js/pages/Workspaces/Index.vue?vue&type=script&setup=true&lang.ts
var Index_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Index",
    __ssrInlineRender: true,
    props: {
        workspaces: {},
        activeWorkspace: {},
        csrfToken: {},
    },
    setup(__props) {
        const props = __props;
        const query = ref("");
        const token = ref("");
        const error = ref("");
        const busy = ref(false);
        const createOpen = ref(false);
        const filtered = computed(() =>
            props.workspaces.filter((space) =>
                space.name.toLowerCase().includes(query.value.trim().toLowerCase()),
            ),
        );

        function inviteCode(value) {
            const fragment = value.trim().split("#").pop() || "";
            return new URLSearchParams(fragment).get("invite") || fragment;
        }

        async function submit(url, data, switchOnly = false) {
            if (busy.value) return;
            busy.value = true;
            error.value = "";
            try {
                const {next} = await post(url, data, props.csrfToken);
                if (switchOnly) router.visit("/");
                else if (next) router.visit(next);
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
                    mergeProps({title: unref(t)("Workspaces", "Espacios de trabajo")}, _attrs),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    `<div class="flex flex-wrap items-start justify-between gap-4"${_scopeId}><div class="flex flex-col gap-1"${_scopeId}><h1 class="text-2xl font-semibold tracking-tight"${_scopeId}>${ssrInterpolate(unref(t)("Workspaces", "Espacios de trabajo"))}</h1><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Manage the workspaces you belong to.", "Administra los espacios de trabajo a los que perteneces."))}</p></div><div class="flex flex-wrap gap-2"${_scopeId}>`,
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
                                                            {href: "/workspaces/archived"},
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push) {
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(Archive),
                                                                                null,
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                        _push(`${ssrInterpolate(unref(t)("Archived", "Archivados"))}`);
                                                                    } else
                                                                        return [
                                                                            createVNode(unref(Archive)),
                                                                            createTextVNode(
                                                                                toDisplayString(unref(t)("Archived", "Archivados")),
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
                                                            {href: "/workspaces/archived"},
                                                            {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(Archive)),
                                                                    createTextVNode(
                                                                        toDisplayString(unref(t)("Archived", "Archivados")),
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
                                        CreateWorkspaceDialog_default,
                                        {
                                            open: createOpen.value,
                                            "onUpdate:open": ($event) => (createOpen.value = $event),
                                            "csrf-token": __props.csrfToken,
                                            "input-id": "new-workspace",
                                        },
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push)
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(DialogTrigger_default),
                                                            {"as-child": ""},
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(Button_default),
                                                                                null,
                                                                                {
                                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                        if (_push) {
                                                                                            _push(
                                                                                                ssrRenderComponent(
                                                                                                    unref(Plus),
                                                                                                    null,
                                                                                                    null,
                                                                                                    _parent,
                                                                                                    _scopeId,
                                                                                                ),
                                                                                            );
                                                                                            _push(
                                                                                                `${ssrInterpolate(unref(t)("New workspace", "Nuevo espacio de trabajo"))}`,
                                                                                            );
                                                                                        } else
                                                                                            return [
                                                                                                createVNode(unref(Plus)),
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "New workspace",
                                                                                                            "Nuevo espacio de trabajo",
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
                                                                            createVNode(unref(Button_default), null, {
                                                                                default: withCtx(() => [
                                                                                    createVNode(unref(Plus)),
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("New workspace", "Nuevo espacio de trabajo"),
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
                                                else
                                                    return [
                                                        createVNode(
                                                            unref(DialogTrigger_default),
                                                            {"as-child": ""},
                                                            {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(Button_default), null, {
                                                                        default: withCtx(() => [
                                                                            createVNode(unref(Plus)),
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("New workspace", "Nuevo espacio de trabajo"),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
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
                                _push(`</div></div>`);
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
                                                                                                `${ssrInterpolate(unref(t)("Your workspaces", "Tus espacios de trabajo"))}`,
                                                                                            );
                                                                                        else
                                                                                            return [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "Your workspaces",
                                                                                                            "Tus espacios de trabajo",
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
                                                                                                `${ssrInterpolate(unref(t)("Switch your current workspace or open its settings.", "Cambia de espacio de trabajo o abre su configuración."))}`,
                                                                                            );
                                                                                        else
                                                                                            return [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "Switch your current workspace or open its settings.",
                                                                                                            "Cambia de espacio de trabajo o abre su configuración.",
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
                                                                                                "Your workspaces",
                                                                                                "Tus espacios de trabajo",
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
                                                                                                "Switch your current workspace or open its settings.",
                                                                                                "Cambia de espacio de trabajo o abre su configuración.",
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
                                                            {class: "flex flex-col gap-4"},
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push) {
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(Input_default),
                                                                                {
                                                                                    modelValue: query.value,
                                                                                    "onUpdate:modelValue": ($event) => (query.value = $event),
                                                                                    type: "search",
                                                                                    "aria-label": unref(t)(
                                                                                        "Search workspaces",
                                                                                        "Buscar espacios de trabajo",
                                                                                    ),
                                                                                    placeholder: unref(t)(
                                                                                        "Search workspaces…",
                                                                                        "Buscar espacios de trabajo…",
                                                                                    ),
                                                                                    class: "max-w-xs",
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                        if (filtered.value.length) {
                                                                            _push(`<div class="rounded-md border"${_scopeId}>`);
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
                                                                                                                                                                            `${ssrInterpolate(unref(t)("Role", "Rol"))}`,
                                                                                                                                                                        );
                                                                                                                                                                    else
                                                                                                                                                                        return [
                                                                                                                                                                            createTextVNode(
                                                                                                                                                                                toDisplayString(
                                                                                                                                                                                    unref(t)(
                                                                                                                                                                                        "Role",
                                                                                                                                                                                        "Rol",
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
                                                                                                                                                        {class: "w-12"},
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
                                                                                                                                                                            `<span class="sr-only"${_scopeId}>${ssrInterpolate(unref(t)("Actions", "Acciones"))}</span>`,
                                                                                                                                                                        );
                                                                                                                                                                    else
                                                                                                                                                                        return [
                                                                                                                                                                            createVNode(
                                                                                                                                                                                "span",
                                                                                                                                                                                {
                                                                                                                                                                                    class:
                                                                                                                                                                                        "sr-only",
                                                                                                                                                                                },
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
                                                                                                                                                        null,
                                                                                                                                                        {
                                                                                                                                                            default: withCtx(
                                                                                                                                                                () => [
                                                                                                                                                                    createTextVNode(
                                                                                                                                                                        toDisplayString(
                                                                                                                                                                            unref(t)(
                                                                                                                                                                                "Role",
                                                                                                                                                                                "Rol",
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
                                                                                                                                                        {class: "w-12"},
                                                                                                                                                        {
                                                                                                                                                            default: withCtx(
                                                                                                                                                                () => [
                                                                                                                                                                    createVNode(
                                                                                                                                                                        "span",
                                                                                                                                                                        {
                                                                                                                                                                            class:
                                                                                                                                                                                "sr-only",
                                                                                                                                                                        },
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
                                                                                                                                            null,
                                                                                                                                            {
                                                                                                                                                default: withCtx(() => [
                                                                                                                                                    createTextVNode(
                                                                                                                                                        toDisplayString(
                                                                                                                                                            unref(t)(
                                                                                                                                                                "Role",
                                                                                                                                                                "Rol",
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
                                                                                                                                            {class: "w-12"},
                                                                                                                                            {
                                                                                                                                                default: withCtx(() => [
                                                                                                                                                    createVNode(
                                                                                                                                                        "span",
                                                                                                                                                        {class: "sr-only"},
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
                                                                                                                            filtered.value,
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
                                                                                                                                                                            if (_push) {
                                                                                                                                                                                _push(
                                                                                                                                                                                    `<div class="flex flex-wrap items-center gap-2"${_scopeId}>`,
                                                                                                                                                                                );
                                                                                                                                                                                _push(
                                                                                                                                                                                    ssrRenderComponent(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            Link,
                                                                                                                                                                                        ),
                                                                                                                                                                                        {
                                                                                                                                                                                            href:
                                                                                                                                                                                                "/workspaces/" +
                                                                                                                                                                                                space.id,
                                                                                                                                                                                            class:
                                                                                                                                                                                                "font-medium break-words hover:underline",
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
                                                                                                                                                                                if (
                                                                                                                                                                                    space.id ===
                                                                                                                                                                                    __props
                                                                                                                                                                                        .activeWorkspace
                                                                                                                                                                                        ?.id
                                                                                                                                                                                )
                                                                                                                                                                                    _push(
                                                                                                                                                                                        ssrRenderComponent(
                                                                                                                                                                                            unref(
                                                                                                                                                                                                Badge_default,
                                                                                                                                                                                            ),
                                                                                                                                                                                            {
                                                                                                                                                                                                variant:
                                                                                                                                                                                                    "outline",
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
                                                                                                                                                                                                                    `${ssrInterpolate(unref(t)("Current", "Actual"))}`,
                                                                                                                                                                                                                );
                                                                                                                                                                                                            else
                                                                                                                                                                                                                return [
                                                                                                                                                                                                                    createTextVNode(
                                                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                t,
                                                                                                                                                                                                                            )(
                                                                                                                                                                                                                                "Current",
                                                                                                                                                                                                                                "Actual",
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
                                                                                                                                                                                    _push(
                                                                                                                                                                                        `<!---->`,
                                                                                                                                                                                    );
                                                                                                                                                                                _push(
                                                                                                                                                                                    `</div>`,
                                                                                                                                                                                );
                                                                                                                                                                            } else
                                                                                                                                                                                return [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        "div",
                                                                                                                                                                                        {
                                                                                                                                                                                            class:
                                                                                                                                                                                                "flex flex-wrap items-center gap-2",
                                                                                                                                                                                        },
                                                                                                                                                                                        [
                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                unref(
                                                                                                                                                                                                    Link,
                                                                                                                                                                                                ),
                                                                                                                                                                                                {
                                                                                                                                                                                                    href:
                                                                                                                                                                                                        "/workspaces/" +
                                                                                                                                                                                                        space.id,
                                                                                                                                                                                                    class:
                                                                                                                                                                                                        "font-medium break-words hover:underline",
                                                                                                                                                                                                },
                                                                                                                                                                                                {
                                                                                                                                                                                                    default:
                                                                                                                                                                                                        withCtx(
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
                                                                                                                                                                                                1032,
                                                                                                                                                                                                [
                                                                                                                                                                                                    "href",
                                                                                                                                                                                                ],
                                                                                                                                                                                            ),
                                                                                                                                                                                            space.id ===
                                                                                                                                                                                            __props
                                                                                                                                                                                                .activeWorkspace
                                                                                                                                                                                                ?.id
                                                                                                                                                                                                ? (openBlock(),
                                                                                                                                                                                                    createBlock(
                                                                                                                                                                                                        unref(
                                                                                                                                                                                                            Badge_default,
                                                                                                                                                                                                        ),
                                                                                                                                                                                                        {
                                                                                                                                                                                                            key: 0,
                                                                                                                                                                                                            variant:
                                                                                                                                                                                                                "outline",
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
                                                                                                                                                                                                                                    "Current",
                                                                                                                                                                                                                                    "Actual",
                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                            1,
                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                ),
                                                                                                                                                                                                            _: 1,
                                                                                                                                                                                                        },
                                                                                                                                                                                                    ))
                                                                                                                                                                                                : createCommentVNode(
                                                                                                                                                                                                    "",
                                                                                                                                                                                                    true,
                                                                                                                                                                                                ),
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
                                                                                                                                                                                    ssrRenderComponent(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            Badge_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        {
                                                                                                                                                                                            variant:
                                                                                                                                                                                                "secondary",
                                                                                                                                                                                            class:
                                                                                                                                                                                                "capitalize",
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
                                                                                                                                                                                                                `${ssrInterpolate(space.role)}`,
                                                                                                                                                                                                            );
                                                                                                                                                                                                        else
                                                                                                                                                                                                            return [
                                                                                                                                                                                                                createTextVNode(
                                                                                                                                                                                                                    toDisplayString(
                                                                                                                                                                                                                        space.role,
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
                                                                                                                                                                                            Badge_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        {
                                                                                                                                                                                            variant:
                                                                                                                                                                                                "secondary",
                                                                                                                                                                                            class:
                                                                                                                                                                                                "capitalize",
                                                                                                                                                                                        },
                                                                                                                                                                                        {
                                                                                                                                                                                            default:
                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                    () => [
                                                                                                                                                                                                        createTextVNode(
                                                                                                                                                                                                            toDisplayString(
                                                                                                                                                                                                                space.role,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                            1,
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
                                                                                                                                                                                    ssrRenderComponent(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            DropdownMenu_default,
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
                                                                                                                                                                                                        if (
                                                                                                                                                                                                            _push
                                                                                                                                                                                                        ) {
                                                                                                                                                                                                            _push(
                                                                                                                                                                                                                ssrRenderComponent(
                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                        DropdownMenuTrigger_default,
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                    {
                                                                                                                                                                                                                        "as-child":
                                                                                                                                                                                                                            "",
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
                                                                                                                                                                                                                                            ssrRenderComponent(
                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                    Button_default,
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                    variant:
                                                                                                                                                                                                                                                        "ghost",
                                                                                                                                                                                                                                                    size: "icon-sm",
                                                                                                                                                                                                                                                    "aria-label":
                                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                                            t,
                                                                                                                                                                                                                                                        )(
                                                                                                                                                                                                                                                            "Actions for ",
                                                                                                                                                                                                                                                            "Acciones para ",
                                                                                                                                                                                                                                                        ) +
                                                                                                                                                                                                                                                        space.name,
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
                                                                                                                                                                                                                                                                        ssrRenderComponent(
                                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                                Ellipsis,
                                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                                            null,
                                                                                                                                                                                                                                                                            null,
                                                                                                                                                                                                                                                                            _parent,
                                                                                                                                                                                                                                                                            _scopeId,
                                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                                    );
                                                                                                                                                                                                                                                                else
                                                                                                                                                                                                                                                                    return [
                                                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                                Ellipsis,
                                                                                                                                                                                                                                                                            ),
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
                                                                                                                                                                                                                                                        "ghost",
                                                                                                                                                                                                                                                    size: "icon-sm",
                                                                                                                                                                                                                                                    "aria-label":
                                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                                            t,
                                                                                                                                                                                                                                                        )(
                                                                                                                                                                                                                                                            "Actions for ",
                                                                                                                                                                                                                                                            "Acciones para ",
                                                                                                                                                                                                                                                        ) +
                                                                                                                                                                                                                                                        space.name,
                                                                                                                                                                                                                                                },
                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                    default:
                                                                                                                                                                                                                                                        withCtx(
                                                                                                                                                                                                                                                            () => [
                                                                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                                                                        Ellipsis,
                                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                            ],
                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                    _: 1,
                                                                                                                                                                                                                                                },
                                                                                                                                                                                                                                                8,
                                                                                                                                                                                                                                                [
                                                                                                                                                                                                                                                    "aria-label",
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
                                                                                                                                                                                                            _push(
                                                                                                                                                                                                                ssrRenderComponent(
                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                        DropdownMenuContent_default,
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                    {
                                                                                                                                                                                                                        align:
                                                                                                                                                                                                                            "end",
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
                                                                                                                                                                                                                                            ssrRenderComponent(
                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                    DropdownMenuGroup_default,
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
                                                                                                                                                                                                                                                                if (
                                                                                                                                                                                                                                                                    _push
                                                                                                                                                                                                                                                                ) {
                                                                                                                                                                                                                                                                    _push(
                                                                                                                                                                                                                                                                        ssrRenderComponent(
                                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                                                "as-child":
                                                                                                                                                                                                                                                                                    "",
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
                                                                                                                                                                                                                                                                                                    ssrRenderComponent(
                                                                                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                                                                                            Link,
                                                                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                                                                        {
                                                                                                                                                                                                                                                                                                            href:
                                                                                                                                                                                                                                                                                                                "/workspaces/" +
                                                                                                                                                                                                                                                                                                                space.id,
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
                                                                                                                                                                                                                                                                                                                                `${ssrInterpolate(unref(t)("Workspace settings", "Configuración del espacio"))}`,
                                                                                                                                                                                                                                                                                                                            );
                                                                                                                                                                                                                                                                                                                        else
                                                                                                                                                                                                                                                                                                                            return [
                                                                                                                                                                                                                                                                                                                                createTextVNode(
                                                                                                                                                                                                                                                                                                                                    toDisplayString(
                                                                                                                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                                                                                                                            t,
                                                                                                                                                                                                                                                                                                                                        )(
                                                                                                                                                                                                                                                                                                                                            "Workspace settings",
                                                                                                                                                                                                                                                                                                                                            "Configuración del espacio",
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
                                                                                                                                                                                                                                                                                                            Link,
                                                                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                                                                        {
                                                                                                                                                                                                                                                                                                            href:
                                                                                                                                                                                                                                                                                                                "/workspaces/" +
                                                                                                                                                                                                                                                                                                                space.id,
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
                                                                                                                                                                                                                                                                                                                                    "Workspace settings",
                                                                                                                                                                                                                                                                                                                                    "Configuración del espacio",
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
                                                                                                                                                                                                                                                                                                            "href",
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
                                                                                                                                                                                                                                                                    _push(
                                                                                                                                                                                                                                                                        ssrRenderComponent(
                                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                                                disabled:
                                                                                                                                                                                                                                                                                busy.value,
                                                                                                                                                                                                                                                                                onSelect:
                                                                                                                                                                                                                                                                                    (
                                                                                                                                                                                                                                                                                        $event,
                                                                                                                                                                                                                                                                                    ) =>
                                                                                                                                                                                                                                                                                        submit(
                                                                                                                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                                                                                                                            space.id +
                                                                                                                                                                                                                                                                                            "/select",
                                                                                                                                                                                                                                                                                            {},
                                                                                                                                                                                                                                                                                            true,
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
                                                                                                                                                                                                                                                                                                    `${ssrInterpolate(unref(t)("Switch workspace", "Cambiar de espacio"))}`,
                                                                                                                                                                                                                                                                                                );
                                                                                                                                                                                                                                                                                            else
                                                                                                                                                                                                                                                                                                return [
                                                                                                                                                                                                                                                                                                    createTextVNode(
                                                                                                                                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                                                                t,
                                                                                                                                                                                                                                                                                                            )(
                                                                                                                                                                                                                                                                                                                "Switch workspace",
                                                                                                                                                                                                                                                                                                                "Cambiar de espacio",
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
                                                                                                                                                                                                                                                                } else
                                                                                                                                                                                                                                                                    return [
                                                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                                                "as-child":
                                                                                                                                                                                                                                                                                    "",
                                                                                                                                                                                                                                                                            },
                                                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                                                default:
                                                                                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                                                                    Link,
                                                                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                                                                    href:
                                                                                                                                                                                                                                                                                                        "/workspaces/" +
                                                                                                                                                                                                                                                                                                        space.id,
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
                                                                                                                                                                                                                                                                                                                            "Workspace settings",
                                                                                                                                                                                                                                                                                                                            "Configuración del espacio",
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
                                                                                                                                                                                                                                                                                                    "href",
                                                                                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                                                _: 2,
                                                                                                                                                                                                                                                                            },
                                                                                                                                                                                                                                                                            1024,
                                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                                                disabled:
                                                                                                                                                                                                                                                                                busy.value,
                                                                                                                                                                                                                                                                                onSelect:
                                                                                                                                                                                                                                                                                    (
                                                                                                                                                                                                                                                                                        $event,
                                                                                                                                                                                                                                                                                    ) =>
                                                                                                                                                                                                                                                                                        submit(
                                                                                                                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                                                                                                                            space.id +
                                                                                                                                                                                                                                                                                            "/select",
                                                                                                                                                                                                                                                                                            {},
                                                                                                                                                                                                                                                                                            true,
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
                                                                                                                                                                                                                                                                                                        "Switch workspace",
                                                                                                                                                                                                                                                                                                        "Cambiar de espacio",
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
                                                                                                                                                                                                                                                                                "onSelect",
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
                                                                                                                                                                                                                                    else
                                                                                                                                                                                                                                        return [
                                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                    DropdownMenuGroup_default,
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                null,
                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                    default:
                                                                                                                                                                                                                                                        withCtx(
                                                                                                                                                                                                                                                            () => [
                                                                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                                                                        DropdownMenuItem_default,
                                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                                    {
                                                                                                                                                                                                                                                                        "as-child":
                                                                                                                                                                                                                                                                            "",
                                                                                                                                                                                                                                                                    },
                                                                                                                                                                                                                                                                    {
                                                                                                                                                                                                                                                                        default:
                                                                                                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                                                                                                () => [
                                                                                                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                                                                            Link,
                                                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                                                        {
                                                                                                                                                                                                                                                                                            href:
                                                                                                                                                                                                                                                                                                "/workspaces/" +
                                                                                                                                                                                                                                                                                                space.id,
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
                                                                                                                                                                                                                                                                                                                    "Workspace settings",
                                                                                                                                                                                                                                                                                                                    "Configuración del espacio",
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
                                                                                                                                                                                                                                                                                            "href",
                                                                                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                                        _: 2,
                                                                                                                                                                                                                                                                    },
                                                                                                                                                                                                                                                                    1024,
                                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                                                                        DropdownMenuItem_default,
                                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                                    {
                                                                                                                                                                                                                                                                        disabled:
                                                                                                                                                                                                                                                                        busy.value,
                                                                                                                                                                                                                                                                        onSelect:
                                                                                                                                                                                                                                                                            (
                                                                                                                                                                                                                                                                                $event,
                                                                                                                                                                                                                                                                            ) =>
                                                                                                                                                                                                                                                                                submit(
                                                                                                                                                                                                                                                                                    "/workspaces/" +
                                                                                                                                                                                                                                                                                    space.id +
                                                                                                                                                                                                                                                                                    "/select",
                                                                                                                                                                                                                                                                                    {},
                                                                                                                                                                                                                                                                                    true,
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
                                                                                                                                                                                                                                                                                                "Switch workspace",
                                                                                                                                                                                                                                                                                                "Cambiar de espacio",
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
                                                                                                                                                                                                                                                                        "onSelect",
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
                                                                                                                                                                                                        } else
                                                                                                                                                                                                            return [
                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                        DropdownMenuTrigger_default,
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                    {
                                                                                                                                                                                                                        "as-child":
                                                                                                                                                                                                                            "",
                                                                                                                                                                                                                    },
                                                                                                                                                                                                                    {
                                                                                                                                                                                                                        default:
                                                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                                                () => [
                                                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                            Button_default,
                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                        {
                                                                                                                                                                                                                                            variant:
                                                                                                                                                                                                                                                "ghost",
                                                                                                                                                                                                                                            size: "icon-sm",
                                                                                                                                                                                                                                            "aria-label":
                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                    t,
                                                                                                                                                                                                                                                )(
                                                                                                                                                                                                                                                    "Actions for ",
                                                                                                                                                                                                                                                    "Acciones para ",
                                                                                                                                                                                                                                                ) +
                                                                                                                                                                                                                                                space.name,
                                                                                                                                                                                                                                        },
                                                                                                                                                                                                                                        {
                                                                                                                                                                                                                                            default:
                                                                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                                                                    () => [
                                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                Ellipsis,
                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                            _: 1,
                                                                                                                                                                                                                                        },
                                                                                                                                                                                                                                        8,
                                                                                                                                                                                                                                        [
                                                                                                                                                                                                                                            "aria-label",
                                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                        _: 2,
                                                                                                                                                                                                                    },
                                                                                                                                                                                                                    1024,
                                                                                                                                                                                                                ),
                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                        DropdownMenuContent_default,
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                    {
                                                                                                                                                                                                                        align:
                                                                                                                                                                                                                            "end",
                                                                                                                                                                                                                    },
                                                                                                                                                                                                                    {
                                                                                                                                                                                                                        default:
                                                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                                                () => [
                                                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                            DropdownMenuGroup_default,
                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                        null,
                                                                                                                                                                                                                                        {
                                                                                                                                                                                                                                            default:
                                                                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                                                                    () => [
                                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                                "as-child":
                                                                                                                                                                                                                                                                    "",
                                                                                                                                                                                                                                                            },
                                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                                default:
                                                                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                                                    Link,
                                                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                                                    href:
                                                                                                                                                                                                                                                                                        "/workspaces/" +
                                                                                                                                                                                                                                                                                        space.id,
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
                                                                                                                                                                                                                                                                                                            "Workspace settings",
                                                                                                                                                                                                                                                                                                            "Configuración del espacio",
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
                                                                                                                                                                                                                                                                                    "href",
                                                                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                                _: 2,
                                                                                                                                                                                                                                                            },
                                                                                                                                                                                                                                                            1024,
                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                                disabled:
                                                                                                                                                                                                                                                                busy.value,
                                                                                                                                                                                                                                                                onSelect:
                                                                                                                                                                                                                                                                    (
                                                                                                                                                                                                                                                                        $event,
                                                                                                                                                                                                                                                                    ) =>
                                                                                                                                                                                                                                                                        submit(
                                                                                                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                                                                                                            space.id +
                                                                                                                                                                                                                                                                            "/select",
                                                                                                                                                                                                                                                                            {},
                                                                                                                                                                                                                                                                            true,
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
                                                                                                                                                                                                                                                                                        "Switch workspace",
                                                                                                                                                                                                                                                                                        "Cambiar de espacio",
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
                                                                                                                                                                                                                                                                "onSelect",
                                                                                                                                                                                                                                                            ],
                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                            _: 2,
                                                                                                                                                                                                                                        },
                                                                                                                                                                                                                                        1024,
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
                                                                                                                                                                            else
                                                                                                                                                                                return [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            DropdownMenu_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        null,
                                                                                                                                                                                        {
                                                                                                                                                                                            default:
                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                    () => [
                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                DropdownMenuTrigger_default,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                            {
                                                                                                                                                                                                                "as-child":
                                                                                                                                                                                                                    "",
                                                                                                                                                                                                            },
                                                                                                                                                                                                            {
                                                                                                                                                                                                                default:
                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                    Button_default,
                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                    variant:
                                                                                                                                                                                                                                        "ghost",
                                                                                                                                                                                                                                    size: "icon-sm",
                                                                                                                                                                                                                                    "aria-label":
                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                            t,
                                                                                                                                                                                                                                        )(
                                                                                                                                                                                                                                            "Actions for ",
                                                                                                                                                                                                                                            "Acciones para ",
                                                                                                                                                                                                                                        ) +
                                                                                                                                                                                                                                        space.name,
                                                                                                                                                                                                                                },
                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                    default:
                                                                                                                                                                                                                                        withCtx(
                                                                                                                                                                                                                                            () => [
                                                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                                                        Ellipsis,
                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                            ],
                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                    _: 1,
                                                                                                                                                                                                                                },
                                                                                                                                                                                                                                8,
                                                                                                                                                                                                                                [
                                                                                                                                                                                                                                    "aria-label",
                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                _: 2,
                                                                                                                                                                                                            },
                                                                                                                                                                                                            1024,
                                                                                                                                                                                                        ),
                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                DropdownMenuContent_default,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                            {
                                                                                                                                                                                                                align:
                                                                                                                                                                                                                    "end",
                                                                                                                                                                                                            },
                                                                                                                                                                                                            {
                                                                                                                                                                                                                default:
                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                    DropdownMenuGroup_default,
                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                null,
                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                    default:
                                                                                                                                                                                                                                        withCtx(
                                                                                                                                                                                                                                            () => [
                                                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                                                        DropdownMenuItem_default,
                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                    {
                                                                                                                                                                                                                                                        "as-child":
                                                                                                                                                                                                                                                            "",
                                                                                                                                                                                                                                                    },
                                                                                                                                                                                                                                                    {
                                                                                                                                                                                                                                                        default:
                                                                                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                                                                                () => [
                                                                                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                                                                            Link,
                                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                                        {
                                                                                                                                                                                                                                                                            href:
                                                                                                                                                                                                                                                                                "/workspaces/" +
                                                                                                                                                                                                                                                                                space.id,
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
                                                                                                                                                                                                                                                                                                    "Workspace settings",
                                                                                                                                                                                                                                                                                                    "Configuración del espacio",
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
                                                                                                                                                                                                                                                                            "href",
                                                                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                        _: 2,
                                                                                                                                                                                                                                                    },
                                                                                                                                                                                                                                                    1024,
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                                                        DropdownMenuItem_default,
                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                    {
                                                                                                                                                                                                                                                        disabled:
                                                                                                                                                                                                                                                        busy.value,
                                                                                                                                                                                                                                                        onSelect:
                                                                                                                                                                                                                                                            (
                                                                                                                                                                                                                                                                $event,
                                                                                                                                                                                                                                                            ) =>
                                                                                                                                                                                                                                                                submit(
                                                                                                                                                                                                                                                                    "/workspaces/" +
                                                                                                                                                                                                                                                                    space.id +
                                                                                                                                                                                                                                                                    "/select",
                                                                                                                                                                                                                                                                    {},
                                                                                                                                                                                                                                                                    true,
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
                                                                                                                                                                                                                                                                                "Switch workspace",
                                                                                                                                                                                                                                                                                "Cambiar de espacio",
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
                                                                                                                                                                                                                                                        "onSelect",
                                                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                            ],
                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                    _: 2,
                                                                                                                                                                                                                                },
                                                                                                                                                                                                                                1024,
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                _: 2,
                                                                                                                                                                                                            },
                                                                                                                                                                                                            1024,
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
                                                                                                                                                                            createVNode(
                                                                                                                                                                                "div",
                                                                                                                                                                                {
                                                                                                                                                                                    class:
                                                                                                                                                                                        "flex flex-wrap items-center gap-2",
                                                                                                                                                                                },
                                                                                                                                                                                [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            Link,
                                                                                                                                                                                        ),
                                                                                                                                                                                        {
                                                                                                                                                                                            href:
                                                                                                                                                                                                "/workspaces/" +
                                                                                                                                                                                                space.id,
                                                                                                                                                                                            class:
                                                                                                                                                                                                "font-medium break-words hover:underline",
                                                                                                                                                                                        },
                                                                                                                                                                                        {
                                                                                                                                                                                            default:
                                                                                                                                                                                                withCtx(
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
                                                                                                                                                                                        1032,
                                                                                                                                                                                        [
                                                                                                                                                                                            "href",
                                                                                                                                                                                        ],
                                                                                                                                                                                    ),
                                                                                                                                                                                    space.id ===
                                                                                                                                                                                    __props
                                                                                                                                                                                        .activeWorkspace
                                                                                                                                                                                        ?.id
                                                                                                                                                                                        ? (openBlock(),
                                                                                                                                                                                            createBlock(
                                                                                                                                                                                                unref(
                                                                                                                                                                                                    Badge_default,
                                                                                                                                                                                                ),
                                                                                                                                                                                                {
                                                                                                                                                                                                    key: 0,
                                                                                                                                                                                                    variant:
                                                                                                                                                                                                        "outline",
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
                                                                                                                                                                                                                            "Current",
                                                                                                                                                                                                                            "Actual",
                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                    1,
                                                                                                                                                                                                                ),
                                                                                                                                                                                                            ],
                                                                                                                                                                                                        ),
                                                                                                                                                                                                    _: 1,
                                                                                                                                                                                                },
                                                                                                                                                                                            ))
                                                                                                                                                                                        : createCommentVNode(
                                                                                                                                                                                            "",
                                                                                                                                                                                            true,
                                                                                                                                                                                        ),
                                                                                                                                                                                ],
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
                                                                                                                                                                null,
                                                                                                                                                                {
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createVNode(
                                                                                                                                                                                unref(
                                                                                                                                                                                    Badge_default,
                                                                                                                                                                                ),
                                                                                                                                                                                {
                                                                                                                                                                                    variant:
                                                                                                                                                                                        "secondary",
                                                                                                                                                                                    class:
                                                                                                                                                                                        "capitalize",
                                                                                                                                                                                },
                                                                                                                                                                                {
                                                                                                                                                                                    default:
                                                                                                                                                                                        withCtx(
                                                                                                                                                                                            () => [
                                                                                                                                                                                                createTextVNode(
                                                                                                                                                                                                    toDisplayString(
                                                                                                                                                                                                        space.role,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    1,
                                                                                                                                                                                                ),
                                                                                                                                                                                            ],
                                                                                                                                                                                        ),
                                                                                                                                                                                    _: 2,
                                                                                                                                                                                },
                                                                                                                                                                                1024,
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
                                                                                                                                                                null,
                                                                                                                                                                {
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createVNode(
                                                                                                                                                                                unref(
                                                                                                                                                                                    DropdownMenu_default,
                                                                                                                                                                                ),
                                                                                                                                                                                null,
                                                                                                                                                                                {
                                                                                                                                                                                    default:
                                                                                                                                                                                        withCtx(
                                                                                                                                                                                            () => [
                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                    unref(
                                                                                                                                                                                                        DropdownMenuTrigger_default,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    {
                                                                                                                                                                                                        "as-child":
                                                                                                                                                                                                            "",
                                                                                                                                                                                                    },
                                                                                                                                                                                                    {
                                                                                                                                                                                                        default:
                                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                                () => [
                                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                            Button_default,
                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                        {
                                                                                                                                                                                                                            variant:
                                                                                                                                                                                                                                "ghost",
                                                                                                                                                                                                                            size: "icon-sm",
                                                                                                                                                                                                                            "aria-label":
                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                    t,
                                                                                                                                                                                                                                )(
                                                                                                                                                                                                                                    "Actions for ",
                                                                                                                                                                                                                                    "Acciones para ",
                                                                                                                                                                                                                                ) +
                                                                                                                                                                                                                                space.name,
                                                                                                                                                                                                                        },
                                                                                                                                                                                                                        {
                                                                                                                                                                                                                            default:
                                                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                                                    () => [
                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                Ellipsis,
                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                            _: 1,
                                                                                                                                                                                                                        },
                                                                                                                                                                                                                        8,
                                                                                                                                                                                                                        [
                                                                                                                                                                                                                            "aria-label",
                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                ],
                                                                                                                                                                                                            ),
                                                                                                                                                                                                        _: 2,
                                                                                                                                                                                                    },
                                                                                                                                                                                                    1024,
                                                                                                                                                                                                ),
                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                    unref(
                                                                                                                                                                                                        DropdownMenuContent_default,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    {
                                                                                                                                                                                                        align:
                                                                                                                                                                                                            "end",
                                                                                                                                                                                                    },
                                                                                                                                                                                                    {
                                                                                                                                                                                                        default:
                                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                                () => [
                                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                            DropdownMenuGroup_default,
                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                        null,
                                                                                                                                                                                                                        {
                                                                                                                                                                                                                            default:
                                                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                                                    () => [
                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                "as-child":
                                                                                                                                                                                                                                                    "",
                                                                                                                                                                                                                                            },
                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                default:
                                                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                                    Link,
                                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                                    href:
                                                                                                                                                                                                                                                                        "/workspaces/" +
                                                                                                                                                                                                                                                                        space.id,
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
                                                                                                                                                                                                                                                                                            "Workspace settings",
                                                                                                                                                                                                                                                                                            "Configuración del espacio",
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
                                                                                                                                                                                                                                                                    "href",
                                                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                _: 2,
                                                                                                                                                                                                                                            },
                                                                                                                                                                                                                                            1024,
                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                                disabled:
                                                                                                                                                                                                                                                busy.value,
                                                                                                                                                                                                                                                onSelect:
                                                                                                                                                                                                                                                    (
                                                                                                                                                                                                                                                        $event,
                                                                                                                                                                                                                                                    ) =>
                                                                                                                                                                                                                                                        submit(
                                                                                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                                                                                            space.id +
                                                                                                                                                                                                                                                            "/select",
                                                                                                                                                                                                                                                            {},
                                                                                                                                                                                                                                                            true,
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
                                                                                                                                                                                                                                                                        "Switch workspace",
                                                                                                                                                                                                                                                                        "Cambiar de espacio",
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
                                                                                                                                                                                                                                                "onSelect",
                                                                                                                                                                                                                                            ],
                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                            _: 2,
                                                                                                                                                                                                                        },
                                                                                                                                                                                                                        1024,
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                ],
                                                                                                                                                                                                            ),
                                                                                                                                                                                                        _: 2,
                                                                                                                                                                                                    },
                                                                                                                                                                                                    1024,
                                                                                                                                                                                                ),
                                                                                                                                                                                            ],
                                                                                                                                                                                        ),
                                                                                                                                                                                    _: 2,
                                                                                                                                                                                },
                                                                                                                                                                                1024,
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
                                                                                                                                        filtered.value,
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
                                                                                                                                                                                createVNode(
                                                                                                                                                                                    "div",
                                                                                                                                                                                    {
                                                                                                                                                                                        class:
                                                                                                                                                                                            "flex flex-wrap items-center gap-2",
                                                                                                                                                                                    },
                                                                                                                                                                                    [
                                                                                                                                                                                        createVNode(
                                                                                                                                                                                            unref(
                                                                                                                                                                                                Link,
                                                                                                                                                                                            ),
                                                                                                                                                                                            {
                                                                                                                                                                                                href:
                                                                                                                                                                                                    "/workspaces/" +
                                                                                                                                                                                                    space.id,
                                                                                                                                                                                                class:
                                                                                                                                                                                                    "font-medium break-words hover:underline",
                                                                                                                                                                                            },
                                                                                                                                                                                            {
                                                                                                                                                                                                default:
                                                                                                                                                                                                    withCtx(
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
                                                                                                                                                                                            1032,
                                                                                                                                                                                            ["href"],
                                                                                                                                                                                        ),
                                                                                                                                                                                        space.id ===
                                                                                                                                                                                        __props
                                                                                                                                                                                            .activeWorkspace
                                                                                                                                                                                            ?.id
                                                                                                                                                                                            ? (openBlock(),
                                                                                                                                                                                                createBlock(
                                                                                                                                                                                                    unref(
                                                                                                                                                                                                        Badge_default,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    {
                                                                                                                                                                                                        key: 0,
                                                                                                                                                                                                        variant:
                                                                                                                                                                                                            "outline",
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
                                                                                                                                                                                                                                "Current",
                                                                                                                                                                                                                                "Actual",
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                        1,
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                ],
                                                                                                                                                                                                            ),
                                                                                                                                                                                                        _: 1,
                                                                                                                                                                                                    },
                                                                                                                                                                                                ))
                                                                                                                                                                                            : createCommentVNode(
                                                                                                                                                                                                "",
                                                                                                                                                                                                true,
                                                                                                                                                                                            ),
                                                                                                                                                                                    ],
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
                                                                                                                                                                    null,
                                                                                                                                                                    {
                                                                                                                                                                        default: withCtx(
                                                                                                                                                                            () => [
                                                                                                                                                                                createVNode(
                                                                                                                                                                                    unref(
                                                                                                                                                                                        Badge_default,
                                                                                                                                                                                    ),
                                                                                                                                                                                    {
                                                                                                                                                                                        variant:
                                                                                                                                                                                            "secondary",
                                                                                                                                                                                        class:
                                                                                                                                                                                            "capitalize",
                                                                                                                                                                                    },
                                                                                                                                                                                    {
                                                                                                                                                                                        default:
                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                () => [
                                                                                                                                                                                                    createTextVNode(
                                                                                                                                                                                                        toDisplayString(
                                                                                                                                                                                                            space.role,
                                                                                                                                                                                                        ),
                                                                                                                                                                                                        1,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                ],
                                                                                                                                                                                            ),
                                                                                                                                                                                        _: 2,
                                                                                                                                                                                    },
                                                                                                                                                                                    1024,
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
                                                                                                                                                                    null,
                                                                                                                                                                    {
                                                                                                                                                                        default: withCtx(
                                                                                                                                                                            () => [
                                                                                                                                                                                createVNode(
                                                                                                                                                                                    unref(
                                                                                                                                                                                        DropdownMenu_default,
                                                                                                                                                                                    ),
                                                                                                                                                                                    null,
                                                                                                                                                                                    {
                                                                                                                                                                                        default:
                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                () => [
                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                        unref(
                                                                                                                                                                                                            DropdownMenuTrigger_default,
                                                                                                                                                                                                        ),
                                                                                                                                                                                                        {
                                                                                                                                                                                                            "as-child":
                                                                                                                                                                                                                "",
                                                                                                                                                                                                        },
                                                                                                                                                                                                        {
                                                                                                                                                                                                            default:
                                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                                    () => [
                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                Button_default,
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                variant:
                                                                                                                                                                                                                                    "ghost",
                                                                                                                                                                                                                                size: "icon-sm",
                                                                                                                                                                                                                                "aria-label":
                                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                                        t,
                                                                                                                                                                                                                                    )(
                                                                                                                                                                                                                                        "Actions for ",
                                                                                                                                                                                                                                        "Acciones para ",
                                                                                                                                                                                                                                    ) +
                                                                                                                                                                                                                                    space.name,
                                                                                                                                                                                                                            },
                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                default:
                                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                    Ellipsis,
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                _: 1,
                                                                                                                                                                                                                            },
                                                                                                                                                                                                                            8,
                                                                                                                                                                                                                            [
                                                                                                                                                                                                                                "aria-label",
                                                                                                                                                                                                                            ],
                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                ),
                                                                                                                                                                                                            _: 2,
                                                                                                                                                                                                        },
                                                                                                                                                                                                        1024,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                        unref(
                                                                                                                                                                                                            DropdownMenuContent_default,
                                                                                                                                                                                                        ),
                                                                                                                                                                                                        {
                                                                                                                                                                                                            align:
                                                                                                                                                                                                                "end",
                                                                                                                                                                                                        },
                                                                                                                                                                                                        {
                                                                                                                                                                                                            default:
                                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                                    () => [
                                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                                DropdownMenuGroup_default,
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                            null,
                                                                                                                                                                                                                            {
                                                                                                                                                                                                                                default:
                                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                    DropdownMenuItem_default,
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                    "as-child":
                                                                                                                                                                                                                                                        "",
                                                                                                                                                                                                                                                },
                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                    default:
                                                                                                                                                                                                                                                        withCtx(
                                                                                                                                                                                                                                                            () => [
                                                                                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                                                                                    unref(
                                                                                                                                                                                                                                                                        Link,
                                                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                                                    {
                                                                                                                                                                                                                                                                        href:
                                                                                                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                                                                                                            space.id,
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
                                                                                                                                                                                                                                                                                                "Workspace settings",
                                                                                                                                                                                                                                                                                                "Configuración del espacio",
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
                                                                                                                                                                                                                                                                        "href",
                                                                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                            ],
                                                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                                                    _: 2,
                                                                                                                                                                                                                                                },
                                                                                                                                                                                                                                                1024,
                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                                    DropdownMenuItem_default,
                                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                                    disabled:
                                                                                                                                                                                                                                                    busy.value,
                                                                                                                                                                                                                                                    onSelect:
                                                                                                                                                                                                                                                        (
                                                                                                                                                                                                                                                            $event,
                                                                                                                                                                                                                                                        ) =>
                                                                                                                                                                                                                                                            submit(
                                                                                                                                                                                                                                                                "/workspaces/" +
                                                                                                                                                                                                                                                                space.id +
                                                                                                                                                                                                                                                                "/select",
                                                                                                                                                                                                                                                                {},
                                                                                                                                                                                                                                                                true,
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
                                                                                                                                                                                                                                                                            "Switch workspace",
                                                                                                                                                                                                                                                                            "Cambiar de espacio",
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
                                                                                                                                                                                                                                                    "onSelect",
                                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                                _: 2,
                                                                                                                                                                                                                            },
                                                                                                                                                                                                                            1024,
                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                    ],
                                                                                                                                                                                                                ),
                                                                                                                                                                                                            _: 2,
                                                                                                                                                                                                        },
                                                                                                                                                                                                        1024,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                ],
                                                                                                                                                                                            ),
                                                                                                                                                                                        _: 2,
                                                                                                                                                                                    },
                                                                                                                                                                                    1024,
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
                                                                                                                        null,
                                                                                                                        {
                                                                                                                            default: withCtx(() => [
                                                                                                                                createTextVNode(
                                                                                                                                    toDisplayString(
                                                                                                                                        unref(t)("Role", "Rol"),
                                                                                                                                    ),
                                                                                                                                    1,
                                                                                                                                ),
                                                                                                                            ]),
                                                                                                                            _: 1,
                                                                                                                        },
                                                                                                                    ),
                                                                                                                    createVNode(
                                                                                                                        unref(TableHead_default),
                                                                                                                        {class: "w-12"},
                                                                                                                        {
                                                                                                                            default: withCtx(() => [
                                                                                                                                createVNode(
                                                                                                                                    "span",
                                                                                                                                    {class: "sr-only"},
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
                                                                                                                    renderList(filtered.value, (space) => {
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
                                                                                                                                                        createVNode(
                                                                                                                                                            "div",
                                                                                                                                                            {
                                                                                                                                                                class:
                                                                                                                                                                    "flex flex-wrap items-center gap-2",
                                                                                                                                                            },
                                                                                                                                                            [
                                                                                                                                                                createVNode(
                                                                                                                                                                    unref(Link),
                                                                                                                                                                    {
                                                                                                                                                                        href:
                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                            space.id,
                                                                                                                                                                        class:
                                                                                                                                                                            "font-medium break-words hover:underline",
                                                                                                                                                                    },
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
                                                                                                                                                                    1032,
                                                                                                                                                                    ["href"],
                                                                                                                                                                ),
                                                                                                                                                                space.id ===
                                                                                                                                                                __props.activeWorkspace
                                                                                                                                                                    ?.id
                                                                                                                                                                    ? (openBlock(),
                                                                                                                                                                        createBlock(
                                                                                                                                                                            unref(
                                                                                                                                                                                Badge_default,
                                                                                                                                                                            ),
                                                                                                                                                                            {
                                                                                                                                                                                key: 0,
                                                                                                                                                                                variant:
                                                                                                                                                                                    "outline",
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
                                                                                                                                                                                                        "Current",
                                                                                                                                                                                                        "Actual",
                                                                                                                                                                                                    ),
                                                                                                                                                                                                ),
                                                                                                                                                                                                1,
                                                                                                                                                                                            ),
                                                                                                                                                                                        ],
                                                                                                                                                                                    ),
                                                                                                                                                                                _: 1,
                                                                                                                                                                            },
                                                                                                                                                                        ))
                                                                                                                                                                    : createCommentVNode(
                                                                                                                                                                        "",
                                                                                                                                                                        true,
                                                                                                                                                                    ),
                                                                                                                                                            ],
                                                                                                                                                        ),
                                                                                                                                                    ]),
                                                                                                                                                    _: 2,
                                                                                                                                                },
                                                                                                                                                1024,
                                                                                                                                            ),
                                                                                                                                            createVNode(
                                                                                                                                                unref(TableCell_default),
                                                                                                                                                null,
                                                                                                                                                {
                                                                                                                                                    default: withCtx(() => [
                                                                                                                                                        createVNode(
                                                                                                                                                            unref(Badge_default),
                                                                                                                                                            {
                                                                                                                                                                variant: "secondary",
                                                                                                                                                                class: "capitalize",
                                                                                                                                                            },
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(() => [
                                                                                                                                                                    createTextVNode(
                                                                                                                                                                        toDisplayString(
                                                                                                                                                                            space.role,
                                                                                                                                                                        ),
                                                                                                                                                                        1,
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
                                                                                                                                            ),
                                                                                                                                            createVNode(
                                                                                                                                                unref(TableCell_default),
                                                                                                                                                null,
                                                                                                                                                {
                                                                                                                                                    default: withCtx(() => [
                                                                                                                                                        createVNode(
                                                                                                                                                            unref(
                                                                                                                                                                DropdownMenu_default,
                                                                                                                                                            ),
                                                                                                                                                            null,
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(() => [
                                                                                                                                                                    createVNode(
                                                                                                                                                                        unref(
                                                                                                                                                                            DropdownMenuTrigger_default,
                                                                                                                                                                        ),
                                                                                                                                                                        {"as-child": ""},
                                                                                                                                                                        {
                                                                                                                                                                            default: withCtx(
                                                                                                                                                                                () => [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            Button_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        {
                                                                                                                                                                                            variant:
                                                                                                                                                                                                "ghost",
                                                                                                                                                                                            size: "icon-sm",
                                                                                                                                                                                            "aria-label":
                                                                                                                                                                                                unref(
                                                                                                                                                                                                    t,
                                                                                                                                                                                                )(
                                                                                                                                                                                                    "Actions for ",
                                                                                                                                                                                                    "Acciones para ",
                                                                                                                                                                                                ) +
                                                                                                                                                                                                space.name,
                                                                                                                                                                                        },
                                                                                                                                                                                        {
                                                                                                                                                                                            default:
                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                    () => [
                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                Ellipsis,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                        ),
                                                                                                                                                                                                    ],
                                                                                                                                                                                                ),
                                                                                                                                                                                            _: 1,
                                                                                                                                                                                        },
                                                                                                                                                                                        8,
                                                                                                                                                                                        [
                                                                                                                                                                                            "aria-label",
                                                                                                                                                                                        ],
                                                                                                                                                                                    ),
                                                                                                                                                                                ],
                                                                                                                                                                            ),
                                                                                                                                                                            _: 2,
                                                                                                                                                                        },
                                                                                                                                                                        1024,
                                                                                                                                                                    ),
                                                                                                                                                                    createVNode(
                                                                                                                                                                        unref(
                                                                                                                                                                            DropdownMenuContent_default,
                                                                                                                                                                        ),
                                                                                                                                                                        {align: "end"},
                                                                                                                                                                        {
                                                                                                                                                                            default: withCtx(
                                                                                                                                                                                () => [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            DropdownMenuGroup_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        null,
                                                                                                                                                                                        {
                                                                                                                                                                                            default:
                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                    () => [
                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                            {
                                                                                                                                                                                                                "as-child":
                                                                                                                                                                                                                    "",
                                                                                                                                                                                                            },
                                                                                                                                                                                                            {
                                                                                                                                                                                                                default:
                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                    Link,
                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                    href:
                                                                                                                                                                                                                                        "/workspaces/" +
                                                                                                                                                                                                                                        space.id,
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
                                                                                                                                                                                                                                                            "Workspace settings",
                                                                                                                                                                                                                                                            "Configuración del espacio",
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
                                                                                                                                                                                                                                    "href",
                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                _: 2,
                                                                                                                                                                                                            },
                                                                                                                                                                                                            1024,
                                                                                                                                                                                                        ),
                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                            {
                                                                                                                                                                                                                disabled:
                                                                                                                                                                                                                busy.value,
                                                                                                                                                                                                                onSelect:
                                                                                                                                                                                                                    (
                                                                                                                                                                                                                        $event,
                                                                                                                                                                                                                    ) =>
                                                                                                                                                                                                                        submit(
                                                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                                                            space.id +
                                                                                                                                                                                                                            "/select",
                                                                                                                                                                                                                            {},
                                                                                                                                                                                                                            true,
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
                                                                                                                                                                                                                                        "Switch workspace",
                                                                                                                                                                                                                                        "Cambiar de espacio",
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
                                                                                                                                                                                                                "onSelect",
                                                                                                                                                                                                            ],
                                                                                                                                                                                                        ),
                                                                                                                                                                                                    ],
                                                                                                                                                                                                ),
                                                                                                                                                                                            _: 2,
                                                                                                                                                                                        },
                                                                                                                                                                                        1024,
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
                                                                                                ];
                                                                                        }),
                                                                                        _: 1,
                                                                                    },
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                            _push(`</div>`);
                                                                        } else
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
                                                                                                                                unref(EmptyMedia_default),
                                                                                                                                {variant: "icon"},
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
                                                                                                                                                        unref(UsersRound),
                                                                                                                                                        null,
                                                                                                                                                        null,
                                                                                                                                                        _parent,
                                                                                                                                                        _scopeId,
                                                                                                                                                    ),
                                                                                                                                                );
                                                                                                                                            else
                                                                                                                                                return [
                                                                                                                                                    createVNode(
                                                                                                                                                        unref(UsersRound),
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
                                                                                                                                                    `${ssrInterpolate(unref(t)("No workspaces found", "No se encontraron espacios de trabajo"))}`,
                                                                                                                                                );
                                                                                                                                            else
                                                                                                                                                return [
                                                                                                                                                    createTextVNode(
                                                                                                                                                        toDisplayString(
                                                                                                                                                            unref(t)(
                                                                                                                                                                "No workspaces found",
                                                                                                                                                                "No se encontraron espacios de trabajo",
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
                                                                                                                                                    `${ssrInterpolate(query.value ? unref(t)("Try a different search.", "Prueba otra búsqueda.") : unref(t)("Create a workspace or join one with an invitation.", "Crea un espacio o únete con una invitación."))}`,
                                                                                                                                                );
                                                                                                                                            else
                                                                                                                                                return [
                                                                                                                                                    createTextVNode(
                                                                                                                                                        toDisplayString(
                                                                                                                                                            query.value
                                                                                                                                                                ? unref(t)(
                                                                                                                                                                    "Try a different search.",
                                                                                                                                                                    "Prueba otra búsqueda.",
                                                                                                                                                                )
                                                                                                                                                                : unref(t)(
                                                                                                                                                                    "Create a workspace or join one with an invitation.",
                                                                                                                                                                    "Crea un espacio o únete con una invitación.",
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
                                                                                                                                unref(EmptyMedia_default),
                                                                                                                                {variant: "icon"},
                                                                                                                                {
                                                                                                                                    default: withCtx(() => [
                                                                                                                                        createVNode(unref(UsersRound)),
                                                                                                                                    ]),
                                                                                                                                    _: 1,
                                                                                                                                },
                                                                                                                            ),
                                                                                                                            createVNode(
                                                                                                                                unref(EmptyTitle_default),
                                                                                                                                null,
                                                                                                                                {
                                                                                                                                    default: withCtx(() => [
                                                                                                                                        createTextVNode(
                                                                                                                                            toDisplayString(
                                                                                                                                                unref(t)(
                                                                                                                                                    "No workspaces found",
                                                                                                                                                    "No se encontraron espacios de trabajo",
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
                                                                                                                                                query.value
                                                                                                                                                    ? unref(t)(
                                                                                                                                                        "Try a different search.",
                                                                                                                                                        "Prueba otra búsqueda.",
                                                                                                                                                    )
                                                                                                                                                    : unref(t)(
                                                                                                                                                        "Create a workspace or join one with an invitation.",
                                                                                                                                                        "Crea un espacio o únete con una invitación.",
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
                                                                                                            createVNode(
                                                                                                                unref(EmptyMedia_default),
                                                                                                                {variant: "icon"},
                                                                                                                {
                                                                                                                    default: withCtx(() => [
                                                                                                                        createVNode(unref(UsersRound)),
                                                                                                                    ]),
                                                                                                                    _: 1,
                                                                                                                },
                                                                                                            ),
                                                                                                            createVNode(unref(EmptyTitle_default), null, {
                                                                                                                default: withCtx(() => [
                                                                                                                    createTextVNode(
                                                                                                                        toDisplayString(
                                                                                                                            unref(t)(
                                                                                                                                "No workspaces found",
                                                                                                                                "No se encontraron espacios de trabajo",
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
                                                                                                                                query.value
                                                                                                                                    ? unref(t)(
                                                                                                                                        "Try a different search.",
                                                                                                                                        "Prueba otra búsqueda.",
                                                                                                                                    )
                                                                                                                                    : unref(t)(
                                                                                                                                        "Create a workspace or join one with an invitation.",
                                                                                                                                        "Crea un espacio o únete con una invitación.",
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
                                                                            createVNode(
                                                                                unref(Input_default),
                                                                                {
                                                                                    modelValue: query.value,
                                                                                    "onUpdate:modelValue": ($event) => (query.value = $event),
                                                                                    type: "search",
                                                                                    "aria-label": unref(t)(
                                                                                        "Search workspaces",
                                                                                        "Buscar espacios de trabajo",
                                                                                    ),
                                                                                    placeholder: unref(t)(
                                                                                        "Search workspaces…",
                                                                                        "Buscar espacios de trabajo…",
                                                                                    ),
                                                                                    class: "max-w-xs",
                                                                                },
                                                                                null,
                                                                                8,
                                                                                [
                                                                                    "modelValue",
                                                                                    "onUpdate:modelValue",
                                                                                    "aria-label",
                                                                                    "placeholder",
                                                                                ],
                                                                            ),
                                                                            filtered.value.length
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "div",
                                                                                        {
                                                                                            key: 0,
                                                                                            class: "rounded-md border",
                                                                                        },
                                                                                        [
                                                                                            createVNode(unref(Table_default), null, {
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
                                                                                                                        null,
                                                                                                                        {
                                                                                                                            default: withCtx(() => [
                                                                                                                                createTextVNode(
                                                                                                                                    toDisplayString(
                                                                                                                                        unref(t)("Role", "Rol"),
                                                                                                                                    ),
                                                                                                                                    1,
                                                                                                                                ),
                                                                                                                            ]),
                                                                                                                            _: 1,
                                                                                                                        },
                                                                                                                    ),
                                                                                                                    createVNode(
                                                                                                                        unref(TableHead_default),
                                                                                                                        {class: "w-12"},
                                                                                                                        {
                                                                                                                            default: withCtx(() => [
                                                                                                                                createVNode(
                                                                                                                                    "span",
                                                                                                                                    {class: "sr-only"},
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
                                                                                                                    renderList(filtered.value, (space) => {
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
                                                                                                                                                        createVNode(
                                                                                                                                                            "div",
                                                                                                                                                            {
                                                                                                                                                                class:
                                                                                                                                                                    "flex flex-wrap items-center gap-2",
                                                                                                                                                            },
                                                                                                                                                            [
                                                                                                                                                                createVNode(
                                                                                                                                                                    unref(Link),
                                                                                                                                                                    {
                                                                                                                                                                        href:
                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                            space.id,
                                                                                                                                                                        class:
                                                                                                                                                                            "font-medium break-words hover:underline",
                                                                                                                                                                    },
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
                                                                                                                                                                    1032,
                                                                                                                                                                    ["href"],
                                                                                                                                                                ),
                                                                                                                                                                space.id ===
                                                                                                                                                                __props.activeWorkspace
                                                                                                                                                                    ?.id
                                                                                                                                                                    ? (openBlock(),
                                                                                                                                                                        createBlock(
                                                                                                                                                                            unref(
                                                                                                                                                                                Badge_default,
                                                                                                                                                                            ),
                                                                                                                                                                            {
                                                                                                                                                                                key: 0,
                                                                                                                                                                                variant:
                                                                                                                                                                                    "outline",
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
                                                                                                                                                                                                        "Current",
                                                                                                                                                                                                        "Actual",
                                                                                                                                                                                                    ),
                                                                                                                                                                                                ),
                                                                                                                                                                                                1,
                                                                                                                                                                                            ),
                                                                                                                                                                                        ],
                                                                                                                                                                                    ),
                                                                                                                                                                                _: 1,
                                                                                                                                                                            },
                                                                                                                                                                        ))
                                                                                                                                                                    : createCommentVNode(
                                                                                                                                                                        "",
                                                                                                                                                                        true,
                                                                                                                                                                    ),
                                                                                                                                                            ],
                                                                                                                                                        ),
                                                                                                                                                    ]),
                                                                                                                                                    _: 2,
                                                                                                                                                },
                                                                                                                                                1024,
                                                                                                                                            ),
                                                                                                                                            createVNode(
                                                                                                                                                unref(TableCell_default),
                                                                                                                                                null,
                                                                                                                                                {
                                                                                                                                                    default: withCtx(() => [
                                                                                                                                                        createVNode(
                                                                                                                                                            unref(Badge_default),
                                                                                                                                                            {
                                                                                                                                                                variant: "secondary",
                                                                                                                                                                class: "capitalize",
                                                                                                                                                            },
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(() => [
                                                                                                                                                                    createTextVNode(
                                                                                                                                                                        toDisplayString(
                                                                                                                                                                            space.role,
                                                                                                                                                                        ),
                                                                                                                                                                        1,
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
                                                                                                                                            ),
                                                                                                                                            createVNode(
                                                                                                                                                unref(TableCell_default),
                                                                                                                                                null,
                                                                                                                                                {
                                                                                                                                                    default: withCtx(() => [
                                                                                                                                                        createVNode(
                                                                                                                                                            unref(
                                                                                                                                                                DropdownMenu_default,
                                                                                                                                                            ),
                                                                                                                                                            null,
                                                                                                                                                            {
                                                                                                                                                                default: withCtx(() => [
                                                                                                                                                                    createVNode(
                                                                                                                                                                        unref(
                                                                                                                                                                            DropdownMenuTrigger_default,
                                                                                                                                                                        ),
                                                                                                                                                                        {"as-child": ""},
                                                                                                                                                                        {
                                                                                                                                                                            default: withCtx(
                                                                                                                                                                                () => [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            Button_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        {
                                                                                                                                                                                            variant:
                                                                                                                                                                                                "ghost",
                                                                                                                                                                                            size: "icon-sm",
                                                                                                                                                                                            "aria-label":
                                                                                                                                                                                                unref(
                                                                                                                                                                                                    t,
                                                                                                                                                                                                )(
                                                                                                                                                                                                    "Actions for ",
                                                                                                                                                                                                    "Acciones para ",
                                                                                                                                                                                                ) +
                                                                                                                                                                                                space.name,
                                                                                                                                                                                        },
                                                                                                                                                                                        {
                                                                                                                                                                                            default:
                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                    () => [
                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                Ellipsis,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                        ),
                                                                                                                                                                                                    ],
                                                                                                                                                                                                ),
                                                                                                                                                                                            _: 1,
                                                                                                                                                                                        },
                                                                                                                                                                                        8,
                                                                                                                                                                                        [
                                                                                                                                                                                            "aria-label",
                                                                                                                                                                                        ],
                                                                                                                                                                                    ),
                                                                                                                                                                                ],
                                                                                                                                                                            ),
                                                                                                                                                                            _: 2,
                                                                                                                                                                        },
                                                                                                                                                                        1024,
                                                                                                                                                                    ),
                                                                                                                                                                    createVNode(
                                                                                                                                                                        unref(
                                                                                                                                                                            DropdownMenuContent_default,
                                                                                                                                                                        ),
                                                                                                                                                                        {align: "end"},
                                                                                                                                                                        {
                                                                                                                                                                            default: withCtx(
                                                                                                                                                                                () => [
                                                                                                                                                                                    createVNode(
                                                                                                                                                                                        unref(
                                                                                                                                                                                            DropdownMenuGroup_default,
                                                                                                                                                                                        ),
                                                                                                                                                                                        null,
                                                                                                                                                                                        {
                                                                                                                                                                                            default:
                                                                                                                                                                                                withCtx(
                                                                                                                                                                                                    () => [
                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                            {
                                                                                                                                                                                                                "as-child":
                                                                                                                                                                                                                    "",
                                                                                                                                                                                                            },
                                                                                                                                                                                                            {
                                                                                                                                                                                                                default:
                                                                                                                                                                                                                    withCtx(
                                                                                                                                                                                                                        () => [
                                                                                                                                                                                                                            createVNode(
                                                                                                                                                                                                                                unref(
                                                                                                                                                                                                                                    Link,
                                                                                                                                                                                                                                ),
                                                                                                                                                                                                                                {
                                                                                                                                                                                                                                    href:
                                                                                                                                                                                                                                        "/workspaces/" +
                                                                                                                                                                                                                                        space.id,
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
                                                                                                                                                                                                                                                            "Workspace settings",
                                                                                                                                                                                                                                                            "Configuración del espacio",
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
                                                                                                                                                                                                                                    "href",
                                                                                                                                                                                                                                ],
                                                                                                                                                                                                                            ),
                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                _: 2,
                                                                                                                                                                                                            },
                                                                                                                                                                                                            1024,
                                                                                                                                                                                                        ),
                                                                                                                                                                                                        createVNode(
                                                                                                                                                                                                            unref(
                                                                                                                                                                                                                DropdownMenuItem_default,
                                                                                                                                                                                                            ),
                                                                                                                                                                                                            {
                                                                                                                                                                                                                disabled:
                                                                                                                                                                                                                busy.value,
                                                                                                                                                                                                                onSelect:
                                                                                                                                                                                                                    (
                                                                                                                                                                                                                        $event,
                                                                                                                                                                                                                    ) =>
                                                                                                                                                                                                                        submit(
                                                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                                                            space.id +
                                                                                                                                                                                                                            "/select",
                                                                                                                                                                                                                            {},
                                                                                                                                                                                                                            true,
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
                                                                                                                                                                                                                                        "Switch workspace",
                                                                                                                                                                                                                                        "Cambiar de espacio",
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
                                                                                                                                                                                                                "onSelect",
                                                                                                                                                                                                            ],
                                                                                                                                                                                                        ),
                                                                                                                                                                                                    ],
                                                                                                                                                                                                ),
                                                                                                                                                                                            _: 2,
                                                                                                                                                                                        },
                                                                                                                                                                                        1024,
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
                                                                                            }),
                                                                                        ],
                                                                                    ))
                                                                                : (openBlock(),
                                                                                    createBlock(
                                                                                        unref(Empty_default),
                                                                                        {key: 1},
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createVNode(unref(EmptyHeader_default), null, {
                                                                                                    default: withCtx(() => [
                                                                                                        createVNode(
                                                                                                            unref(EmptyMedia_default),
                                                                                                            {variant: "icon"},
                                                                                                            {
                                                                                                                default: withCtx(() => [
                                                                                                                    createVNode(unref(UsersRound)),
                                                                                                                ]),
                                                                                                                _: 1,
                                                                                                            },
                                                                                                        ),
                                                                                                        createVNode(unref(EmptyTitle_default), null, {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)(
                                                                                                                            "No workspaces found",
                                                                                                                            "No se encontraron espacios de trabajo",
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
                                                                                                                            query.value
                                                                                                                                ? unref(t)(
                                                                                                                                    "Try a different search.",
                                                                                                                                    "Prueba otra búsqueda.",
                                                                                                                                )
                                                                                                                                : unref(t)(
                                                                                                                                    "Create a workspace or join one with an invitation.",
                                                                                                                                    "Crea un espacio o únete con una invitación.",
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
                                                                                unref(t)("Your workspaces", "Tus espacios de trabajo"),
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
                                                                                    "Switch your current workspace or open its settings.",
                                                                                    "Cambia de espacio de trabajo o abre su configuración.",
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
                                                        createVNode(
                                                            unref(CardContent_default),
                                                            {class: "flex flex-col gap-4"},
                                                            {
                                                                default: withCtx(() => [
                                                                    createVNode(
                                                                        unref(Input_default),
                                                                        {
                                                                            modelValue: query.value,
                                                                            "onUpdate:modelValue": ($event) => (query.value = $event),
                                                                            type: "search",
                                                                            "aria-label": unref(t)(
                                                                                "Search workspaces",
                                                                                "Buscar espacios de trabajo",
                                                                            ),
                                                                            placeholder: unref(t)(
                                                                                "Search workspaces…",
                                                                                "Buscar espacios de trabajo…",
                                                                            ),
                                                                            class: "max-w-xs",
                                                                        },
                                                                        null,
                                                                        8,
                                                                        [
                                                                            "modelValue",
                                                                            "onUpdate:modelValue",
                                                                            "aria-label",
                                                                            "placeholder",
                                                                        ],
                                                                    ),
                                                                    filtered.value.length
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                "div",
                                                                                {
                                                                                    key: 0,
                                                                                    class: "rounded-md border",
                                                                                },
                                                                                [
                                                                                    createVNode(unref(Table_default), null, {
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
                                                                                                            createVNode(unref(TableHead_default), null, {
                                                                                                                default: withCtx(() => [
                                                                                                                    createTextVNode(
                                                                                                                        toDisplayString(
                                                                                                                            unref(t)("Role", "Rol"),
                                                                                                                        ),
                                                                                                                        1,
                                                                                                                    ),
                                                                                                                ]),
                                                                                                                _: 1,
                                                                                                            }),
                                                                                                            createVNode(
                                                                                                                unref(TableHead_default),
                                                                                                                {class: "w-12"},
                                                                                                                {
                                                                                                                    default: withCtx(() => [
                                                                                                                        createVNode(
                                                                                                                            "span",
                                                                                                                            {class: "sr-only"},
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
                                                                                                            renderList(filtered.value, (space) => {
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
                                                                                                                                                createVNode(
                                                                                                                                                    "div",
                                                                                                                                                    {
                                                                                                                                                        class:
                                                                                                                                                            "flex flex-wrap items-center gap-2",
                                                                                                                                                    },
                                                                                                                                                    [
                                                                                                                                                        createVNode(
                                                                                                                                                            unref(Link),
                                                                                                                                                            {
                                                                                                                                                                href:
                                                                                                                                                                    "/workspaces/" +
                                                                                                                                                                    space.id,
                                                                                                                                                                class:
                                                                                                                                                                    "font-medium break-words hover:underline",
                                                                                                                                                            },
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
                                                                                                                                                            1032,
                                                                                                                                                            ["href"],
                                                                                                                                                        ),
                                                                                                                                                        space.id ===
                                                                                                                                                        __props.activeWorkspace?.id
                                                                                                                                                            ? (openBlock(),
                                                                                                                                                                createBlock(
                                                                                                                                                                    unref(Badge_default),
                                                                                                                                                                    {
                                                                                                                                                                        key: 0,
                                                                                                                                                                        variant: "outline",
                                                                                                                                                                    },
                                                                                                                                                                    {
                                                                                                                                                                        default: withCtx(
                                                                                                                                                                            () => [
                                                                                                                                                                                createTextVNode(
                                                                                                                                                                                    toDisplayString(
                                                                                                                                                                                        unref(t)(
                                                                                                                                                                                            "Current",
                                                                                                                                                                                            "Actual",
                                                                                                                                                                                        ),
                                                                                                                                                                                    ),
                                                                                                                                                                                    1,
                                                                                                                                                                                ),
                                                                                                                                                                            ],
                                                                                                                                                                        ),
                                                                                                                                                                        _: 1,
                                                                                                                                                                    },
                                                                                                                                                                ))
                                                                                                                                                            : createCommentVNode(
                                                                                                                                                                "",
                                                                                                                                                                true,
                                                                                                                                                            ),
                                                                                                                                                    ],
                                                                                                                                                ),
                                                                                                                                            ]),
                                                                                                                                            _: 2,
                                                                                                                                        },
                                                                                                                                        1024,
                                                                                                                                    ),
                                                                                                                                    createVNode(
                                                                                                                                        unref(TableCell_default),
                                                                                                                                        null,
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createVNode(
                                                                                                                                                    unref(Badge_default),
                                                                                                                                                    {
                                                                                                                                                        variant: "secondary",
                                                                                                                                                        class: "capitalize",
                                                                                                                                                    },
                                                                                                                                                    {
                                                                                                                                                        default: withCtx(() => [
                                                                                                                                                            createTextVNode(
                                                                                                                                                                toDisplayString(
                                                                                                                                                                    space.role,
                                                                                                                                                                ),
                                                                                                                                                                1,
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
                                                                                                                                    ),
                                                                                                                                    createVNode(
                                                                                                                                        unref(TableCell_default),
                                                                                                                                        null,
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createVNode(
                                                                                                                                                    unref(DropdownMenu_default),
                                                                                                                                                    null,
                                                                                                                                                    {
                                                                                                                                                        default: withCtx(() => [
                                                                                                                                                            createVNode(
                                                                                                                                                                unref(
                                                                                                                                                                    DropdownMenuTrigger_default,
                                                                                                                                                                ),
                                                                                                                                                                {"as-child": ""},
                                                                                                                                                                {
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createVNode(
                                                                                                                                                                                unref(
                                                                                                                                                                                    Button_default,
                                                                                                                                                                                ),
                                                                                                                                                                                {
                                                                                                                                                                                    variant:
                                                                                                                                                                                        "ghost",
                                                                                                                                                                                    size: "icon-sm",
                                                                                                                                                                                    "aria-label":
                                                                                                                                                                                        unref(t)(
                                                                                                                                                                                            "Actions for ",
                                                                                                                                                                                            "Acciones para ",
                                                                                                                                                                                        ) +
                                                                                                                                                                                        space.name,
                                                                                                                                                                                },
                                                                                                                                                                                {
                                                                                                                                                                                    default:
                                                                                                                                                                                        withCtx(
                                                                                                                                                                                            () => [
                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                    unref(
                                                                                                                                                                                                        Ellipsis,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                ),
                                                                                                                                                                                            ],
                                                                                                                                                                                        ),
                                                                                                                                                                                    _: 1,
                                                                                                                                                                                },
                                                                                                                                                                                8,
                                                                                                                                                                                ["aria-label"],
                                                                                                                                                                            ),
                                                                                                                                                                        ],
                                                                                                                                                                    ),
                                                                                                                                                                    _: 2,
                                                                                                                                                                },
                                                                                                                                                                1024,
                                                                                                                                                            ),
                                                                                                                                                            createVNode(
                                                                                                                                                                unref(
                                                                                                                                                                    DropdownMenuContent_default,
                                                                                                                                                                ),
                                                                                                                                                                {align: "end"},
                                                                                                                                                                {
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createVNode(
                                                                                                                                                                                unref(
                                                                                                                                                                                    DropdownMenuGroup_default,
                                                                                                                                                                                ),
                                                                                                                                                                                null,
                                                                                                                                                                                {
                                                                                                                                                                                    default:
                                                                                                                                                                                        withCtx(
                                                                                                                                                                                            () => [
                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                    unref(
                                                                                                                                                                                                        DropdownMenuItem_default,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    {
                                                                                                                                                                                                        "as-child":
                                                                                                                                                                                                            "",
                                                                                                                                                                                                    },
                                                                                                                                                                                                    {
                                                                                                                                                                                                        default:
                                                                                                                                                                                                            withCtx(
                                                                                                                                                                                                                () => [
                                                                                                                                                                                                                    createVNode(
                                                                                                                                                                                                                        unref(
                                                                                                                                                                                                                            Link,
                                                                                                                                                                                                                        ),
                                                                                                                                                                                                                        {
                                                                                                                                                                                                                            href:
                                                                                                                                                                                                                                "/workspaces/" +
                                                                                                                                                                                                                                space.id,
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
                                                                                                                                                                                                                                                    "Workspace settings",
                                                                                                                                                                                                                                                    "Configuración del espacio",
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
                                                                                                                                                                                                                            "href",
                                                                                                                                                                                                                        ],
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                ],
                                                                                                                                                                                                            ),
                                                                                                                                                                                                        _: 2,
                                                                                                                                                                                                    },
                                                                                                                                                                                                    1024,
                                                                                                                                                                                                ),
                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                    unref(
                                                                                                                                                                                                        DropdownMenuItem_default,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    {
                                                                                                                                                                                                        disabled:
                                                                                                                                                                                                        busy.value,
                                                                                                                                                                                                        onSelect:
                                                                                                                                                                                                            (
                                                                                                                                                                                                                $event,
                                                                                                                                                                                                            ) =>
                                                                                                                                                                                                                submit(
                                                                                                                                                                                                                    "/workspaces/" +
                                                                                                                                                                                                                    space.id +
                                                                                                                                                                                                                    "/select",
                                                                                                                                                                                                                    {},
                                                                                                                                                                                                                    true,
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
                                                                                                                                                                                                                                "Switch workspace",
                                                                                                                                                                                                                                "Cambiar de espacio",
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
                                                                                                                                                                                                        "onSelect",
                                                                                                                                                                                                    ],
                                                                                                                                                                                                ),
                                                                                                                                                                                            ],
                                                                                                                                                                                        ),
                                                                                                                                                                                    _: 2,
                                                                                                                                                                                },
                                                                                                                                                                                1024,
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
                                                                                    }),
                                                                                ],
                                                                            ))
                                                                        : (openBlock(),
                                                                            createBlock(
                                                                                unref(Empty_default),
                                                                                {key: 1},
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createVNode(unref(EmptyHeader_default), null, {
                                                                                            default: withCtx(() => [
                                                                                                createVNode(
                                                                                                    unref(EmptyMedia_default),
                                                                                                    {variant: "icon"},
                                                                                                    {
                                                                                                        default: withCtx(() => [
                                                                                                            createVNode(unref(UsersRound)),
                                                                                                        ]),
                                                                                                        _: 1,
                                                                                                    },
                                                                                                ),
                                                                                                createVNode(unref(EmptyTitle_default), null, {
                                                                                                    default: withCtx(() => [
                                                                                                        createTextVNode(
                                                                                                            toDisplayString(
                                                                                                                unref(t)(
                                                                                                                    "No workspaces found",
                                                                                                                    "No se encontraron espacios de trabajo",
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
                                                                                                                query.value
                                                                                                                    ? unref(t)(
                                                                                                                        "Try a different search.",
                                                                                                                        "Prueba otra búsqueda.",
                                                                                                                    )
                                                                                                                    : unref(t)(
                                                                                                                        "Create a workspace or join one with an invitation.",
                                                                                                                        "Crea un espacio o únete con una invitación.",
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
                                                                                                `${ssrInterpolate(unref(t)("Join a workspace", "Unirse a un espacio"))}`,
                                                                                            );
                                                                                        else
                                                                                            return [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "Join a workspace",
                                                                                                            "Unirse a un espacio",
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
                                                                                                `${ssrInterpolate(unref(t)("Use the invitation link shared with your verified account.", "Usa el enlace de invitación enviado a tu cuenta verificada."))}`,
                                                                                            );
                                                                                        else
                                                                                            return [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "Use the invitation link shared with your verified account.",
                                                                                                            "Usa el enlace de invitación enviado a tu cuenta verificada.",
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
                                                                                            unref(t)("Join a workspace", "Unirse a un espacio"),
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
                                                                                                "Use the invitation link shared with your verified account.",
                                                                                                "Usa el enlace de invitación enviado a tu cuenta verificada.",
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
                                                                        _push(
                                                                            `<form class="flex flex-wrap items-end gap-3"${_scopeId}>`,
                                                                        );
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(Field_default),
                                                                                {class: "min-w-0 flex-1 basis-52"},
                                                                                {
                                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                        if (_push) {
                                                                                            _push(
                                                                                                ssrRenderComponent(
                                                                                                    unref(FieldLabel_default),
                                                                                                    {
                                                                                                        for: "invite-link",
                                                                                                        text: unref(t)(
                                                                                                            "Invitation link or code",
                                                                                                            "Enlace o código de invitación",
                                                                                                        ),
                                                                                                    },
                                                                                                    null,
                                                                                                    _parent,
                                                                                                    _scopeId,
                                                                                                ),
                                                                                            );
                                                                                            _push(
                                                                                                ssrRenderComponent(
                                                                                                    unref(Input_default),
                                                                                                    {
                                                                                                        id: "invite-link",
                                                                                                        modelValue: token.value,
                                                                                                        "onUpdate:modelValue": ($event) =>
                                                                                                            (token.value = $event),
                                                                                                        autocomplete: "off",
                                                                                                        required: "",
                                                                                                    },
                                                                                                    null,
                                                                                                    _parent,
                                                                                                    _scopeId,
                                                                                                ),
                                                                                            );
                                                                                        } else
                                                                                            return [
                                                                                                createVNode(
                                                                                                    unref(FieldLabel_default),
                                                                                                    {
                                                                                                        for: "invite-link",
                                                                                                        text: unref(t)(
                                                                                                            "Invitation link or code",
                                                                                                            "Enlace o código de invitación",
                                                                                                        ),
                                                                                                    },
                                                                                                    null,
                                                                                                    8,
                                                                                                    ["text"],
                                                                                                ),
                                                                                                createVNode(
                                                                                                    unref(Input_default),
                                                                                                    {
                                                                                                        id: "invite-link",
                                                                                                        modelValue: token.value,
                                                                                                        "onUpdate:modelValue": ($event) =>
                                                                                                            (token.value = $event),
                                                                                                        autocomplete: "off",
                                                                                                        required: "",
                                                                                                    },
                                                                                                    null,
                                                                                                    8,
                                                                                                    ["modelValue", "onUpdate:modelValue"],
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
                                                                                    disabled: busy.value,
                                                                                    variant: "outline",
                                                                                },
                                                                                {
                                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                        if (_push)
                                                                                            _push(
                                                                                                `${ssrInterpolate(unref(t)("Accept invitation", "Aceptar invitación"))}`,
                                                                                            );
                                                                                        else
                                                                                            return [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "Accept invitation",
                                                                                                            "Aceptar invitación",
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
                                                                        _push(`</form>`);
                                                                    } else
                                                                        return [
                                                                            createVNode(
                                                                                "form",
                                                                                {
                                                                                    class: "flex flex-wrap items-end gap-3",
                                                                                    onSubmit: withModifiers(
                                                                                        ($event) =>
                                                                                            submit("/workspaces/invitations/accept", {
                                                                                                token: inviteCode(token.value),
                                                                                            }),
                                                                                        ["prevent"],
                                                                                    ),
                                                                                },
                                                                                [
                                                                                    createVNode(
                                                                                        unref(Field_default),
                                                                                        {class: "min-w-0 flex-1 basis-52"},
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createVNode(
                                                                                                    unref(FieldLabel_default),
                                                                                                    {
                                                                                                        for: "invite-link",
                                                                                                        text: unref(t)(
                                                                                                            "Invitation link or code",
                                                                                                            "Enlace o código de invitación",
                                                                                                        ),
                                                                                                    },
                                                                                                    null,
                                                                                                    8,
                                                                                                    ["text"],
                                                                                                ),
                                                                                                createVNode(
                                                                                                    unref(Input_default),
                                                                                                    {
                                                                                                        id: "invite-link",
                                                                                                        modelValue: token.value,
                                                                                                        "onUpdate:modelValue": ($event) =>
                                                                                                            (token.value = $event),
                                                                                                        autocomplete: "off",
                                                                                                        required: "",
                                                                                                    },
                                                                                                    null,
                                                                                                    8,
                                                                                                    ["modelValue", "onUpdate:modelValue"],
                                                                                                ),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        },
                                                                                    ),
                                                                                    createVNode(
                                                                                        unref(Button_default),
                                                                                        {
                                                                                            disabled: busy.value,
                                                                                            variant: "outline",
                                                                                        },
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)(
                                                                                                            "Accept invitation",
                                                                                                            "Aceptar invitación",
                                                                                                        ),
                                                                                                    ),
                                                                                                    1,
                                                                                                ),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        },
                                                                                        8,
                                                                                        ["disabled"],
                                                                                    ),
                                                                                ],
                                                                                40,
                                                                                ["onSubmit"],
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
                                                                createVNode(unref(CardTitle_default), null, {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("Join a workspace", "Unirse a un espacio"),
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
                                                                                    "Use the invitation link shared with your verified account.",
                                                                                    "Usa el enlace de invitación enviado a tu cuenta verificada.",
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
                                                                createVNode(
                                                                    "form",
                                                                    {
                                                                        class: "flex flex-wrap items-end gap-3",
                                                                        onSubmit: withModifiers(
                                                                            ($event) =>
                                                                                submit("/workspaces/invitations/accept", {
                                                                                    token: inviteCode(token.value),
                                                                                }),
                                                                            ["prevent"],
                                                                        ),
                                                                    },
                                                                    [
                                                                        createVNode(
                                                                            unref(Field_default),
                                                                            {class: "min-w-0 flex-1 basis-52"},
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createVNode(
                                                                                        unref(FieldLabel_default),
                                                                                        {
                                                                                            for: "invite-link",
                                                                                            text: unref(t)(
                                                                                                "Invitation link or code",
                                                                                                "Enlace o código de invitación",
                                                                                            ),
                                                                                        },
                                                                                        null,
                                                                                        8,
                                                                                        ["text"],
                                                                                    ),
                                                                                    createVNode(
                                                                                        unref(Input_default),
                                                                                        {
                                                                                            id: "invite-link",
                                                                                            modelValue: token.value,
                                                                                            "onUpdate:modelValue": ($event) =>
                                                                                                (token.value = $event),
                                                                                            autocomplete: "off",
                                                                                            required: "",
                                                                                        },
                                                                                        null,
                                                                                        8,
                                                                                        ["modelValue", "onUpdate:modelValue"],
                                                                                    ),
                                                                                ]),
                                                                                _: 1,
                                                                            },
                                                                        ),
                                                                        createVNode(
                                                                            unref(Button_default),
                                                                            {
                                                                                disabled: busy.value,
                                                                                variant: "outline",
                                                                            },
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("Accept invitation", "Aceptar invitación"),
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                _: 1,
                                                                            },
                                                                            8,
                                                                            ["disabled"],
                                                                        ),
                                                                    ],
                                                                    40,
                                                                    ["onSubmit"],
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
                                    createVNode(
                                        "div",
                                        {class: "flex flex-wrap items-start justify-between gap-4"},
                                        [
                                            createVNode("div", {class: "flex flex-col gap-1"}, [
                                                createVNode(
                                                    "h1",
                                                    {class: "text-2xl font-semibold tracking-tight"},
                                                    toDisplayString(unref(t)("Workspaces", "Espacios de trabajo")),
                                                    1,
                                                ),
                                                createVNode(
                                                    "p",
                                                    {class: "text-sm text-muted-foreground"},
                                                    toDisplayString(
                                                        unref(t)(
                                                            "Manage the workspaces you belong to.",
                                                            "Administra los espacios de trabajo a los que perteneces.",
                                                        ),
                                                    ),
                                                    1,
                                                ),
                                            ]),
                                            createVNode("div", {class: "flex flex-wrap gap-2"}, [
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
                                                                {href: "/workspaces/archived"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(Archive)),
                                                                        createTextVNode(
                                                                            toDisplayString(unref(t)("Archived", "Archivados")),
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
                                                    CreateWorkspaceDialog_default,
                                                    {
                                                        open: createOpen.value,
                                                        "onUpdate:open": ($event) => (createOpen.value = $event),
                                                        "csrf-token": __props.csrfToken,
                                                        "input-id": "new-workspace",
                                                    },
                                                    {
                                                        default: withCtx(() => [
                                                            createVNode(
                                                                unref(DialogTrigger_default),
                                                                {"as-child": ""},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(Button_default), null, {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(Plus)),
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("New workspace", "Nuevo espacio de trabajo"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        }),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                        ]),
                                                        _: 1,
                                                    },
                                                    8,
                                                    ["open", "onUpdate:open", "csrf-token"],
                                                ),
                                            ]),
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
                                                                    unref(t)("Your workspaces", "Tus espacios de trabajo"),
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
                                                                        "Switch your current workspace or open its settings.",
                                                                        "Cambia de espacio de trabajo o abre su configuración.",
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
                                            createVNode(
                                                unref(CardContent_default),
                                                {class: "flex flex-col gap-4"},
                                                {
                                                    default: withCtx(() => [
                                                        createVNode(
                                                            unref(Input_default),
                                                            {
                                                                modelValue: query.value,
                                                                "onUpdate:modelValue": ($event) => (query.value = $event),
                                                                type: "search",
                                                                "aria-label": unref(t)(
                                                                    "Search workspaces",
                                                                    "Buscar espacios de trabajo",
                                                                ),
                                                                placeholder: unref(t)(
                                                                    "Search workspaces…",
                                                                    "Buscar espacios de trabajo…",
                                                                ),
                                                                class: "max-w-xs",
                                                            },
                                                            null,
                                                            8,
                                                            ["modelValue", "onUpdate:modelValue", "aria-label", "placeholder"],
                                                        ),
                                                        filtered.value.length
                                                            ? (openBlock(),
                                                                createBlock(
                                                                    "div",
                                                                    {
                                                                        key: 0,
                                                                        class: "rounded-md border",
                                                                    },
                                                                    [
                                                                        createVNode(unref(Table_default), null, {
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
                                                                                                createVNode(unref(TableHead_default), null, {
                                                                                                    default: withCtx(() => [
                                                                                                        createTextVNode(
                                                                                                            toDisplayString(unref(t)("Role", "Rol")),
                                                                                                            1,
                                                                                                        ),
                                                                                                    ]),
                                                                                                    _: 1,
                                                                                                }),
                                                                                                createVNode(
                                                                                                    unref(TableHead_default),
                                                                                                    {class: "w-12"},
                                                                                                    {
                                                                                                        default: withCtx(() => [
                                                                                                            createVNode(
                                                                                                                "span",
                                                                                                                {class: "sr-only"},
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
                                                                                                renderList(filtered.value, (space) => {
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
                                                                                                                                    createVNode(
                                                                                                                                        "div",
                                                                                                                                        {
                                                                                                                                            class:
                                                                                                                                                "flex flex-wrap items-center gap-2",
                                                                                                                                        },
                                                                                                                                        [
                                                                                                                                            createVNode(
                                                                                                                                                unref(Link),
                                                                                                                                                {
                                                                                                                                                    href:
                                                                                                                                                        "/workspaces/" + space.id,
                                                                                                                                                    class:
                                                                                                                                                        "font-medium break-words hover:underline",
                                                                                                                                                },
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
                                                                                                                                                1032,
                                                                                                                                                ["href"],
                                                                                                                                            ),
                                                                                                                                            space.id ===
                                                                                                                                            __props.activeWorkspace?.id
                                                                                                                                                ? (openBlock(),
                                                                                                                                                    createBlock(
                                                                                                                                                        unref(Badge_default),
                                                                                                                                                        {
                                                                                                                                                            key: 0,
                                                                                                                                                            variant: "outline",
                                                                                                                                                        },
                                                                                                                                                        {
                                                                                                                                                            default: withCtx(() => [
                                                                                                                                                                createTextVNode(
                                                                                                                                                                    toDisplayString(
                                                                                                                                                                        unref(t)(
                                                                                                                                                                            "Current",
                                                                                                                                                                            "Actual",
                                                                                                                                                                        ),
                                                                                                                                                                    ),
                                                                                                                                                                    1,
                                                                                                                                                                ),
                                                                                                                                                            ]),
                                                                                                                                                            _: 1,
                                                                                                                                                        },
                                                                                                                                                    ))
                                                                                                                                                : createCommentVNode("", true),
                                                                                                                                        ],
                                                                                                                                    ),
                                                                                                                                ]),
                                                                                                                                _: 2,
                                                                                                                            },
                                                                                                                            1024,
                                                                                                                        ),
                                                                                                                        createVNode(
                                                                                                                            unref(TableCell_default),
                                                                                                                            null,
                                                                                                                            {
                                                                                                                                default: withCtx(() => [
                                                                                                                                    createVNode(
                                                                                                                                        unref(Badge_default),
                                                                                                                                        {
                                                                                                                                            variant: "secondary",
                                                                                                                                            class: "capitalize",
                                                                                                                                        },
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createTextVNode(
                                                                                                                                                    toDisplayString(space.role),
                                                                                                                                                    1,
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
                                                                                                                        ),
                                                                                                                        createVNode(
                                                                                                                            unref(TableCell_default),
                                                                                                                            null,
                                                                                                                            {
                                                                                                                                default: withCtx(() => [
                                                                                                                                    createVNode(
                                                                                                                                        unref(DropdownMenu_default),
                                                                                                                                        null,
                                                                                                                                        {
                                                                                                                                            default: withCtx(() => [
                                                                                                                                                createVNode(
                                                                                                                                                    unref(
                                                                                                                                                        DropdownMenuTrigger_default,
                                                                                                                                                    ),
                                                                                                                                                    {"as-child": ""},
                                                                                                                                                    {
                                                                                                                                                        default: withCtx(() => [
                                                                                                                                                            createVNode(
                                                                                                                                                                unref(Button_default),
                                                                                                                                                                {
                                                                                                                                                                    variant: "ghost",
                                                                                                                                                                    size: "icon-sm",
                                                                                                                                                                    "aria-label":
                                                                                                                                                                        unref(t)(
                                                                                                                                                                            "Actions for ",
                                                                                                                                                                            "Acciones para ",
                                                                                                                                                                        ) + space.name,
                                                                                                                                                                },
                                                                                                                                                                {
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createVNode(
                                                                                                                                                                                unref(Ellipsis),
                                                                                                                                                                            ),
                                                                                                                                                                        ],
                                                                                                                                                                    ),
                                                                                                                                                                    _: 1,
                                                                                                                                                                },
                                                                                                                                                                8,
                                                                                                                                                                ["aria-label"],
                                                                                                                                                            ),
                                                                                                                                                        ]),
                                                                                                                                                        _: 2,
                                                                                                                                                    },
                                                                                                                                                    1024,
                                                                                                                                                ),
                                                                                                                                                createVNode(
                                                                                                                                                    unref(
                                                                                                                                                        DropdownMenuContent_default,
                                                                                                                                                    ),
                                                                                                                                                    {align: "end"},
                                                                                                                                                    {
                                                                                                                                                        default: withCtx(() => [
                                                                                                                                                            createVNode(
                                                                                                                                                                unref(
                                                                                                                                                                    DropdownMenuGroup_default,
                                                                                                                                                                ),
                                                                                                                                                                null,
                                                                                                                                                                {
                                                                                                                                                                    default: withCtx(
                                                                                                                                                                        () => [
                                                                                                                                                                            createVNode(
                                                                                                                                                                                unref(
                                                                                                                                                                                    DropdownMenuItem_default,
                                                                                                                                                                                ),
                                                                                                                                                                                {
                                                                                                                                                                                    "as-child":
                                                                                                                                                                                        "",
                                                                                                                                                                                },
                                                                                                                                                                                {
                                                                                                                                                                                    default:
                                                                                                                                                                                        withCtx(
                                                                                                                                                                                            () => [
                                                                                                                                                                                                createVNode(
                                                                                                                                                                                                    unref(
                                                                                                                                                                                                        Link,
                                                                                                                                                                                                    ),
                                                                                                                                                                                                    {
                                                                                                                                                                                                        href:
                                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                                            space.id,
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
                                                                                                                                                                                                                                "Workspace settings",
                                                                                                                                                                                                                                "Configuración del espacio",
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
                                                                                                                                                                                                        "href",
                                                                                                                                                                                                    ],
                                                                                                                                                                                                ),
                                                                                                                                                                                            ],
                                                                                                                                                                                        ),
                                                                                                                                                                                    _: 2,
                                                                                                                                                                                },
                                                                                                                                                                                1024,
                                                                                                                                                                            ),
                                                                                                                                                                            createVNode(
                                                                                                                                                                                unref(
                                                                                                                                                                                    DropdownMenuItem_default,
                                                                                                                                                                                ),
                                                                                                                                                                                {
                                                                                                                                                                                    disabled:
                                                                                                                                                                                    busy.value,
                                                                                                                                                                                    onSelect: (
                                                                                                                                                                                        $event,
                                                                                                                                                                                    ) =>
                                                                                                                                                                                        submit(
                                                                                                                                                                                            "/workspaces/" +
                                                                                                                                                                                            space.id +
                                                                                                                                                                                            "/select",
                                                                                                                                                                                            {},
                                                                                                                                                                                            true,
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
                                                                                                                                                                                                            "Switch workspace",
                                                                                                                                                                                                            "Cambiar de espacio",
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
                                                                                                                                                                                    "onSelect",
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
                                                                        }),
                                                                    ],
                                                                ))
                                                            : (openBlock(),
                                                                createBlock(
                                                                    unref(Empty_default),
                                                                    {key: 1},
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createVNode(unref(EmptyHeader_default), null, {
                                                                                default: withCtx(() => [
                                                                                    createVNode(
                                                                                        unref(EmptyMedia_default),
                                                                                        {variant: "icon"},
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createVNode(unref(UsersRound)),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        },
                                                                                    ),
                                                                                    createVNode(unref(EmptyTitle_default), null, {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    unref(t)(
                                                                                                        "No workspaces found",
                                                                                                        "No se encontraron espacios de trabajo",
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
                                                                                                    query.value
                                                                                                        ? unref(t)(
                                                                                                            "Try a different search.",
                                                                                                            "Prueba otra búsqueda.",
                                                                                                        )
                                                                                                        : unref(t)(
                                                                                                            "Create a workspace or join one with an invitation.",
                                                                                                            "Crea un espacio o únete con una invitación.",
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
                                                },
                                            ),
                                        ]),
                                        _: 1,
                                    }),
                                    createVNode(unref(Card_default), null, {
                                        default: withCtx(() => [
                                            createVNode(unref(CardHeader_default), null, {
                                                default: withCtx(() => [
                                                    createVNode(unref(CardTitle_default), null, {
                                                        default: withCtx(() => [
                                                            createTextVNode(
                                                                toDisplayString(
                                                                    unref(t)("Join a workspace", "Unirse a un espacio"),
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
                                                                        "Use the invitation link shared with your verified account.",
                                                                        "Usa el enlace de invitación enviado a tu cuenta verificada.",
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
                                                    createVNode(
                                                        "form",
                                                        {
                                                            class: "flex flex-wrap items-end gap-3",
                                                            onSubmit: withModifiers(
                                                                ($event) =>
                                                                    submit("/workspaces/invitations/accept", {
                                                                        token: inviteCode(token.value),
                                                                    }),
                                                                ["prevent"],
                                                            ),
                                                        },
                                                        [
                                                            createVNode(
                                                                unref(Field_default),
                                                                {class: "min-w-0 flex-1 basis-52"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(
                                                                            unref(FieldLabel_default),
                                                                            {
                                                                                for: "invite-link",
                                                                                text: unref(t)(
                                                                                    "Invitation link or code",
                                                                                    "Enlace o código de invitación",
                                                                                ),
                                                                            },
                                                                            null,
                                                                            8,
                                                                            ["text"],
                                                                        ),
                                                                        createVNode(
                                                                            unref(Input_default),
                                                                            {
                                                                                id: "invite-link",
                                                                                modelValue: token.value,
                                                                                "onUpdate:modelValue": ($event) => (token.value = $event),
                                                                                autocomplete: "off",
                                                                                required: "",
                                                                            },
                                                                            null,
                                                                            8,
                                                                            ["modelValue", "onUpdate:modelValue"],
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                            createVNode(
                                                                unref(Button_default),
                                                                {
                                                                    disabled: busy.value,
                                                                    variant: "outline",
                                                                },
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("Accept invitation", "Aceptar invitación"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                                8,
                                                                ["disabled"],
                                                            ),
                                                        ],
                                                        40,
                                                        ["onSubmit"],
                                                    ),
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
// resources/js/pages/Workspaces/Index.vue
var _sfc_setup = Index_vue_vue_type_script_setup_true_lang_default.setup;
Index_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Workspaces/Index.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Index_default = Index_vue_vue_type_script_setup_true_lang_default;
export {Index_default as default};

//# sourceMappingURL=Index-CCgryHj5.js.map
