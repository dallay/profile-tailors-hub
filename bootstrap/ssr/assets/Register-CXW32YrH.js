import {
    createBlock,
    createCommentVNode,
    createTextVNode,
    createVNode,
    defineComponent,
    Fragment,
    mergeProps,
    onMounted,
    openBlock,
    ref,
    toDisplayString,
    unref,
    useSSRContext,
    withCtx,
} from "vue";
import {ssrInterpolate, ssrRenderAttr, ssrRenderComponent} from "vue/server-renderer";
import {Form, Link, router} from "@inertiajs/vue3";
import {t as AuthCard_default} from "./AuthCard-kdHdTTJc.js";
import {t as AuthField_default} from "./AuthField-DeEv5e3r.js";
import {n as message, r as post} from "./workspace-requests-40ahzLnc.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {r as t} from "./locale-BA1VkC-f.js";
// resources/js/pages/Auth/Register.vue?vue&type=script&setup=true&lang.ts
var Register_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Register",
    __ssrInlineRender: true,
    props: {
        registrationOpen: {type: Boolean},
        inviteEmail: {},
        status: {},
        authenticated: {type: Boolean},
        verified: {type: Boolean},
        csrfToken: {},
    },
    setup(__props) {
        const props = __props;
        const inviteToken = ref("");
        const initialized = ref(false);
        const joining = ref(false);
        const joinError = ref("");

        async function acceptInvite() {
            if (joining.value || !props.csrfToken || !inviteToken.value) return;
            joining.value = true;
            joinError.value = "";
            try {
                const result = await post(
                    "/workspaces/invitations/accept",
                    {token: inviteToken.value},
                    props.csrfToken,
                );
                router.visit(result.next ?? "/workspaces");
            } catch (error) {
                joinError.value = message(error);
            } finally {
                joining.value = false;
            }
        }

        onMounted(() => {
            inviteToken.value = new URLSearchParams(window.location.hash.slice(1)).get("invite") ?? "";
            initialized.value = true;
        });
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    AuthCard_default,
                    mergeProps(
                        {
                            title: __props.authenticated
                                ? unref(t)("Workspace invitation", "Invitación al espacio")
                                : unref(t)("Create an account", "Crear una cuenta"),
                            description: unref(t)(
                                "Set up your account to start using your workspace.",
                                "Configura tu cuenta para empezar a usar tu espacio de trabajo.",
                            ),
                            status: __props.status,
                        },
                        _attrs,
                    ),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                if (__props.authenticated) {
                                    _push(`<div class="grid gap-3"${_scopeId}>`);
                                    if (inviteToken.value && __props.verified) {
                                        _push(
                                            `<!--[--><p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Accept this invitation with your verified account.", "Acepta esta invitación con tu cuenta verificada."))}</p>`,
                                        );
                                        if (joinError.value)
                                            _push(
                                                `<p role="alert" class="text-sm text-destructive"${_scopeId}>${ssrInterpolate(joinError.value)}</p>`,
                                            );
                                        else _push(`<!---->`);
                                        _push(
                                            ssrRenderComponent(
                                                unref(Button_default),
                                                {
                                                    disabled: joining.value,
                                                    onClick: acceptInvite,
                                                },
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                            _push(
                                                                `${ssrInterpolate(unref(t)("Accept invitation", "Aceptar invitación"))}`,
                                                            );
                                                        else
                                                            return [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        unref(t)("Accept invitation", "Aceptar invitación"),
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
                                        _push(`<!--]-->`);
                                    } else if (inviteToken.value) {
                                        _push(`<p class="text-sm text-muted-foreground"${_scopeId}>`);
                                        _push(
                                            ssrRenderComponent(
                                                unref(Link),
                                                {
                                                    href: "/verify-email",
                                                    class: "underline",
                                                },
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                            _push(
                                                                `${ssrInterpolate(unref(t)("Verify your email", "Verifica tu correo"))}`,
                                                            );
                                                        else
                                                            return [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        unref(t)("Verify your email", "Verifica tu correo"),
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
                                            `${ssrInterpolate(unref(t)(", then reopen this invitation.", ", luego vuelve a abrir esta invitación."))}</p>`,
                                        );
                                    } else
                                        _push(
                                            ssrRenderComponent(
                                                unref(Link),
                                                {
                                                    href: "/workspaces",
                                                    class: "text-sm underline",
                                                },
                                                {
                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                            _push(
                                                                `${ssrInterpolate(unref(t)("Back to workspaces", "Volver a los espacios"))}`,
                                                            );
                                                        else
                                                            return [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        unref(t)("Back to workspaces", "Volver a los espacios"),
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
                                    _push(`</div>`);
                                } else if (initialized.value && (__props.registrationOpen || inviteToken.value))
                                    _push(
                                        ssrRenderComponent(
                                            unref(Form),
                                            {
                                                action: "/register",
                                                method: "post",
                                                "reset-on-error": ["password", "password_confirmation"],
                                                class: "grid gap-4",
                                            },
                                            {
                                                default: withCtx(({errors, processing}, _push, _parent, _scopeId) => {
                                                    if (_push) {
                                                        if (inviteToken.value)
                                                            _push(
                                                                `<input type="hidden" name="invite_token"${ssrRenderAttr("value", inviteToken.value)}${_scopeId}>`,
                                                            );
                                                        else _push(`<!---->`);
                                                        _push(
                                                            ssrRenderComponent(
                                                                AuthField_default,
                                                                {
                                                                    name: "name",
                                                                    label: unref(t)("Name", "Nombre"),
                                                                    type: "text",
                                                                    autofill: "name",
                                                                    error: errors.name,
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
                                                                    name: "email",
                                                                    label: unref(t)("Email", "Correo electrónico"),
                                                                    type: "email",
                                                                    autofill: "email",
                                                                    error: errors.email,
                                                                    value: __props.inviteEmail,
                                                                    readonly: Boolean(__props.inviteEmail),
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
                                                                    label: unref(t)("Confirm password", "Confirmar contraseña"),
                                                                    type: "password",
                                                                    autofill: "new-password",
                                                                    error: errors.password_confirmation,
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
                                                                                `${ssrInterpolate(processing ? unref(t)("Please wait…", "Espera…") : unref(t)("Create an account", "Crear una cuenta"))}`,
                                                                            );
                                                                        else
                                                                            return [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        processing
                                                                                            ? unref(t)("Please wait…", "Espera…")
                                                                                            : unref(t)("Create an account", "Crear una cuenta"),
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
                                                            inviteToken.value
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "input",
                                                                        {
                                                                            key: 0,
                                                                            type: "hidden",
                                                                            name: "invite_token",
                                                                            value: inviteToken.value,
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["value"],
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            createVNode(
                                                                AuthField_default,
                                                                {
                                                                    name: "name",
                                                                    label: unref(t)("Name", "Nombre"),
                                                                    type: "text",
                                                                    autofill: "name",
                                                                    error: errors.name,
                                                                },
                                                                null,
                                                                8,
                                                                ["label", "error"],
                                                            ),
                                                            createVNode(
                                                                AuthField_default,
                                                                {
                                                                    name: "email",
                                                                    label: unref(t)("Email", "Correo electrónico"),
                                                                    type: "email",
                                                                    autofill: "email",
                                                                    error: errors.email,
                                                                    value: __props.inviteEmail,
                                                                    readonly: Boolean(__props.inviteEmail),
                                                                },
                                                                null,
                                                                8,
                                                                ["label", "error", "value", "readonly"],
                                                            ),
                                                            createVNode(
                                                                AuthField_default,
                                                                {
                                                                    name: "password",
                                                                    label: unref(t)("Password", "Contraseña"),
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
                                                                    label: unref(t)("Confirm password", "Confirmar contraseña"),
                                                                    type: "password",
                                                                    autofill: "new-password",
                                                                    error: errors.password_confirmation,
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
                                                                            key: 1,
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
                                                                                    : unref(t)("Create an account", "Crear una cuenta"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 2,
                                                                },
                                                                1032,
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
                                else if (initialized.value)
                                    _push(
                                        `<p class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Registration is by invitation. Open your invitation link to create an account.", "El registro requiere una invitación. Abre el enlace que recibiste para crear una cuenta."))}</p>`,
                                    );
                                else _push(`<!---->`);
                                if (!__props.authenticated) {
                                    _push(
                                        `<p class="mt-4 text-center text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Already have an account?", "¿Ya tienes una cuenta?"))} `,
                                    );
                                    _push(
                                        ssrRenderComponent(
                                            unref(Link),
                                            {
                                                href: "/login",
                                                class: "font-medium text-foreground underline underline-offset-4",
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push)
                                                        _push(`${ssrInterpolate(unref(t)("Sign in", "Iniciar sesión"))}`);
                                                    else
                                                        return [
                                                            createTextVNode(
                                                                toDisplayString(unref(t)("Sign in", "Iniciar sesión")),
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
                                    if (inviteToken.value)
                                        _push(
                                            `<span${_scopeId}>${ssrInterpolate(unref(t)(", then reopen this invitation.", ", luego vuelve a abrir esta invitación."))}</span>`,
                                        );
                                    else _push(`<!---->`);
                                    _push(`</p>`);
                                } else _push(`<!---->`);
                            } else
                                return [
                                    __props.authenticated
                                        ? (openBlock(),
                                            createBlock(
                                                "div",
                                                {
                                                    key: 0,
                                                    class: "grid gap-3",
                                                },
                                                [
                                                    inviteToken.value && __props.verified
                                                        ? (openBlock(),
                                                            createBlock(
                                                                Fragment,
                                                                {key: 0},
                                                                [
                                                                    createVNode(
                                                                        "p",
                                                                        {class: "text-sm text-muted-foreground"},
                                                                        toDisplayString(
                                                                            unref(t)(
                                                                                "Accept this invitation with your verified account.",
                                                                                "Acepta esta invitación con tu cuenta verificada.",
                                                                            ),
                                                                        ),
                                                                        1,
                                                                    ),
                                                                    joinError.value
                                                                        ? (openBlock(),
                                                                            createBlock(
                                                                                "p",
                                                                                {
                                                                                    key: 0,
                                                                                    role: "alert",
                                                                                    class: "text-sm text-destructive",
                                                                                },
                                                                                toDisplayString(joinError.value),
                                                                                1,
                                                                            ))
                                                                        : createCommentVNode("", true),
                                                                    createVNode(
                                                                        unref(Button_default),
                                                                        {
                                                                            disabled: joining.value,
                                                                            onClick: acceptInvite,
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("Accept invitation", "Aceptar invitación"),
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
                                                                64,
                                                            ))
                                                        : inviteToken.value
                                                            ? (openBlock(),
                                                                createBlock(
                                                                    "p",
                                                                    {
                                                                        key: 1,
                                                                        class: "text-sm text-muted-foreground",
                                                                    },
                                                                    [
                                                                        createVNode(
                                                                            unref(Link),
                                                                            {
                                                                                href: "/verify-email",
                                                                                class: "underline",
                                                                            },
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("Verify your email", "Verifica tu correo"),
                                                                                        ),
                                                                                        1,
                                                                                    ),
                                                                                ]),
                                                                                _: 1,
                                                                            },
                                                                        ),
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)(
                                                                                    ", then reopen this invitation.",
                                                                                    ", luego vuelve a abrir esta invitación.",
                                                                                ),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ],
                                                                ))
                                                            : (openBlock(),
                                                                createBlock(
                                                                    unref(Link),
                                                                    {
                                                                        key: 2,
                                                                        href: "/workspaces",
                                                                        class: "text-sm underline",
                                                                    },
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)("Back to workspaces", "Volver a los espacios"),
                                                                                ),
                                                                                1,
                                                                            ),
                                                                        ]),
                                                                        _: 1,
                                                                    },
                                                                )),
                                                ],
                                            ))
                                        : initialized.value && (__props.registrationOpen || inviteToken.value)
                                            ? (openBlock(),
                                                createBlock(
                                                    unref(Form),
                                                    {
                                                        key: 1,
                                                        action: "/register",
                                                        method: "post",
                                                        "reset-on-error": ["password", "password_confirmation"],
                                                        class: "grid gap-4",
                                                    },
                                                    {
                                                        default: withCtx(({errors, processing}) => [
                                                            inviteToken.value
                                                                ? (openBlock(),
                                                                    createBlock(
                                                                        "input",
                                                                        {
                                                                            key: 0,
                                                                            type: "hidden",
                                                                            name: "invite_token",
                                                                            value: inviteToken.value,
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["value"],
                                                                    ))
                                                                : createCommentVNode("", true),
                                                            createVNode(
                                                                AuthField_default,
                                                                {
                                                                    name: "name",
                                                                    label: unref(t)("Name", "Nombre"),
                                                                    type: "text",
                                                                    autofill: "name",
                                                                    error: errors.name,
                                                                },
                                                                null,
                                                                8,
                                                                ["label", "error"],
                                                            ),
                                                            createVNode(
                                                                AuthField_default,
                                                                {
                                                                    name: "email",
                                                                    label: unref(t)("Email", "Correo electrónico"),
                                                                    type: "email",
                                                                    autofill: "email",
                                                                    error: errors.email,
                                                                    value: __props.inviteEmail,
                                                                    readonly: Boolean(__props.inviteEmail),
                                                                },
                                                                null,
                                                                8,
                                                                ["label", "error", "value", "readonly"],
                                                            ),
                                                            createVNode(
                                                                AuthField_default,
                                                                {
                                                                    name: "password",
                                                                    label: unref(t)("Password", "Contraseña"),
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
                                                                    label: unref(t)("Confirm password", "Confirmar contraseña"),
                                                                    type: "password",
                                                                    autofill: "new-password",
                                                                    error: errors.password_confirmation,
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
                                                                            key: 1,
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
                                                                                    : unref(t)("Create an account", "Crear una cuenta"),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 2,
                                                                },
                                                                1032,
                                                                ["disabled"],
                                                            ),
                                                        ]),
                                                        _: 1,
                                                    },
                                                ))
                                            : initialized.value
                                                ? (openBlock(),
                                                    createBlock(
                                                        "p",
                                                        {
                                                            key: 2,
                                                            class: "text-sm text-muted-foreground",
                                                        },
                                                        toDisplayString(
                                                            unref(t)(
                                                                "Registration is by invitation. Open your invitation link to create an account.",
                                                                "El registro requiere una invitación. Abre el enlace que recibiste para crear una cuenta.",
                                                            ),
                                                        ),
                                                        1,
                                                    ))
                                                : createCommentVNode("", true),
                                    !__props.authenticated
                                        ? (openBlock(),
                                            createBlock(
                                                "p",
                                                {
                                                    key: 3,
                                                    class: "mt-4 text-center text-sm text-muted-foreground",
                                                },
                                                [
                                                    createTextVNode(
                                                        toDisplayString(
                                                            unref(t)("Already have an account?", "¿Ya tienes una cuenta?"),
                                                        ) + " ",
                                                        1,
                                                    ),
                                                    createVNode(
                                                        unref(Link),
                                                        {
                                                            href: "/login",
                                                            class: "font-medium text-foreground underline underline-offset-4",
                                                        },
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(
                                                                    toDisplayString(unref(t)("Sign in", "Iniciar sesión")),
                                                                    1,
                                                                ),
                                                            ]),
                                                            _: 1,
                                                        },
                                                    ),
                                                    inviteToken.value
                                                        ? (openBlock(),
                                                            createBlock(
                                                                "span",
                                                                {key: 0},
                                                                toDisplayString(
                                                                    unref(t)(
                                                                        ", then reopen this invitation.",
                                                                        ", luego vuelve a abrir esta invitación.",
                                                                    ),
                                                                ),
                                                                1,
                                                            ))
                                                        : createCommentVNode("", true),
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
// resources/js/pages/Auth/Register.vue
var _sfc_setup = Register_vue_vue_type_script_setup_true_lang_default.setup;
Register_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/pages/Auth/Register.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Register_default = Register_vue_vue_type_script_setup_true_lang_default;
export {Register_default as default};

//# sourceMappingURL=Register-CXW32YrH.js.map
