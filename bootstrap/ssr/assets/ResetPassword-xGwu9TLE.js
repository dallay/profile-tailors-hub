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
import {ssrInterpolate, ssrRenderAttr, ssrRenderComponent} from "vue/server-renderer";
import {Form, Link} from "@inertiajs/vue3";
import {t as AuthCard_default} from "./AuthCard-kdHdTTJc.js";
import {t as AuthField_default} from "./AuthField-DeEv5e3r.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Auth/ResetPassword.vue?vue&type=script&setup=true&lang.ts
var ResetPassword_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "ResetPassword",
    __ssrInlineRender: true,
    props: {
        email: {},
        token: {},
        status: {},
    },
    setup(__props) {
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    AuthCard_default,
                    mergeProps(
                        {
                            title: unref(t)("Set a new password", "Establece una contraseña nueva"),
                            description: unref(t)(
                                "Use a new password for this account.",
                                "Usa una contraseña nueva para esta cuenta.",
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
                                            action: "/reset-password",
                                            method: "post",
                                            "reset-on-error": ["password", "password_confirmation"],
                                            class: "grid gap-4",
                                        },
                                        {
                                            default: withCtx(({errors, processing}, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    _push(
                                                        `<input type="hidden" name="token"${ssrRenderAttr("value", __props.token)}${_scopeId}>`,
                                                    );
                                                    _push(
                                                        ssrRenderComponent(
                                                            AuthField_default,
                                                            {
                                                                name: "email",
                                                                label: unref(t)("Email", "Correo electrónico"),
                                                                type: "email",
                                                                autofill: "email",
                                                                value: __props.email,
                                                                error: errors.email,
                                                            },
                                                            null,
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
                                                    _push(
                                                        ssrRenderComponent(
                                                            AuthField_default,
                                                            {
                                                                name: "password",
                                                                label: unref(t)("New password", "Contraseña nueva"),
                                                                type: "password",
                                                                autofill: "new-password",
                                                                error: errors.password,
                                                            },
                                                            null,
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
                                                    _push(
                                                        ssrRenderComponent(
                                                            AuthField_default,
                                                            {
                                                                name: "password_confirmation",
                                                                label: unref(t)(
                                                                    "Confirm new password",
                                                                    "Confirma la contraseña nueva",
                                                                ),
                                                                type: "password",
                                                                autofill: "new-password",
                                                                error: errors.password_confirmation,
                                                            },
                                                            null,
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
                                                    if (errors.token || errors.form)
                                                        _push(
                                                            `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(errors.token || errors.form)}</p>`,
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
                                                                            `${ssrInterpolate(unref(t)("Save new password", "Guardar contraseña nueva"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Save new password", "Guardar contraseña nueva"),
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
                                                            "input",
                                                            {
                                                                type: "hidden",
                                                                name: "token",
                                                                value: __props.token,
                                                            },
                                                            null,
                                                            8,
                                                            ["value"],
                                                        ),
                                                        createVNode(
                                                            AuthField_default,
                                                            {
                                                                name: "email",
                                                                label: unref(t)("Email", "Correo electrónico"),
                                                                type: "email",
                                                                autofill: "email",
                                                                value: __props.email,
                                                                error: errors.email,
                                                            },
                                                            null,
                                                            8,
                                                            ["label", "value", "error"],
                                                        ),
                                                        createVNode(
                                                            AuthField_default,
                                                            {
                                                                name: "password",
                                                                label: unref(t)("New password", "Contraseña nueva"),
                                                                type: "password",
                                                                autofill: "new-password",
                                                                error: errors.password,
                                                            },
                                                            null,
                                                            8,
                                                            ["label", "error"],
                                                        ),
                                                        createVNode(
                                                            AuthField_default,
                                                            {
                                                                name: "password_confirmation",
                                                                label: unref(t)(
                                                                    "Confirm new password",
                                                                    "Confirma la contraseña nueva",
                                                                ),
                                                                type: "password",
                                                                autofill: "new-password",
                                                                error: errors.password_confirmation,
                                                            },
                                                            null,
                                                            8,
                                                            ["label", "error"],
                                                        ),
                                                        errors.token || errors.form
                                                            ? (openBlock(),
                                                                createBlock(
                                                                    "p",
                                                                    {
                                                                        key: 0,
                                                                        role: "alert",
                                                                        class: "text-sm text-destructive",
                                                                    },
                                                                    toDisplayString(errors.token || errors.form),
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
                                                                            unref(t)("Save new password", "Guardar contraseña nueva"),
                                                                        ),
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
                                            action: "/reset-password",
                                            method: "post",
                                            "reset-on-error": ["password", "password_confirmation"],
                                            class: "grid gap-4",
                                        },
                                        {
                                            default: withCtx(({errors, processing}) => [
                                                createVNode(
                                                    "input",
                                                    {
                                                        type: "hidden",
                                                        name: "token",
                                                        value: __props.token,
                                                    },
                                                    null,
                                                    8,
                                                    ["value"],
                                                ),
                                                createVNode(
                                                    AuthField_default,
                                                    {
                                                        name: "email",
                                                        label: unref(t)("Email", "Correo electrónico"),
                                                        type: "email",
                                                        autofill: "email",
                                                        value: __props.email,
                                                        error: errors.email,
                                                    },
                                                    null,
                                                    8,
                                                    ["label", "value", "error"],
                                                ),
                                                createVNode(
                                                    AuthField_default,
                                                    {
                                                        name: "password",
                                                        label: unref(t)("New password", "Contraseña nueva"),
                                                        type: "password",
                                                        autofill: "new-password",
                                                        error: errors.password,
                                                    },
                                                    null,
                                                    8,
                                                    ["label", "error"],
                                                ),
                                                createVNode(
                                                    AuthField_default,
                                                    {
                                                        name: "password_confirmation",
                                                        label: unref(t)("Confirm new password", "Confirma la contraseña nueva"),
                                                        type: "password",
                                                        autofill: "new-password",
                                                        error: errors.password_confirmation,
                                                    },
                                                    null,
                                                    8,
                                                    ["label", "error"],
                                                ),
                                                errors.token || errors.form
                                                    ? (openBlock(),
                                                        createBlock(
                                                            "p",
                                                            {
                                                                key: 0,
                                                                role: "alert",
                                                                class: "text-sm text-destructive",
                                                            },
                                                            toDisplayString(errors.token || errors.form),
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
                                                                    unref(t)("Save new password", "Guardar contraseña nueva"),
                                                                ),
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
// resources/js/pages/Auth/ResetPassword.vue
var _sfc_setup = ResetPassword_vue_vue_type_script_setup_true_lang_default.setup;
ResetPassword_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Auth/ResetPassword.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var ResetPassword_default = ResetPassword_vue_vue_type_script_setup_true_lang_default;
export {ResetPassword_default as default};

//# sourceMappingURL=ResetPassword-xGwu9TLE.js.map
