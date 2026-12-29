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
import {Form, Link} from "@inertiajs/vue3";
import {t as AuthCard_default} from "./AuthCard-kdHdTTJc.js";
import {t as AuthField_default} from "./AuthField-DeEv5e3r.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Auth/Login.vue?vue&type=script&setup=true&lang.ts
var Login_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Login",
    __ssrInlineRender: true,
    props: {
        registrationOpen: {type: Boolean},
        status: {},
    },
    setup(__props) {
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    AuthCard_default,
                    mergeProps(
                        {
                            title: unref(t)("Sign in", "Iniciar sesión"),
                            description: unref(t)(
                                "Enter your email and password to access your workspaces.",
                                "Escribe tu correo y contraseña para acceder a tus espacios de trabajo.",
                            ),
                            status: __props.status,
                        },
                        _attrs,
                    ),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    ssrRenderComponent(
                                        unref(Form),
                                        {
                                            action: "/login",
                                            method: "post",
                                            "reset-on-error": ["password"],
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
                                                            AuthField_default,
                                                            {
                                                                name: "password",
                                                                label: unref(t)("Password", "Contraseña"),
                                                                type: "password",
                                                                autofill: "current-password",
                                                                error: errors.password,
                                                            },
                                                            null,
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
                                                    if (errors.form)
                                                        _push(
                                                            `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(errors.form)}</p>`,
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
                                                                            `${ssrInterpolate(processing ? unref(t)("Please wait…", "Espera…") : unref(t)("Sign in", "Iniciar sesión"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    processing
                                                                                        ? unref(t)("Please wait…", "Espera…")
                                                                                        : unref(t)("Sign in", "Iniciar sesión"),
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
                                                                href: "/forgot-password",
                                                                class: "text-sm font-medium underline underline-offset-4",
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            `${ssrInterpolate(unref(t)("Forgot your password?", "¿Olvidaste tu contraseña?"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "Forgot your password?",
                                                                                        "¿Olvidaste tu contraseña?",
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
                                                            AuthField_default,
                                                            {
                                                                name: "password",
                                                                label: unref(t)("Password", "Contraseña"),
                                                                type: "password",
                                                                autofill: "current-password",
                                                                error: errors.password,
                                                            },
                                                            null,
                                                            8,
                                                            ["label", "error"],
                                                        ),
                                                        errors.form
                                                            ? (openBlock(),
                                                                createBlock(
                                                                    "p",
                                                                    {
                                                                        key: 0,
                                                                        role: "alert",
                                                                        class: "text-sm text-destructive",
                                                                    },
                                                                    toDisplayString(errors.form),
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
                                                                            processing
                                                                                ? unref(t)("Please wait…", "Espera…")
                                                                                : unref(t)("Sign in", "Iniciar sesión"),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                ]),
                                                                _: 2,
                                                            },
                                                            1032,
                                                            ["disabled"],
                                                        ),
                                                        createVNode(
                                                            unref(Link),
                                                            {
                                                                href: "/forgot-password",
                                                                class: "text-sm font-medium underline underline-offset-4",
                                                            },
                                                            {
                                                                default: withCtx(() => [
                                                                    createTextVNode(
                                                                        toDisplayString(
                                                                            unref(t)(
                                                                                "Forgot your password?",
                                                                                "¿Olvidaste tu contraseña?",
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
                                if (__props.registrationOpen) {
                                    _push(
                                        `<p class="mt-4 text-center text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("New here?", "¿Eres nuevo?"))} `,
                                    );
                                    _push(
                                        ssrRenderComponent(
                                            unref(Link),
                                            {
                                                href: "/register",
                                                class: "font-medium text-foreground underline underline-offset-4",
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(
                                                            `${ssrInterpolate(unref(t)("Create an account", "Crear una cuenta"))}`,
                                                        );
                                                    else
                                                        return [
                                                            createTextVNode(
                                                                toDisplayString(unref(t)("Create an account", "Crear una cuenta")),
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
                                    _push(`</p>`);
                                } else _push(`<!---->`);
                            } else
                                return [
                                    createVNode(
                                        unref(Form),
                                        {
                                            action: "/login",
                                            method: "post",
                                            "reset-on-error": ["password"],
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
                                                    AuthField_default,
                                                    {
                                                        name: "password",
                                                        label: unref(t)("Password", "Contraseña"),
                                                        type: "password",
                                                        autofill: "current-password",
                                                        error: errors.password,
                                                    },
                                                    null,
                                                    8,
                                                    ["label", "error"],
                                                ),
                                                errors.form
                                                    ? (openBlock(),
                                                        createBlock(
                                                            "p",
                                                            {
                                                                key: 0,
                                                                role: "alert",
                                                                class: "text-sm text-destructive",
                                                            },
                                                            toDisplayString(errors.form),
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
                                                                    processing
                                                                        ? unref(t)("Please wait…", "Espera…")
                                                                        : unref(t)("Sign in", "Iniciar sesión"),
                                                                ),
                                                                1,
                                                            ),
                                                        ]),
                                                        _: 2,
                                                    },
                                                    1032,
                                                    ["disabled"],
                                                ),
                                                createVNode(
                                                    unref(Link),
                                                    {
                                                        href: "/forgot-password",
                                                        class: "text-sm font-medium underline underline-offset-4",
                                                    },
                                                    {
                                                        default: withCtx(() => [
                                                            createTextVNode(
                                                                toDisplayString(
                                                                    unref(t)("Forgot your password?", "¿Olvidaste tu contraseña?"),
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
                                    __props.registrationOpen
                                        ? (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 0,
                                                    class: "mt-4 text-center text-sm text-muted-foreground",
                                                },
                                                [
                                                    createTextVNode(
                                                        toDisplayString(unref(t)("New here?", "¿Eres nuevo?")) + " ",
                                                        1,
                                                    ),
                                                    createVNode(
                                                        unref(Link),
                                                        {
                                                            href: "/register",
                                                            class: "font-medium text-foreground underline underline-offset-4",
                                                        },
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        unref(t)("Create an account", "Crear una cuenta"),
                                                                    ),
                                                                    1,
                                                                ),
                                                            ]),
                                                            _: 1,
                                                        },
                                                    ),
                                                ],
                                            ))
                                        : createCommentVNode("", true),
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
// resources/js/pages/Auth/Login.vue
var _sfc_setup = Login_vue_vue_type_script_setup_true_lang_default.setup;
Login_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Auth/Login.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Login_default = Login_vue_vue_type_script_setup_true_lang_default;
export {Login_default as default};

//# sourceMappingURL=Login-BTbx6xt9.js.map
