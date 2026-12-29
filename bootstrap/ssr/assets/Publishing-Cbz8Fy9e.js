import {
    computed,
    createBlock,
    createCommentVNode,
    createTextVNode,
    createVNode,
    defineComponent,
    Fragment,
    mergeProps,
    onMounted,
    onUnmounted,
    openBlock,
    ref,
    renderList,
    toDisplayString,
    unref,
    useSSRContext,
    vModelSelect,
    vModelText,
    withCtx,
    withDirectives,
} from "vue";
import {
    ssrIncludeBooleanAttr,
    ssrInterpolate,
    ssrLooseContain,
    ssrLooseEqual,
    ssrRenderAttr,
    ssrRenderClass,
    ssrRenderComponent,
    ssrRenderList,
} from "vue/server-renderer";
import {router} from "@inertiajs/vue3";
import {CalendarDays, ChevronLeft, ChevronRight, Plus} from "@lucide/vue";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {t as Badge_default} from "./badge-7rz90_qd.js";
import {
    c as DialogTitle_default,
    d as DialogContent_default,
    f as Dialog_default,
    l as DialogHeader_default,
    t as WorkspaceShell_default,
    u as DialogDescription_default,
} from "./WorkspaceShell-QCwadQ_a.js";
import {r as post} from "./workspace-requests-40ahzLnc.js";
import {r as t} from "./locale-BA1VkC-f.js";

// resources/js/lib/publishing-time.ts
function wallTime(epoch, zone) {
    return new Intl.DateTimeFormat("sv-SE", {
        timeZone: zone,
        year: "numeric",
        month: "2-digit",
        day: "2-digit",
        hour: "2-digit",
        minute: "2-digit",
        hourCycle: "h23",
    })
        .format(epoch * 1e3)
        .replace(" ", "T");
}

function instant(local, zone) {
    const target = Date.parse(local + "Z") / 1e3;
    if (!Number.isFinite(target)) return null;
    const matches = /* @__PURE__ */ new Set();
    for (const probe of [target - 86400, target, target + 86400]) {
        const offset = Date.parse(wallTime(probe, zone) + "Z") / 1e3 - probe;
        if (wallTime(target - offset, zone) === local) matches.add(target - offset);
    }
    return matches.size === 1 ? [...matches][0] : null;
}

// resources/js/pages/Publishing.vue?vue&type=script&setup=true&lang.ts
var Publishing_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Publishing",
    __ssrInlineRender: true,
    props: {
        activeWorkspace: {},
        posts: {},
        media: {},
        network: {},
        csrfToken: {},
        connected: {type: Boolean},
        driver: {},
    },
    setup(__props) {
        const props = __props;
        const base = computed(() => "/w/" + props.activeWorkspace.id + "/publishing/");
        const mediaId = ref();
        const networkName = computed(() => (props.network === "threads" ? "Threads" : "LinkedIn"));
        const limit = computed(() => (props.network === "threads" ? 500 : 3e3));
        const busy = ref(false),
            open = ref(false),
            error = ref(""),
            body = ref(""),
            local = ref("");
        const selected = ref();
        let requestKey = "";
        const zone = ref(Intl.DateTimeFormat().resolvedOptions().timeZone);
        const zones = [
            .../* @__PURE__ */ new Set([zone.value, "UTC", ...Intl.supportedValuesOf("timeZone")]),
        ];
        const view = ref("list");
        const entries = computed(() => props.posts.filter((p) => !p.idea));
        const today = () => wallTime(Date.now() / 1e3, zone.value).slice(0, 10);
        const cursor = ref(today());
        const editable = computed(
            () =>
                !selected.value ||
                ["draft", "failed", "cancelled", "scheduled"].includes(selected.value.state),
        );
        const dates = computed(() => {
            const date = /* @__PURE__ */ new Date(cursor.value + "T00:00Z");
            const month = view.value === "month";
            if (month) date.setUTCDate(1);
            const first = date.getTime() - ((date.getUTCDay() + 6) % 7) * 864e5;
            return Array.from({length: month ? 42 : 7}, (_, i) =>
                new Date(first + i * 864e5).toISOString().slice(0, 10),
            );
        });
        const calendar = computed(() => {
            const days = /* @__PURE__ */ new Map();
            for (const entry of props.posts) {
                if (!entry.due_at || entry.state === "cancelled" || entry.idea) continue;
                const day = wallTime(entry.due_at, zone.value).slice(0, 10);
                if (!days.has(day)) days.set(day, []);
                days.get(day)?.push(entry);
            }
            return days;
        });

        function move(n) {
            const date = /* @__PURE__ */ new Date(cursor.value + "T00:00Z");
            if (view.value === "month") date.setUTCMonth(date.getUTCMonth() + n, 1);
            else date.setUTCDate(date.getUTCDate() + 7 * n);
            cursor.value = date.toISOString().slice(0, 10);
        }

        function label(state) {
            const translation = {
                ideas: ["Ideas", "Ideas"],
                media: ["Media", "Imágenes"],
                draft: ["Draft", "Borrador"],
                scheduled: ["Scheduled", "Programada"],
                published: ["Published", "Publicada"],
                queued: ["Queued", "En cola"],
                publishing: ["Publishing", "Enviando"],
                failed: ["Failed", "Fallida"],
                uncertain: ["Check network", "Revisar en la red"],
                cancelled: ["Cancelled", "Cancelada"],
                list: ["List", "Lista"],
                week: ["Week", "Semana"],
                month: ["Month", "Mes"],
            }[state];
            return translation ? t(...translation) : state.charAt(0).toUpperCase() + state.slice(1);
        }

        function editor(entry, day) {
            selected.value = entry;
            mediaId.value = entry?.media_id ?? void 0;
            requestKey = crypto.randomUUID();
            error.value = "";
            body.value = entry?.body ?? "";
            local.value = entry?.due_at ? wallTime(entry.due_at, zone.value) : day ? day + "T09:00" : "";
            open.value = true;
        }

        function refresh() {
            router.reload({only: ["posts", "connected", "driver", "media"]});
        }

        let timer;
        onMounted(() => {
            timer = setInterval(() => {
                if (
                    !open.value &&
                    !document.hidden &&
                    props.posts.some((p) => ["scheduled", "queued", "publishing"].includes(p.state))
                )
                    refresh();
            }, 15e3);
        });
        onUnmounted(() => clearInterval(timer));

        async function submit(action) {
            if (busy.value) return;
            const due = instant(local.value, zone.value);
            error.value = "";
            if (action === "schedule" && (!due || due * 1e3 <= Date.now())) {
                error.value = t(
                    "Choose an unambiguous future time.",
                    "Elige una hora futura sin ambigüedad.",
                );
                return;
            }
            if (
                action === "disconnect" &&
                !window.confirm(
                    t(
                        "Disconnect and cancel pending posts?",
                        "¿Desconectar y cancelar las publicaciones pendientes?",
                    ),
                )
            )
                return;
            if (action === "delete" && !window.confirm(t("Delete this draft?", "¿Eliminar el borrador?")))
                return;
            busy.value = true;
            try {
                const data = {
                    action,
                    body: body.value,
                    zone: zone.value,
                    request_key: requestKey,
                    driver: props.driver,
                };
                if (selected.value) {
                    data.id = selected.value.id;
                    data.revision = selected.value.revision;
                }
                if (mediaId.value) data.media_id = mediaId.value;
                if (due) data.due = due;
                const endpoint = ["connect", "disconnect"].includes(action) ? action : "posts";
                const result = await post(
                    base.value + endpoint + "?network=" + props.network,
                    data,
                    props.csrfToken,
                );
                if (result.next) {
                    window.location.assign(result.next);
                    return;
                }
                if (action === "schedule") cursor.value = local.value.slice(0, 10);
                if (action === "save") view.value = "list";
                open.value = false;
                refresh();
            } catch {
                error.value = t(
                    "Could not confirm the change. Refresh before retrying.",
                    "No se pudo confirmar el cambio. Actualiza antes de reintentar.",
                );
            } finally {
                busy.value = false;
            }
        }

        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    WorkspaceShell_default,
                    mergeProps({title: unref(t)("Publishing", "Publicaciones")}, _attrs),
                    {
                        toolbar: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push)
                                _push(
                                    ssrRenderComponent(
                                        unref(Button_default),
                                        {
                                            size: "sm",
                                            onClick: ($event) => editor(),
                                        },
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    _push(ssrRenderComponent(unref(Plus), null, null, _parent, _scopeId));
                                                    _push(`${ssrInterpolate(unref(t)("New post", "Nueva publicación"))}`);
                                                } else
                                                    return [
                                                        createVNode(unref(Plus)),
                                                        createTextVNode(
                                                            toDisplayString(unref(t)("New post", "Nueva publicación")),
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
                                            onClick: ($event) => editor(),
                                        },
                                        {
                                            default: withCtx(() => [
                                                createVNode(unref(Plus)),
                                                createTextVNode(
                                                    toDisplayString(unref(t)("New post", "Nueva publicación")),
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
                                    `<section class="flex flex-wrap items-center justify-between gap-4"${_scopeId}><div${_scopeId}><h1 class="text-2xl font-semibold tracking-tight"${_scopeId}>${ssrInterpolate(unref(t)("My posts on ", "Mis publicaciones en ") + networkName.value)}</h1><p class="mt-1 text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(__props.activeWorkspace.name)} · ${ssrInterpolate(__props.driver === "simulated" ? unref(t)("Simulation · nothing is sent", "Simulación · sin envíos reales") : __props.driver === "disabled" ? unref(t)("Drafts only", "Solo borradores") : unref(t)("Public visibility", "Visibilidad pública"))}</p></div>`,
                                );
                                if (__props.driver !== "disabled")
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                variant: "outline",
                                                disabled: busy.value,
                                                onClick: ($event) => submit(__props.connected ? "disconnect" : "connect"),
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            `${ssrInterpolate(__props.connected ? unref(t)("Disconnect", "Desconectar") : __props.driver === "simulated" ? unref(t)("Connect simulator", "Conectar simulador") : unref(t)("Connect ", "Conectar ") + networkName.value)}`,
                                                        );
                                                    else
                                                        return [
                                                            createTextVNode(
                                                                toDisplayString(
                                                                    __props.connected
                                                                        ? unref(t)("Disconnect", "Desconectar")
                                                                        : __props.driver === "simulated"
                                                                            ? unref(t)("Connect simulator", "Conectar simulador")
                                                                            : unref(t)("Connect ", "Conectar ") + networkName.value,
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
                                _push(`</section>`);
                                if (error.value && !open.value)
                                    _push(`<p role="alert"${_scopeId}>${ssrInterpolate(error.value)}</p>`);
                                else _push(`<!---->`);
                                _push(
                                    `<div class="flex flex-wrap items-center justify-between gap-2"${_scopeId}><div class="flex flex-wrap rounded-lg bg-muted p-1 text-foreground"${_scopeId}><!--[-->`,
                                );
                                ssrRenderList(["list", "week", "month"], (mode) => {
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                key: mode,
                                                variant: view.value === mode ? "outline" : "ghost",
                                                size: "sm",
                                                "aria-pressed": view.value === mode,
                                                onClick: ($event) => (view.value = mode),
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push) _push(`${ssrInterpolate(label(mode))}`);
                                                    else return [createTextVNode(toDisplayString(label(mode)), 1)];
                                                }),
                                                _: 2,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                });
                                _push(
                                    `<!--]--></div><select class="max-w-full rounded-md border bg-background p-2 text-sm"${ssrRenderAttr("aria-label", unref(t)("Time zone", "Zona horaria"))}${_scopeId}><!--[-->`,
                                );
                                ssrRenderList(zones, (item) => {
                                    _push(
                                        `<option${ssrIncludeBooleanAttr(Array.isArray(zone.value) ? ssrLooseContain(zone.value, null) : ssrLooseEqual(zone.value, null)) ? " selected" : ""}${_scopeId}>${ssrInterpolate(item)}</option>`,
                                    );
                                });
                                _push(`<!--]--></select></div>`);
                                if (view.value === "list") {
                                    _push(`<div class="divide-y rounded-xl border"${_scopeId}><!--[-->`);
                                    ssrRenderList(entries.value, (entry) => {
                                        _push(
                                            `<button class="flex w-full flex-wrap items-center justify-between gap-3 p-4 text-left hover:bg-muted/50"${_scopeId}><span class="min-w-0 flex-1"${_scopeId}><span class="block truncate font-medium"${_scopeId}>${ssrInterpolate(entry.body)}</span><span class="text-xs text-muted-foreground"${_scopeId}>${ssrInterpolate(entry.due_at ? unref(wallTime)(entry.due_at, zone.value).replace("T", " ") : "—")} ${ssrInterpolate(entry.driver === "simulated" ? unref(t)("· Simulation", "· Simulación") : "")} ${ssrInterpolate(entry.external_id)}</span></span>`,
                                        );
                                        _push(
                                            ssrRenderComponent(
                                                unref(Badge_default),
                                                {variant: entry.state === "failed" ? "destructive" : "secondary"},
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                            _push(
                                                                `${ssrInterpolate(entry.idea ? unref(t)("Idea", "Idea") : label(entry.state))}`,
                                                            );
                                                        else
                                                            return [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        entry.idea ? unref(t)("Idea", "Idea") : label(entry.state),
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
                                        _push(`</button>`);
                                    });
                                    _push(`<!--]-->`);
                                    if (!entries.value.length) {
                                        _push(
                                            `<div class="flex flex-col items-center gap-3 px-5 py-16 text-center"${_scopeId}>`,
                                        );
                                        _push(
                                            ssrRenderComponent(
                                                unref(CalendarDays),
                                                {class: "size-8 text-primary"},
                                                null,
                                                _parent,
                                                _scopeId,
                                            ),
                                        );
                                        _push(
                                            `<h2 class="font-semibold"${_scopeId}>${ssrInterpolate(unref(t)("No posts yet", "Aún no hay publicaciones"))}</h2><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Save a draft before connecting your profile.", "Puedes guardar un borrador antes de conectar tu perfil."))}</p></div>`,
                                        );
                                    } else _push(`<!---->`);
                                    _push(`</div>`);
                                } else {
                                    _push(
                                        `<section${_scopeId}><div class="mb-3 flex items-center justify-between"${_scopeId}>`,
                                    );
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                size: "icon",
                                                variant: "outline",
                                                "aria-label": unref(t)("Previous", "Anterior"),
                                                onClick: ($event) => move(-1),
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            ssrRenderComponent(unref(ChevronLeft), null, null, _parent, _scopeId),
                                                        );
                                                    else return [createVNode(unref(ChevronLeft))];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    _push(
                                        `<span class="font-medium"${_scopeId}>${ssrInterpolate(view.value === "month" ? cursor.value.slice(0, 7) : dates.value[0] + " – " + dates.value[6])}</span>`,
                                    );
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                size: "icon",
                                                variant: "outline",
                                                "aria-label": unref(t)("Next", "Siguiente"),
                                                onClick: ($event) => move(1),
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(ChevronRight),
                                                                null,
                                                                null,
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    else return [createVNode(unref(ChevronRight))];
                                                }),
                                                _: 1,
                                            },
                                            _parent,
                                            _scopeId,
                                        ),
                                    );
                                    _push(
                                        `</div><div class="grid gap-px overflow-hidden rounded-lg border bg-border @2xl/main:grid-cols-7"${_scopeId}><!--[-->`,
                                    );
                                    ssrRenderList(dates.value, (day) => {
                                        _push(
                                            `<div class="min-w-0 bg-background p-2 @2xl/main:min-h-24"${_scopeId}><button class="${ssrRenderClass([day === today() ? "text-primary font-bold" : "text-muted-foreground", "text-sm hover:underline"])}"${ssrRenderAttr("aria-label", day)}${_scopeId}>${ssrInterpolate(
                                                new Date(day).toLocaleDateString(unref(t)("en", "es"), {
                                                    weekday: "short",
                                                    day: "numeric",
                                                    month: "short",
                                                    timeZone: "UTC",
                                                }),
                                            )}</button><!--[-->`,
                                        );
                                        ssrRenderList(calendar.value.get(day), (entry) => {
                                            _push(
                                                `<button class="mt-1 block w-full truncate rounded bg-primary/10 p-1 text-left text-xs"${_scopeId}>${ssrInterpolate(unref(wallTime)(entry.due_at, zone.value).slice(11))} · ${ssrInterpolate(label(entry.state))} · ${ssrInterpolate(entry.body)}</button>`,
                                            );
                                        });
                                        _push(`<!--]--></div>`);
                                    });
                                    _push(`<!--]--></div></section>`);
                                }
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
                                                            {class: "max-h-[90dvh] overflow-y-auto"},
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
                                                                                                                        `${ssrInterpolate(selected.value ? label(selected.value.state) : unref(t)("New post", "Nueva publicación"))}`,
                                                                                                                    );
                                                                                                                else
                                                                                                                    return [
                                                                                                                        createTextVNode(
                                                                                                                            toDisplayString(
                                                                                                                                selected.value
                                                                                                                                    ? label(selected.value.state)
                                                                                                                                    : unref(t)(
                                                                                                                                        "New post",
                                                                                                                                        "Nueva publicación",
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
                                                                                                                        `${ssrInterpolate(__props.driver === "simulated" ? unref(t)("Simulation only", "Solo simulación") : unref(t)("Public post on ", "Publicación pública en ") + networkName.value)} · ${ssrInterpolate(zone.value)}`,
                                                                                                                    );
                                                                                                                else
                                                                                                                    return [
                                                                                                                        createTextVNode(
                                                                                                                            toDisplayString(
                                                                                                                                __props.driver === "simulated"
                                                                                                                                    ? unref(t)(
                                                                                                                                        "Simulation only",
                                                                                                                                        "Solo simulación",
                                                                                                                                    )
                                                                                                                                    : unref(t)(
                                                                                                                                    "Public post on ",
                                                                                                                                    "Publicación pública en ",
                                                                                                                                ) + networkName.value,
                                                                                                                            ) +
                                                                                                                            " · " +
                                                                                                                            toDisplayString(zone.value),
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
                                                                                                                    ? label(selected.value.state)
                                                                                                                    : unref(t)(
                                                                                                                        "New post",
                                                                                                                        "Nueva publicación",
                                                                                                                    ),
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
                                                                                                                    __props.driver === "simulated"
                                                                                                                        ? unref(t)(
                                                                                                                            "Simulation only",
                                                                                                                            "Solo simulación",
                                                                                                                        )
                                                                                                                        : unref(t)(
                                                                                                                        "Public post on ",
                                                                                                                        "Publicación pública en ",
                                                                                                                    ) + networkName.value,
                                                                                                                ) +
                                                                                                                " · " +
                                                                                                                toDisplayString(zone.value),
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
                                                                            `<textarea rows="7"${ssrRenderAttr("maxlength", limit.value)}${ssrIncludeBooleanAttr(!editable.value) ? " readonly" : ""}${ssrRenderAttr("aria-label", unref(t)("Post text", "Texto"))} class="w-full rounded-lg border p-3"${ssrRenderAttr("placeholder", unref(t)("What would you like to share?", "¿Qué quieres compartir?"))}${_scopeId}>${ssrInterpolate(body.value)}</textarea><div class="text-right text-xs text-muted-foreground"${_scopeId}>${ssrInterpolate(body.value.length)} / ${ssrInterpolate(limit.value)}</div>`,
                                                                        );
                                                                        if (selected.value?.error)
                                                                            _push(
                                                                                `<p role="status"${_scopeId}>${ssrInterpolate(selected.value.error)}</p>`,
                                                                            );
                                                                        else _push(`<!---->`);
                                                                        if (error.value)
                                                                            _push(
                                                                                `<p role="alert"${_scopeId}>${ssrInterpolate(error.value)}</p>`,
                                                                            );
                                                                        else _push(`<!---->`);
                                                                        if (editable.value) {
                                                                            _push(
                                                                                `<!--[--><label class="grid min-w-0 gap-2 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Schedule for", "Programar para"))}<input${ssrRenderAttr("value", local.value)} type="datetime-local" class="min-w-0 rounded-md border p-2"${_scopeId}></label>`,
                                                                            );
                                                                            if (!__props.connected)
                                                                                _push(
                                                                                    `<p class="text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Connect a profile to publish.", "Conecta un perfil para publicar."))}</p>`,
                                                                                );
                                                                            else _push(`<!---->`);
                                                                            _push(`<div class="flex flex-wrap gap-2"${_scopeId}>`);
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        variant: "outline",
                                                                                        disabled: busy.value || !body.value.trim(),
                                                                                        onClick: ($event) => submit("save"),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Save draft", "Guardar borrador"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Save draft", "Guardar borrador"),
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
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        variant: "outline",
                                                                                        disabled:
                                                                                            busy.value ||
                                                                                            !__props.connected ||
                                                                                            !body.value.trim(),
                                                                                        onClick: ($event) => submit("publish"),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Publish now", "Publicar ahora"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Publish now", "Publicar ahora"),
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
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        disabled:
                                                                                            busy.value ||
                                                                                            !__props.connected ||
                                                                                            !local.value ||
                                                                                            !body.value.trim(),
                                                                                        onClick: ($event) => submit("schedule"),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Schedule", "Programar"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Schedule", "Programar"),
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
                                                                            _push(`</div><!--]-->`);
                                                                        } else _push(`<!---->`);
                                                                        if (
                                                                            selected.value &&
                                                                            ["scheduled", "queued"].includes(selected.value.state)
                                                                        )
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        variant: "ghost",
                                                                                        disabled: busy.value,
                                                                                        onClick: ($event) => submit("cancel"),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(unref(t)("Cancel delivery", "Cancelar envío"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Cancel delivery", "Cancelar envío"),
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
                                                                        if (
                                                                            selected.value &&
                                                                            ["draft", "cancelled"].includes(selected.value.state)
                                                                        )
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        variant: "ghost",
                                                                                        disabled: busy.value,
                                                                                        onClick: ($event) => submit("delete"),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push)
                                                                                                _push(
                                                                                                    `${ssrInterpolate(selected.value?.idea ? unref(t)("Delete idea", "Eliminar idea") : unref(t)("Delete draft", "Eliminar borrador"))}`,
                                                                                                );
                                                                                            else
                                                                                                return [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            selected.value?.idea
                                                                                                                ? unref(t)("Delete idea", "Eliminar idea")
                                                                                                                : unref(t)(
                                                                                                                    "Delete draft",
                                                                                                                    "Eliminar borrador",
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
                                                                        else _push(`<!---->`);
                                                                    } else
                                                                        return [
                                                                            createVNode(unref(DialogHeader_default), null, {
                                                                                default: withCtx(() => [
                                                                                    createVNode(unref(DialogTitle_default), null, {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    selected.value
                                                                                                        ? label(selected.value.state)
                                                                                                        : unref(t)("New post", "Nueva publicación"),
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
                                                                                                    __props.driver === "simulated"
                                                                                                        ? unref(t)("Simulation only", "Solo simulación")
                                                                                                        : unref(t)(
                                                                                                        "Public post on ",
                                                                                                        "Publicación pública en ",
                                                                                                    ) + networkName.value,
                                                                                                ) +
                                                                                                " · " +
                                                                                                toDisplayString(zone.value),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    }),
                                                                                ]),
                                                                                _: 1,
                                                                            }),
                                                                            withDirectives(
                                                                                createVNode(
                                                                                    "textarea",
                                                                                    {
                                                                                        "onUpdate:modelValue": ($event) =>
                                                                                            (body.value = $event),
                                                                                        rows: "7",
                                                                                        maxlength: limit.value,
                                                                                        readonly: !editable.value,
                                                                                        "aria-label": unref(t)("Post text", "Texto"),
                                                                                        class: "w-full rounded-lg border p-3",
                                                                                        placeholder: unref(t)(
                                                                                            "What would you like to share?",
                                                                                            "¿Qué quieres compartir?",
                                                                                        ),
                                                                                    },
                                                                                    null,
                                                                                    8,
                                                                                    [
                                                                                        "onUpdate:modelValue",
                                                                                        "maxlength",
                                                                                        "readonly",
                                                                                        "aria-label",
                                                                                        "placeholder",
                                                                                    ],
                                                                                ),
                                                                                [[vModelText, body.value]],
                                                                            ),
                                                                            createVNode(
                                                                                "div",
                                                                                {class: "text-right text-xs text-muted-foreground"},
                                                                                toDisplayString(body.value.length) +
                                                                                " / " +
                                                                                toDisplayString(limit.value),
                                                                                1,
                                                                            ),
                                                                            selected.value?.error
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "p",
                                                                                        {
                                                                                            key: 0,
                                                                                            role: "status",
                                                                                        },
                                                                                        toDisplayString(selected.value.error),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            error.value
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "p",
                                                                                        {
                                                                                            key: 1,
                                                                                            role: "alert",
                                                                                        },
                                                                                        toDisplayString(error.value),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            editable.value
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        Fragment,
                                                                                        {key: 2},
                                                                                        [
                                                                                            createVNode(
                                                                                                "label",
                                                                                                {class: "grid min-w-0 gap-2 text-sm"},
                                                                                                [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Schedule for", "Programar para"),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                    withDirectives(
                                                                                                        createVNode(
                                                                                                            "input",
                                                                                                            {
                                                                                                                "onUpdate:modelValue": ($event) =>
                                                                                                                    (local.value = $event),
                                                                                                                type: "datetime-local",
                                                                                                                class: "min-w-0 rounded-md border p-2",
                                                                                                            },
                                                                                                            null,
                                                                                                            8,
                                                                                                            ["onUpdate:modelValue"],
                                                                                                        ),
                                                                                                        [[vModelText, local.value]],
                                                                                                    ),
                                                                                                ],
                                                                                            ),
                                                                                            !__props.connected
                                                                                                ? (openBlock(),
                                                                                                    createBlock(
                                                                                                        "p",
                                                                                                        {
                                                                                                            key: 0,
                                                                                                            class: "text-sm",
                                                                                                        },
                                                                                                        toDisplayString(
                                                                                                            unref(t)(
                                                                                                                "Connect a profile to publish.",
                                                                                                                "Conecta un perfil para publicar.",
                                                                                                            ),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ))
                                                                                                : createCommentVNode("", true),
                                                                                            createVNode(
                                                                                                "div",
                                                                                                {class: "flex flex-wrap gap-2"},
                                                                                                [
                                                                                                    createVNode(
                                                                                                        unref(Button_default),
                                                                                                        {
                                                                                                            variant: "outline",
                                                                                                            disabled: busy.value || !body.value.trim(),
                                                                                                            onClick: ($event) => submit("save"),
                                                                                                        },
                                                                                                        {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)(
                                                                                                                            "Save draft",
                                                                                                                            "Guardar borrador",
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
                                                                                                    createVNode(
                                                                                                        unref(Button_default),
                                                                                                        {
                                                                                                            variant: "outline",
                                                                                                            disabled:
                                                                                                                busy.value ||
                                                                                                                !__props.connected ||
                                                                                                                !body.value.trim(),
                                                                                                            onClick: ($event) => submit("publish"),
                                                                                                        },
                                                                                                        {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)(
                                                                                                                            "Publish now",
                                                                                                                            "Publicar ahora",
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
                                                                                                    createVNode(
                                                                                                        unref(Button_default),
                                                                                                        {
                                                                                                            disabled:
                                                                                                                busy.value ||
                                                                                                                !__props.connected ||
                                                                                                                !local.value ||
                                                                                                                !body.value.trim(),
                                                                                                            onClick: ($event) => submit("schedule"),
                                                                                                        },
                                                                                                        {
                                                                                                            default: withCtx(() => [
                                                                                                                createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)("Schedule", "Programar"),
                                                                                                                    ),
                                                                                                                    1,
                                                                                                                ),
                                                                                                            ]),
                                                                                                            _: 1,
                                                                                                        },
                                                                                                        8,
                                                                                                        ["disabled", "onClick"],
                                                                                                    ),
                                                                                                ],
                                                                                            ),
                                                                                        ],
                                                                                        64,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            selected.value &&
                                                                            ["scheduled", "queued"].includes(selected.value.state)
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        unref(Button_default),
                                                                                        {
                                                                                            key: 3,
                                                                                            variant: "ghost",
                                                                                            disabled: busy.value,
                                                                                            onClick: ($event) => submit("cancel"),
                                                                                        },
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        unref(t)("Cancel delivery", "Cancelar envío"),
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
                                                                            selected.value &&
                                                                            ["draft", "cancelled"].includes(selected.value.state)
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        unref(Button_default),
                                                                                        {
                                                                                            key: 4,
                                                                                            variant: "ghost",
                                                                                            disabled: busy.value,
                                                                                            onClick: ($event) => submit("delete"),
                                                                                        },
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        selected.value?.idea
                                                                                                            ? unref(t)("Delete idea", "Eliminar idea")
                                                                                                            : unref(t)(
                                                                                                                "Delete draft",
                                                                                                                "Eliminar borrador",
                                                                                                            ),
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
                                                            unref(DialogContent_default),
                                                            {class: "max-h-[90dvh] overflow-y-auto"},
                                                            {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(DialogHeader_default), null, {
                                                                        default: withCtx(() => [
                                                                            createVNode(unref(DialogTitle_default), null, {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            selected.value
                                                                                                ? label(selected.value.state)
                                                                                                : unref(t)("New post", "Nueva publicación"),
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
                                                                                            __props.driver === "simulated"
                                                                                                ? unref(t)("Simulation only", "Solo simulación")
                                                                                                : unref(t)(
                                                                                                "Public post on ",
                                                                                                "Publicación pública en ",
                                                                                            ) + networkName.value,
                                                                                        ) +
                                                                                        " · " +
                                                                                        toDisplayString(zone.value),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                _: 1,
                                                                            }),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                    withDirectives(
                                                                        createVNode(
                                                                            "textarea",
                                                                            {
                                                                                "onUpdate:modelValue": ($event) => (body.value = $event),
                                                                                rows: "7",
                                                                                maxlength: limit.value,
                                                                                readonly: !editable.value,
                                                                                "aria-label": unref(t)("Post text", "Texto"),
                                                                                class: "w-full rounded-lg border p-3",
                                                                                placeholder: unref(t)(
                                                                                    "What would you like to share?",
                                                                                    "¿Qué quieres compartir?",
                                                                                ),
                                                                            },
                                                                            null,
                                                                            8,
                                                                            [
                                                                                "onUpdate:modelValue",
                                                                                "maxlength",
                                                                                "readonly",
                                                                                "aria-label",
                                                                                "placeholder",
                                                                            ],
                                                                        ),
                                                                        [[vModelText, body.value]],
                                                                    ),
                                                                    createVNode(
                                                                        "div",
                                                                        {class: "text-right text-xs text-muted-foreground"},
                                                                        toDisplayString(body.value.length) +
                                                                        " / " +
                                                                        toDisplayString(limit.value),
                                                                        1,
                                                                    ),
                                                                    selected.value?.error
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                "p",
                                                                                {
                                                                                    key: 0,
                                                                                    role: "status",
                                                                                },
                                                                                toDisplayString(selected.value.error),
                                                                                1,
                                                                            ))
                                                                        : createCommentVNode("", true),
                                                                    error.value
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                "p",
                                                                                {
                                                                                    key: 1,
                                                                                    role: "alert",
                                                                                },
                                                                                toDisplayString(error.value),
                                                                                1,
                                                                            ))
                                                                        : createCommentVNode("", true),
                                                                    editable.value
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                Fragment,
                                                                                {key: 2},
                                                                                [
                                                                                    createVNode(
                                                                                        "label",
                                                                                        {class: "grid min-w-0 gap-2 text-sm"},
                                                                                        [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    unref(t)("Schedule for", "Programar para"),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                            withDirectives(
                                                                                                createVNode(
                                                                                                    "input",
                                                                                                    {
                                                                                                        "onUpdate:modelValue": ($event) =>
                                                                                                            (local.value = $event),
                                                                                                        type: "datetime-local",
                                                                                                        class: "min-w-0 rounded-md border p-2",
                                                                                                    },
                                                                                                    null,
                                                                                                    8,
                                                                                                    ["onUpdate:modelValue"],
                                                                                                ),
                                                                                                [[vModelText, local.value]],
                                                                                            ),
                                                                                        ],
                                                                                    ),
                                                                                    !__props.connected
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "p",
                                                                                                {
                                                                                                    key: 0,
                                                                                                    class: "text-sm",
                                                                                                },
                                                                                                toDisplayString(
                                                                                                    unref(t)(
                                                                                                        "Connect a profile to publish.",
                                                                                                        "Conecta un perfil para publicar.",
                                                                                                    ),
                                                                                                ),
                                                                                                1,
                                                                                            ))
                                                                                        : createCommentVNode("", true),
                                                                                    createVNode("div", {class: "flex flex-wrap gap-2"}, [
                                                                                        createVNode(
                                                                                            unref(Button_default),
                                                                                            {
                                                                                                variant: "outline",
                                                                                                disabled: busy.value || !body.value.trim(),
                                                                                                onClick: ($event) => submit("save"),
                                                                                            },
                                                                                            {
                                                                                                default: withCtx(() => [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Save draft", "Guardar borrador"),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ]),
                                                                                                _: 1,
                                                                                            },
                                                                                            8,
                                                                                            ["disabled", "onClick"],
                                                                                        ),
                                                                                        createVNode(
                                                                                            unref(Button_default),
                                                                                            {
                                                                                                variant: "outline",
                                                                                                disabled:
                                                                                                    busy.value ||
                                                                                                    !__props.connected ||
                                                                                                    !body.value.trim(),
                                                                                                onClick: ($event) => submit("publish"),
                                                                                            },
                                                                                            {
                                                                                                default: withCtx(() => [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Publish now", "Publicar ahora"),
                                                                                                        ),
                                                                                                        1,
                                                                                                    ),
                                                                                                ]),
                                                                                                _: 1,
                                                                                            },
                                                                                            8,
                                                                                            ["disabled", "onClick"],
                                                                                        ),
                                                                                        createVNode(
                                                                                            unref(Button_default),
                                                                                            {
                                                                                                disabled:
                                                                                                    busy.value ||
                                                                                                    !__props.connected ||
                                                                                                    !local.value ||
                                                                                                    !body.value.trim(),
                                                                                                onClick: ($event) => submit("schedule"),
                                                                                            },
                                                                                            {
                                                                                                default: withCtx(() => [
                                                                                                    createTextVNode(
                                                                                                        toDisplayString(
                                                                                                            unref(t)("Schedule", "Programar"),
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
                                                                                ],
                                                                                64,
                                                                            ))
                                                                        : createCommentVNode("", true),
                                                                    selected.value &&
                                                                    ["scheduled", "queued"].includes(selected.value.state)
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Button_default),
                                                                                {
                                                                                    key: 3,
                                                                                    variant: "ghost",
                                                                                    disabled: busy.value,
                                                                                    onClick: ($event) => submit("cancel"),
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)("Cancel delivery", "Cancelar envío"),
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
                                                                    selected.value &&
                                                                    ["draft", "cancelled"].includes(selected.value.state)
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Button_default),
                                                                                {
                                                                                    key: 4,
                                                                                    variant: "ghost",
                                                                                    disabled: busy.value,
                                                                                    onClick: ($event) => submit("delete"),
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                selected.value?.idea
                                                                                                    ? unref(t)("Delete idea", "Eliminar idea")
                                                                                                    : unref(t)("Delete draft", "Eliminar borrador"),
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
                            } else
                                return [
                                    createVNode(
                                        "section",
                                        {class: "flex flex-wrap items-center justify-between gap-4"},
                                        [
                                            createVNode("div", null, [
                                                createVNode(
                                                    "h1",
                                                    {class: "text-2xl font-semibold tracking-tight"},
                                                    toDisplayString(
                                                        unref(t)("My posts on ", "Mis publicaciones en ") + networkName.value,
                                                    ),
                                                    1,
                                                ),
                                                createVNode(
                                                    "p",
                                                    {class: "mt-1 text-sm text-muted-foreground"},
                                                    toDisplayString(__props.activeWorkspace.name) +
                                                    " · " +
                                                    toDisplayString(
                                                        __props.driver === "simulated"
                                                            ? unref(t)(
                                                                "Simulation · nothing is sent",
                                                                "Simulación · sin envíos reales",
                                                            )
                                                            : __props.driver === "disabled"
                                                                ? unref(t)("Drafts only", "Solo borradores")
                                                                : unref(t)("Public visibility", "Visibilidad pública"),
                                                    ),
                                                    1,
                                                ),
                                            ]),
                                            __props.driver !== "disabled"
                                                ? (openBlock(),
                                                    createBlock(
                                                        unref(Button_default),
                                                        {
                                                            key: 0,
                                                            variant: "outline",
                                                            disabled: busy.value,
                                                            onClick: ($event) =>
                                                                submit(__props.connected ? "disconnect" : "connect"),
                                                        },
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        __props.connected
                                                                            ? unref(t)("Disconnect", "Desconectar")
                                                                            : __props.driver === "simulated"
                                                                                ? unref(t)("Connect simulator", "Conectar simulador")
                                                                                : unref(t)("Connect ", "Conectar ") + networkName.value,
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
                                        ],
                                    ),
                                    error.value && !open.value
                                        ? (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 0,
                                                    role: "alert",
                                                },
                                                toDisplayString(error.value),
                                                1,
                                            ))
                                        : createCommentVNode("", true),
                                    createVNode(
                                        "div",
                                        {class: "flex flex-wrap items-center justify-between gap-2"},
                                        [
                                            createVNode(
                                                "div",
                                                {class: "flex flex-wrap rounded-lg bg-muted p-1 text-foreground"},
                                                [
                                                    (openBlock(),
                                                        createBlock(
                                                            Fragment,
                                                            null,
                                                            renderList(["list", "week", "month"], (mode) => {
                                                                return createVNode(
                                                                    unref(Button_default),
                                                                    {
                                                                        key: mode,
                                                                        variant: view.value === mode ? "outline" : "ghost",
                                                                        size: "sm",
                                                                        "aria-pressed": view.value === mode,
                                                                        onClick: ($event) => (view.value = mode),
                                                                    },
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(toDisplayString(label(mode)), 1),
                                                                        ]),
                                                                        _: 2,
                                                                    },
                                                                    1032,
                                                                    ["variant", "aria-pressed", "onClick"],
                                                                );
                                                            }),
                                                            64,
                                                        )),
                                                ],
                                            ),
                                            withDirectives(
                                                createVNode(
                                                    "select",
                                                    {
                                                        "onUpdate:modelValue": ($event) => (zone.value = $event),
                                                        class: "max-w-full rounded-md border bg-background p-2 text-sm",
                                                        "aria-label": unref(t)("Time zone", "Zona horaria"),
                                                    },
                                                    [
                                                        (openBlock(),
                                                            createBlock(
                                                                Fragment,
                                                                null,
                                                                renderList(zones, (item) => {
                                                                    return createVNode(
                                                                        "option",
                                                                        {key: item},
                                                                        toDisplayString(item),
                                                                        1,
                                                                    );
                                                                }),
                                                                64,
                                                            )),
                                                    ],
                                                    8,
                                                    ["onUpdate:modelValue", "aria-label"],
                                                ),
                                                [[vModelSelect, zone.value]],
                                            ),
                                        ],
                                    ),
                                    view.value === "list"
                                        ? (openBlock(),
                                            createBlock(
                                                "div",
                                                {
                                                    key: 1,
                                                    class: "divide-y rounded-xl border",
                                                },
                                                [
                                                    (openBlock(true),
                                                        createBlock(
                                                            Fragment,
                                                            null,
                                                            renderList(entries.value, (entry) => {
                                                                return (
                                                                    openBlock(),
                                                                        createBlock(
                                                                            "button",
                                                                            {
                                                                                key: entry.id,
                                                                                class:
                                                                                    "flex w-full flex-wrap items-center justify-between gap-3 p-4 text-left hover:bg-muted/50",
                                                                                onClick: ($event) => editor(entry),
                                                                            },
                                                                            [
                                                                                createVNode("span", {class: "min-w-0 flex-1"}, [
                                                                                    createVNode(
                                                                                        "span",
                                                                                        {class: "block truncate font-medium"},
                                                                                        toDisplayString(entry.body),
                                                                                        1,
                                                                                    ),
                                                                                    createVNode(
                                                                                        "span",
                                                                                        {class: "text-xs text-muted-foreground"},
                                                                                        toDisplayString(
                                                                                            entry.due_at
                                                                                                ? unref(wallTime)(entry.due_at, zone.value).replace(
                                                                                                    "T",
                                                                                                    " ",
                                                                                                )
                                                                                                : "—",
                                                                                        ) +
                                                                                        " " +
                                                                                        toDisplayString(
                                                                                            entry.driver === "simulated"
                                                                                                ? unref(t)("· Simulation", "· Simulación")
                                                                                                : "",
                                                                                        ) +
                                                                                        " " +
                                                                                        toDisplayString(entry.external_id),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                createVNode(
                                                                                    unref(Badge_default),
                                                                                    {
                                                                                        variant:
                                                                                            entry.state === "failed" ? "destructive" : "secondary",
                                                                                    },
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    entry.idea
                                                                                                        ? unref(t)("Idea", "Idea")
                                                                                                        : label(entry.state),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 2,
                                                                                    },
                                                                                    1032,
                                                                                    ["variant"],
                                                                                ),
                                                                            ],
                                                                            8,
                                                                            ["onClick"],
                                                                        )
                                                                );
                                                            }),
                                                            128,
                                                        )),
                                                    !entries.value.length
                                                        ? (openBlock(),
                                                            createBlock(
                                                                "div",
                                                                {
                                                                    key: 0,
                                                                    class: "flex flex-col items-center gap-3 px-5 py-16 text-center",
                                                                },
                                                                [
                                                                    createVNode(unref(CalendarDays), {
                                                                        class: "size-8 text-primary",
                                                                    }),
                                                                    createVNode(
                                                                        "h2",
                                                                        {class: "font-semibold"},
                                                                        toDisplayString(
                                                                            unref(t)("No posts yet", "Aún no hay publicaciones"),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                    createVNode(
                                                                        "p",
                                                                        {class: "text-sm text-muted-foreground"},
                                                                        toDisplayString(
                                                                            unref(t)(
                                                                                "Save a draft before connecting your profile.",
                                                                                "Puedes guardar un borrador antes de conectar tu perfil.",
                                                                            ),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                ],
                                                            ))
                                                        : createCommentVNode("", true),
                                                ],
                                            ))
                                        : (openBlock(),
                                            createBlock("section", {key: 2}, [
                                                createVNode("div", {class: "mb-3 flex items-center justify-between"}, [
                                                    createVNode(
                                                        unref(Button_default),
                                                        {
                                                            size: "icon",
                                                            variant: "outline",
                                                            "aria-label": unref(t)("Previous", "Anterior"),
                                                            onClick: ($event) => move(-1),
                                                        },
                                                        {
                                                            default: withCtx(() => [createVNode(unref(ChevronLeft))]),
                                                            _: 1,
                                                        },
                                                        8,
                                                        ["aria-label", "onClick"],
                                                    ),
                                                    createVNode(
                                                        "span",
                                                        {class: "font-medium"},
                                                        toDisplayString(
                                                            view.value === "month"
                                                                ? cursor.value.slice(0, 7)
                                                                : dates.value[0] + " – " + dates.value[6],
                                                        ),
                                                        1,
                                                    ),
                                                    createVNode(
                                                        unref(Button_default),
                                                        {
                                                            size: "icon",
                                                            variant: "outline",
                                                            "aria-label": unref(t)("Next", "Siguiente"),
                                                            onClick: ($event) => move(1),
                                                        },
                                                        {
                                                            default: withCtx(() => [createVNode(unref(ChevronRight))]),
                                                            _: 1,
                                                        },
                                                        8,
                                                        ["aria-label", "onClick"],
                                                    ),
                                                ]),
                                                createVNode(
                                                    "div",
                                                    {
                                                        class:
                                                            "grid gap-px overflow-hidden rounded-lg border bg-border @2xl/main:grid-cols-7",
                                                    },
                                                    [
                                                        (openBlock(true),
                                                            createBlock(
                                                                Fragment,
                                                                null,
                                                                renderList(dates.value, (day) => {
                                                                    return (
                                                                        openBlock(),
                                                                            createBlock(
                                                                                "div",
                                                                                {
                                                                                    key: day,
                                                                                    class: "min-w-0 bg-background p-2 @2xl/main:min-h-24",
                                                                                },
                                                                                [
                                                                                    createVNode(
                                                                                        "button",
                                                                                        {
                                                                                            class: [
                                                                                                "text-sm hover:underline",
                                                                                                day === today()
                                                                                                    ? "text-primary font-bold"
                                                                                                    : "text-muted-foreground",
                                                                                            ],
                                                                                            "aria-label": day,
                                                                                            onClick: ($event) => editor(void 0, day),
                                                                                        },
                                                                                        toDisplayString(
                                                                                            new Date(day).toLocaleDateString(unref(t)("en", "es"), {
                                                                                                weekday: "short",
                                                                                                day: "numeric",
                                                                                                month: "short",
                                                                                                timeZone: "UTC",
                                                                                            }),
                                                                                        ),
                                                                                        11,
                                                                                        ["aria-label", "onClick"],
                                                                                    ),
                                                                                    (openBlock(true),
                                                                                        createBlock(
                                                                                            Fragment,
                                                                                            null,
                                                                                            renderList(calendar.value.get(day), (entry) => {
                                                                                                return (
                                                                                                    openBlock(),
                                                                                                        createBlock(
                                                                                                            "button",
                                                                                                            {
                                                                                                                key: entry.id,
                                                                                                                class:
                                                                                                                    "mt-1 block w-full truncate rounded bg-primary/10 p-1 text-left text-xs",
                                                                                                                onClick: ($event) => editor(entry),
                                                                                                            },
                                                                                                            toDisplayString(
                                                                                                                unref(wallTime)(entry.due_at, zone.value).slice(11),
                                                                                                            ) +
                                                                                                            " · " +
                                                                                                            toDisplayString(label(entry.state)) +
                                                                                                            " · " +
                                                                                                            toDisplayString(entry.body),
                                                                                                            9,
                                                                                                            ["onClick"],
                                                                                                        )
                                                                                                );
                                                                                            }),
                                                                                            128,
                                                                                        )),
                                                                                ],
                                                                            )
                                                                    );
                                                                }),
                                                                128,
                                                            )),
                                                    ],
                                                ),
                                            ])),
                                    createVNode(
                                        unref(Dialog_default),
                                        {
                                            open: open.value,
                                            "onUpdate:open": ($event) => (open.value = $event),
                                        },
                                        {
                                            default: withCtx(() => [
                                                createVNode(
                                                    unref(DialogContent_default),
                                                    {class: "max-h-[90dvh] overflow-y-auto"},
                                                    {
                                                        default: withCtx(() => [
                                                            createVNode(unref(DialogHeader_default), null, {
                                                                default: withCtx(() => [
                                                                    createVNode(unref(DialogTitle_default), null, {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    selected.value
                                                                                        ? label(selected.value.state)
                                                                                        : unref(t)("New post", "Nueva publicación"),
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
                                                                                    __props.driver === "simulated"
                                                                                        ? unref(t)("Simulation only", "Solo simulación")
                                                                                        : unref(t)(
                                                                                        "Public post on ",
                                                                                        "Publicación pública en ",
                                                                                    ) + networkName.value,
                                                                                ) +
                                                                                " · " +
                                                                                toDisplayString(zone.value),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    }),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                            withDirectives(
                                                                createVNode(
                                                                    "textarea",
                                                                    {
                                                                        "onUpdate:modelValue": ($event) => (body.value = $event),
                                                                        rows: "7",
                                                                        maxlength: limit.value,
                                                                        readonly: !editable.value,
                                                                        "aria-label": unref(t)("Post text", "Texto"),
                                                                        class: "w-full rounded-lg border p-3",
                                                                        placeholder: unref(t)(
                                                                            "What would you like to share?",
                                                                            "¿Qué quieres compartir?",
                                                                        ),
                                                                    },
                                                                    null,
                                                                    8,
                                                                    [
                                                                        "onUpdate:modelValue",
                                                                        "maxlength",
                                                                        "readonly",
                                                                        "aria-label",
                                                                        "placeholder",
                                                                    ],
                                                                ),
                                                                [[vModelText, body.value]],
                                                            ),
                                                            createVNode(
                                                                "div",
                                                                {class: "text-right text-xs text-muted-foreground"},
                                                                toDisplayString(body.value.length) +
                                                                " / " +
                                                                toDisplayString(limit.value),
                                                                1,
                                                            ),
                                                            selected.value?.error
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 0,
                                                                            role: "status",
                                                                        },
                                                                        toDisplayString(selected.value.error),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            error.value
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 1,
                                                                            role: "alert",
                                                                        },
                                                                        toDisplayString(error.value),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            editable.value
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        Fragment,
                                                                        {key: 2},
                                                                        [
                                                                            createVNode(
                                                                                "label",
                                                                                {class: "grid min-w-0 gap-2 text-sm"},
                                                                                [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("Schedule for", "Programar para"),
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                    withDirectives(
                                                                                        createVNode(
                                                                                            "input",
                                                                                            {
                                                                                                "onUpdate:modelValue": ($event) =>
                                                                                                    (local.value = $event),
                                                                                                type: "datetime-local",
                                                                                                class: "min-w-0 rounded-md border p-2",
                                                                                            },
                                                                                            null,
                                                                                            8,
                                                                                            ["onUpdate:modelValue"],
                                                                                        ),
                                                                                        [[vModelText, local.value]],
                                                                                    ),
                                                                                ],
                                                                            ),
                                                                            !__props.connected
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "p",
                                                                                        {
                                                                                            key: 0,
                                                                                            class: "text-sm",
                                                                                        },
                                                                                        toDisplayString(
                                                                                            unref(t)(
                                                                                                "Connect a profile to publish.",
                                                                                                "Conecta un perfil para publicar.",
                                                                                            ),
                                                                                        ),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            createVNode("div", {class: "flex flex-wrap gap-2"}, [
                                                                                createVNode(
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        variant: "outline",
                                                                                        disabled: busy.value || !body.value.trim(),
                                                                                        onClick: ($event) => submit("save"),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    unref(t)("Save draft", "Guardar borrador"),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                    8,
                                                                                    ["disabled", "onClick"],
                                                                                ),
                                                                                createVNode(
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        variant: "outline",
                                                                                        disabled:
                                                                                            busy.value ||
                                                                                            !__props.connected ||
                                                                                            !body.value.trim(),
                                                                                        onClick: ($event) => submit("publish"),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(
                                                                                                    unref(t)("Publish now", "Publicar ahora"),
                                                                                                ),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 1,
                                                                                    },
                                                                                    8,
                                                                                    ["disabled", "onClick"],
                                                                                ),
                                                                                createVNode(
                                                                                    unref(Button_default),
                                                                                    {
                                                                                        disabled:
                                                                                            busy.value ||
                                                                                            !__props.connected ||
                                                                                            !local.value ||
                                                                                            !body.value.trim(),
                                                                                        onClick: ($event) => submit("schedule"),
                                                                                    },
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            createTextVNode(
                                                                                                toDisplayString(unref(t)("Schedule", "Programar")),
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
                                                                        64,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            selected.value &&
                                                            ["scheduled", "queued"].includes(selected.value.state)
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        unref(Button_default),
                                                                        {
                                                                            key: 3,
                                                                            variant: "ghost",
                                                                            disabled: busy.value,
                                                                            onClick: ($event) => submit("cancel"),
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("Cancel delivery", "Cancelar envío"),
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
                                                            selected.value &&
                                                            ["draft", "cancelled"].includes(selected.value.state)
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        unref(Button_default),
                                                                        {
                                                                            key: 4,
                                                                            variant: "ghost",
                                                                            disabled: busy.value,
                                                                            onClick: ($event) => submit("delete"),
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        selected.value?.idea
                                                                                            ? unref(t)("Delete idea", "Eliminar idea")
                                                                                            : unref(t)("Delete draft", "Eliminar borrador"),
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
                                                        _: 1,
                                                    },
                                                ),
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
// resources/js/pages/Publishing.vue
var _sfc_setup = Publishing_vue_vue_type_script_setup_true_lang_default.setup;
Publishing_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Publishing.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Publishing_default = Publishing_vue_vue_type_script_setup_true_lang_default;
export {Publishing_default as default};

//# sourceMappingURL=Publishing-Cbz8Fy9e.js.map
