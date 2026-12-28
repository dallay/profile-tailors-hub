import {
    createTextVNode,
    createVNode,
    defineComponent,
    mergeProps,
    toDisplayString,
    unref,
    useSSRContext,
    withCtx,
} from "vue";
import {ssrInterpolate, ssrRenderComponent} from "vue/server-renderer";
import {Form, Link} from "@inertiajs/vue3";
import {t as AuthCard_default} from "./AuthCard-kdHdTTJc.js";
import {t as AuthField_default} from "./AuthField-DeEv5e3r.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Auth/ForgotPassword.vue?vue&type=script&setup=true&lang.ts
var ForgotPassword_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "ForgotPassword",
    __ssrInlineRender: true,
    props: {status: {}},
    setup(__props) {
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    AuthCard_default,
                    mergeProps(
                        {
                            title: unref(t)("Reset your password", "Restablece tu contraseña"),
                            description: unref(t)(
                                "Enter your email address to request a reset link.",
                                "Escribe tu correo para solicitar un enlace de restablecimiento.",
                            ),
                            status: __props.status,
                        },
                        _attrs,
                    ),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push)
                                _push(
                                    ssrRenderComponent(
                                        unref(Form),
                                        {
                                            action: "/forgot-password",
                                            method: "post",
                                            class: "grid gap-4",
                                        },
                                        {
                                            default: withCtx(({errors, processing}, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    _push(
                                                        ssrRenderComponent(
                                                            AuthField_default,
                                                            {
                                                                name: "email",
                                                                label: unref(t)("Email", "Correo electrónico"),
                                                                type: "email",
                                                                autofill: "email",
                                                                error: errors.email,
                                                            },
                                                            null,
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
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
                                                                            `${ssrInterpolate(unref(t)("Send reset link", "Enviar enlace"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Send reset link", "Enviar enlace"),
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
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(Link),
                                                            {
                                                                href: "/login",
                                                                class: "text-sm font-medium underline underline-offset-4",
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            `${ssrInterpolate(unref(t)("Back to sign in", "Volver al inicio de sesión"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Back to sign in", "Volver al inicio de sesión"),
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
                                                        createVNode(
                                                            AuthField_default,
                                                            {
                                                                name: "email",
                                                                label: unref(t)("Email", "Correo electrónico"),
                                                                type: "email",
                                                                autofill: "email",
                                                                error: errors.email,
                                                            },
                                                            null,
                                                            8,
                                                            ["label", "error"],
                                                        ),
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
                                                                        toDisplayString(unref(t)("Send reset link", "Enviar enlace")),
                                                                        1,
                                                                    ),
                                                                ]),
                                                                _: 1,
                                                            },
                                                            8,
                                                            ["disabled"],
                                                        ),
                                                        createVNode(
                                                            unref(Link),
                                                            {
                                                                href: "/login",
                                                                class: "text-sm font-medium underline underline-offset-4",
                                                            },
                                                            {
                                                                default: withCtx(() => [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)("Back to sign in", "Volver al inicio de sesión"),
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
                            else
                                return [
                                    createVNode(
                                        unref(Form),
                                        {
                                            action: "/forgot-password",
                                            method: "post",
                                            class: "grid gap-4",
                                        },
                                        {
                                            default: withCtx(({errors, processing}) => [
                                                createVNode(
                                                    AuthField_default,
                                                    {
                                                        name: "email",
                                                        label: unref(t)("Email", "Correo electrónico"),
                                                        type: "email",
                                                        autofill: "email",
                                                        error: errors.email,
                                                    },
                                                    null,
                                                    8,
                                                    ["label", "error"],
                                                ),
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
                                                                toDisplayString(unref(t)("Send reset link", "Enviar enlace")),
                                                                1,
                                                            ),
                                                        ]),
                                                        _: 1,
                                                    },
                                                    8,
                                                    ["disabled"],
                                                ),
                                                createVNode(
                                                    unref(Link),
                                                    {
                                                        href: "/login",
                                                        class: "text-sm font-medium underline underline-offset-4",
                                                    },
                                                    {
                                                        default: withCtx(() => [
                                                            createTextVNode(
                                                                toDisplayString(
                                                                    unref(t)("Back to sign in", "Volver al inicio de sesión"),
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
                        }),
                        _: 1,
                    },
                    _parent,
                ),
            );
        };
    },
});
// resources/js/pages/Auth/ForgotPassword.vue
var _sfc_setup = ForgotPassword_vue_vue_type_script_setup_true_lang_default.setup;
ForgotPassword_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Auth/ForgotPassword.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var ForgotPassword_default = ForgotPassword_vue_vue_type_script_setup_true_lang_default;
export {ForgotPassword_default as default};

//# sourceMappingURL=ForgotPassword-DbQRwFyo.js.map
