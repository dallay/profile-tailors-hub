import {computed, createTextVNode, defineComponent, toDisplayString, unref, useSSRContext, withCtx,} from "vue";
import {
    ssrIncludeBooleanAttr,
    ssrInterpolate,
    ssrRenderAttr,
    ssrRenderComponent,
    ssrRenderDynamicModel,
} from "vue/server-renderer";
import {Head, useForm, usePage} from "@inertiajs/vue3";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {t as readNewsletterFlash} from "./newsletter-flash-DcEyYdzH.js";
// resources/js/pages/NewsletterPublic.vue?vue&type=script&setup=true&lang.ts
var NewsletterPublic_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "NewsletterPublic",
    __ssrInlineRender: true,
    props: {
        mode: {},
        value: {},
        csrfToken: {},
    },
    setup(__props) {
        const page = usePage();
        const form = useForm({
            email: "",
            consent: false,
        });
        const feedback = computed(() => {
            const flash = readNewsletterFlash(page.flash.newsletter);
            if (flash?.code === "subscription_requested")
                return "If this address can subscribe, a confirmation email will be sent.";
            if (flash?.code === "subscription_confirmed") return "Your subscription is confirmed.";
        });
        return (_ctx, _push, _parent, _attrs) => {
            _push(`<!--[-->`);
            _push(
                ssrRenderComponent(
                    unref(Head),
                    {title: __props.mode === "subscribe" ? "Subscribe" : "Confirm subscription"},
                    null,
                    _parent,
                ),
            );
            _push(
                `<main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6"><h1 class="text-2xl font-semibold">${ssrInterpolate(__props.mode === "subscribe" ? "Subscribe to the newsletter" : "Confirm subscription")}</h1>`,
            );
            if (feedback.value) _push(`<output>${ssrInterpolate(feedback.value)}</output>`);
            else {
                _push(`<form class="grid gap-4">`);
                if (__props.mode === "subscribe") {
                    _push(
                        `<!--[--><label class="grid gap-1">Email<input${ssrRenderAttr("value", unref(form).email)} type="email" required maxlength="254"${ssrIncludeBooleanAttr(unref(form).processing) ? " disabled" : ""} class="rounded-md border bg-background p-2"></label>`,
                    );
                    if (unref(form).errors.email)
                        _push(
                            `<p role="alert" class="text-sm text-destructive">${ssrInterpolate(unref(form).errors.email)}</p>`,
                        );
                    else _push(`<!---->`);
                    _push(
                        `<label class="flex gap-2"><input${ssrRenderDynamicModel("checkbox", unref(form).consent, void 0)} type="checkbox" required${ssrIncludeBooleanAttr(unref(form).processing) ? " disabled" : ""}>I agree to receive this newsletter.</label><!--]-->`,
                    );
                } else _push(`<p>Confirm that you want to receive this newsletter.</p>`);
                if (unref(form).hasErrors)
                    _push(`<p role="alert">${ssrInterpolate(Object.values(unref(form).errors)[0])}</p>`);
                else _push(`<!---->`);
                _push(
                    ssrRenderComponent(
                        unref(Button_default),
                        {
                            class: "w-fit",
                            disabled: unref(form).processing,
                            type: "submit",
                        },
                        {
                            default: withCtx((_, _push, _parent, _scopeId) => {
                                if (_push)
                                    _push(
                                        `${ssrInterpolate(__props.mode === "subscribe" ? "Subscribe" : "Confirm")}`,
                                    );
                                else
                                    return [
                                        createTextVNode(
                                            toDisplayString(__props.mode === "subscribe" ? "Subscribe" : "Confirm"),
                                            1,
                                        ),
                                    ];
                            }),
                            _: 1,
                        },
                        _parent,
                    ),
                );
                _push(`</form>`);
            }
            _push(`</main><!--]-->`);
        };
    },
});
// resources/js/pages/NewsletterPublic.vue
var _sfc_setup = NewsletterPublic_vue_vue_type_script_setup_true_lang_default.setup;
NewsletterPublic_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/NewsletterPublic.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var NewsletterPublic_default = NewsletterPublic_vue_vue_type_script_setup_true_lang_default;
export {NewsletterPublic_default as default};

//# sourceMappingURL=NewsletterPublic-RbI75Oj_.js.map
