import {
    createBlock,
    createVNode,
    defineComponent,
    mergeProps,
    openBlock,
    toDisplayString,
    unref,
    useSSRContext,
    withCtx,
} from "vue";
import {ssrInterpolate, ssrRenderAttr, ssrRenderComponent} from "vue/server-renderer";
import {t as WorkspaceShell_default} from "./WorkspaceShell-QCwadQ_a.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Feedback.vue?vue&type=script&setup=true&lang.ts
var Feedback_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Feedback",
    __ssrInlineRender: true,
    props: {margindropUrl: {}},
    setup(__props) {
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    WorkspaceShell_default,
                    mergeProps({title: "Margindrop"}, _attrs),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    `<section class="max-w-2xl space-y-4"${_scopeId}><h1 class="text-2xl font-semibold"${_scopeId}>Margindrop</h1><p class="text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Collect and review feedback in your existing Margindrop workspace.", "Recoge y revisa comentarios en tu espacio actual de Margindrop."))}</p><p class="text-sm"${_scopeId}>${ssrInterpolate(unref(t)("Margindrop manages its own accounts and workspaces. You may need to sign in separately and choose the correct workspace.", "Margindrop gestiona sus propias cuentas y espacios. Puede que tengas que iniciar sesión por separado y elegir el espacio correcto."))}</p>`,
                                );
                                if (__props.margindropUrl)
                                    _push(
                                        ssrRenderComponent(
                                            unref(Button_default),
                                            {"as-child": ""},
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            `<a${ssrRenderAttr("href", __props.margindropUrl)} target="_blank" rel="noopener noreferrer"${_scopeId}>${ssrInterpolate(unref(t)("Open Margindrop", "Abrir Margindrop"))}</a>`,
                                                        );
                                                    else
                                                        return [
                                                            createVNode(
                                                                "a",
                                                                {
                                                                    href: __props.margindropUrl,
                                                                    target: "_blank",
                                                                    rel: "noopener noreferrer",
                                                                },
                                                                toDisplayString(unref(t)("Open Margindrop", "Abrir Margindrop")),
                                                                9,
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
                                else
                                    _push(
                                        `<p class="rounded-lg border p-4 text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("The Margindrop connection has not been configured.", "La conexión con Margindrop no está configurada."))}</p>`,
                                    );
                                _push(`</section>`);
                            } else
                                return [
                                    createVNode("section", {class: "max-w-2xl space-y-4"}, [
                                        createVNode("h1", {class: "text-2xl font-semibold"}, "Margindrop"),
                                        createVNode(
                                            "p",
                                            {class: "text-muted-foreground"},
                                            toDisplayString(
                                                unref(t)(
                                                    "Collect and review feedback in your existing Margindrop workspace.",
                                                    "Recoge y revisa comentarios en tu espacio actual de Margindrop.",
                                                ),
                                            ),
                                            1,
                                        ),
                                        createVNode(
                                            "p",
                                            {class: "text-sm"},
                                            toDisplayString(
                                                unref(t)(
                                                    "Margindrop manages its own accounts and workspaces. You may need to sign in separately and choose the correct workspace.",
                                                    "Margindrop gestiona sus propias cuentas y espacios. Puede que tengas que iniciar sesión por separado y elegir el espacio correcto.",
                                                ),
                                            ),
                                            1,
                                        ),
                                        __props.margindropUrl
                                            ? (openBlock(),
                                                createBlock(
                                                    unref(Button_default),
                                                    {
                                                        key: 0,
                                                        "as-child": "",
                                                    },
                                                    {
                                                        default: withCtx(() => [
                                                            createVNode(
                                                                "a",
                                                                {
                                                                    href: __props.margindropUrl,
                                                                    target: "_blank",
                                                                    rel: "noopener noreferrer",
                                                                },
                                                                toDisplayString(unref(t)("Open Margindrop", "Abrir Margindrop")),
                                                                9,
                                                                ["href"],
                                                            ),
                                                        ]),
                                                        _: 1,
                                                    },
                                                ))
                                            : (openBlock(),
                                                createBlock(
                                                    "p",
                                                    {
                                                        key: 1,
                                                        class: "rounded-lg border p-4 text-sm text-muted-foreground",
                                                    },
                                                    toDisplayString(
                                                        unref(t)(
                                                            "The Margindrop connection has not been configured.",
                                                            "La conexión con Margindrop no está configurada.",
                                                        ),
                                                    ),
                                                    1,
                                                )),
                                    ]),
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
// resources/js/pages/Feedback.vue
var _sfc_setup = Feedback_vue_vue_type_script_setup_true_lang_default.setup;
Feedback_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Feedback.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Feedback_default = Feedback_vue_vue_type_script_setup_true_lang_default;
export {Feedback_default as default};

//# sourceMappingURL=Feedback-mUpZpeqt.js.map
