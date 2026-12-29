import {cva} from "class-variance-authority";
import {defineComponent, mergeProps, unref, useSSRContext} from "vue";
import {ssrRenderAttrs, ssrRenderSlot} from "vue/server-renderer";
import {cn} from "cn";
// resources/js/components/ui/empty/Empty.vue?vue&type=script&setup=true&lang.ts
var Empty_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Empty",
    __ssrInlineRender: true,
    props: {class: {type: [Boolean, null, String, Object, Array]}},
    setup(__props) {
        const props = __props;
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<div${ssrRenderAttrs(
                    mergeProps(
                        {
                            "data-slot": "empty",
                            class: unref(cn)(
                                "gap-4 rounded-xl border-dashed p-6 flex w-full min-w-0 flex-1 flex-col items-center justify-center text-center text-balance",
                                props.class,
                            ),
                        },
                        _attrs,
                    ),
                )}>`,
            );
            ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
            _push(`</div>`);
        };
    },
});
// resources/js/components/ui/empty/Empty.vue
var _sfc_setup$5 = Empty_vue_vue_type_script_setup_true_lang_default.setup;
Empty_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/ui/empty/Empty.vue",
    );
    return _sfc_setup$5 ? _sfc_setup$5(props, ctx) : void 0;
};
var Empty_default = Empty_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/empty/EmptyContent.vue?vue&type=script&setup=true&lang.ts
var EmptyContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "EmptyContent",
    __ssrInlineRender: true,
    props: {class: {type: [Boolean, null, String, Object, Array]}},
    setup(__props) {
        const props = __props;
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<div${ssrRenderAttrs(
                    mergeProps(
                        {
                            "data-slot": "empty-content",
                            class: unref(cn)(
                                "gap-2.5 text-sm flex w-full max-w-sm min-w-0 flex-col items-center text-balance",
                                props.class,
                            ),
                        },
                        _attrs,
                    ),
                )}>`,
            );
            ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
            _push(`</div>`);
        };
    },
});
// resources/js/components/ui/empty/EmptyContent.vue
var _sfc_setup$4 = EmptyContent_vue_vue_type_script_setup_true_lang_default.setup;
EmptyContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/ui/empty/EmptyContent.vue",
    );
    return _sfc_setup$4 ? _sfc_setup$4(props, ctx) : void 0;
};
// resources/js/components/ui/empty/EmptyDescription.vue?vue&type=script&setup=true&lang.ts
var EmptyDescription_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "EmptyDescription",
    __ssrInlineRender: true,
    props: {class: {type: [Boolean, null, String, Object, Array]}},
    setup(__props) {
        const props = __props;
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<p${ssrRenderAttrs(
                    mergeProps(
                        {
                            "data-slot": "empty-description",
                            class: unref(cn)(
                                "text-sm/relaxed text-muted-foreground [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary",
                                props.class,
                            ),
                        },
                        _attrs,
                    ),
                )}>`,
            );
            ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
            _push(`</p>`);
        };
    },
});
// resources/js/components/ui/empty/EmptyDescription.vue
var _sfc_setup$3 = EmptyDescription_vue_vue_type_script_setup_true_lang_default.setup;
EmptyDescription_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/ui/empty/EmptyDescription.vue",
    );
    return _sfc_setup$3 ? _sfc_setup$3(props, ctx) : void 0;
};
var EmptyDescription_default = EmptyDescription_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/empty/EmptyHeader.vue?vue&type=script&setup=true&lang.ts
var EmptyHeader_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "EmptyHeader",
    __ssrInlineRender: true,
    props: {class: {type: [Boolean, null, String, Object, Array]}},
    setup(__props) {
        const props = __props;
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<div${ssrRenderAttrs(
                    mergeProps(
                        {
                            "data-slot": "empty-header",
                            class: unref(cn)("gap-2 flex max-w-sm flex-col items-center", props.class),
                        },
                        _attrs,
                    ),
                )}>`,
            );
            ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
            _push(`</div>`);
        };
    },
});
// resources/js/components/ui/empty/EmptyHeader.vue
var _sfc_setup$2 = EmptyHeader_vue_vue_type_script_setup_true_lang_default.setup;
EmptyHeader_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/ui/empty/EmptyHeader.vue",
    );
    return _sfc_setup$2 ? _sfc_setup$2(props, ctx) : void 0;
};
var EmptyHeader_default = EmptyHeader_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/empty/EmptyMedia.vue?vue&type=script&setup=true&lang.ts
var EmptyMedia_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "EmptyMedia",
    __ssrInlineRender: true,
    props: {
        class: {type: [Boolean, null, String, Object, Array]},
        variant: {default: "default"},
    },
    setup(__props) {
        const props = __props;
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<div${ssrRenderAttrs(
                    mergeProps(
                        {
                            "data-slot": "empty-icon",
                            "data-variant": __props.variant,
                            class: unref(cn)(
                                unref(emptyMediaVariants)({variant: __props.variant}),
                                props.class,
                            ),
                        },
                        _attrs,
                    ),
                )}>`,
            );
            ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
            _push(`</div>`);
        };
    },
});
// resources/js/components/ui/empty/EmptyMedia.vue
var _sfc_setup$1 = EmptyMedia_vue_vue_type_script_setup_true_lang_default.setup;
EmptyMedia_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/ui/empty/EmptyMedia.vue",
    );
    return _sfc_setup$1 ? _sfc_setup$1(props, ctx) : void 0;
};
var EmptyMedia_default = EmptyMedia_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/empty/EmptyTitle.vue?vue&type=script&setup=true&lang.ts
var EmptyTitle_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "EmptyTitle",
    __ssrInlineRender: true,
    props: {class: {type: [Boolean, null, String, Object, Array]}},
    setup(__props) {
        const props = __props;
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<div${ssrRenderAttrs(
                    mergeProps(
                        {
                            "data-slot": "empty-title",
                            class: unref(cn)("text-sm font-medium tracking-tight cn-font-heading", props.class),
                        },
                        _attrs,
                    ),
                )}>`,
            );
            ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
            _push(`</div>`);
        };
    },
});
// resources/js/components/ui/empty/EmptyTitle.vue
var _sfc_setup = EmptyTitle_vue_vue_type_script_setup_true_lang_default.setup;
EmptyTitle_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/ui/empty/EmptyTitle.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var EmptyTitle_default = EmptyTitle_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/empty/index.ts
var emptyMediaVariants = cva(
    "mb-2 flex shrink-0 items-center justify-center [&_svg]:pointer-events-none [&_svg]:shrink-0",
    {
        variants: {
            variant: {
                default: "bg-transparent",
                icon: "bg-muted text-foreground flex size-8 shrink-0 items-center justify-center rounded-lg [&_svg:not([class*=size-])]:size-4",
            },
        },
        defaultVariants: {variant: "default"},
    },
);
export {
    Empty_default as a,
    EmptyDescription_default as i,
    EmptyMedia_default as n,
    EmptyHeader_default as r,
    EmptyTitle_default as t,
};

//# sourceMappingURL=empty-b5aHQr8O.js.map
