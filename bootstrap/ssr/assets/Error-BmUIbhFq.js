import {computed, defineComponent, mergeProps, unref, useSSRContext} from "vue";
import {ssrInterpolate, ssrRenderAttrs} from "vue/server-renderer";
import {r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Error.vue?vue&type=script&setup=true&lang.ts
var Error_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Error",
    __ssrInlineRender: true,
    props: {error: {}},
    setup(__props) {
        const props = __props;
        const messages = {
            401: ["Sign in to continue.", "Para continuar, inicia sesión."],
            403: [
                "You don’t have permission to access this page.",
                "No tienes permiso para acceder a esta página.",
            ],
            404: [
                "The page you requested could not be found.",
                "No se encontró la página que solicitaste.",
            ],
            419: [
                "Your session has expired. Sign in again to continue.",
                "Tu sesión venció. Inicia sesión de nuevo para continuar.",
            ],
            500: [
                "Something went wrong. Please try again later.",
                "Ocurrió un error. Vuelve a intentarlo más tarde.",
            ],
            503: [
                "This service is temporarily unavailable.",
                "Este servicio no está disponible temporalmente.",
            ],
        };
        const message = computed(() => {
            const description = messages[props.error.status];
            return description ? t(...description) : props.error.message;
        });
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<div${ssrRenderAttrs(mergeProps({class: "flex min-h-dvh items-center justify-center bg-background px-6 text-foreground"}, _attrs))}><main class="flex items-center gap-4 text-muted-foreground" aria-labelledby="error-heading"><h1 id="error-heading" class="sr-only">${ssrInterpolate(unref(t)("Request error", "Error de solicitud"))}</h1><span class="border-r border-border pr-4 text-lg font-medium text-foreground">${ssrInterpolate(__props.error.status)}</span><p class="text-sm">${ssrInterpolate(message.value)}</p></main></div>`,
            );
        };
    },
});
// resources/js/pages/Error.vue
var _sfc_setup = Error_vue_vue_type_script_setup_true_lang_default.setup;
Error_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Error.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Error_default = Error_vue_vue_type_script_setup_true_lang_default;
export {Error_default as default};

//# sourceMappingURL=Error-BmUIbhFq.js.map
