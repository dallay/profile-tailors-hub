import {
    computed,
    createBlock,
    createCommentVNode,
    createTextVNode,
    createVNode,
    defineComponent,
    openBlock,
    renderSlot,
    toDisplayString,
    unref,
    useSSRContext,
    withCtx,
} from "vue";
import {ssrInterpolate, ssrRenderComponent, ssrRenderSlot} from "vue/server-renderer";
import {Head, usePage} from "@inertiajs/vue3";
import {
    a as CardContent_default,
    i as CardDescription_default,
    n as CardHeader_default,
    s as Card_default,
    t as CardTitle_default,
} from "./card-B8FGPQNu.js";
import {t as escapeHeadText} from "./head-text-CjzcJYet.js";
// resources/js/components/auth/AuthCard.vue?vue&type=script&setup=true&lang.ts
var AuthCard_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "AuthCard",
    __ssrInlineRender: true,
    props: {
        title: {},
        description: {},
        status: {},
    },
    setup(__props) {
        const props = __props;
        const page = usePage();
        const notice = computed(() =>
            typeof page.flash?.status === "string" ? page.flash.status : props.status,
        );
        return (_ctx, _push, _parent, _attrs) => {
            _push(`<!--[-->`);
            _push(
                ssrRenderComponent(
                    unref(Head),
                    null,
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push)
                                _push(
                                    `<title${_scopeId}>${ssrInterpolate(unref(escapeHeadText)(__props.title))}</title>`,
                                );
                            else
                                return [
                                    createVNode(
                                        "title",
                                        null,
                                        toDisplayString(unref(escapeHeadText)(__props.title)),
                                        1,
                                    ),
                                ];
                        }),
                        _: 1,
                    },
                    _parent,
                ),
            );
            _push(`<main class="flex min-h-svh items-center justify-center bg-muted/40 p-4 sm:p-8">`);
            _push(
                ssrRenderComponent(
                    unref(Card_default),
                    {class: "w-full max-w-sm"},
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    ssrRenderComponent(
                                        unref(CardHeader_default),
                                        null,
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(CardTitle_default),
                                                            null,
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            `<h1 class="text-xl"${_scopeId}>${ssrInterpolate(__props.title)}</h1>`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createVNode(
                                                                                "h1",
                                                                                {class: "text-xl"},
                                                                                toDisplayString(__props.title),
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
                                                        ssrRenderComponent(
                                                            unref(CardDescription_default),
                                                            null,
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push) _push(`${ssrInterpolate(__props.description)}`);
                                                                    else
                                                                        return [
                                                                            createTextVNode(toDisplayString(__props.description), 1),
                                                                        ];
                                                                }),
                                                                _: 1,
                                                            },
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
                                                } else
                                                    return [
                                                        createVNode(unref(CardTitle_default), null, {
                                                            default: withCtx(() => [
                                                                createVNode(
                                                                    "h1",
                                                                    {class: "text-xl"},
                                                                    toDisplayString(__props.title),
                                                                    1,
                                                                ),
                                                            ]),
                                                            _: 1,
                                                        }),
                                                        createVNode(unref(CardDescription_default), null, {
                                                            default: withCtx(() => [
                                                                createTextVNode(toDisplayString(__props.description), 1),
                                                            ]),
                                                            _: 1,
                                                        }),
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
                                        unref(CardContent_default),
                                        null,
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    if (notice.value)
                                                        _push(
                                                            `<output class="mb-4 block text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(notice.value)}</output>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                                                } else
                                                    return [
                                                        notice.value
                                                            ? (openBlock(),
                                                                createBlock(
                                                                    "output",
                                                                    {
                                                                        key: 0,
                                                                        class: "mb-4 block text-sm text-muted-foreground",
                                                                    },
                                                                    toDisplayString(notice.value),
                                                                    1,
                                                                ))
                                                            : createCommentVNode("", true),
                                                        renderSlot(_ctx.$slots, "default"),
                                                    ];
                                            }),
                                            _: 3,
                                        },
                                        _parent,
                                        _scopeId,
                                    ),
                                );
                            } else
                                return [
                                    createVNode(unref(CardHeader_default), null, {
                                        default: withCtx(() => [
                                            createVNode(unref(CardTitle_default), null, {
                                                default: withCtx(() => [
                                                    createVNode(
                                                        "h1",
                                                        {class: "text-xl"},
                                                        toDisplayString(__props.title),
                                                        1,
                                                    ),
                                                ]),
                                                _: 1,
                                            }),
                                            createVNode(unref(CardDescription_default), null, {
                                                default: withCtx(() => [
                                                    createTextVNode(toDisplayString(__props.description), 1),
                                                ]),
                                                _: 1,
                                            }),
                                        ]),
                                        _: 1,
                                    }),
                                    createVNode(unref(CardContent_default), null, {
                                        default: withCtx(() => [
                                            notice.value
                                                ? (openBlock(),
                                                    createBlock(
                                                        "output",
                                                        {
                                                            key: 0,
                                                            class: "mb-4 block text-sm text-muted-foreground",
                                                        },
                                                        toDisplayString(notice.value),
                                                        1,
                                                    ))
                                                : createCommentVNode("", true),
                                            renderSlot(_ctx.$slots, "default"),
                                        ]),
                                        _: 3,
                                    }),
                                ];
                        }),
                        _: 3,
                    },
                    _parent,
                ),
            );
            _push(`</main><!--]-->`);
        };
    },
});
// resources/js/components/auth/AuthCard.vue
var _sfc_setup = AuthCard_vue_vue_type_script_setup_true_lang_default.setup;
AuthCard_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/auth/AuthCard.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var AuthCard_default = AuthCard_vue_vue_type_script_setup_true_lang_default;
export {AuthCard_default as t};

//# sourceMappingURL=AuthCard-kdHdTTJc.js.map
