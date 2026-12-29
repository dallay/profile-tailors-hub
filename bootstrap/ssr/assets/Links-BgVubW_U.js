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
    vModelText,
    withCtx,
    withDirectives,
    withModifiers,
} from "vue";
import {
    ssrIncludeBooleanAttr,
    ssrInterpolate,
    ssrRenderAttr,
    ssrRenderComponent,
    ssrRenderList,
} from "vue/server-renderer";
import {router} from "@inertiajs/vue3";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {
    c as DialogTitle_default,
    d as DialogContent_default,
    f as Dialog_default,
    l as DialogHeader_default,
    t as WorkspaceShell_default,
    u as DialogDescription_default,
} from "./WorkspaceShell-QCwadQ_a.js";
import {r as post, t as RequestError} from "./workspace-requests-40ahzLnc.js";
import {n as language, r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Links.vue?vue&type=script&setup=true&lang.ts
var Links_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Links",
    __ssrInlineRender: true,
    props: {
        activeWorkspace: {},
        links: {},
        csrfToken: {},
        publicUrl: {},
    },
    setup(__props) {
        const props = __props;
        const open = ref(false),
            busy = ref(false),
            error = ref(""),
            slug = ref(""),
            destination = ref(""),
            expiry = ref("");
        const selected = ref();
        const shortName = computed(() =>
            slug.value
                .normalize("NFKD")
                .replace(/[\u0300-\u036f]/g, "")
                .toLowerCase()
                .trim()
                .replace(/[^a-z0-9]+/g, "-")
                .replace(/^-+|-+$/g, ""),
        );
        const path = "/w/" + props.activeWorkspace.id + "/links";

        function edit(link) {
            selected.value = link;
            slug.value = link?.slug ?? "";
            destination.value = link?.destination ?? "";
            expiry.value = link?.expires_at
                ? /* @__PURE__ */ new Date(link.expires_at * 1e3).toISOString().slice(0, 16)
                : "";
            error.value = "";
            open.value = true;
        }

        async function submit(action = "save") {
            if (busy.value) return;
            error.value = "";
            if (
                action === "save" &&
                !selected.value &&
                (shortName.value.length < 3 || shortName.value.length > 64 || shortName.value === "up")
            ) {
                error.value = t(
                    "Enter a short name that produces 3 to 64 letters, numbers or hyphens.",
                    "Escribe un nombre corto de 3 a 64 letras, números o guiones.",
                );
                return;
            }
            busy.value = true;
            try {
                const data = {action};
                if (selected.value) data.revision = selected.value.revision;
                if (action === "save") {
                    data.destination = destination.value;
                    if (!selected.value) data.slug = shortName.value;
                    if (expiry.value)
                        data.expires_at = Math.floor(
                            /* @__PURE__ */ new Date(expiry.value + "Z").getTime() / 1e3,
                        );
                }
                await post(path + (selected.value ? "/" + selected.value.id : ""), data, props.csrfToken);
                open.value = false;
                router.reload({only: ["links"]});
            } catch (reason) {
                if (reason instanceof RequestError && reason.status === 409)
                    error.value = selected.value
                        ? t(
                            "This link changed. Close the dialog and refresh before trying again.",
                            "Este enlace cambió. Cierra el diálogo y actualiza antes de volver a intentarlo.",
                        )
                        : t(
                            "This short name is already in use. Choose another.",
                            "Ese nombre corto ya está en uso. Elige otro.",
                        );
                else if (reason instanceof RequestError && reason.status === 422)
                    error.value = t(
                        "Check that the destination is an HTTP or HTTPS URL and the expiration is in the future.",
                        "Comprueba que el destino use HTTP o HTTPS y que el vencimiento sea futuro.",
                    );
                else
                    error.value = t(
                        "Could not save this link. Please try again.",
                        "No se pudo guardar el enlace. Vuelve a intentarlo.",
                    );
            } finally {
                busy.value = false;
            }
        }

        function address(link) {
            return props.publicUrl?.replace(/\/$/, "") + "/" + link.slug;
        }

        function linkStatus(link) {
            return link.archived
                ? t("Archived", "Archivado")
                : link.expires_at && link.expires_at * 1e3 <= Date.now()
                    ? t("Expired", "Vencido")
                    : t("Active", "Activo");
        }

        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    WorkspaceShell_default,
                    mergeProps({title: unref(t)("Links", "Enlaces")}, _attrs),
                    {
                        toolbar: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push)
                                _push(
                                    ssrRenderComponent(
                                        unref(Button_default),
                                        {
                                            size: "sm",
                                            onClick: ($event) => edit(),
                                        },
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push)
                                                    _push(`${ssrInterpolate(unref(t)("Create link", "Crear enlace"))}`);
                                                else
                                                    return [
                                                        createTextVNode(
                                                            toDisplayString(unref(t)("Create link", "Crear enlace")),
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
                                        unref(Button_default),
                                        {
                                            size: "sm",
                                            onClick: ($event) => edit(),
                                        },
                                        {
                                            default: withCtx(() => [
                                                createTextVNode(
                                                    toDisplayString(unref(t)("Create link", "Crear enlace")),
                                                    1,
                                                ),
                                            ]),
                                            _: 1,
                                        },
                                        8,
                                        ["onClick"],
                                    ),
                                ];
                        }),
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    `<div${_scopeId}><h1 class="text-2xl font-semibold"${_scopeId}>${ssrInterpolate(unref(t)("Links", "Enlaces"))}</h1><p class="mt-1 text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Create and manage short links for ", "Crea y administra enlaces cortos para ") + __props.activeWorkspace.name + ".")}</p></div>`,
                                );
                                if (!__props.publicUrl)
                                    _push(
                                        `<p class="rounded-lg border p-4 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Set LINKS_PUBLIC_URL to show shareable links.", "Configura LINKS_PUBLIC_URL para mostrar enlaces compartibles."))}</p>`,
                                    );
                                else _push(`<!---->`);
                                if (__props.links.length) {
                                    _push(`<div class="divide-y rounded-lg border"${_scopeId}><!--[-->`);
                                    ssrRenderList(__props.links, (link) => {
                                        _push(
                                            `<div class="flex flex-wrap items-center justify-between gap-3 p-4"${_scopeId}><div class="min-w-0 flex-1"${_scopeId}>`,
                                        );
                                        if (__props.publicUrl)
                                            _push(
                                                `<a${ssrRenderAttr("href", address(link))} target="_blank" rel="noopener noreferrer" class="font-medium text-primary underline"${_scopeId}>${ssrInterpolate(address(link))}</a>`,
                                            );
                                        else
                                            _push(
                                                `<span class="font-medium"${_scopeId}>${ssrInterpolate(link.slug)}</span>`,
                                            );
                                        _push(
                                            `<p class="truncate text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(link.destination)}</p><p class="text-xs text-muted-foreground"${_scopeId}>${ssrInterpolate(link.clicks)} ${ssrInterpolate(unref(t)(link.clicks === 1 ? "visit" : "visits", link.clicks === 1 ? "visita" : "visitas"))} · ${ssrInterpolate(linkStatus(link))}`,
                                        );
                                        if (link.expires_at)
                                            _push(
                                                `<!--[--> · ${ssrInterpolate(unref(t)("Expires ", "Vence "))}${ssrInterpolate(/* @__PURE__ */ new Date(link.expires_at * 1e3).toLocaleString(unref(language)))}<!--]-->`,
                                            );
                                        else _push(`<!---->`);
                                        _push(`</p></div>`);
                                        _push(
                                            ssrRenderComponent(
                                                unref(Button_default),
                                                {
                                                    variant: "outline",
                                                    size: "sm",
                                                    "aria-label": unref(t)("Edit ", "Editar ") + link.slug,
                                                    onClick: ($event) => edit(link),
                                                },
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push) _push(`${ssrInterpolate(unref(t)("Edit", "Editar"))}`);
                                                        else
                                                            return [
                                                                createTextVNode(toDisplayString(unref(t)("Edit", "Editar")), 1),
                                                            ];
                                                    }),
                                                    _: 2,
                                                },
                                                _parent,
                                                _scopeId,
                                            ),
                                        );
                                        _push(`</div>`);
                                    });
                                    _push(`<!--]--></div>`);
                                } else
                                    _push(
                                        `<p class="rounded-lg border border-dashed p-8 text-center text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("No links yet. Create one to share a destination.", "Todavía no hay enlaces. Crea uno para compartir un destino."))}</p>`,
                                    );
                                _push(
                                    ssrRenderComponent(
                                        unref(Dialog_default),
                                        {
                                            open: open.value,
                                            "onUpdate:open": ($event) => (open.value = $event),
                                        },
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push)
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(DialogContent_default),
                                                            null,
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push) {
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(DialogHeader_default),
                                                                                null,
                                                                                {
                                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                        if (_push) {
                                                                                            _push(
                                                                                                ssrRenderComponent(
                                                                                                    unref(DialogTitle_default),
                                                                                                    null,
                                                                                                    {
                                                                                                        default: withCtx(
                                                                                                            (_, _push, _parent, _scopeId) => {
                                                                                                                if (_push)
                                                                                                                    _push(
                                                                                                                        `${ssrInterpolate(selected.value ? unref(t)("Edit link", "Editar enlace") : unref(t)("Create link", "Crear enlace"))}`,
                                                                                                                    );
                                                                                                                else
                                                                                                                    return [
                                                                                                                        createTextVNode(
                                                                                                                            toDisplayString(
                                                                                                                                selected.value
                                                                                                                                    ? unref(t)(
                                                                                                                                        "Edit link",
                                                                                                                                        "Editar enlace",
                                                                                                                                    )
                                                                                                                                    : unref(t)(
                                                                                                                                        "Create link",
                                                                                                                                        "Crear enlace",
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
                                                                                                    unref(DialogDescription_default),
                                                                                                    null,
                                                                                                    {
                                                                                                        default: withCtx(
                                                                                                            (_, _push, _parent, _scopeId) => {
                                                                                                                if (_push)
                                                                                                                    _push(
                                                                                                                        `${ssrInterpolate(unref(t)("Short links redirect to the destination until archived or expired.", "Los enlaces cortos redirigen al destino hasta que se archivan o vencen."))}`,
                                                                                                                    );
                                                                                                                else
                                                                                                                    return [
                                                                                                                        createTextVNode(
                                                                                                                            toDisplayString(
                                                                                                                                unref(t)(
                                                                                                                                    "Short links redirect to the destination until archived or expired.",
                                                                                                                                    "Los enlaces cortos redirigen al destino hasta que se archivan o vencen.",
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
                                                                                                createVNode(unref(DialogTitle_default), null, {
                                                                                                    default: withCtx(() => [
                                                                                                        createTextVNode(
                                                                                                            toDisplayString(
                                                                                                                selected.value
                                                                                                                    ? unref(t)("Edit link", "Editar enlace")
                                                                                                                    : unref(t)("Create link", "Crear enlace"),
                                                                                                            ),
                                                                                                            1,
                                                                                                        ),
                                                                                                    ]),
                                                                                                    _: 1,
                                                                                                }),
                                                                                                createVNode(
                                                                                                    unref(DialogDescription_default),
                                                                                                    null,
                                                                                                    {
                                                                                                        default: withCtx(() => [
                                                                                                            createTextVNode(
                                                                                                                toDisplayString(
                                                                                                                    unref(t)(
                                                                                                                        "Short links redirect to the destination until archived or expired.",
                                                                                                                        "Los enlaces cortos redirigen al destino hasta que se archivan o vencen.",
                                                                                                                    ),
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
                                                                            `<form class="grid gap-4"${_scopeId}><label class="grid gap-1 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Short name", "Nombre corto"))}<input${ssrRenderAttr("value", slug.value)}${ssrIncludeBooleanAttr(!!selected.value) ? " disabled" : ""} required maxlength="128" class="rounded-md border bg-background p-2"${_scopeId}><span class="text-xs text-muted-foreground"${_scopeId}>${ssrInterpolate(selected.value ? unref(t)("The short name cannot be changed.", "El nombre corto no se puede cambiar.") : shortName.value ? unref(t)("Short link name: ", "Nombre del enlace corto: ") + shortName.value : unref(t)("Letters and numbers will form the short link name.", "Las letras y los números formarán el nombre corto."))}</span></label><label class="grid gap-1 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Destination URL", "URL de destino"))}<input${ssrRenderAttr("value", destination.value)} type="url" required maxlength="2048" class="rounded-md border bg-background p-2"${_scopeId}></label><label class="grid gap-1 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Expiration in UTC, optional", "Vencimiento en UTC, opcional"))}<input${ssrRenderAttr("value", expiry.value)} type="datetime-local" class="rounded-md border bg-background p-2"${_scopeId}></label>`,
                                                                        );
                                                                        if (error.value)
                                                                            _push(
                                                                                `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(error.value)}</p>`,
                                                                            );
                                                                        else _push(`<!---->`);
                                                                        _push(`<div class="flex gap-2"${_scopeId}>`);
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(Button_default),
                                                                                {
                                                                                    type: "submit",
                                                                                    disabled: busy.value,
                                                                                },
                                                                                {
                                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                        if (_push)
                                                                                            _push(
                                                                                                `${ssrInterpolate(unref(t)("Save", "Guardar"))}`,
                                                                                            );
                                                                                        else
                                                                                            return [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(unref(t)("Save", "Guardar")),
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
                                                                        if (selected.value)
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        type: "button",
                                                                                        variant: "outline",
                                                                                        disabled: busy.value,
                                                                                        onClick: ($event) =>
                                                                                            submit(
                                                                                                selected.value.archived ? "restore" : "archive",
                                                                                            ),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(selected.value.archived ? unref(t)("Restore", "Restaurar") : unref(t)("Archive", "Archivar"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            selected.value.archived
                                                                                                                ? unref(t)("Restore", "Restaurar")
                                                                                                                : unref(t)("Archive", "Archivar"),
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
                                                                        else _push(`<!---->`);
                                                                        _push(`</div></form>`);
                                                                    } else
                                                                        return [
                                                                            createVNode(unref(DialogHeader_default), null, {
                                                                                default: withCtx(() => [
                                                                                    createVNode(unref(DialogTitle_default), null, {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    selected.value
                                                                                                        ? unref(t)("Edit link", "Editar enlace")
                                                                                                        : unref(t)("Create link", "Crear enlace"),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    }),
                                                                                    createVNode(unref(DialogDescription_default), null, {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    unref(t)(
                                                                                                        "Short links redirect to the destination until archived or expired.",
                                                                                                        "Los enlaces cortos redirigen al destino hasta que se archivan o vencen.",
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
                                                                                "form",
                                                                                {
                                                                                    class: "grid gap-4",
                                                                                    onSubmit: withModifiers(
                                                                                        ($event) => submit(),
                                                                                        ["prevent"],
                                                                                    ),
                                                                                },
                                                                                [
                                                                                    createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)("Short name", "Nombre corto"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                        withDirectives(
                                                                                            createVNode(
                                                                                                "input",
                                                                                                {
                                                                                                    "onUpdate:modelValue": ($event) =>
                                                                                                        (slug.value = $event),
                                                                                                    disabled: !!selected.value,
                                                                                                    required: "",
                                                                                                    maxlength: "128",
                                                                                                    class: "rounded-md border bg-background p-2",
                                                                                                },
                                                                                                null,
                                                                                                8,
                                                                                                ["onUpdate:modelValue", "disabled"],
                                                                                            ),
                                                                                            [[vModelText, slug.value]],
                                                                                        ),
                                                                                        createVNode(
                                                                                            "span",
                                                                                            {class: "text-xs text-muted-foreground"},
                                                                                            toDisplayString(
                                                                                                selected.value
                                                                                                    ? unref(t)(
                                                                                                        "The short name cannot be changed.",
                                                                                                        "El nombre corto no se puede cambiar.",
                                                                                                    )
                                                                                                    : shortName.value
                                                                                                        ? unref(t)(
                                                                                                        "Short link name: ",
                                                                                                        "Nombre del enlace corto: ",
                                                                                                    ) + shortName.value
                                                                                                        : unref(t)(
                                                                                                            "Letters and numbers will form the short link name.",
                                                                                                            "Las letras y los números formarán el nombre corto.",
                                                                                                        ),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)("Destination URL", "URL de destino"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                        withDirectives(
                                                                                            createVNode(
                                                                                                "input",
                                                                                                {
                                                                                                    "onUpdate:modelValue": ($event) =>
                                                                                                        (destination.value = $event),
                                                                                                    type: "url",
                                                                                                    required: "",
                                                                                                    maxlength: "2048",
                                                                                                    class: "rounded-md border bg-background p-2",
                                                                                                },
                                                                                                null,
                                                                                                8,
                                                                                                ["onUpdate:modelValue"],
                                                                                            ),
                                                                                            [[vModelText, destination.value]],
                                                                                        ),
                                                                                    ]),
                                                                                    createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "Expiration in UTC, optional",
                                                                                                    "Vencimiento en UTC, opcional",
                                                                                                ),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                        withDirectives(
                                                                                            createVNode(
                                                                                                "input",
                                                                                                {
                                                                                                    "onUpdate:modelValue": ($event) =>
                                                                                                        (expiry.value = $event),
                                                                                                    type: "datetime-local",
                                                                                                    class: "rounded-md border bg-background p-2",
                                                                                                },
                                                                                                null,
                                                                                                8,
                                                                                                ["onUpdate:modelValue"],
                                                                                            ),
                                                                                            [[vModelText, expiry.value]],
                                                                                        ),
                                                                                    ]),
                                                                                    error.value
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "p",
                                                                                                {
                                                                                                    key: 0,
                                                                                                    role: "alert",
                                                                                                    class: "text-sm text-destructive",
                                                                                                },
                                                                                                toDisplayString(error.value),
                                                                                                1,
                                                                                            ))
                                                                                        : createCommentVNode("", true),
                                                                                    createVNode("div", {class: "flex gap-2"}, [
                                                                                        createVNode(
                                                                                            unref(Button_default),
                                                                                            {
                                                                                                type: "submit",
                                                                                                disabled: busy.value,
                                                                                            },
                                                                                            {
                                                                                                default: withCtx(() => [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(unref(t)("Save", "Guardar")),
                                                                                                        1,
                                                                                                    ),
                                                                                                ]),
                                                                                                _: 1,
                                                                                            },
                                                                                            8,
                                                                                            ["disabled"],
                                                                                        ),
                                                                                        selected.value
                                                                                            ? (openBlock(),
                                                                                                createBlock(
                                                                                                    unref(Button_default),
                                                                                                    {
                                                                                                        key: 0,
                                                                                                        type: "button",
                                                                                                        variant: "outline",
                                                                                                        disabled: busy.value,
                                                                                                        onClick: ($event) =>
                                                                                                            submit(
                                                                                                                selected.value.archived
                                                                                                                    ? "restore"
                                                                                                                    : "archive",
                                                                                                            ),
                                                                                                    },
                                                                                                    {
                                                                                                        default: withCtx(() => [
                                                                                                            createTextVNode(
                                                                                                                toDisplayString(
                                                                                                                    selected.value.archived
                                                                                                                        ? unref(t)("Restore", "Restaurar")
                                                                                                                        : unref(t)("Archive", "Archivar"),
                                                                                                                ),
                                                                                                                1,
                                                                                                            ),
                                                                                                        ]),
                                                                                                        _: 1,
                                                                                                    },
                                                                                                    8,
                                                                                                    ["disabled", "onClick"],
                                                                                                ))
                                                                                            : createCommentVNode("", true),
                                                                                    ]),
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
                                                else
                                                    return [
                                                        createVNode(unref(DialogContent_default), null, {
                                                            default: withCtx(() => [
                                                                createVNode(unref(DialogHeader_default), null, {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(DialogTitle_default), null, {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        selected.value
                                                                                            ? unref(t)("Edit link", "Editar enlace")
                                                                                            : unref(t)("Create link", "Crear enlace"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        }),
                                                                        createVNode(unref(DialogDescription_default), null, {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)(
                                                                                            "Short links redirect to the destination until archived or expired.",
                                                                                            "Los enlaces cortos redirigen al destino hasta que se archivan o vencen.",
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
                                                                    "form",
                                                                    {
                                                                        class: "grid gap-4",
                                                                        onSubmit: withModifiers(($event) => submit(), ["prevent"]),
                                                                    },
                                                                    [
                                                                        createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                            createTextVNode(
                                                                                toDisplayString(unref(t)("Short name", "Nombre corto")),
                                                                                1,
                                                                            ),
                                                                            withDirectives(
                                                                                createVNode(
                                                                                    "input",
                                                                                    {
                                                                                        "onUpdate:modelValue": ($event) =>
                                                                                            (slug.value = $event),
                                                                                        disabled: !!selected.value,
                                                                                        required: "",
                                                                                        maxlength: "128",
                                                                                        class: "rounded-md border bg-background p-2",
                                                                                    },
                                                                                    null,
                                                                                    8,
                                                                                    ["onUpdate:modelValue", "disabled"],
                                                                                ),
                                                                                [[vModelText, slug.value]],
                                                                            ),
                                                                            createVNode(
                                                                                "span",
                                                                                {class: "text-xs text-muted-foreground"},
                                                                                toDisplayString(
                                                                                    selected.value
                                                                                        ? unref(t)(
                                                                                            "The short name cannot be changed.",
                                                                                            "El nombre corto no se puede cambiar.",
                                                                                        )
                                                                                        : shortName.value
                                                                                            ? unref(t)(
                                                                                            "Short link name: ",
                                                                                            "Nombre del enlace corto: ",
                                                                                        ) + shortName.value
                                                                                            : unref(t)(
                                                                                                "Letters and numbers will form the short link name.",
                                                                                                "Las letras y los números formarán el nombre corto.",
                                                                                            ),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Destination URL", "URL de destino"),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                            withDirectives(
                                                                                createVNode(
                                                                                    "input",
                                                                                    {
                                                                                        "onUpdate:modelValue": ($event) =>
                                                                                            (destination.value = $event),
                                                                                        type: "url",
                                                                                        required: "",
                                                                                        maxlength: "2048",
                                                                                        class: "rounded-md border bg-background p-2",
                                                                                    },
                                                                                    null,
                                                                                    8,
                                                                                    ["onUpdate:modelValue"],
                                                                                ),
                                                                                [[vModelText, destination.value]],
                                                                            ),
                                                                        ]),
                                                                        createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "Expiration in UTC, optional",
                                                                                        "Vencimiento en UTC, opcional",
                                                                                    ),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                            withDirectives(
                                                                                createVNode(
                                                                                    "input",
                                                                                    {
                                                                                        "onUpdate:modelValue": ($event) =>
                                                                                            (expiry.value = $event),
                                                                                        type: "datetime-local",
                                                                                        class: "rounded-md border bg-background p-2",
                                                                                    },
                                                                                    null,
                                                                                    8,
                                                                                    ["onUpdate:modelValue"],
                                                                                ),
                                                                                [[vModelText, expiry.value]],
                                                                            ),
                                                                        ]),
                                                                        error.value
                                                                            ? (openBlock(),
                                                                                createBlock(
                                                                                    "p",
                                                                                    {
                                                                                        key: 0,
                                                                                        role: "alert",
                                                                                        class: "text-sm text-destructive",
                                                                                    },
                                                                                    toDisplayString(error.value),
                                                                                    1,
                                                                                ))
                                                                            : createCommentVNode("", true),
                                                                        createVNode("div", {class: "flex gap-2"}, [
                                                                            createVNode(
                                                                                unref(Button_default),
                                                                                {
                                                                                    type: "submit",
                                                                                    disabled: busy.value,
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(unref(t)("Save", "Guardar")),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["disabled"],
                                                                            ),
                                                                            selected.value
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        unref(Button_default),
                                                                                        {
                                                                                            key: 0,
                                                                                            type: "button",
                                                                                            variant: "outline",
                                                                                            disabled: busy.value,
                                                                                            onClick: ($event) =>
                                                                                                submit(
                                                                                                    selected.value.archived ? "restore" : "archive",
                                                                                                ),
                                                                                        },
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        selected.value.archived
                                                                                                            ? unref(t)("Restore", "Restaurar")
                                                                                                            : unref(t)("Archive", "Archivar"),
                                                                                                    ),
                                                                                                    1,
                                                                                                ),
                                                                                            ]),
                                                                                            _: 1,
                                                                                        },
                                                                                        8,
                                                                                        ["disabled", "onClick"],
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                        ]),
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
                                    createVNode("div", null, [
                                        createVNode(
                                            "h1",
                                            {class: "text-2xl font-semibold"},
                                            toDisplayString(unref(t)("Links", "Enlaces")),
                                            1,
                                        ),
                                        createVNode(
                                            "p",
                                            {class: "mt-1 text-sm text-muted-foreground"},
                                            toDisplayString(
                                                unref(t)(
                                                    "Create and manage short links for ",
                                                    "Crea y administra enlaces cortos para ",
                                                ) +
                                                __props.activeWorkspace.name +
                                                ".",
                                            ),
                                            1,
                                        ),
                                    ]),
                                    !__props.publicUrl
                                        ? (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 0,
                                                    class: "rounded-lg border p-4 text-sm",
                                                },
                                                toDisplayString(
                                                    unref(t)(
                                                        "Set LINKS_PUBLIC_URL to show shareable links.",
                                                        "Configura LINKS_PUBLIC_URL para mostrar enlaces compartibles.",
                                                    ),
                                                ),
                                                1,
                                            ))
                                        : createCommentVNode("", true),
                                    __props.links.length
                                        ? (openBlock(),
                                            createBlock(
                                                "div",
                                                {
                                                    key: 1,
                                                    class: "divide-y rounded-lg border",
                                                },
                                                [
                                                    (openBlock(true),
                                                        createBlock(
                                                            Fragment,
                                                            null,
                                                            renderList(__props.links, (link) => {
                                                                return (
                                                                    openBlock(),
                                                                        createBlock(
                                                                            "div",
                                                                            {
                                                                                key: link.id,
                                                                                class: "flex flex-wrap items-center justify-between gap-3 p-4",
                                                                            },
                                                                            [
                                                                                createVNode("div", {class: "min-w-0 flex-1"}, [
                                                                                    __props.publicUrl
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "a",
                                                                                                {
                                                                                                    key: 0,
                                                                                                    href: address(link),
                                                                                                    target: "_blank",
                                                                                                    rel: "noopener noreferrer",
                                                                                                    class: "font-medium text-primary underline",
                                                                                                },
                                                                                                toDisplayString(address(link)),
                                                                                                9,
                                                                                                ["href"],
                                                                                            ))
                                                                                        : (openBlock(),
                                                                                            createBlock(
                                                                                                "span",
                                                                                                {
                                                                                                    key: 1,
                                                                                                    class: "font-medium",
                                                                                                },
                                                                                                toDisplayString(link.slug),
                                                                                                1,
                                                                                            )),
                                                                                    createVNode(
                                                                                        "p",
                                                                                        {class: "truncate text-sm text-muted-foreground"},
                                                                                        toDisplayString(link.destination),
                                                                                        1,
                                                                                    ),
                                                                                    createVNode("p", {class: "text-xs text-muted-foreground"}, [
                                                                                        createTextVNode(
                                                                                            toDisplayString(link.clicks) +
                                                                                            " " +
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    link.clicks === 1 ? "visit" : "visits",
                                                                                                    link.clicks === 1 ? "visita" : "visitas",
                                                                                                ),
                                                                                            ) +
                                                                                            " · " +
                                                                                            toDisplayString(linkStatus(link)),
                                                                                            1,
                                                                                        ),
                                                                                        link.expires_at
                                                                                            ? (openBlock(),
                                                                                                createBlock(
                                                                                                    Fragment,
                                                                                                    {key: 0},
                                                                                                    [
                                                                                                        createTextVNode(
                                                                                                            " · " +
                                                                                                            toDisplayString(
                                                                                                                unref(t)("Expires ", "Vence "),
                                                                                                            ) +
                                                                                                            toDisplayString(
                                                                                                                /* @__PURE__ */ new Date(
                                                                                                                    link.expires_at * 1e3,
                                                                                                                ).toLocaleString(unref(language)),
                                                                                                            ),
                                                                                                            1,
                                                                                                        ),
                                                                                                    ],
                                                                                                    64,
                                                                                                ))
                                                                                            : createCommentVNode("", true),
                                                                                    ]),
                                                                                ]),
                                                                                createVNode(
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        variant: "outline",
                                                                                        size: "sm",
                                                                                        "aria-label": unref(t)("Edit ", "Editar ") + link.slug,
                                                                                        onClick: ($event) => edit(link),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(unref(t)("Edit", "Editar")),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                    8,
                                                                                    ["aria-label", "onClick"],
                                                                                ),
                                                                            ],
                                                                        )
                                                                );
                                                            }),
                                                            128,
                                                        )),
                                                ],
                                            ))
                                        : (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 2,
                                                    class:
                                                        "rounded-lg border border-dashed p-8 text-center text-sm text-muted-foreground",
                                                },
                                                toDisplayString(
                                                    unref(t)(
                                                        "No links yet. Create one to share a destination.",
                                                        "Todavía no hay enlaces. Crea uno para compartir un destino.",
                                                    ),
                                                ),
                                                1,
                                            )),
                                    createVNode(
                                        unref(Dialog_default),
                                        {
                                            open: open.value,
                                            "onUpdate:open": ($event) => (open.value = $event),
                                        },
                                        {
                                            default: withCtx(() => [
                                                createVNode(unref(DialogContent_default), null, {
                                                    default: withCtx(() => [
                                                        createVNode(unref(DialogHeader_default), null, {
                                                            default: withCtx(() => [
                                                                createVNode(unref(DialogTitle_default), null, {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                selected.value
                                                                                    ? unref(t)("Edit link", "Editar enlace")
                                                                                    : unref(t)("Create link", "Crear enlace"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                }),
                                                                createVNode(unref(DialogDescription_default), null, {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)(
                                                                                    "Short links redirect to the destination until archived or expired.",
                                                                                    "Los enlaces cortos redirigen al destino hasta que se archivan o vencen.",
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
                                                            "form",
                                                            {
                                                                class: "grid gap-4",
                                                                onSubmit: withModifiers(($event) => submit(), ["prevent"]),
                                                            },
                                                            [
                                                                createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                    createTextVNode(
                                                                        toDisplayString(unref(t)("Short name", "Nombre corto")),
                                                                        1,
                                                                    ),
                                                                    withDirectives(
                                                                        createVNode(
                                                                            "input",
                                                                            {
                                                                                "onUpdate:modelValue": ($event) => (slug.value = $event),
                                                                                disabled: !!selected.value,
                                                                                required: "",
                                                                                maxlength: "128",
                                                                                class: "rounded-md border bg-background p-2",
                                                                            },
                                                                            null,
                                                                            8,
                                                                            ["onUpdate:modelValue", "disabled"],
                                                                        ),
                                                                        [[vModelText, slug.value]],
                                                                    ),
                                                                    createVNode(
                                                                        "span",
                                                                        {class: "text-xs text-muted-foreground"},
                                                                        toDisplayString(
                                                                            selected.value
                                                                                ? unref(t)(
                                                                                    "The short name cannot be changed.",
                                                                                    "El nombre corto no se puede cambiar.",
                                                                                )
                                                                                : shortName.value
                                                                                    ? unref(t)(
                                                                                    "Short link name: ",
                                                                                    "Nombre del enlace corto: ",
                                                                                ) + shortName.value
                                                                                    : unref(t)(
                                                                                        "Letters and numbers will form the short link name.",
                                                                                        "Las letras y los números formarán el nombre corto.",
                                                                                    ),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                ]),
                                                                createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                    createTextVNode(
                                                                        toDisplayString(unref(t)("Destination URL", "URL de destino")),
                                                                        1,
                                                                    ),
                                                                    withDirectives(
                                                                        createVNode(
                                                                            "input",
                                                                            {
                                                                                "onUpdate:modelValue": ($event) =>
                                                                                    (destination.value = $event),
                                                                                type: "url",
                                                                                required: "",
                                                                                maxlength: "2048",
                                                                                class: "rounded-md border bg-background p-2",
                                                                            },
                                                                            null,
                                                                            8,
                                                                            ["onUpdate:modelValue"],
                                                                        ),
                                                                        [[vModelText, destination.value]],
                                                                    ),
                                                                ]),
                                                                createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)(
                                                                                "Expiration in UTC, optional",
                                                                                "Vencimiento en UTC, opcional",
                                                                            ),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                    withDirectives(
                                                                        createVNode(
                                                                            "input",
                                                                            {
                                                                                "onUpdate:modelValue": ($event) => (expiry.value = $event),
                                                                                type: "datetime-local",
                                                                                class: "rounded-md border bg-background p-2",
                                                                            },
                                                                            null,
                                                                            8,
                                                                            ["onUpdate:modelValue"],
                                                                        ),
                                                                        [[vModelText, expiry.value]],
                                                                    ),
                                                                ]),
                                                                error.value
                                                                    ? (openBlock(),
                                                                        createBlock(
                                                                            "p",
                                                                            {
                                                                                key: 0,
                                                                                role: "alert",
                                                                                class: "text-sm text-destructive",
                                                                            },
                                                                            toDisplayString(error.value),
                                                                            1,
                                                                        ))
                                                                    : createCommentVNode("", true),
                                                                createVNode("div", {class: "flex gap-2"}, [
                                                                    createVNode(
                                                                        unref(Button_default),
                                                                        {
                                                                            type: "submit",
                                                                            disabled: busy.value,
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(unref(t)("Save", "Guardar")),
                                                                                    1,
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                        8,
                                                                        ["disabled"],
                                                                    ),
                                                                    selected.value
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Button_default),
                                                                                {
                                                                                    key: 0,
                                                                                    type: "button",
                                                                                    variant: "outline",
                                                                                    disabled: busy.value,
                                                                                    onClick: ($event) =>
                                                                                        submit(selected.value.archived ? "restore" : "archive"),
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                selected.value.archived
                                                                                                    ? unref(t)("Restore", "Restaurar")
                                                                                                    : unref(t)("Archive", "Archivar"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["disabled", "onClick"],
                                                                            ))
                                                                        : createCommentVNode("", true),
                                                                ]),
                                                            ],
                                                            40,
                                                            ["onSubmit"],
                                                        ),
                                                    ]),
                                                    _: 1,
                                                }),
                                            ]),
                                            _: 1,
                                        },
                                        8,
                                        ["open", "onUpdate:open"],
                                    ),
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
// resources/js/pages/Links.vue
var _sfc_setup = Links_vue_vue_type_script_setup_true_lang_default.setup;
Links_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Links.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Links_default = Links_vue_vue_type_script_setup_true_lang_default;
export {Links_default as default};

//# sourceMappingURL=Links-BgVubW_U.js.map
