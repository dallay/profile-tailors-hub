import {cva} from "class-variance-authority";
import {defineComponent, mergeProps, renderSlot, unref, useSSRContext, withCtx} from "vue";
import {ssrRenderComponent, ssrRenderSlot} from "vue/server-renderer";
import {reactiveOmit} from "@vueuse/core";
import {cn} from "cn";
import {Primitive} from "reka-ui";
// resources/js/components/ui/badge/Badge.vue?vue&type=script&setup=true&lang.ts
var Badge_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Badge",
    __ssrInlineRender: true,
    props: {
        asChild: {type: Boolean},
        as: {type: [String, Object, Function]},
        variant: {},
        class: {type: [Boolean, null, String, Object, Array]},
    },
    setup(__props) {
        const props = __props;
        const delegatedProps = reactiveOmit(props, "class");
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    unref(Primitive),
                    mergeProps(
                        {
                            "data-slot": "badge",
                            "data-variant": __props.variant,
                            class: unref(cn)(unref(badgeVariants)({variant: __props.variant}), props.class),
                        },
                        unref(delegatedProps),
                        _attrs,
                    ),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                            else return [renderSlot(_ctx.$slots, "default")];
                        }),
                        _: 3,
                    },
                    _parent,
                ),
            );
        };
    },
});
// resources/js/components/ui/badge/Badge.vue
var _sfc_setup = Badge_vue_vue_type_script_setup_true_lang_default.setup;
Badge_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/ui/badge/Badge.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Badge_default = Badge_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/badge/index.ts
var badgeVariants = cva(
    "h-5 gap-1 rounded-4xl border border-transparent px-2 py-0.5 text-xs font-medium transition-all has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&>svg]:size-3! group/badge inline-flex w-fit shrink-0 items-center justify-center overflow-hidden whitespace-nowrap focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 [&>svg]:pointer-events-none",
    {
        variants: {
            variant: {
                default: "bg-primary text-primary-foreground [a]:hover:bg-primary/80",
                secondary: "bg-secondary text-secondary-foreground [a]:hover:bg-secondary/80",
                destructive:
                    "bg-destructive/10 [a]:hover:bg-destructive/20 focus-visible:ring-destructive/20 dark:focus-visible:ring-destructive/40 text-destructive dark:bg-destructive/20",
                outline: "border-border text-foreground [a]:hover:bg-muted [a]:hover:text-muted-foreground",
                ghost: "hover:bg-muted hover:text-muted-foreground dark:hover:bg-muted/50",
                link: "text-primary underline-offset-4 hover:underline",
            },
        },
        defaultVariants: {variant: "default"},
    },
);
export {Badge_default as t};

//# sourceMappingURL=badge-7rz90_qd.js.map
