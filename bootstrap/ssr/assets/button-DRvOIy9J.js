import {cva} from "class-variance-authority";
import {defineComponent, mergeProps, renderSlot, unref, useSSRContext, withCtx} from "vue";
import {ssrRenderComponent, ssrRenderSlot} from "vue/server-renderer";
import {cn} from "cn";
import {Primitive} from "reka-ui";
// resources/js/components/ui/button/Button.vue?vue&type=script&setup=true&lang.ts
var Button_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "Button",
    __ssrInlineRender: true,
    props: {
        variant: {},
        size: {},
        class: {type: [Boolean, null, String, Object, Array]},
        asChild: {type: Boolean},
        as: {
            type: [String, Object, Function],
            default: "button",
        },
    },
    setup(__props) {
        const props = __props;
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    unref(Primitive),
                    mergeProps(
                        {
                            "data-slot": "button",
                            "data-variant": __props.variant,
                            "data-size": __props.size,
                            as: __props.as,
                            "as-child": __props.asChild,
                            class: unref(cn)(
                                unref(buttonVariants)({
                                    variant: __props.variant,
                                    size: __props.size,
                                }),
                                props.class,
                            ),
                        },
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
// resources/js/components/ui/button/Button.vue
var _sfc_setup = Button_vue_vue_type_script_setup_true_lang_default.setup;
Button_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/ui/button/Button.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var Button_default = Button_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/button/index.ts
var buttonVariants = cva(
    "focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 rounded-lg border border-transparent bg-clip-padding text-sm font-medium focus-visible:ring-3 aria-invalid:ring-3 active:not-aria-[haspopup]:translate-y-px [&_svg:not([class*=size-])]:size-4 group/button inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-all outline-none select-none disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
    {
        variants: {
            variant: {
                default: "bg-primary text-primary-foreground [a]:hover:bg-primary/80",
                outline:
                    "border-border bg-background hover:bg-muted hover:text-foreground dark:bg-input/30 dark:border-input dark:hover:bg-input/50 aria-expanded:bg-muted aria-expanded:text-foreground",
                secondary:
                    "bg-secondary text-secondary-foreground hover:bg-secondary/80 aria-expanded:bg-secondary aria-expanded:text-secondary-foreground",
                ghost:
                    "hover:bg-muted hover:text-foreground dark:hover:bg-muted/50 aria-expanded:bg-muted aria-expanded:text-foreground",
                destructive:
                    "bg-destructive/10 hover:bg-destructive/20 focus-visible:ring-destructive/20 dark:focus-visible:ring-destructive/40 dark:bg-destructive/20 text-destructive focus-visible:border-destructive/40 dark:hover:bg-destructive/30",
                link: "text-primary underline-offset-4 hover:underline",
            },
            size: {
                default:
                    "h-8 gap-1.5 px-2.5 has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2",
                xs: "h-6 gap-1 rounded-[min(var(--radius-md),10px)] px-2 text-xs in-data-[slot=button-group]:rounded-lg has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&_svg:not([class*=size-])]:size-3",
                sm: "h-7 gap-1 rounded-[min(var(--radius-md),12px)] px-2.5 text-[0.8rem] in-data-[slot=button-group]:rounded-lg has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&_svg:not([class*=size-])]:size-3.5",
                lg: "h-9 gap-1.5 px-2.5 has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2",
                icon: "size-8",
                "icon-xs":
                    "size-6 rounded-[min(var(--radius-md),10px)] in-data-[slot=button-group]:rounded-lg [&_svg:not([class*=size-])]:size-3",
                "icon-sm":
                    "size-7 rounded-[min(var(--radius-md),12px)] in-data-[slot=button-group]:rounded-lg",
                "icon-lg": "size-9",
            },
        },
        defaultVariants: {
            variant: "default",
            size: "default",
        },
    },
);
export {Button_default as n, buttonVariants as t};

//# sourceMappingURL=button-DRvOIy9J.js.map
