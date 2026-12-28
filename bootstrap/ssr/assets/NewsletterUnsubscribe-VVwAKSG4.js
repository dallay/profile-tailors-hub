import {computed, createTextVNode, defineComponent, unref, useSSRContext, withCtx} from "vue";
import {ssrInterpolate, ssrRenderComponent} from "vue/server-renderer";
import {Head, useForm, usePage} from "@inertiajs/vue3";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {t as readNewsletterFlash} from "./newsletter-flash-DcEyYdzH.js";
// resources/js/pages/NewsletterUnsubscribe.vue?vue&type=script&setup=true&lang.ts
var NewsletterUnsubscribe_vue_vue_type_script_setup_true_lang_default =
    /*@__PURE__*/ defineComponent({
    __name: "NewsletterUnsubscribe",
    __ssrInlineRender: true,
    props: {
        token: {},
        csrfToken: {},
    },
    setup(__props) {
        const page = usePage();
        const form = useForm({});
        const feedback = computed(() => {
            return readNewsletterFlash(page.flash.newsletter)?.code === "unsubscribed"
                ? "You have been unsubscribed."
                : void 0;
        });
        return (_ctx, _push, _parent, _attrs) => {
            _push(`<!--[-->`);
            _push(ssrRenderComponent(unref(Head), {title: "Unsubscribe"}, null, _parent));
            _push(
                `<main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6"><h1 class="text-2xl font-semibold">Unsubscribe from this newsletter</h1>`,
            );
            if (feedback.value) _push(`<output>${ssrInterpolate(feedback.value)}</output>`);
            else {
                _push(`<!--[--><p>Confirm that you no longer want to receive this newsletter.</p>`);
                if (unref(form).hasErrors)
                    _push(
                        `<p role="alert">The link could not be used. Contact the newsletter owner for help.</p>`,
                    );
                else _push(`<!---->`);
                _push(`<form>`);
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
                                if (_push) _push(`Unsubscribe`);
                                else return [createTextVNode("Unsubscribe")];
                            }),
                            _: 1,
                        },
                        _parent,
                    ),
                );
                _push(`</form><!--]-->`);
            }
            _push(`</main><!--]-->`);
        };
    },
});
// resources/js/pages/NewsletterUnsubscribe.vue
var _sfc_setup = NewsletterUnsubscribe_vue_vue_type_script_setup_true_lang_default.setup;
NewsletterUnsubscribe_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/NewsletterUnsubscribe.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var NewsletterUnsubscribe_default =
    NewsletterUnsubscribe_vue_vue_type_script_setup_true_lang_default;
export {NewsletterUnsubscribe_default as default};

//# sourceMappingURL=NewsletterUnsubscribe-VVwAKSG4.js.map
