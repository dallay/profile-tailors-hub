import {
    createBlock,
    createCommentVNode,
    createTextVNode,
    createVNode,
    defineComponent,
    mergeProps,
    openBlock,
    toDisplayString,
    unref,
    useSSRContext,
    withCtx,
} from "vue";
import {ssrInterpolate, ssrRenderComponent} from "vue/server-renderer";
import {Form} from "@inertiajs/vue3";
import {t as AuthCard_default} from "./AuthCard-kdHdTTJc.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Auth/VerifyEmail.vue?vue&type=script&setup=true&lang.ts
var VerifyEmail_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "VerifyEmail",
    __ssrInlineRender: true,
    props: {status: {}},
    setup(__props) {
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    AuthCard_default,
                    mergeProps(
                        {
                            title: unref(t)("Verify your email", "Verifica tu correo electrónico"),
                            description: unref(t)(
                                "Follow the link in your inbox to verify your email address and continue.",
                                "Abre el enlace de tu correo para verificar tu dirección y continuar.",
                            ),
                            status: __props.status,
                        },
                        _attrs,
                    ),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(`<div class="grid gap-3"${_scopeId}>`);
                                _push(
                                    ssrRenderComponent(
                                        unref(Form),
                                        {
                                            action: "/email/verification-notification",
                                            method: "post",
                                            class: "grid gap-2",
                                        },
                                        {
                                            default: withCtx(({errors, processing}, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    if (errors.email)
                                                        _push(
                                                            `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(errors.email)}</p>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(Button_default),
                                                            {
                                                                type: "submit",
                                                                class: "w-full",
                                                                disabled: processing,
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            `${ssrInterpolate(unref(t)("Resend verification email", "Reenviar correo de verificación"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "Resend verification email",
                                                                                        "Reenviar correo de verificación",
                                                                                    ),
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
                                                } else
                                                    return [
                                                        errors.email
                                                            ? (openBlock(),
                                                                createBlock(
                                                                    "p",
                                                                    {
                                                                        key: 0,
                                                                        role: "alert",
                                                                        class: "text-sm text-destructive",
                                                                    },
                                                                    toDisplayString(errors.email),
                                                                    1,
                                                                ))
                                                            : createCommentVNode("", true),
                                                        createVNode(
                                                            unref(Button_default),
                                                            {
                                                                type: "submit",
                                                                class: "w-full",
                                                                disabled: processing,
                                                            },
                                                            {
                                                                default: withCtx(() => [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)(
                                                                                "Resend verification email",
                                                                                "Reenviar correo de verificación",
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
                                        unref(Form),
                                        {
                                            action: "/logout",
                                            method: "post",
                                        },
                                        {
                                            default: withCtx(({processing}, _push, _parent, _scopeId) => {
                                                if (_push)
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(Button_default),
                                                            {
                                                                type: "submit",
                                                                class: "w-full",
                                                                variant: "outline",
                                                                disabled: processing,
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            `${ssrInterpolate(unref(t)("Sign out", "Cerrar sesión"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(unref(t)("Sign out", "Cerrar sesión")),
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
                                                else
                                                    return [
                                                        createVNode(
                                                            unref(Button_default),
                                                            {
                                                                type: "submit",
                                                                class: "w-full",
                                                                variant: "outline",
                                                                disabled: processing,
                                                            },
                                                            {
                                                                default: withCtx(() => [
                                                                    createTextVNode(
                                                                        toDisplayString(unref(t)("Sign out", "Cerrar sesión")),
                                                                        1,
                                                                    ),
                                                                ]),
                                                                _: 1,
                                                            },
                                                            8,
                                                            ["disabled"],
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
                            } else
                                return [
                                    createVNode("div", {class: "grid gap-3"}, [
                                        createVNode(
                                            unref(Form),
                                            {
                                                action: "/email/verification-notification",
                                                method: "post",
                                                class: "grid gap-2",
                                            },
                                            {
                                                default: withCtx(({errors, processing}) => [
                                                    errors.email
                                                        ? (openBlock(),
                                                            createBlock(
                                                                "p",
                                                                {
                                                                    key: 0,
                                                                    role: "alert",
                                                                    class: "text-sm text-destructive",
                                                                },
                                                                toDisplayString(errors.email),
                                                                1,
                                                            ))
                                                        : createCommentVNode("", true),
                                                    createVNode(
                                                        unref(Button_default),
                                                        {
                                                            type: "submit",
                                                            class: "w-full",
                                                            disabled: processing,
                                                        },
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        unref(t)(
                                                                            "Resend verification email",
                                                                            "Reenviar correo de verificación",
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
                                                ]),
                                                _: 1,
                                            },
                                        ),
                                        createVNode(
                                            unref(Form),
                                            {
                                                action: "/logout",
                                                method: "post",
                                            },
                                            {
                                                default: withCtx(({processing}) => [
                                                    createVNode(
                                                        unref(Button_default),
                                                        {
                                                            type: "submit",
                                                            class: "w-full",
                                                            variant: "outline",
                                                            disabled: processing,
                                                        },
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(
                                                                    toDisplayString(unref(t)("Sign out", "Cerrar sesión")),
                                                                    1,
                                                                ),
                                                            ]),
                                                            _: 1,
                                                        },
                                                        8,
                                                        ["disabled"],
                                                    ),
                                                ]),
                                                _: 1,
                                            },
                                        ),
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
// resources/js/pages/Auth/VerifyEmail.vue
var _sfc_setup = VerifyEmail_vue_vue_type_script_setup_true_lang_default.setup;
VerifyEmail_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Auth/VerifyEmail.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var VerifyEmail_default = VerifyEmail_vue_vue_type_script_setup_true_lang_default;
export {VerifyEmail_default as default};

//# sourceMappingURL=VerifyEmail-DnBx05gv.js.map
