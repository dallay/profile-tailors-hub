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
    vModelCheckbox,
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
    ssrRenderDynamicModel,
    ssrRenderList,
} from "vue/server-renderer";
import {Link, useForm, usePage} from "@inertiajs/vue3";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {r as t} from "./locale-BA1VkC-f.js";
import {t as readNewsletterFlash} from "./newsletter-flash-DcEyYdzH.js";
import {t as WorkspaceShell_default} from "./WorkspaceShell-QCwadQ_a.js";
// resources/js/lib/newsletter-validation.ts
var newsletterCampaignBodyLimit = 1e5;
var rustWhitespace = /^[\p{White_Space}]+|[\p{White_Space}]+$/gu;

function isCampaignBodyWithinByteLimit(body) {
    const trimmed = body.replace(rustWhitespace, "");
    return new TextEncoder().encode(trimmed).byteLength <= newsletterCampaignBodyLimit;
}

// resources/js/pages/Newsletters.vue?vue&type=script&setup=true&lang.ts
var Newsletters_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Newsletters",
    __ssrInlineRender: true,
    props: {
        activeWorkspace: {},
        mailDriver: {},
        csrfToken: {},
        subscribers: {},
        campaigns: {},
    },
    setup(__props) {
        const props = __props;
        const path = "/w/" + props.activeWorkspace.id + "/newsletters";
        const options = {
            headers: {"X-CSRF-TOKEN": props.csrfToken},
            preserveScroll: true,
        };
        const page = usePage();
        const activeTab = new URLSearchParams(page.url.split("?")[1] ?? "").get("tab");
        const tab = ref(activeTab === "subscribers" ? "subscribers" : "campaigns");
        const campaignForm = useForm({
            subject: "",
            body: "",
            revision: void 0,
        });
        const subscriberForm = useForm({
            email: "",
            consent_source: "",
            confirmed: false,
        });
        const sendForm = useForm({revision: 0});
        const actionForm = useForm({});
        const editing = ref();
        const campaignBodyError = computed(() =>
            isCampaignBodyWithinByteLimit(campaignForm.body)
                ? void 0
                : t(
                    "Content must be 100,000 UTF-8 bytes or less.",
                    "El contenido no puede superar 100.000 bytes UTF-8.",
                ),
        );
        const busy = computed(
            () =>
                campaignForm.processing ||
                subscriberForm.processing ||
                sendForm.processing ||
                actionForm.processing,
        );
        const feedback = computed(() => {
            const flash = readNewsletterFlash(page.flash.newsletter);
            if (!flash) return void 0;
            return {
                campaign_queued: t("Campaign queued.", "Campaña puesta en cola."),
                campaign_saved: t("Draft saved.", "Borrador guardado."),
                subscriber_added: t("Subscriber added.", "Suscriptor añadido."),
                subscriber_unsubscribed: t("Subscriber unsubscribed.", "Suscriptor dado de baja."),
            }[flash.code];
        });

        function newsletterError(errors) {
            return errors.newsletter;
        }

        function clearAllNewsletterErrors() {
            campaignForm.clearErrors();
            subscriberForm.clearErrors();
            sendForm.clearErrors();
            actionForm.clearErrors();
        }

        const formError = computed(
            () =>
                newsletterError(campaignForm.errors) ||
                newsletterError(subscriberForm.errors) ||
                newsletterError(sendForm.errors) ||
                newsletterError(actionForm.errors),
        );

        function mutationUrl(url) {
            return `${url}?${new URLSearchParams({
                subscribers_page: String(props.subscribers.current_page),
                campaigns_page: String(props.campaigns.current_page),
                tab: tab.value,
            }).toString()}`;
        }

        function edit(campaign) {
            if (busy.value) return;
            editing.value = campaign;
            campaignForm.subject = campaign?.subject ?? "";
            campaignForm.body = campaign?.body ?? "";
            campaignForm.revision = campaign?.revision;
            campaignForm.clearErrors();
        }

        function saveCampaign() {
            if (!isCampaignBodyWithinByteLimit(campaignForm.body)) return;
            campaignForm.post(
                mutationUrl(path + "/campaigns" + (editing.value ? "/" + editing.value.id : "")),
                {
                    ...options,
                    onSuccess: () => {
                        clearAllNewsletterErrors();
                        editing.value = void 0;
                        campaignForm.reset();
                    },
                },
            );
        }

        function saveSubscriber() {
            subscriberForm.post(mutationUrl(path + "/subscribers"), {
                ...options,
                onSuccess: () => {
                    clearAllNewsletterErrors();
                    subscriberForm.reset();
                },
            });
        }

        function unsubscribe(id) {
            actionForm.post(mutationUrl(path + "/subscribers/" + id + "/unsubscribe"), {
                ...options,
                onSuccess: clearAllNewsletterErrors,
            });
        }

        function send(campaign) {
            if (
                busy.value ||
                !window.confirm(
                    t(
                        "Send this campaign to all currently subscribed contacts?",
                        "¿Enviar esta campaña a todos los contactos suscritos actualmente?",
                    ),
                )
            )
                return;
            sendForm.revision = campaign.revision;
            sendForm.post(mutationUrl(path + "/campaigns/" + campaign.id + "/send"), {
                ...options,
                onSuccess: () => {
                    clearAllNewsletterErrors();
                    editing.value = void 0;
                    campaignForm.reset();
                },
            });
        }

        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    WorkspaceShell_default,
                    mergeProps({title: unref(t)("Newsletters", "Boletines")}, _attrs),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    `<div${_scopeId}><h1 class="text-2xl font-semibold"${_scopeId}>${ssrInterpolate(unref(t)("Newsletters", "Boletines"))}</h1><p class="mt-1 text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Prepare campaigns and manage consent in this workspace.", "Prepara campañas y gestiona el consentimiento en este espacio."))}</p></div>`,
                                );
                                if (__props.mailDriver === "log")
                                    _push(
                                        `<p class="rounded-lg border p-4 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("The log mailer is active. Newsletter messages are blocked outside tests and are not delivered.", "El mailer de registro está activo. Los mensajes de Newsletters se bloquean fuera de las pruebas y no se entregan."))}</p>`,
                                    );
                                else _push(`<!---->`);
                                _push(
                                    `<p class="rounded-lg border p-4 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Campaigns are sent to contacts subscribed when sending begins.", "Las campañas se envían a los contactos suscritos cuando comienza el envío."))}</p><div class="flex gap-2"${_scopeId}>`,
                                );
                                _push(
                                    ssrRenderComponent(
                                        unref(Button_default),
                                        {
                                            variant: tab.value === "campaigns" ? "default" : "outline",
                                            disabled: busy.value,
                                            onClick: ($event) => (tab.value = "campaigns"),
                                        },
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) _push(`${ssrInterpolate(unref(t)("Campaigns", "Campañas"))}`);
                                                else
                                                    return [
                                                        createTextVNode(toDisplayString(unref(t)("Campaigns", "Campañas")), 1),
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
                                            variant: tab.value === "subscribers" ? "default" : "outline",
                                            disabled: busy.value,
                                            onClick: ($event) => (tab.value = "subscribers"),
                                        },
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push)
                                                    _push(`${ssrInterpolate(unref(t)("Subscribers", "Suscriptores"))}`);
                                                else
                                                    return [
                                                        createTextVNode(
                                                            toDisplayString(unref(t)("Subscribers", "Suscriptores")),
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
                                _push(`</div>`);
                                if (feedback.value)
                                    _push(
                                        `<output class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(feedback.value)}</output>`,
                                    );
                                else _push(`<!---->`);
                                if (formError.value)
                                    _push(
                                        `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(formError.value)}</p>`,
                                    );
                                else _push(`<!---->`);
                                if (tab.value === "campaigns") {
                                    _push(
                                        `<!--[--><form class="grid max-w-2xl gap-3 rounded-lg border p-4"${_scopeId}><h2 class="font-semibold"${_scopeId}>${ssrInterpolate(editing.value ? unref(t)("Edit draft", "Editar borrador") : unref(t)("New draft", "Nuevo borrador"))}</h2><label class="grid gap-1 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Subject", "Asunto"))}<input${ssrRenderAttr("value", unref(campaignForm).subject)} required maxlength="200"${ssrIncludeBooleanAttr(busy.value) ? " disabled" : ""} class="rounded-md border bg-background p-2"${_scopeId}></label>`,
                                    );
                                    if (unref(campaignForm).errors.subject)
                                        _push(
                                            `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(unref(campaignForm).errors.subject)}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(
                                        `<label class="grid gap-1 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Content", "Contenido"))}<textarea required rows="7"${ssrIncludeBooleanAttr(busy.value) ? " disabled" : ""} class="rounded-md border bg-background p-2"${_scopeId}>${ssrInterpolate(unref(campaignForm).body)}</textarea></label>`,
                                    );
                                    if (campaignBodyError.value || unref(campaignForm).errors.body)
                                        _push(
                                            `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(campaignBodyError.value || unref(campaignForm).errors.body)}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(`<div class="flex gap-2"${_scopeId}>`);
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                type: "submit",
                                                disabled: busy.value || editing.value?.state === "queued",
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(`${ssrInterpolate(unref(t)("Save draft", "Guardar borrador"))}`);
                                                    else
                                                        return [
                                                            createTextVNode(
                                                                toDisplayString(unref(t)("Save draft", "Guardar borrador")),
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
                                    if (editing.value && editing.value.state === "draft")
                                        _push(
                                            ssrRenderComponent(
                                                unref(Button_default),
                                                {
                                                    type: "button",
                                                    variant: "outline",
                                                    disabled:
                                                        busy.value ||
                                                        unref(campaignForm).subject !== editing.value.subject ||
                                                        unref(campaignForm).body !== editing.value.body,
                                                    onClick: ($event) => send(editing.value),
                                                },
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                            _push(
                                                                `${ssrInterpolate(unref(t)("Send campaign", "Enviar campaña"))}`,
                                                            );
                                                        else
                                                            return [
                                                                createTextVNode(
                                                                    toDisplayString(unref(t)("Send campaign", "Enviar campaña")),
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
                                    if (editing.value)
                                        _push(
                                            ssrRenderComponent(
                                                unref(Button_default),
                                                {
                                                    type: "button",
                                                    variant: "outline",
                                                    disabled: busy.value,
                                                    onClick: ($event) => edit(),
                                                },
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push) _push(`${ssrInterpolate(unref(t)("Cancel", "Cancelar"))}`);
                                                        else
                                                            return [
                                                                createTextVNode(toDisplayString(unref(t)("Cancel", "Cancelar")), 1),
                                                            ];
                                                    }),
                                                    _: 1,
                                                },
                                                _parent,
                                                _scopeId,
                                            ),
                                        );
                                    else _push(`<!---->`);
                                    _push(`</div>`);
                                    if (
                                        editing.value &&
                                        editing.value.state === "draft" &&
                                        (unref(campaignForm).subject !== editing.value.subject ||
                                            unref(campaignForm).body !== editing.value.body)
                                    )
                                        _push(
                                            `<p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Save your changes before sending.", "Guarda los cambios antes de enviar."))}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(`</form><section class="max-w-2xl divide-y rounded-lg border"${_scopeId}>`);
                                    if (!__props.campaigns.data.length)
                                        _push(
                                            `<p class="p-4 text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("No drafts yet.", "Todavía no hay borradores."))}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(`<!--[-->`);
                                    ssrRenderList(__props.campaigns.data, (campaign) => {
                                        _push(
                                            `<button class="block w-full p-4 text-left hover:bg-muted"${ssrIncludeBooleanAttr(busy.value) ? " disabled" : ""}${_scopeId}><span class="font-medium"${_scopeId}>${ssrInterpolate(campaign.subject)}</span><span class="block text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(campaign.state === "queued" ? unref(t)("Queued", "En cola") : unref(t)("Draft", "Borrador"))}`,
                                        );
                                        if (campaign.state === "queued")
                                            _push(
                                                `<!--[--> · ${ssrInterpolate(campaign.sent)} ${ssrInterpolate(unref(t)("accepted by mailer", "aceptados por el transporte"))} · ${ssrInterpolate(campaign.pending)} ${ssrInterpolate(unref(t)("pending", "pendientes"))} · ${ssrInterpolate(campaign.uncertain)} ${ssrInterpolate(unref(t)("uncertain", "inciertos"))} · ${ssrInterpolate(campaign.failed)} ${ssrInterpolate(unref(t)("failed", "fallidos"))} · ${ssrInterpolate(campaign.suppressed)} ${ssrInterpolate(unref(t)("suppressed", "excluidos"))}<!--]-->`,
                                            );
                                        else _push(`<!---->`);
                                        _push(
                                            ` · ${ssrInterpolate(/* @__PURE__ */ new Date(campaign.updated_at * 1e3).toLocaleString())}</span></button>`,
                                        );
                                    });
                                    _push(`<!--]--></section>`);
                                    if (__props.campaigns.previous_page_url || __props.campaigns.next_page_url) {
                                        _push(
                                            `<nav class="flex max-w-2xl justify-between"${ssrRenderAttr("aria-label", unref(t)("Campaign pages", "Páginas de campañas"))}${_scopeId}>`,
                                        );
                                        if (__props.campaigns.previous_page_url)
                                            _push(
                                                ssrRenderComponent(
                                                    unref(Link),
                                                    {
                                                        href: __props.campaigns.previous_page_url,
                                                        "preserve-state": "",
                                                        class: "text-primary underline",
                                                    },
                                                    {
                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                            if (_push)
                                                                _push(
                                                                    `${ssrInterpolate(unref(t)("Previous campaigns", "Campañas anteriores"))}`,
                                                                );
                                                            else
                                                                return [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)("Previous campaigns", "Campañas anteriores"),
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
                                        else _push(`<span${_scopeId}></span>`);
                                        if (__props.campaigns.next_page_url)
                                            _push(
                                                ssrRenderComponent(
                                                    unref(Link),
                                                    {
                                                        href: __props.campaigns.next_page_url,
                                                        "preserve-state": "",
                                                        class: "text-primary underline",
                                                    },
                                                    {
                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                            if (_push)
                                                                _push(
                                                                    `${ssrInterpolate(unref(t)("More campaigns", "Más campañas"))}`,
                                                                );
                                                            else
                                                                return [
                                                                    createTextVNode(
                                                                        toDisplayString(unref(t)("More campaigns", "Más campañas")),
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
                                        _push(`</nav>`);
                                    } else _push(`<!---->`);
                                    _push(`<!--]-->`);
                                } else {
                                    _push(
                                        `<!--[--><p class="text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Public subscription page", "Página pública de suscripción"))} <a class="text-primary underline"${ssrRenderAttr("href", "/newsletters/subscribe/" + __props.activeWorkspace.id)} target="_blank" rel="noopener noreferrer"${_scopeId}>${ssrInterpolate(unref(t)("Open", "Abrir"))}</a></p><form class="grid max-w-2xl gap-3 rounded-lg border p-4"${_scopeId}><h2 class="font-semibold"${_scopeId}>${ssrInterpolate(unref(t)("Add subscriber", "Añadir suscriptor"))}</h2><label class="grid gap-1 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Email", "Correo electrónico"))}<input${ssrRenderAttr("value", unref(subscriberForm).email)} type="email" required maxlength="254"${ssrIncludeBooleanAttr(busy.value) ? " disabled" : ""} class="rounded-md border bg-background p-2"${_scopeId}></label>`,
                                    );
                                    if (unref(subscriberForm).errors.email)
                                        _push(
                                            `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(unref(subscriberForm).errors.email)}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(
                                        `<label class="grid gap-1 text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Consent evidence", "Evidencia de consentimiento"))}<input${ssrRenderAttr("value", unref(subscriberForm).consent_source)} required maxlength="500"${ssrIncludeBooleanAttr(busy.value) ? " disabled" : ""} class="rounded-md border bg-background p-2"${ssrRenderAttr("placeholder", unref(t)("How and when was consent given?", "¿Cómo y cuándo dio su consentimiento?"))}${_scopeId}></label>`,
                                    );
                                    if (unref(subscriberForm).errors.consent_source)
                                        _push(
                                            `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(unref(subscriberForm).errors.consent_source)}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(
                                        `<label class="flex items-start gap-2 text-sm"${_scopeId}><input${ssrRenderDynamicModel("checkbox", unref(subscriberForm).confirmed, void 0)} type="checkbox" required${ssrIncludeBooleanAttr(busy.value) ? " disabled" : ""} class="mt-1"${_scopeId}>${ssrInterpolate(unref(t)("I have permission to send this person newsletters.", "Tengo permiso para enviar boletines a esta persona."))}</label>`,
                                    );
                                    if (unref(subscriberForm).errors.confirmed)
                                        _push(
                                            `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(unref(subscriberForm).errors.confirmed)}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {
                                                type: "submit",
                                                disabled: busy.value,
                                                class: "w-fit",
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            `${ssrInterpolate(unref(t)("Add subscriber", "Añadir suscriptor"))}`,
                                                        );
                                                    else
                                                        return [
                                                            createTextVNode(
                                                                toDisplayString(unref(t)("Add subscriber", "Añadir suscriptor")),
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
                                    _push(`</form><section class="max-w-2xl divide-y rounded-lg border"${_scopeId}>`);
                                    if (!__props.subscribers.data.length)
                                        _push(
                                            `<p class="p-4 text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("No subscribers yet.", "Todavía no hay suscriptores."))}</p>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(`<!--[-->`);
                                    ssrRenderList(__props.subscribers.data, (subscriber) => {
                                        _push(
                                            `<div class="flex flex-wrap items-center justify-between gap-2 p-4"${_scopeId}><div class="min-w-0"${_scopeId}><p class="break-all font-medium"${_scopeId}>${ssrInterpolate(subscriber.email)}</p><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(subscriber.status === "subscribed" ? unref(t)("Subscribed", "Suscrito") : subscriber.status === "pending" ? unref(t)("Awaiting confirmation", "Pendiente de confirmación") : unref(t)("Unsubscribed", "Dado de baja"))} · ${ssrInterpolate(subscriber.consent_source)}</p></div>`,
                                        );
                                        if (subscriber.status !== "unsubscribed")
                                            _push(
                                                ssrRenderComponent(
                                                    unref(Button_default),
                                                    {
                                                        size: "sm",
                                                        variant: "outline",
                                                        disabled: busy.value,
                                                        onClick: ($event) => unsubscribe(subscriber.id),
                                                    },
                                                    {
                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                            if (_push)
                                                                _push(
                                                                    `${ssrInterpolate(unref(t)("Record unsubscribe", "Registrar baja"))}`,
                                                                );
                                                            else
                                                                return [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)("Record unsubscribe", "Registrar baja"),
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
                                        else _push(`<!---->`);
                                        _push(`</div>`);
                                    });
                                    _push(`<!--]--></section>`);
                                    if (__props.subscribers.previous_page_url || __props.subscribers.next_page_url) {
                                        _push(
                                            `<nav class="flex max-w-2xl justify-between"${ssrRenderAttr("aria-label", unref(t)("Subscriber pages", "Páginas de suscriptores"))}${_scopeId}>`,
                                        );
                                        if (__props.subscribers.previous_page_url)
                                            _push(
                                                ssrRenderComponent(
                                                    unref(Link),
                                                    {
                                                        href: __props.subscribers.previous_page_url,
                                                        "preserve-state": "",
                                                        class: "text-primary underline",
                                                    },
                                                    {
                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                            if (_push)
                                                                _push(
                                                                    `${ssrInterpolate(unref(t)("Previous subscribers", "Suscriptores anteriores"))}`,
                                                                );
                                                            else
                                                                return [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)("Previous subscribers", "Suscriptores anteriores"),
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
                                        else _push(`<span${_scopeId}></span>`);
                                        if (__props.subscribers.next_page_url)
                                            _push(
                                                ssrRenderComponent(
                                                    unref(Link),
                                                    {
                                                        href: __props.subscribers.next_page_url,
                                                        "preserve-state": "",
                                                        class: "text-primary underline",
                                                    },
                                                    {
                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                            if (_push)
                                                                _push(
                                                                    `${ssrInterpolate(unref(t)("More subscribers", "Más suscriptores"))}`,
                                                                );
                                                            else
                                                                return [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)("More subscribers", "Más suscriptores"),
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
                                        _push(`</nav>`);
                                    } else _push(`<!---->`);
                                    _push(`<!--]-->`);
                                }
                                _push(
                                    `<p class="text-xs text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Each list shows up to 50 records per page.", "Cada lista muestra hasta 50 registros por página."))}</p>`,
                                );
                            } else
                                return [
                                    createVNode("div", null, [
                                        createVNode(
                                            "h1",
                                            {class: "text-2xl font-semibold"},
                                            toDisplayString(unref(t)("Newsletters", "Boletines")),
                                            1,
                                        ),
                                        createVNode(
                                            "p",
                                            {class: "mt-1 text-sm text-muted-foreground"},
                                            toDisplayString(
                                                unref(t)(
                                                    "Prepare campaigns and manage consent in this workspace.",
                                                    "Prepara campañas y gestiona el consentimiento en este espacio.",
                                                ),
                                            ),
                                            1,
                                        ),
                                    ]),
                                    __props.mailDriver === "log"
                                        ? (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 0,
                                                    class: "rounded-lg border p-4 text-sm",
                                                },
                                                toDisplayString(
                                                    unref(t)(
                                                        "The log mailer is active. Newsletter messages are blocked outside tests and are not delivered.",
                                                        "El mailer de registro está activo. Los mensajes de Newsletters se bloquean fuera de las pruebas y no se entregan.",
                                                    ),
                                                ),
                                                1,
                                            ))
                                        : createCommentVNode("", true),
                                    createVNode(
                                        "p",
                                        {class: "rounded-lg border p-4 text-sm"},
                                        toDisplayString(
                                            unref(t)(
                                                "Campaigns are sent to contacts subscribed when sending begins.",
                                                "Las campañas se envían a los contactos suscritos cuando comienza el envío.",
                                            ),
                                        ),
                                        1,
                                    ),
                                    createVNode("div", {class: "flex gap-2"}, [
                                        createVNode(
                                            unref(Button_default),
                                            {
                                                variant: tab.value === "campaigns" ? "default" : "outline",
                                                disabled: busy.value,
                                                onClick: ($event) => (tab.value = "campaigns"),
                                            },
                                            {
                                                default: withCtx(() => [
                                                    createTextVNode(toDisplayString(unref(t)("Campaigns", "Campañas")), 1),
                                                ]),
                                                _: 1,
                                            },
                                            8,
                                            ["variant", "disabled", "onClick"],
                                        ),
                                        createVNode(
                                            unref(Button_default),
                                            {
                                                variant: tab.value === "subscribers" ? "default" : "outline",
                                                disabled: busy.value,
                                                onClick: ($event) => (tab.value = "subscribers"),
                                            },
                                            {
                                                default: withCtx(() => [
                                                    createTextVNode(
                                                        toDisplayString(unref(t)("Subscribers", "Suscriptores")),
                                                        1,
                                                    ),
                                                ]),
                                                _: 1,
                                            },
                                            8,
                                            ["variant", "disabled", "onClick"],
                                        ),
                                    ]),
                                    feedback.value
                                        ? (openBlock(),
                                            createBlock(
                                                "output",
                                                {
                                                    key: 1,
                                                    class: "text-sm text-muted-foreground",
                                                },
                                                toDisplayString(feedback.value),
                                                1,
                                            ))
                                        : createCommentVNode("", true),
                                    formError.value
                                        ? (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 2,
                                                    role: "alert",
                                                    class: "text-sm text-destructive",
                                                },
                                                toDisplayString(formError.value),
                                                1,
                                            ))
                                        : createCommentVNode("", true),
                                    tab.value === "campaigns"
                                        ? (openBlock(),
                                            createBlock(
                                                Fragment,
                                                {key: 3},
                                                [
                                                    createVNode(
                                                        "form",
                                                        {
                                                            class: "grid max-w-2xl gap-3 rounded-lg border p-4",
                                                            onSubmit: withModifiers(saveCampaign, ["prevent"]),
                                                        },
                                                        [
                                                            createVNode(
                                                                "h2",
                                                                {class: "font-semibold"},
                                                                toDisplayString(
                                                                    editing.value
                                                                        ? unref(t)("Edit draft", "Editar borrador")
                                                                        : unref(t)("New draft", "Nuevo borrador"),
                                                                ),
                                                                1,
                                                            ),
                                                            createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                createTextVNode(toDisplayString(unref(t)("Subject", "Asunto")), 1),
                                                                withDirectives(
                                                                    createVNode(
                                                                        "input",
                                                                        {
                                                                            "onUpdate:modelValue": ($event) =>
                                                                                (unref(campaignForm).subject = $event),
                                                                            required: "",
                                                                            maxlength: "200",
                                                                            disabled: busy.value,
                                                                            class: "rounded-md border bg-background p-2",
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["onUpdate:modelValue", "disabled"],
                                                                    ),
                                                                    [[vModelText, unref(campaignForm).subject]],
                                                                ),
                                                            ]),
                                                            unref(campaignForm).errors.subject
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 0,
                                                                            role: "alert",
                                                                            class: "text-sm text-destructive",
                                                                        },
                                                                        toDisplayString(unref(campaignForm).errors.subject),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                createTextVNode(
                                                                    toDisplayString(unref(t)("Content", "Contenido")),
                                                                    1,
                                                                ),
                                                                withDirectives(
                                                                    createVNode(
                                                                        "textarea",
                                                                        {
                                                                            "onUpdate:modelValue": ($event) =>
                                                                                (unref(campaignForm).body = $event),
                                                                            required: "",
                                                                            rows: "7",
                                                                            disabled: busy.value,
                                                                            class: "rounded-md border bg-background p-2",
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["onUpdate:modelValue", "disabled"],
                                                                    ),
                                                                    [[vModelText, unref(campaignForm).body]],
                                                                ),
                                                            ]),
                                                            campaignBodyError.value || unref(campaignForm).errors.body
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 1,
                                                                            role: "alert",
                                                                            class: "text-sm text-destructive",
                                                                        },
                                                                        toDisplayString(
                                                                            campaignBodyError.value || unref(campaignForm).errors.body,
                                                                        ),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            createVNode("div", {class: "flex gap-2"}, [
                                                                createVNode(
                                                                    unref(Button_default),
                                                                    {
                                                                        type: "submit",
                                                                        disabled: busy.value || editing.value?.state === "queued",
                                                                    },
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(unref(t)("Save draft", "Guardar borrador")),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    },
                                                                    8,
                                                                    ["disabled"],
                                                                ),
                                                                editing.value && editing.value.state === "draft"
                                                                    ? (openBlock(),
                                                                        createBlock(
                                                                            unref(Button_default),
                                                                            {
                                                                                key: 0,
                                                                                type: "button",
                                                                                variant: "outline",
                                                                                disabled:
                                                                                    busy.value ||
                                                                                    unref(campaignForm).subject !== editing.value.subject ||
                                                                                    unref(campaignForm).body !== editing.value.body,
                                                                                onClick: ($event) => send(editing.value),
                                                                            },
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("Send campaign", "Enviar campaña"),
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
                                                                editing.value
                                                                    ? (openBlock(),
                                                                        createBlock(
                                                                            unref(Button_default),
                                                                            {
                                                                                key: 1,
                                                                                type: "button",
                                                                                variant: "outline",
                                                                                disabled: busy.value,
                                                                                onClick: ($event) => edit(),
                                                                            },
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(unref(t)("Cancel", "Cancelar")),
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
                                                            editing.value &&
                                                            editing.value.state === "draft" &&
                                                            (unref(campaignForm).subject !== editing.value.subject ||
                                                                unref(campaignForm).body !== editing.value.body)
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 2,
                                                                            class: "text-sm text-muted-foreground",
                                                                        },
                                                                        toDisplayString(
                                                                            unref(t)(
                                                                                "Save your changes before sending.",
                                                                                "Guarda los cambios antes de enviar.",
                                                                            ),
                                                                        ),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                        ],
                                                        32,
                                                    ),
                                                    createVNode(
                                                        "section",
                                                        {class: "max-w-2xl divide-y rounded-lg border"},
                                                        [
                                                            !__props.campaigns.data.length
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 0,
                                                                            class: "p-4 text-sm text-muted-foreground",
                                                                        },
                                                                        toDisplayString(
                                                                            unref(t)("No drafts yet.", "Todavía no hay borradores."),
                                                                        ),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            (openBlock(true),
                                                                createBlock(
                                                                    Fragment,
                                                                    null,
                                                                    renderList(__props.campaigns.data, (campaign) => {
                                                                        return (
                                                                            openBlock(),
                                                                                createBlock(
                                                                                    "button",
                                                                                    {
                                                                                        key: campaign.id,
                                                                                        class: "block w-full p-4 text-left hover:bg-muted",
                                                                                        disabled: busy.value,
                                                                                        onClick: ($event) => edit(campaign),
                                                                                    },
                                                                                    [
                                                                                        createVNode(
                                                                                            "span",
                                                                                            {class: "font-medium"},
                                                                                            toDisplayString(campaign.subject),
                                                                                            1,
                                                                                        ),
                                                                                        createVNode(
                                                                                            "span",
                                                                                            {class: "block text-sm text-muted-foreground"},
                                                                                            [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(
                                                                                                        campaign.state === "queued"
                                                                                                            ? unref(t)("Queued", "En cola")
                                                                                                            : unref(t)("Draft", "Borrador"),
                                                                                                    ),
                                                                                                    1,
                                                                                                ),
                                                                                                campaign.state === "queued"
                                                                                                    ? (openBlock(),
                                                                                                        createBlock(
                                                                                                            Fragment,
                                                                                                            {key: 0},
                                                                                                            [
                                                                                                                createTextVNode(
                                                                                                                    " · " +
                                                                                                                    toDisplayString(campaign.sent) +
                                                                                                                    " " +
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)(
                                                                                                                            "accepted by mailer",
                                                                                                                            "aceptados por el transporte",
                                                                                                                        ),
                                                                                                                    ) +
                                                                                                                    " · " +
                                                                                                                    toDisplayString(campaign.pending) +
                                                                                                                    " " +
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)("pending", "pendientes"),
                                                                                                                    ) +
                                                                                                                    " · " +
                                                                                                                    toDisplayString(campaign.uncertain) +
                                                                                                                    " " +
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)("uncertain", "inciertos"),
                                                                                                                    ) +
                                                                                                                    " · " +
                                                                                                                    toDisplayString(campaign.failed) +
                                                                                                                    " " +
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)("failed", "fallidos"),
                                                                                                                    ) +
                                                                                                                    " · " +
                                                                                                                    toDisplayString(campaign.suppressed) +
                                                                                                                    " " +
                                                                                                                    toDisplayString(
                                                                                                                        unref(t)("suppressed", "excluidos"),
                                                                                                                    ),
                                                                                                                    1,
                                                                                                                ),
                                                                                                            ],
                                                                                                            64,
                                                                                                        ))
                                                                                                    : createCommentVNode("", true),
                                                                                                createTextVNode(
                                                                                                    " · " +
                                                                                                    toDisplayString(
                                                                                                        /* @__PURE__ */ new Date(
                                                                                                            campaign.updated_at * 1e3,
                                                                                                        ).toLocaleString(),
                                                                                                    ),
                                                                                                    1,
                                                                                                ),
                                                                                            ],
                                                                                        ),
                                                                                    ],
                                                                                    8,
                                                                                    ["disabled", "onClick"],
                                                                                )
                                                                        );
                                                                    }),
                                                                    128,
                                                                )),
                                                        ],
                                                    ),
                                                    __props.campaigns.previous_page_url || __props.campaigns.next_page_url
                                                        ? (openBlock(),
                                                            createBlock(
                                                                "nav",
                                                                {
                                                                    key: 0,
                                                                    class: "flex max-w-2xl justify-between",
                                                                    "aria-label": unref(t)("Campaign pages", "Páginas de campañas"),
                                                                },
                                                                [
                                                                    __props.campaigns.previous_page_url
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Link),
                                                                                {
                                                                                    key: 0,
                                                                                    href: __props.campaigns.previous_page_url,
                                                                                    "preserve-state": "",
                                                                                    class: "text-primary underline",
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "Previous campaigns",
                                                                                                    "Campañas anteriores",
                                                                                                ),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["href"],
                                                                            ))
                                                                        : (openBlock(), createBlock("span", {key: 1})),
                                                                    __props.campaigns.next_page_url
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Link),
                                                                                {
                                                                                    key: 2,
                                                                                    href: __props.campaigns.next_page_url,
                                                                                    "preserve-state": "",
                                                                                    class: "text-primary underline",
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)("More campaigns", "Más campañas"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["href"],
                                                                            ))
                                                                        : createCommentVNode("", true),
                                                                ],
                                                                8,
                                                                ["aria-label"],
                                                            ))
                                                        : createCommentVNode("", true),
                                                ],
                                                64,
                                            ))
                                        : (openBlock(),
                                            createBlock(
                                                Fragment,
                                                {key: 4},
                                                [
                                                    createVNode("p", {class: "text-sm"}, [
                                                        createTextVNode(
                                                            toDisplayString(
                                                                unref(t)(
                                                                    "Public subscription page",
                                                                    "Página pública de suscripción",
                                                                ),
                                                            ) + " ",
                                                            1,
                                                        ),
                                                        createVNode(
                                                            "a",
                                                            {
                                                                class: "text-primary underline",
                                                                href: "/newsletters/subscribe/" + __props.activeWorkspace.id,
                                                                target: "_blank",
                                                                rel: "noopener noreferrer",
                                                            },
                                                            toDisplayString(unref(t)("Open", "Abrir")),
                                                            9,
                                                            ["href"],
                                                        ),
                                                    ]),
                                                    createVNode(
                                                        "form",
                                                        {
                                                            class: "grid max-w-2xl gap-3 rounded-lg border p-4",
                                                            onSubmit: withModifiers(saveSubscriber, ["prevent"]),
                                                        },
                                                        [
                                                            createVNode(
                                                                "h2",
                                                                {class: "font-semibold"},
                                                                toDisplayString(unref(t)("Add subscriber", "Añadir suscriptor")),
                                                                1,
                                                            ),
                                                            createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                createTextVNode(
                                                                    toDisplayString(unref(t)("Email", "Correo electrónico")),
                                                                    1,
                                                                ),
                                                                withDirectives(
                                                                    createVNode(
                                                                        "input",
                                                                        {
                                                                            "onUpdate:modelValue": ($event) =>
                                                                                (unref(subscriberForm).email = $event),
                                                                            type: "email",
                                                                            required: "",
                                                                            maxlength: "254",
                                                                            disabled: busy.value,
                                                                            class: "rounded-md border bg-background p-2",
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["onUpdate:modelValue", "disabled"],
                                                                    ),
                                                                    [[vModelText, unref(subscriberForm).email]],
                                                                ),
                                                            ]),
                                                            unref(subscriberForm).errors.email
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 0,
                                                                            role: "alert",
                                                                            class: "text-sm text-destructive",
                                                                        },
                                                                        toDisplayString(unref(subscriberForm).errors.email),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            createVNode("label", {class: "grid gap-1 text-sm"}, [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        unref(t)("Consent evidence", "Evidencia de consentimiento"),
                                                                    ),
                                                                    1,
                                                                ),
                                                                withDirectives(
                                                                    createVNode(
                                                                        "input",
                                                                        {
                                                                            "onUpdate:modelValue": ($event) =>
                                                                                (unref(subscriberForm).consent_source = $event),
                                                                            required: "",
                                                                            maxlength: "500",
                                                                            disabled: busy.value,
                                                                            class: "rounded-md border bg-background p-2",
                                                                            placeholder: unref(t)(
                                                                                "How and when was consent given?",
                                                                                "¿Cómo y cuándo dio su consentimiento?",
                                                                            ),
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["onUpdate:modelValue", "disabled", "placeholder"],
                                                                    ),
                                                                    [[vModelText, unref(subscriberForm).consent_source]],
                                                                ),
                                                            ]),
                                                            unref(subscriberForm).errors.consent_source
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 1,
                                                                            role: "alert",
                                                                            class: "text-sm text-destructive",
                                                                        },
                                                                        toDisplayString(unref(subscriberForm).errors.consent_source),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            createVNode("label", {class: "flex items-start gap-2 text-sm"}, [
                                                                withDirectives(
                                                                    createVNode(
                                                                        "input",
                                                                        {
                                                                            "onUpdate:modelValue": ($event) =>
                                                                                (unref(subscriberForm).confirmed = $event),
                                                                            type: "checkbox",
                                                                            required: "",
                                                                            disabled: busy.value,
                                                                            class: "mt-1",
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["onUpdate:modelValue", "disabled"],
                                                                    ),
                                                                    [[vModelCheckbox, unref(subscriberForm).confirmed]],
                                                                ),
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        unref(t)(
                                                                            "I have permission to send this person newsletters.",
                                                                            "Tengo permiso para enviar boletines a esta persona.",
                                                                        ),
                                                                    ),
                                                                    1,
                                                                ),
                                                            ]),
                                                            unref(subscriberForm).errors.confirmed
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 2,
                                                                            role: "alert",
                                                                            class: "text-sm text-destructive",
                                                                        },
                                                                        toDisplayString(unref(subscriberForm).errors.confirmed),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            createVNode(
                                                                unref(Button_default),
                                                                {
                                                                    type: "submit",
                                                                    disabled: busy.value,
                                                                    class: "w-fit",
                                                                },
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("Add subscriber", "Añadir suscriptor"),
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
                                                        32,
                                                    ),
                                                    createVNode(
                                                        "section",
                                                        {class: "max-w-2xl divide-y rounded-lg border"},
                                                        [
                                                            !__props.subscribers.data.length
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "p",
                                                                        {
                                                                            key: 0,
                                                                            class: "p-4 text-sm text-muted-foreground",
                                                                        },
                                                                        toDisplayString(
                                                                            unref(t)(
                                                                                "No subscribers yet.",
                                                                                "Todavía no hay suscriptores.",
                                                                            ),
                                                                        ),
                                                                        1,
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            (openBlock(true),
                                                                createBlock(
                                                                    Fragment,
                                                                    null,
                                                                    renderList(__props.subscribers.data, (subscriber) => {
                                                                        return (
                                                                            openBlock(),
                                                                                createBlock(
                                                                                    "div",
                                                                                    {
                                                                                        key: subscriber.id,
                                                                                        class:
                                                                                            "flex flex-wrap items-center justify-between gap-2 p-4",
                                                                                    },
                                                                                    [
                                                                                        createVNode("div", {class: "min-w-0"}, [
                                                                                            createVNode(
                                                                                                "p",
                                                                                                {class: "break-all font-medium"},
                                                                                                toDisplayString(subscriber.email),
                                                                                                1,
                                                                                            ),
                                                                                            createVNode(
                                                                                                "p",
                                                                                                {class: "text-sm text-muted-foreground"},
                                                                                                toDisplayString(
                                                                                                    subscriber.status === "subscribed"
                                                                                                        ? unref(t)("Subscribed", "Suscrito")
                                                                                                        : subscriber.status === "pending"
                                                                                                            ? unref(t)(
                                                                                                                "Awaiting confirmation",
                                                                                                                "Pendiente de confirmación",
                                                                                                            )
                                                                                                            : unref(t)("Unsubscribed", "Dado de baja"),
                                                                                                ) +
                                                                                                " · " +
                                                                                                toDisplayString(subscriber.consent_source),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        subscriber.status !== "unsubscribed"
                                                                                            ? (openBlock(),
                                                                                                createBlock(
                                                                                                    unref(Button_default),
                                                                                                    {
                                                                                                        key: 0,
                                                                                                        size: "sm",
                                                                                                        variant: "outline",
                                                                                                        disabled: busy.value,
                                                                                                        onClick: ($event) => unsubscribe(subscriber.id),
                                                                                                    },
                                                                                                    {
                                                                                                        default: withCtx(() => [
                                                                                                            createTextVNode(
                                                                                                                toDisplayString(
                                                                                                                    unref(t)(
                                                                                                                        "Record unsubscribe",
                                                                                                                        "Registrar baja",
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
                                                                                    ],
                                                                                )
                                                                        );
                                                                    }),
                                                                    128,
                                                                )),
                                                        ],
                                                    ),
                                                    __props.subscribers.previous_page_url || __props.subscribers.next_page_url
                                                        ? (openBlock(),
                                                            createBlock(
                                                                "nav",
                                                                {
                                                                    key: 0,
                                                                    class: "flex max-w-2xl justify-between",
                                                                    "aria-label": unref(t)(
                                                                        "Subscriber pages",
                                                                        "Páginas de suscriptores",
                                                                    ),
                                                                },
                                                                [
                                                                    __props.subscribers.previous_page_url
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Link),
                                                                                {
                                                                                    key: 0,
                                                                                    href: __props.subscribers.previous_page_url,
                                                                                    "preserve-state": "",
                                                                                    class: "text-primary underline",
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "Previous subscribers",
                                                                                                    "Suscriptores anteriores",
                                                                                                ),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["href"],
                                                                            ))
                                                                        : (openBlock(), createBlock("span", {key: 1})),
                                                                    __props.subscribers.next_page_url
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                unref(Link),
                                                                                {
                                                                                    key: 2,
                                                                                    href: __props.subscribers.next_page_url,
                                                                                    "preserve-state": "",
                                                                                    class: "text-primary underline",
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(
                                                                                                unref(t)("More subscribers", "Más suscriptores"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["href"],
                                                                            ))
                                                                        : createCommentVNode("", true),
                                                                ],
                                                                8,
                                                                ["aria-label"],
                                                            ))
                                                        : createCommentVNode("", true),
                                                ],
                                                64,
                                            )),
                                    createVNode(
                                        "p",
                                        {class: "text-xs text-muted-foreground"},
                                        toDisplayString(
                                            unref(t)(
                                                "Each list shows up to 50 records per page.",
                                                "Cada lista muestra hasta 50 registros por página.",
                                            ),
                                        ),
                                        1,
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
// resources/js/pages/Newsletters.vue
var _sfc_setup = Newsletters_vue_vue_type_script_setup_true_lang_default.setup;
Newsletters_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Newsletters.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Newsletters_default = Newsletters_vue_vue_type_script_setup_true_lang_default;
export {Newsletters_default as default};

//# sourceMappingURL=Newsletters-z6WuRvWj.js.map
