import {
  Fragment,
  computed,
  createBlock,
  createCommentVNode,
  createTextVNode,
  createVNode,
  defineComponent,
  mergeModels,
  mergeProps,
  openBlock,
  ref,
  renderList,
  renderSlot,
  resolveDynamicComponent,
  toDisplayString,
  unref,
  useId,
  useModel,
  useSSRContext,
  watch,
  withCtx,
  withModifiers,
} from "vue";
import {
  ssrGetDynamicModelProps,
  ssrInterpolate,
  ssrRenderAttrs,
  ssrRenderClass,
  ssrRenderComponent,
  ssrRenderList,
  ssrRenderSlot,
  ssrRenderVNode,
} from "vue/server-renderer";
import { Head, Link, router, usePage } from "@inertiajs/vue3";
import {
  Building2,
  Check,
  CheckIcon,
  ChevronRightIcon,
  ChevronsUpDown,
  Languages,
  LayoutDashboard,
  Link2,
  LogOut,
  Mail,
  MessageCircle,
  Moon,
  PanelLeftIcon,
  Plus,
  Send,
  Settings2,
  Sun,
  UsersRound,
  XIcon,
} from "@lucide/vue";
import {
  AvatarFallback,
  AvatarImage,
  AvatarRoot,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
  DialogTrigger,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuItemIndicator,
  DropdownMenuLabel,
  DropdownMenuPortal,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuRoot,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
  Primitive,
  Separator,
  TooltipArrow,
  TooltipContent,
  TooltipPortal,
  TooltipProvider,
  TooltipRoot,
  TooltipTrigger,
  createContext,
  useForwardProps,
  useForwardPropsEmits,
} from "reka-ui";
import {
  defaultDocument,
  reactiveOmit,
  useEventListener,
  useMediaQuery,
  useVModel,
} from "@vueuse/core";
import { cn } from "cn";
import { cva } from "class-variance-authority";
import { n as Button_default } from "./button-DRvOIy9J.js";
import { r as t, t as changeLanguage } from "./locale-BA1VkC-f.js";
import { n as message, r as post } from "./workspace-requests-40ahzLnc.js";
import { t as escapeHeadText } from "./head-text-CjzcJYet.js";
// \0rolldown/runtime.js
var __defProp = Object.defineProperty;
var __exportAll = (all, flags) => {
  let target = Object.setPrototypeOf({}, null);
  for (var name in all)
    __defProp(target, name, {
      get: all[name],
      enumerable: true,
    });
  if (!(flags & 1)) __defProp(target, Symbol.toStringTag, { value: "Module" });
  return flags & 2 ? target : Object.preventExtensions(target);
};
// resources/js/components/ui/dropdown-menu/DropdownMenu.vue?vue&type=script&setup=true&lang.ts
var DropdownMenu_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DropdownMenu",
  __ssrInlineRender: true,
  props: {
    defaultOpen: { type: Boolean },
    open: { type: Boolean },
    dir: {},
    modal: { type: Boolean },
    unmountOnHide: { type: Boolean },
  },
  emits: ["update:open"],
  setup(__props, { emit: __emit }) {
    const forwarded = useForwardPropsEmits(__props, __emit);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DropdownMenuRoot),
          mergeProps({ "data-slot": "dropdown-menu" }, unref(forwarded), _attrs),
          {
            default: withCtx((slotProps, _push, _parent, _scopeId) => {
              if (_push)
                ssrRenderSlot(_ctx.$slots, "default", slotProps, null, _push, _parent, _scopeId);
              else return [renderSlot(_ctx.$slots, "default", slotProps)];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/dropdown-menu/DropdownMenu.vue
var _sfc_setup$84 = DropdownMenu_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenu_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenu.vue",
  );
  return _sfc_setup$84 ? _sfc_setup$84(props, ctx) : void 0;
};
var DropdownMenu_default = DropdownMenu_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dropdown-menu/DropdownMenuCheckboxItem.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuCheckboxItem_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "DropdownMenuCheckboxItem",
    __ssrInlineRender: true,
    props: {
      modelValue: { type: [Boolean, String] },
      disabled: { type: Boolean },
      textValue: {},
      asChild: { type: Boolean },
      as: { type: [String, Object, Function] },
      class: { type: [Boolean, null, String, Object, Array] },
    },
    emits: ["select", "update:modelValue"],
    setup(__props, { emit: __emit }) {
      const props = __props;
      const emits = __emit;
      const delegatedProps = reactiveOmit(props, "class");
      const forwarded = useForwardPropsEmits(delegatedProps, emits);
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DropdownMenuCheckboxItem),
            mergeProps(
              { "data-slot": "dropdown-menu-checkbox-item" },
              unref(forwarded),
              {
                class: unref(cn)(
                  "focus:bg-accent focus:text-accent-foreground focus:**:text-accent-foreground gap-1.5 rounded-md py-1 pr-8 pl-1.5 text-sm data-inset:pl-7 [&_svg:not([class*=size-])]:size-4 relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
                  props.class,
                ),
              },
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push) {
                  _push(
                    `<span class="absolute right-2 flex items-center justify-center pointer-events-none" data-slot="dropdown-menu-checkbox-item-indicator"${_scopeId}>`,
                  );
                  _push(
                    ssrRenderComponent(
                      unref(DropdownMenuItemIndicator),
                      null,
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push)
                            ssrRenderSlot(
                              _ctx.$slots,
                              "indicator-icon",
                              {},
                              () => {
                                _push(
                                  ssrRenderComponent(
                                    unref(CheckIcon),
                                    null,
                                    null,
                                    _parent,
                                    _scopeId,
                                  ),
                                );
                              },
                              _push,
                              _parent,
                              _scopeId,
                            );
                          else
                            return [
                              renderSlot(_ctx.$slots, "indicator-icon", {}, () => [
                                createVNode(unref(CheckIcon)),
                              ]),
                            ];
                        }),
                        _: 3,
                      },
                      _parent,
                      _scopeId,
                    ),
                  );
                  _push(`</span>`);
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                } else
                  return [
                    createVNode(
                      "span",
                      {
                        class:
                          "absolute right-2 flex items-center justify-center pointer-events-none",
                        "data-slot": "dropdown-menu-checkbox-item-indicator",
                      },
                      [
                        createVNode(unref(DropdownMenuItemIndicator), null, {
                          default: withCtx(() => [
                            renderSlot(_ctx.$slots, "indicator-icon", {}, () => [
                              createVNode(unref(CheckIcon)),
                            ]),
                          ]),
                          _: 3,
                        }),
                      ],
                    ),
                    renderSlot(_ctx.$slots, "default"),
                  ];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      };
    },
  });
// resources/js/components/ui/dropdown-menu/DropdownMenuCheckboxItem.vue
var _sfc_setup$83 = DropdownMenuCheckboxItem_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuCheckboxItem_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuCheckboxItem.vue",
  );
  return _sfc_setup$83 ? _sfc_setup$83(props, ctx) : void 0;
};
// resources/js/components/ui/dropdown-menu/DropdownMenuContent.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent(
  {
    inheritAttrs: false,
    __name: "DropdownMenuContent",
    __ssrInlineRender: true,
    props: {
      forceMount: { type: Boolean },
      loop: { type: Boolean },
      spaceExtendsTypeahead: { type: Boolean },
      memoDependencies: {},
      side: {},
      sideOffset: { default: 4 },
      sideFlip: { type: Boolean },
      fallbackAxisSideDirection: {},
      align: { default: "start" },
      alignOffset: {},
      alignFlip: { type: Boolean },
      avoidCollisions: { type: Boolean },
      collisionBoundary: {},
      collisionPadding: {},
      arrowPadding: {},
      hideShiftedArrow: { type: Boolean },
      sticky: {},
      hideWhenDetached: { type: Boolean },
      positionStrategy: {},
      updatePositionStrategy: {},
      disableUpdateOnLayoutShift: { type: Boolean },
      prioritizePosition: { type: Boolean },
      reference: {},
      asChild: { type: Boolean },
      as: {},
      class: { type: [Boolean, null, String, Object, Array] },
    },
    emits: [
      "escapeKeyDown",
      "pointerDownOutside",
      "focusOutside",
      "interactOutside",
      "openAutoFocus",
      "closeAutoFocus",
    ],
    setup(__props, { emit: __emit }) {
      const props = __props;
      const emits = __emit;
      const delegatedProps = reactiveOmit(props, "class");
      const forwarded = useForwardPropsEmits(delegatedProps, emits);
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DropdownMenuPortal),
            _attrs,
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  _push(
                    ssrRenderComponent(
                      unref(DropdownMenuContent),
                      mergeProps(
                        { "data-slot": "dropdown-menu-content" },
                        {
                          ..._ctx.$attrs,
                          ...unref(forwarded),
                        },
                        {
                          class: unref(cn)(
                            "data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 data-[state=closed]:zoom-out-95 data-[state=open]:zoom-in-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 ring-foreground/10 bg-popover text-popover-foreground min-w-32 rounded-lg p-1 shadow-md ring-1 duration-100 cn-menu-translucent z-50 max-h-(--reka-dropdown-menu-content-available-height) w-(--reka-dropdown-menu-trigger-width) origin-(--reka-dropdown-menu-content-transform-origin) overflow-x-hidden overflow-y-auto data-[state=closed]:overflow-hidden",
                            props.class,
                          ),
                        },
                      ),
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push)
                            ssrRenderSlot(
                              _ctx.$slots,
                              "default",
                              {},
                              null,
                              _push,
                              _parent,
                              _scopeId,
                            );
                          else return [renderSlot(_ctx.$slots, "default")];
                        }),
                        _: 3,
                      },
                      _parent,
                      _scopeId,
                    ),
                  );
                else
                  return [
                    createVNode(
                      unref(DropdownMenuContent),
                      mergeProps(
                        { "data-slot": "dropdown-menu-content" },
                        {
                          ..._ctx.$attrs,
                          ...unref(forwarded),
                        },
                        {
                          class: unref(cn)(
                            "data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 data-[state=closed]:zoom-out-95 data-[state=open]:zoom-in-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 ring-foreground/10 bg-popover text-popover-foreground min-w-32 rounded-lg p-1 shadow-md ring-1 duration-100 cn-menu-translucent z-50 max-h-(--reka-dropdown-menu-content-available-height) w-(--reka-dropdown-menu-trigger-width) origin-(--reka-dropdown-menu-content-transform-origin) overflow-x-hidden overflow-y-auto data-[state=closed]:overflow-hidden",
                            props.class,
                          ),
                        },
                      ),
                      {
                        default: withCtx(() => [renderSlot(_ctx.$slots, "default")]),
                        _: 3,
                      },
                      16,
                      ["class"],
                    ),
                  ];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      };
    },
  },
);
// resources/js/components/ui/dropdown-menu/DropdownMenuContent.vue
var _sfc_setup$82 = DropdownMenuContent_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuContent.vue",
  );
  return _sfc_setup$82 ? _sfc_setup$82(props, ctx) : void 0;
};
var DropdownMenuContent_default = DropdownMenuContent_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dropdown-menu/DropdownMenuGroup.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuGroup_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DropdownMenuGroup",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DropdownMenuGroup),
          mergeProps({ "data-slot": "dropdown-menu-group" }, props, _attrs),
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
// resources/js/components/ui/dropdown-menu/DropdownMenuGroup.vue
var _sfc_setup$81 = DropdownMenuGroup_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuGroup_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuGroup.vue",
  );
  return _sfc_setup$81 ? _sfc_setup$81(props, ctx) : void 0;
};
var DropdownMenuGroup_default = DropdownMenuGroup_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dropdown-menu/DropdownMenuItem.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuItem_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DropdownMenuItem",
  __ssrInlineRender: true,
  props: {
    disabled: { type: Boolean },
    textValue: {},
    asChild: { type: Boolean },
    as: {},
    class: { type: [Boolean, null, String, Object, Array] },
    inset: { type: Boolean },
    variant: { default: "default" },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "inset", "variant", "class");
    const forwardedProps = useForwardProps(delegatedProps);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DropdownMenuItem),
          mergeProps(
            {
              "data-slot": "dropdown-menu-item",
              "data-inset": __props.inset ? "" : void 0,
              "data-variant": __props.variant,
            },
            unref(forwardedProps),
            {
              class: unref(cn)(
                "focus:bg-accent focus:text-accent-foreground data-[variant=destructive]:text-destructive data-[variant=destructive]:focus:bg-destructive/10 dark:data-[variant=destructive]:focus:bg-destructive/20 data-[variant=destructive]:focus:text-destructive data-[variant=destructive]:*:[svg]:text-destructive not-data-[variant=destructive]:focus:**:text-accent-foreground gap-1.5 rounded-md px-1.5 py-1 text-sm data-inset:pl-7 [&_svg:not([class*=size-])]:size-4 group/dropdown-menu-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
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
// resources/js/components/ui/dropdown-menu/DropdownMenuItem.vue
var _sfc_setup$80 = DropdownMenuItem_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuItem_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuItem.vue",
  );
  return _sfc_setup$80 ? _sfc_setup$80(props, ctx) : void 0;
};
var DropdownMenuItem_default = DropdownMenuItem_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dropdown-menu/DropdownMenuLabel.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuLabel_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DropdownMenuLabel",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
    inset: { type: Boolean },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class", "inset");
    const forwardedProps = useForwardProps(delegatedProps);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DropdownMenuLabel),
          mergeProps(
            {
              "data-slot": "dropdown-menu-label",
              "data-inset": __props.inset ? "" : void 0,
            },
            unref(forwardedProps),
            {
              class: unref(cn)(
                "text-muted-foreground px-1.5 py-1 text-xs font-medium data-inset:pl-7",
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
// resources/js/components/ui/dropdown-menu/DropdownMenuLabel.vue
var _sfc_setup$79 = DropdownMenuLabel_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuLabel_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuLabel.vue",
  );
  return _sfc_setup$79 ? _sfc_setup$79(props, ctx) : void 0;
};
var DropdownMenuLabel_default = DropdownMenuLabel_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dropdown-menu/DropdownMenuRadioGroup.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuRadioGroup_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "DropdownMenuRadioGroup",
    __ssrInlineRender: true,
    props: {
      modelValue: {},
      asChild: { type: Boolean },
      as: { type: [String, Object, Function] },
    },
    emits: ["update:modelValue"],
    setup(__props, { emit: __emit }) {
      const forwarded = useForwardPropsEmits(__props, __emit);
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DropdownMenuRadioGroup),
            mergeProps({ "data-slot": "dropdown-menu-radio-group" }, unref(forwarded), _attrs),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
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
// resources/js/components/ui/dropdown-menu/DropdownMenuRadioGroup.vue
var _sfc_setup$78 = DropdownMenuRadioGroup_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuRadioGroup_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuRadioGroup.vue",
  );
  return _sfc_setup$78 ? _sfc_setup$78(props, ctx) : void 0;
};
// resources/js/components/ui/dropdown-menu/DropdownMenuRadioItem.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuRadioItem_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "DropdownMenuRadioItem",
    __ssrInlineRender: true,
    props: {
      value: {},
      disabled: { type: Boolean },
      textValue: {},
      asChild: { type: Boolean },
      as: { type: [String, Object, Function] },
      class: { type: [Boolean, null, String, Object, Array] },
    },
    emits: ["select"],
    setup(__props, { emit: __emit }) {
      const props = __props;
      const emits = __emit;
      const delegatedProps = reactiveOmit(props, "class");
      const forwarded = useForwardPropsEmits(delegatedProps, emits);
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DropdownMenuRadioItem),
            mergeProps(
              { "data-slot": "dropdown-menu-radio-item" },
              unref(forwarded),
              {
                class: unref(cn)(
                  "focus:bg-accent focus:text-accent-foreground focus:**:text-accent-foreground gap-1.5 rounded-md py-1 pr-8 pl-1.5 text-sm data-inset:pl-7 [&_svg:not([class*=size-])]:size-4 relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
                  props.class,
                ),
              },
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push) {
                  _push(
                    `<span class="absolute right-2 flex items-center justify-center pointer-events-none" data-slot="dropdown-menu-radio-item-indicator"${_scopeId}>`,
                  );
                  _push(
                    ssrRenderComponent(
                      unref(DropdownMenuItemIndicator),
                      null,
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push)
                            ssrRenderSlot(
                              _ctx.$slots,
                              "indicator-icon",
                              {},
                              () => {
                                _push(
                                  ssrRenderComponent(
                                    unref(CheckIcon),
                                    null,
                                    null,
                                    _parent,
                                    _scopeId,
                                  ),
                                );
                              },
                              _push,
                              _parent,
                              _scopeId,
                            );
                          else
                            return [
                              renderSlot(_ctx.$slots, "indicator-icon", {}, () => [
                                createVNode(unref(CheckIcon)),
                              ]),
                            ];
                        }),
                        _: 3,
                      },
                      _parent,
                      _scopeId,
                    ),
                  );
                  _push(`</span>`);
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                } else
                  return [
                    createVNode(
                      "span",
                      {
                        class:
                          "absolute right-2 flex items-center justify-center pointer-events-none",
                        "data-slot": "dropdown-menu-radio-item-indicator",
                      },
                      [
                        createVNode(unref(DropdownMenuItemIndicator), null, {
                          default: withCtx(() => [
                            renderSlot(_ctx.$slots, "indicator-icon", {}, () => [
                              createVNode(unref(CheckIcon)),
                            ]),
                          ]),
                          _: 3,
                        }),
                      ],
                    ),
                    renderSlot(_ctx.$slots, "default"),
                  ];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      };
    },
  });
// resources/js/components/ui/dropdown-menu/DropdownMenuRadioItem.vue
var _sfc_setup$77 = DropdownMenuRadioItem_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuRadioItem_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuRadioItem.vue",
  );
  return _sfc_setup$77 ? _sfc_setup$77(props, ctx) : void 0;
};
// resources/js/components/ui/dropdown-menu/DropdownMenuSeparator.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuSeparator_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "DropdownMenuSeparator",
    __ssrInlineRender: true,
    props: {
      asChild: { type: Boolean },
      as: { type: [String, Object, Function] },
      class: { type: [Boolean, null, String, Object, Array] },
    },
    setup(__props) {
      const props = __props;
      const delegatedProps = reactiveOmit(props, "class");
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DropdownMenuSeparator),
            mergeProps(
              { "data-slot": "dropdown-menu-separator" },
              unref(delegatedProps),
              { class: unref(cn)("bg-border -mx-1 my-1 h-px", props.class) },
              _attrs,
            ),
            null,
            _parent,
          ),
        );
      };
    },
  });
// resources/js/components/ui/dropdown-menu/DropdownMenuSeparator.vue
var _sfc_setup$76 = DropdownMenuSeparator_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuSeparator_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuSeparator.vue",
  );
  return _sfc_setup$76 ? _sfc_setup$76(props, ctx) : void 0;
};
var DropdownMenuSeparator_default =
  DropdownMenuSeparator_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dropdown-menu/DropdownMenuShortcut.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuShortcut_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "DropdownMenuShortcut",
    __ssrInlineRender: true,
    props: { class: { type: [Boolean, null, String, Object, Array] } },
    setup(__props) {
      const props = __props;
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          `<span${ssrRenderAttrs(
            mergeProps(
              {
                "data-slot": "dropdown-menu-shortcut",
                class: unref(cn)(
                  "text-muted-foreground group-focus/dropdown-menu-item:text-accent-foreground ml-auto text-xs tracking-widest",
                  props.class,
                ),
              },
              _attrs,
            ),
          )}>`,
        );
        ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
        _push(`</span>`);
      };
    },
  });
// resources/js/components/ui/dropdown-menu/DropdownMenuShortcut.vue
var _sfc_setup$75 = DropdownMenuShortcut_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuShortcut_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuShortcut.vue",
  );
  return _sfc_setup$75 ? _sfc_setup$75(props, ctx) : void 0;
};
// resources/js/components/ui/dropdown-menu/DropdownMenuSub.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuSub_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DropdownMenuSub",
  __ssrInlineRender: true,
  props: {
    defaultOpen: { type: Boolean },
    open: { type: Boolean },
  },
  emits: ["update:open"],
  setup(__props, { emit: __emit }) {
    const forwarded = useForwardPropsEmits(__props, __emit);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DropdownMenuSub),
          mergeProps({ "data-slot": "dropdown-menu-sub" }, unref(forwarded), _attrs),
          {
            default: withCtx((slotProps, _push, _parent, _scopeId) => {
              if (_push)
                ssrRenderSlot(_ctx.$slots, "default", slotProps, null, _push, _parent, _scopeId);
              else return [renderSlot(_ctx.$slots, "default", slotProps)];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/dropdown-menu/DropdownMenuSub.vue
var _sfc_setup$74 = DropdownMenuSub_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuSub_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuSub.vue",
  );
  return _sfc_setup$74 ? _sfc_setup$74(props, ctx) : void 0;
};
// resources/js/components/ui/dropdown-menu/DropdownMenuSubContent.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuSubContent_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "DropdownMenuSubContent",
    __ssrInlineRender: true,
    props: {
      forceMount: { type: Boolean },
      loop: { type: Boolean },
      spaceExtendsTypeahead: { type: Boolean },
      memoDependencies: {},
      sideOffset: {},
      sideFlip: { type: Boolean },
      fallbackAxisSideDirection: {},
      alignOffset: {},
      alignFlip: { type: Boolean },
      avoidCollisions: { type: Boolean },
      collisionBoundary: {},
      collisionPadding: {},
      arrowPadding: {},
      hideShiftedArrow: { type: Boolean },
      sticky: {},
      hideWhenDetached: { type: Boolean },
      positionStrategy: {},
      updatePositionStrategy: {},
      disableUpdateOnLayoutShift: { type: Boolean },
      prioritizePosition: { type: Boolean },
      reference: {},
      asChild: { type: Boolean },
      as: { type: [String, Object, Function] },
      class: { type: [Boolean, null, String, Object, Array] },
    },
    emits: [
      "escapeKeyDown",
      "pointerDownOutside",
      "focusOutside",
      "interactOutside",
      "entryFocus",
      "openAutoFocus",
      "closeAutoFocus",
    ],
    setup(__props, { emit: __emit }) {
      const props = __props;
      const emits = __emit;
      const delegatedProps = reactiveOmit(props, "class");
      const forwarded = useForwardPropsEmits(delegatedProps, emits);
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DropdownMenuSubContent),
            mergeProps(
              { "data-slot": "dropdown-menu-sub-content" },
              unref(forwarded),
              {
                class: unref(cn)(
                  "data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 data-[state=closed]:zoom-out-95 data-[state=open]:zoom-in-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 ring-foreground/10 bg-popover text-popover-foreground min-w-[96px] rounded-lg p-1 shadow-lg ring-1 duration-100 cn-menu-translucent z-50 max-w-(--reka-dropdown-menu-content-available-width) origin-(--reka-dropdown-menu-content-transform-origin) overflow-hidden",
                  props.class,
                ),
              },
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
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
// resources/js/components/ui/dropdown-menu/DropdownMenuSubContent.vue
var _sfc_setup$73 = DropdownMenuSubContent_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuSubContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuSubContent.vue",
  );
  return _sfc_setup$73 ? _sfc_setup$73(props, ctx) : void 0;
};
// resources/js/components/ui/dropdown-menu/DropdownMenuSubTrigger.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuSubTrigger_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "DropdownMenuSubTrigger",
    __ssrInlineRender: true,
    props: {
      graceDuration: {},
      disabled: { type: Boolean },
      textValue: {},
      asChild: { type: Boolean },
      as: { type: [String, Object, Function] },
      class: { type: [Boolean, null, String, Object, Array] },
      inset: { type: Boolean },
    },
    setup(__props) {
      const props = __props;
      const delegatedProps = reactiveOmit(props, "class", "inset");
      const forwardedProps = useForwardProps(delegatedProps);
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DropdownMenuSubTrigger),
            mergeProps(
              {
                "data-slot": "dropdown-menu-sub-trigger",
                "data-inset": __props.inset ? "" : void 0,
              },
              unref(forwardedProps),
              {
                class: unref(cn)(
                  "focus:bg-accent focus:text-accent-foreground data-[state=open]:bg-accent data-[state=open]:text-accent-foreground not-data-[variant=destructive]:focus:**:text-accent-foreground gap-1.5 rounded-md px-1.5 py-1 text-sm data-inset:pl-7 [&_svg:not([class*=size-])]:size-4 flex cursor-default items-center outline-hidden select-none [&_svg]:pointer-events-none [&_svg]:shrink-0",
                  props.class,
                ),
              },
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push) {
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                  _push(
                    ssrRenderComponent(
                      unref(ChevronRightIcon),
                      { class: "cn-rtl-flip ml-auto" },
                      null,
                      _parent,
                      _scopeId,
                    ),
                  );
                } else
                  return [
                    renderSlot(_ctx.$slots, "default"),
                    createVNode(unref(ChevronRightIcon), { class: "cn-rtl-flip ml-auto" }),
                  ];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      };
    },
  });
// resources/js/components/ui/dropdown-menu/DropdownMenuSubTrigger.vue
var _sfc_setup$72 = DropdownMenuSubTrigger_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuSubTrigger_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuSubTrigger.vue",
  );
  return _sfc_setup$72 ? _sfc_setup$72(props, ctx) : void 0;
};
// resources/js/components/ui/dropdown-menu/DropdownMenuTrigger.vue?vue&type=script&setup=true&lang.ts
var DropdownMenuTrigger_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent(
  {
    __name: "DropdownMenuTrigger",
    __ssrInlineRender: true,
    props: {
      disabled: { type: Boolean },
      asChild: { type: Boolean },
      as: { type: [String, Object, Function] },
    },
    setup(__props) {
      const forwardedProps = useForwardProps(__props);
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DropdownMenuTrigger),
            mergeProps({ "data-slot": "dropdown-menu-trigger" }, unref(forwardedProps), _attrs),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                else return [renderSlot(_ctx.$slots, "default")];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      };
    },
  },
);
// resources/js/components/ui/dropdown-menu/DropdownMenuTrigger.vue
var _sfc_setup$71 = DropdownMenuTrigger_vue_vue_type_script_setup_true_lang_default.setup;
DropdownMenuTrigger_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dropdown-menu/DropdownMenuTrigger.vue",
  );
  return _sfc_setup$71 ? _sfc_setup$71(props, ctx) : void 0;
};
var DropdownMenuTrigger_default = DropdownMenuTrigger_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sheet/Sheet.vue?vue&type=script&setup=true&lang.ts
var Sheet_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "Sheet",
  __ssrInlineRender: true,
  props: {
    open: { type: Boolean },
    defaultOpen: { type: Boolean },
    modal: { type: Boolean },
    unmountOnHide: { type: Boolean },
  },
  emits: ["update:open"],
  setup(__props, { emit: __emit }) {
    const forwarded = useForwardPropsEmits(__props, __emit);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogRoot),
          mergeProps({ "data-slot": "sheet" }, unref(forwarded), _attrs),
          {
            default: withCtx((slotProps, _push, _parent, _scopeId) => {
              if (_push)
                ssrRenderSlot(_ctx.$slots, "default", slotProps, null, _push, _parent, _scopeId);
              else return [renderSlot(_ctx.$slots, "default", slotProps)];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/sheet/Sheet.vue
var _sfc_setup$70 = Sheet_vue_vue_type_script_setup_true_lang_default.setup;
Sheet_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/Sheet.vue",
  );
  return _sfc_setup$70 ? _sfc_setup$70(props, ctx) : void 0;
};
var Sheet_default = Sheet_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sheet/SheetClose.vue?vue&type=script&setup=true&lang.ts
var SheetClose_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SheetClose",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogClose),
          mergeProps({ "data-slot": "sheet-close" }, props, _attrs),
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
// resources/js/components/ui/sheet/SheetClose.vue
var _sfc_setup$69 = SheetClose_vue_vue_type_script_setup_true_lang_default.setup;
SheetClose_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/SheetClose.vue",
  );
  return _sfc_setup$69 ? _sfc_setup$69(props, ctx) : void 0;
};
// resources/js/components/ui/sheet/SheetOverlay.vue?vue&type=script&setup=true&lang.ts
var SheetOverlay_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SheetOverlay",
  __ssrInlineRender: true,
  props: {
    forceMount: { type: Boolean },
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class");
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogOverlay),
          mergeProps(
            {
              "data-slot": "sheet-overlay",
              class: unref(cn)(
                "bg-black/10 supports-backdrop-filter:backdrop-blur-xs fixed inset-0 z-50 duration-100 data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=closed]:animate-out data-[state=closed]:fade-out-0",
                props.class,
              ),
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
// resources/js/components/ui/sheet/SheetOverlay.vue
var _sfc_setup$68 = SheetOverlay_vue_vue_type_script_setup_true_lang_default.setup;
SheetOverlay_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/SheetOverlay.vue",
  );
  return _sfc_setup$68 ? _sfc_setup$68(props, ctx) : void 0;
};
var SheetOverlay_default = SheetOverlay_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sheet/SheetContent.vue?vue&type=script&setup=true&lang.ts
var SheetContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  inheritAttrs: false,
  __name: "SheetContent",
  __ssrInlineRender: true,
  props: {
    class: { type: [Boolean, null, String, Object, Array] },
    side: { default: "right" },
    showCloseButton: {
      type: Boolean,
      default: true,
    },
    forceMount: { type: Boolean },
    disableOutsidePointerEvents: { type: Boolean },
    asChild: { type: Boolean },
    as: {},
  },
  emits: [
    "escapeKeyDown",
    "pointerDownOutside",
    "focusOutside",
    "interactOutside",
    "openAutoFocus",
    "closeAutoFocus",
  ],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emits = __emit;
    const delegatedProps = reactiveOmit(props, "class", "side", "showCloseButton");
    const forwarded = useForwardPropsEmits(delegatedProps, emits);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogPortal),
          _attrs,
          {
            default: withCtx((_, _push, _parent, _scopeId) => {
              if (_push) {
                _push(ssrRenderComponent(SheetOverlay_default, null, null, _parent, _scopeId));
                _push(
                  ssrRenderComponent(
                    unref(DialogContent),
                    mergeProps(
                      {
                        "data-slot": "sheet-content",
                        "data-side": __props.side,
                        class: unref(cn)(
                          "bg-popover text-popover-foreground fixed z-50 flex flex-col gap-4 bg-clip-padding text-sm shadow-lg transition duration-200 ease-in-out data-[side=bottom]:inset-x-0 data-[side=bottom]:bottom-0 data-[side=bottom]:h-auto data-[side=bottom]:border-t data-[side=left]:inset-y-0 data-[side=left]:left-0 data-[side=left]:h-full data-[side=left]:w-3/4 data-[side=left]:border-r data-[side=right]:inset-y-0 data-[side=right]:right-0 data-[side=right]:h-full data-[side=right]:w-3/4 data-[side=right]:border-l data-[side=top]:inset-x-0 data-[side=top]:top-0 data-[side=top]:h-auto data-[side=top]:border-b data-[side=left]:sm:max-w-sm data-[side=right]:sm:max-w-sm data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[side=bottom]:data-[state=open]:slide-in-from-bottom-10 data-[side=left]:data-[state=open]:slide-in-from-left-10 data-[side=right]:data-[state=open]:slide-in-from-right-10 data-[side=top]:data-[state=open]:slide-in-from-top-10 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[side=bottom]:data-[state=closed]:slide-out-to-bottom-10 data-[side=left]:data-[state=closed]:slide-out-to-left-10 data-[side=right]:data-[state=closed]:slide-out-to-right-10 data-[side=top]:data-[state=closed]:slide-out-to-top-10",
                          props.class,
                        ),
                      },
                      {
                        ..._ctx.$attrs,
                        ...unref(forwarded),
                      },
                    ),
                    {
                      default: withCtx((_, _push, _parent, _scopeId) => {
                        if (_push) {
                          ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                          if (__props.showCloseButton)
                            _push(
                              ssrRenderComponent(
                                unref(DialogClose),
                                {
                                  "data-slot": "sheet-close",
                                  "as-child": "",
                                },
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push)
                                      _push(
                                        ssrRenderComponent(
                                          unref(Button_default),
                                          {
                                            variant: "ghost",
                                            class: "absolute top-3 right-3",
                                            size: "icon-sm",
                                          },
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push) {
                                                _push(
                                                  ssrRenderComponent(
                                                    unref(XIcon),
                                                    null,
                                                    null,
                                                    _parent,
                                                    _scopeId,
                                                  ),
                                                );
                                                _push(
                                                  `<span class="sr-only"${_scopeId}>Close</span>`,
                                                );
                                              } else
                                                return [
                                                  createVNode(unref(XIcon)),
                                                  createVNode(
                                                    "span",
                                                    { class: "sr-only" },
                                                    "Close",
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
                                          unref(Button_default),
                                          {
                                            variant: "ghost",
                                            class: "absolute top-3 right-3",
                                            size: "icon-sm",
                                          },
                                          {
                                            default: withCtx(() => [
                                              createVNode(unref(XIcon)),
                                              createVNode("span", { class: "sr-only" }, "Close"),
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
                          else _push(`<!---->`);
                        } else
                          return [
                            renderSlot(_ctx.$slots, "default"),
                            __props.showCloseButton
                              ? (openBlock(),
                                createBlock(
                                  unref(DialogClose),
                                  {
                                    key: 0,
                                    "data-slot": "sheet-close",
                                    "as-child": "",
                                  },
                                  {
                                    default: withCtx(() => [
                                      createVNode(
                                        unref(Button_default),
                                        {
                                          variant: "ghost",
                                          class: "absolute top-3 right-3",
                                          size: "icon-sm",
                                        },
                                        {
                                          default: withCtx(() => [
                                            createVNode(unref(XIcon)),
                                            createVNode("span", { class: "sr-only" }, "Close"),
                                          ]),
                                          _: 1,
                                        },
                                      ),
                                    ]),
                                    _: 1,
                                  },
                                ))
                              : createCommentVNode("", true),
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
                  createVNode(SheetOverlay_default),
                  createVNode(
                    unref(DialogContent),
                    mergeProps(
                      {
                        "data-slot": "sheet-content",
                        "data-side": __props.side,
                        class: unref(cn)(
                          "bg-popover text-popover-foreground fixed z-50 flex flex-col gap-4 bg-clip-padding text-sm shadow-lg transition duration-200 ease-in-out data-[side=bottom]:inset-x-0 data-[side=bottom]:bottom-0 data-[side=bottom]:h-auto data-[side=bottom]:border-t data-[side=left]:inset-y-0 data-[side=left]:left-0 data-[side=left]:h-full data-[side=left]:w-3/4 data-[side=left]:border-r data-[side=right]:inset-y-0 data-[side=right]:right-0 data-[side=right]:h-full data-[side=right]:w-3/4 data-[side=right]:border-l data-[side=top]:inset-x-0 data-[side=top]:top-0 data-[side=top]:h-auto data-[side=top]:border-b data-[side=left]:sm:max-w-sm data-[side=right]:sm:max-w-sm data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[side=bottom]:data-[state=open]:slide-in-from-bottom-10 data-[side=left]:data-[state=open]:slide-in-from-left-10 data-[side=right]:data-[state=open]:slide-in-from-right-10 data-[side=top]:data-[state=open]:slide-in-from-top-10 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[side=bottom]:data-[state=closed]:slide-out-to-bottom-10 data-[side=left]:data-[state=closed]:slide-out-to-left-10 data-[side=right]:data-[state=closed]:slide-out-to-right-10 data-[side=top]:data-[state=closed]:slide-out-to-top-10",
                          props.class,
                        ),
                      },
                      {
                        ..._ctx.$attrs,
                        ...unref(forwarded),
                      },
                    ),
                    {
                      default: withCtx(() => [
                        renderSlot(_ctx.$slots, "default"),
                        __props.showCloseButton
                          ? (openBlock(),
                            createBlock(
                              unref(DialogClose),
                              {
                                key: 0,
                                "data-slot": "sheet-close",
                                "as-child": "",
                              },
                              {
                                default: withCtx(() => [
                                  createVNode(
                                    unref(Button_default),
                                    {
                                      variant: "ghost",
                                      class: "absolute top-3 right-3",
                                      size: "icon-sm",
                                    },
                                    {
                                      default: withCtx(() => [
                                        createVNode(unref(XIcon)),
                                        createVNode("span", { class: "sr-only" }, "Close"),
                                      ]),
                                      _: 1,
                                    },
                                  ),
                                ]),
                                _: 1,
                              },
                            ))
                          : createCommentVNode("", true),
                      ]),
                      _: 3,
                    },
                    16,
                    ["data-side", "class"],
                  ),
                ];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/sheet/SheetContent.vue
var _sfc_setup$67 = SheetContent_vue_vue_type_script_setup_true_lang_default.setup;
SheetContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/SheetContent.vue",
  );
  return _sfc_setup$67 ? _sfc_setup$67(props, ctx) : void 0;
};
var SheetContent_default = SheetContent_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sheet/SheetDescription.vue?vue&type=script&setup=true&lang.ts
var SheetDescription_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SheetDescription",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class");
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogDescription),
          mergeProps(
            {
              "data-slot": "sheet-description",
              class: unref(cn)("text-muted-foreground text-sm", props.class),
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
// resources/js/components/ui/sheet/SheetDescription.vue
var _sfc_setup$66 = SheetDescription_vue_vue_type_script_setup_true_lang_default.setup;
SheetDescription_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/SheetDescription.vue",
  );
  return _sfc_setup$66 ? _sfc_setup$66(props, ctx) : void 0;
};
var SheetDescription_default = SheetDescription_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sheet/SheetFooter.vue?vue&type=script&setup=true&lang.ts
var SheetFooter_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SheetFooter",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sheet-footer",
              class: unref(cn)("gap-2 p-4 mt-auto flex flex-col", props.class),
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
// resources/js/components/ui/sheet/SheetFooter.vue
var _sfc_setup$65 = SheetFooter_vue_vue_type_script_setup_true_lang_default.setup;
SheetFooter_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/SheetFooter.vue",
  );
  return _sfc_setup$65 ? _sfc_setup$65(props, ctx) : void 0;
};
// resources/js/components/ui/sheet/SheetHeader.vue?vue&type=script&setup=true&lang.ts
var SheetHeader_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SheetHeader",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sheet-header",
              class: unref(cn)("gap-0.5 p-4 flex flex-col", props.class),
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
// resources/js/components/ui/sheet/SheetHeader.vue
var _sfc_setup$64 = SheetHeader_vue_vue_type_script_setup_true_lang_default.setup;
SheetHeader_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/SheetHeader.vue",
  );
  return _sfc_setup$64 ? _sfc_setup$64(props, ctx) : void 0;
};
var SheetHeader_default = SheetHeader_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sheet/SheetTitle.vue?vue&type=script&setup=true&lang.ts
var SheetTitle_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SheetTitle",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class");
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogTitle),
          mergeProps(
            {
              "data-slot": "sheet-title",
              class: unref(cn)(
                "text-foreground text-base font-medium cn-font-heading",
                props.class,
              ),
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
// resources/js/components/ui/sheet/SheetTitle.vue
var _sfc_setup$63 = SheetTitle_vue_vue_type_script_setup_true_lang_default.setup;
SheetTitle_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/SheetTitle.vue",
  );
  return _sfc_setup$63 ? _sfc_setup$63(props, ctx) : void 0;
};
var SheetTitle_default = SheetTitle_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sheet/SheetTrigger.vue?vue&type=script&setup=true&lang.ts
var SheetTrigger_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SheetTrigger",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogTrigger),
          mergeProps({ "data-slot": "sheet-trigger" }, props, _attrs),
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
// resources/js/components/ui/sheet/SheetTrigger.vue
var _sfc_setup$62 = SheetTrigger_vue_vue_type_script_setup_true_lang_default.setup;
SheetTrigger_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sheet/SheetTrigger.vue",
  );
  return _sfc_setup$62 ? _sfc_setup$62(props, ctx) : void 0;
};
// resources/js/components/ui/sidebar/utils.ts
var SIDEBAR_COOKIE_NAME = "sidebar_state";
var SIDEBAR_COOKIE_MAX_AGE = 604800;
var SIDEBAR_WIDTH = "16rem";
var SIDEBAR_WIDTH_MOBILE = "18rem";
var SIDEBAR_WIDTH_ICON = "3rem";
var [useSidebar, provideSidebarContext] = createContext("Sidebar");
// resources/js/components/ui/sidebar/Sidebar.vue?vue&type=script&setup=true&lang.ts
var Sidebar_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  inheritAttrs: false,
  __name: "Sidebar",
  __ssrInlineRender: true,
  props: {
    side: { default: "left" },
    variant: { default: "sidebar" },
    collapsible: { default: "offcanvas" },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const { isMobile, state, openMobile, setOpenMobile } = useSidebar();
    return (_ctx, _push, _parent, _attrs) => {
      if (__props.collapsible === "none") {
        _push(
          `<div${ssrRenderAttrs(
            mergeProps(
              {
                "data-slot": "sidebar",
                class: unref(cn)(
                  "bg-sidebar text-sidebar-foreground flex w-(--sidebar-width) flex-col",
                  props.class,
                ),
              },
              _ctx.$attrs,
              _attrs,
            ),
          )}>`,
        );
        ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
        _push(`</div>`);
      } else if (unref(isMobile))
        _push(
          ssrRenderComponent(
            unref(Sheet_default),
            mergeProps(
              { open: unref(openMobile) },
              _ctx.$attrs,
              { "onUpdate:open": unref(setOpenMobile) },
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  _push(
                    ssrRenderComponent(
                      unref(SheetContent_default),
                      {
                        "data-sidebar": "sidebar",
                        "data-slot": "sidebar",
                        "data-mobile": "true",
                        side: __props.side,
                        class:
                          "bg-sidebar text-sidebar-foreground w-(--sidebar-width) p-0 [&>button]:hidden",
                        style: { "--sidebar-width": unref(SIDEBAR_WIDTH_MOBILE) },
                      },
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push) {
                            _push(
                              ssrRenderComponent(
                                SheetHeader_default,
                                { class: "sr-only" },
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push) {
                                      _push(
                                        ssrRenderComponent(
                                          SheetTitle_default,
                                          null,
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push) _push(`Sidebar`);
                                              else return [createTextVNode("Sidebar")];
                                            }),
                                            _: 1,
                                          },
                                          _parent,
                                          _scopeId,
                                        ),
                                      );
                                      _push(
                                        ssrRenderComponent(
                                          SheetDescription_default,
                                          null,
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push) _push(`Displays the mobile sidebar.`);
                                              else
                                                return [
                                                  createTextVNode("Displays the mobile sidebar."),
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
                                        createVNode(SheetTitle_default, null, {
                                          default: withCtx(() => [createTextVNode("Sidebar")]),
                                          _: 1,
                                        }),
                                        createVNode(SheetDescription_default, null, {
                                          default: withCtx(() => [
                                            createTextVNode("Displays the mobile sidebar."),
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
                            _push(`<div class="flex h-full w-full flex-col"${_scopeId}>`);
                            ssrRenderSlot(
                              _ctx.$slots,
                              "default",
                              {},
                              null,
                              _push,
                              _parent,
                              _scopeId,
                            );
                            _push(`</div>`);
                          } else
                            return [
                              createVNode(
                                SheetHeader_default,
                                { class: "sr-only" },
                                {
                                  default: withCtx(() => [
                                    createVNode(SheetTitle_default, null, {
                                      default: withCtx(() => [createTextVNode("Sidebar")]),
                                      _: 1,
                                    }),
                                    createVNode(SheetDescription_default, null, {
                                      default: withCtx(() => [
                                        createTextVNode("Displays the mobile sidebar."),
                                      ]),
                                      _: 1,
                                    }),
                                  ]),
                                  _: 1,
                                },
                              ),
                              createVNode("div", { class: "flex h-full w-full flex-col" }, [
                                renderSlot(_ctx.$slots, "default"),
                              ]),
                            ];
                        }),
                        _: 3,
                      },
                      _parent,
                      _scopeId,
                    ),
                  );
                else
                  return [
                    createVNode(
                      unref(SheetContent_default),
                      {
                        "data-sidebar": "sidebar",
                        "data-slot": "sidebar",
                        "data-mobile": "true",
                        side: __props.side,
                        class:
                          "bg-sidebar text-sidebar-foreground w-(--sidebar-width) p-0 [&>button]:hidden",
                        style: { "--sidebar-width": unref(SIDEBAR_WIDTH_MOBILE) },
                      },
                      {
                        default: withCtx(() => [
                          createVNode(
                            SheetHeader_default,
                            { class: "sr-only" },
                            {
                              default: withCtx(() => [
                                createVNode(SheetTitle_default, null, {
                                  default: withCtx(() => [createTextVNode("Sidebar")]),
                                  _: 1,
                                }),
                                createVNode(SheetDescription_default, null, {
                                  default: withCtx(() => [
                                    createTextVNode("Displays the mobile sidebar."),
                                  ]),
                                  _: 1,
                                }),
                              ]),
                              _: 1,
                            },
                          ),
                          createVNode("div", { class: "flex h-full w-full flex-col" }, [
                            renderSlot(_ctx.$slots, "default"),
                          ]),
                        ]),
                        _: 3,
                      },
                      8,
                      ["side", "style"],
                    ),
                  ];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      else {
        _push(
          `<div${ssrRenderAttrs(
            mergeProps(
              {
                class: "group peer text-sidebar-foreground hidden md:block",
                "data-slot": "sidebar",
                "data-state": unref(state),
                "data-collapsible": unref(state) === "collapsed" ? __props.collapsible : "",
                "data-variant": __props.variant,
                "data-side": __props.side,
              },
              _attrs,
            ),
          )}><div data-slot="sidebar-gap" class="${ssrRenderClass(unref(cn)("transition-[width] duration-200 ease-linear relative w-(--sidebar-width) bg-transparent", "group-data-[collapsible=offcanvas]:w-0", "group-data-[side=right]:rotate-180", __props.variant === "floating" || __props.variant === "inset" ? "group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4)))]" : "group-data-[collapsible=icon]:w-(--sidebar-width-icon)"))}"></div><div${ssrRenderAttrs(
            mergeProps(
              {
                "data-slot": "sidebar-container",
                "data-side": __props.side,
                class: unref(cn)(
                  "fixed inset-y-0 z-10 hidden h-svh w-(--sidebar-width) transition-[left,right,width] duration-200 ease-linear md:flex",
                  __props.side === "left"
                    ? "left-0 group-data-[collapsible=offcanvas]:left-[calc(var(--sidebar-width)*-1)]"
                    : "right-0 group-data-[collapsible=offcanvas]:right-[calc(var(--sidebar-width)*-1)]",
                  __props.variant === "floating" || __props.variant === "inset"
                    ? "p-2 group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]"
                    : "group-data-[collapsible=icon]:w-(--sidebar-width-icon) group-data-[side=left]:border-r group-data-[side=right]:border-l",
                  props.class,
                ),
              },
              _ctx.$attrs,
            ),
          )}><div data-sidebar="sidebar" data-slot="sidebar-inner" class="bg-sidebar group-data-[variant=floating]:ring-sidebar-border group-data-[variant=floating]:rounded-lg group-data-[variant=floating]:shadow-sm group-data-[variant=floating]:ring-1 flex size-full flex-col">`,
        );
        ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
        _push(`</div></div></div>`);
      }
    };
  },
});
// resources/js/components/ui/sidebar/Sidebar.vue
var _sfc_setup$61 = Sidebar_vue_vue_type_script_setup_true_lang_default.setup;
Sidebar_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/Sidebar.vue",
  );
  return _sfc_setup$61 ? _sfc_setup$61(props, ctx) : void 0;
};
var Sidebar_default = Sidebar_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarContent.vue?vue&type=script&setup=true&lang.ts
var SidebarContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarContent",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-content",
              "data-sidebar": "content",
              class: unref(cn)(
                "no-scrollbar gap-0 flex min-h-0 flex-1 flex-col overflow-auto group-data-[collapsible=icon]:overflow-hidden",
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
// resources/js/components/ui/sidebar/SidebarContent.vue
var _sfc_setup$60 = SidebarContent_vue_vue_type_script_setup_true_lang_default.setup;
SidebarContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarContent.vue",
  );
  return _sfc_setup$60 ? _sfc_setup$60(props, ctx) : void 0;
};
var SidebarContent_default = SidebarContent_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarFooter.vue?vue&type=script&setup=true&lang.ts
var SidebarFooter_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarFooter",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-footer",
              "data-sidebar": "footer",
              class: unref(cn)("gap-2 p-2 flex flex-col", props.class),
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
// resources/js/components/ui/sidebar/SidebarFooter.vue
var _sfc_setup$59 = SidebarFooter_vue_vue_type_script_setup_true_lang_default.setup;
SidebarFooter_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarFooter.vue",
  );
  return _sfc_setup$59 ? _sfc_setup$59(props, ctx) : void 0;
};
var SidebarFooter_default = SidebarFooter_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarGroup.vue?vue&type=script&setup=true&lang.ts
var SidebarGroup_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarGroup",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-group",
              "data-sidebar": "group",
              class: unref(cn)("p-2 relative flex w-full min-w-0 flex-col", props.class),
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
// resources/js/components/ui/sidebar/SidebarGroup.vue
var _sfc_setup$58 = SidebarGroup_vue_vue_type_script_setup_true_lang_default.setup;
SidebarGroup_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarGroup.vue",
  );
  return _sfc_setup$58 ? _sfc_setup$58(props, ctx) : void 0;
};
var SidebarGroup_default = SidebarGroup_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarGroupAction.vue?vue&type=script&setup=true&lang.ts
var SidebarGroupAction_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarGroupAction",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(Primitive),
          mergeProps(
            {
              "data-slot": "sidebar-group-action",
              "data-sidebar": "group-action",
              as: __props.as,
              "as-child": __props.asChild,
              class: unref(cn)(
                "text-sidebar-foreground ring-sidebar-ring hover:bg-sidebar-accent hover:text-sidebar-accent-foreground absolute top-3.5 right-3 w-5 rounded-md p-0 focus-visible:ring-2 [&>svg]:size-4 flex aspect-square items-center justify-center outline-hidden transition-transform group-data-[collapsible=icon]:hidden after:absolute after:-inset-2 md:after:hidden [&>svg]:shrink-0",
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
// resources/js/components/ui/sidebar/SidebarGroupAction.vue
var _sfc_setup$57 = SidebarGroupAction_vue_vue_type_script_setup_true_lang_default.setup;
SidebarGroupAction_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarGroupAction.vue",
  );
  return _sfc_setup$57 ? _sfc_setup$57(props, ctx) : void 0;
};
// resources/js/components/ui/sidebar/SidebarGroupContent.vue?vue&type=script&setup=true&lang.ts
var SidebarGroupContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent(
  {
    __name: "SidebarGroupContent",
    __ssrInlineRender: true,
    props: { class: { type: [Boolean, null, String, Object, Array] } },
    setup(__props) {
      const props = __props;
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          `<div${ssrRenderAttrs(
            mergeProps(
              {
                "data-slot": "sidebar-group-content",
                "data-sidebar": "group-content",
                class: unref(cn)("text-sm w-full", props.class),
              },
              _attrs,
            ),
          )}>`,
        );
        ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
        _push(`</div>`);
      };
    },
  },
);
// resources/js/components/ui/sidebar/SidebarGroupContent.vue
var _sfc_setup$56 = SidebarGroupContent_vue_vue_type_script_setup_true_lang_default.setup;
SidebarGroupContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarGroupContent.vue",
  );
  return _sfc_setup$56 ? _sfc_setup$56(props, ctx) : void 0;
};
// resources/js/components/ui/sidebar/SidebarGroupLabel.vue?vue&type=script&setup=true&lang.ts
var SidebarGroupLabel_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarGroupLabel",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(Primitive),
          mergeProps(
            {
              "data-slot": "sidebar-group-label",
              "data-sidebar": "group-label",
              as: __props.as,
              "as-child": __props.asChild,
              class: unref(cn)(
                "text-sidebar-foreground/70 ring-sidebar-ring h-8 rounded-md px-2 text-xs font-medium transition-[margin,opacity] duration-200 ease-linear group-data-[collapsible=icon]:pointer-events-none group-data-[collapsible=icon]:-mt-8 group-data-[collapsible=icon]:select-none group-data-[collapsible=icon]:opacity-0 focus-visible:ring-2 [&>svg]:size-4 flex shrink-0 items-center outline-hidden [&>svg]:shrink-0",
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
// resources/js/components/ui/sidebar/SidebarGroupLabel.vue
var _sfc_setup$55 = SidebarGroupLabel_vue_vue_type_script_setup_true_lang_default.setup;
SidebarGroupLabel_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarGroupLabel.vue",
  );
  return _sfc_setup$55 ? _sfc_setup$55(props, ctx) : void 0;
};
var SidebarGroupLabel_default = SidebarGroupLabel_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarHeader.vue?vue&type=script&setup=true&lang.ts
var SidebarHeader_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarHeader",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-header",
              "data-sidebar": "header",
              class: unref(cn)("gap-2 p-2 flex flex-col", props.class),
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
// resources/js/components/ui/sidebar/SidebarHeader.vue
var _sfc_setup$54 = SidebarHeader_vue_vue_type_script_setup_true_lang_default.setup;
SidebarHeader_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarHeader.vue",
  );
  return _sfc_setup$54 ? _sfc_setup$54(props, ctx) : void 0;
};
var SidebarHeader_default = SidebarHeader_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarInset.vue?vue&type=script&setup=true&lang.ts
var SidebarInset_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarInset",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<main${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-inset",
              class: unref(cn)(
                "bg-background md:peer-data-[variant=inset]:m-2 md:peer-data-[variant=inset]:ml-0 md:peer-data-[variant=inset]:rounded-xl md:peer-data-[variant=inset]:shadow-sm md:peer-data-[variant=inset]:peer-data-[state=collapsed]:ml-2 relative flex w-full flex-1 flex-col",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</main>`);
    };
  },
});
// resources/js/components/ui/sidebar/SidebarInset.vue
var _sfc_setup$53 = SidebarInset_vue_vue_type_script_setup_true_lang_default.setup;
SidebarInset_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarInset.vue",
  );
  return _sfc_setup$53 ? _sfc_setup$53(props, ctx) : void 0;
};
var SidebarInset_default = SidebarInset_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarMenu.vue?vue&type=script&setup=true&lang.ts
var SidebarMenu_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarMenu",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<ul${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-menu",
              "data-sidebar": "menu",
              class: unref(cn)("gap-0 flex w-full min-w-0 flex-col", props.class),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</ul>`);
    };
  },
});
// resources/js/components/ui/sidebar/SidebarMenu.vue
var _sfc_setup$52 = SidebarMenu_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenu_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenu.vue",
  );
  return _sfc_setup$52 ? _sfc_setup$52(props, ctx) : void 0;
};
var SidebarMenu_default = SidebarMenu_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarMenuAction.vue?vue&type=script&setup=true&lang.ts
var SidebarMenuAction_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarMenuAction",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: {
      type: [String, Object, Function],
      default: "button",
    },
    showOnHover: { type: Boolean },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(Primitive),
          mergeProps(
            {
              "data-slot": "sidebar-menu-action",
              "data-sidebar": "menu-action",
              class: unref(cn)(
                "text-sidebar-foreground ring-sidebar-ring hover:bg-sidebar-accent hover:text-sidebar-accent-foreground peer-hover/menu-button:text-sidebar-accent-foreground absolute top-1.5 right-1 aspect-square w-5 rounded-md p-0 peer-data-[size=default]/menu-button:top-1.5 peer-data-[size=lg]/menu-button:top-2.5 peer-data-[size=sm]/menu-button:top-1 focus-visible:ring-2 [&>svg]:size-4 flex items-center justify-center outline-hidden transition-transform group-data-[collapsible=icon]:hidden after:absolute after:-inset-2 md:after:hidden [&>svg]:shrink-0",
                __props.showOnHover &&
                  "group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 peer-data-active/menu-button:text-sidebar-accent-foreground aria-expanded:opacity-100 md:opacity-0",
                props.class,
              ),
              as: __props.as,
              "as-child": __props.asChild,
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
// resources/js/components/ui/sidebar/SidebarMenuAction.vue
var _sfc_setup$51 = SidebarMenuAction_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenuAction_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenuAction.vue",
  );
  return _sfc_setup$51 ? _sfc_setup$51(props, ctx) : void 0;
};
// resources/js/components/ui/sidebar/SidebarMenuBadge.vue?vue&type=script&setup=true&lang.ts
var SidebarMenuBadge_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarMenuBadge",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-menu-badge",
              "data-sidebar": "menu-badge",
              class: unref(cn)(
                "text-sidebar-foreground peer-hover/menu-button:text-sidebar-accent-foreground peer-data-active/menu-button:text-sidebar-accent-foreground pointer-events-none absolute right-1 h-5 min-w-5 rounded-md px-1 text-xs font-medium peer-data-[size=default]/menu-button:top-1.5 peer-data-[size=lg]/menu-button:top-2.5 peer-data-[size=sm]/menu-button:top-1 flex items-center justify-center tabular-nums select-none group-data-[collapsible=icon]:hidden",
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
// resources/js/components/ui/sidebar/SidebarMenuBadge.vue
var _sfc_setup$50 = SidebarMenuBadge_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenuBadge_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenuBadge.vue",
  );
  return _sfc_setup$50 ? _sfc_setup$50(props, ctx) : void 0;
};
// resources/js/components/ui/tooltip/Tooltip.vue?vue&type=script&setup=true&lang.ts
var Tooltip_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "Tooltip",
  __ssrInlineRender: true,
  props: {
    defaultOpen: { type: Boolean },
    open: { type: Boolean },
    delayDuration: {},
    disableHoverableContent: { type: Boolean },
    disableClosingTrigger: { type: Boolean },
    disabled: { type: Boolean },
    ignoreNonKeyboardFocus: { type: Boolean },
  },
  emits: ["update:open"],
  setup(__props, { emit: __emit }) {
    const forwarded = useForwardPropsEmits(__props, __emit);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(TooltipRoot),
          mergeProps({ "data-slot": "tooltip" }, unref(forwarded), _attrs),
          {
            default: withCtx((slotProps, _push, _parent, _scopeId) => {
              if (_push)
                ssrRenderSlot(_ctx.$slots, "default", slotProps, null, _push, _parent, _scopeId);
              else return [renderSlot(_ctx.$slots, "default", slotProps)];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/tooltip/Tooltip.vue
var _sfc_setup$49 = Tooltip_vue_vue_type_script_setup_true_lang_default.setup;
Tooltip_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/tooltip/Tooltip.vue",
  );
  return _sfc_setup$49 ? _sfc_setup$49(props, ctx) : void 0;
};
var Tooltip_default = Tooltip_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/tooltip/TooltipContent.vue?vue&type=script&setup=true&lang.ts
var TooltipContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  inheritAttrs: false,
  __name: "TooltipContent",
  __ssrInlineRender: true,
  props: {
    forceMount: { type: Boolean },
    ariaLabel: {},
    asChild: { type: Boolean },
    as: {},
    side: {},
    sideOffset: { default: 0 },
    fallbackAxisSideDirection: {},
    align: {},
    alignOffset: {},
    avoidCollisions: { type: Boolean },
    collisionBoundary: {},
    collisionPadding: {},
    arrowPadding: {},
    sticky: {},
    hideWhenDetached: { type: Boolean },
    positionStrategy: {},
    updatePositionStrategy: {},
    class: { type: [Boolean, null, String, Object, Array] },
  },
  emits: ["escapeKeyDown", "pointerDownOutside"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emits = __emit;
    const delegatedProps = reactiveOmit(props, "class");
    const forwarded = useForwardPropsEmits(delegatedProps, emits);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(TooltipPortal),
          _attrs,
          {
            default: withCtx((_, _push, _parent, _scopeId) => {
              if (_push)
                _push(
                  ssrRenderComponent(
                    unref(TooltipContent),
                    mergeProps(
                      { "data-slot": "tooltip-content" },
                      {
                        ...unref(forwarded),
                        ..._ctx.$attrs,
                      },
                      {
                        class: unref(cn)(
                          "data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95 data-[state=delayed-open]:animate-in data-[state=delayed-open]:fade-in-0 data-[state=delayed-open]:zoom-in-95 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs has-data-[slot=kbd]:pr-1.5 **:data-[slot=kbd]:relative **:data-[slot=kbd]:isolate **:data-[slot=kbd]:z-50 **:data-[slot=kbd]:rounded-sm bg-foreground text-background z-50 w-fit max-w-xs origin-(--reka-tooltip-content-transform-origin)",
                          props.class,
                        ),
                      },
                    ),
                    {
                      default: withCtx((_, _push, _parent, _scopeId) => {
                        if (_push) {
                          ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                          _push(
                            ssrRenderComponent(
                              unref(TooltipArrow),
                              {
                                class:
                                  "size-2.5 rotate-45 rounded-xs bg-foreground fill-foreground z-50 translate-y-[calc(-50%_-_2px)]",
                              },
                              null,
                              _parent,
                              _scopeId,
                            ),
                          );
                        } else
                          return [
                            renderSlot(_ctx.$slots, "default"),
                            createVNode(unref(TooltipArrow), {
                              class:
                                "size-2.5 rotate-45 rounded-xs bg-foreground fill-foreground z-50 translate-y-[calc(-50%_-_2px)]",
                            }),
                          ];
                      }),
                      _: 3,
                    },
                    _parent,
                    _scopeId,
                  ),
                );
              else
                return [
                  createVNode(
                    unref(TooltipContent),
                    mergeProps(
                      { "data-slot": "tooltip-content" },
                      {
                        ...unref(forwarded),
                        ..._ctx.$attrs,
                      },
                      {
                        class: unref(cn)(
                          "data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95 data-[state=delayed-open]:animate-in data-[state=delayed-open]:fade-in-0 data-[state=delayed-open]:zoom-in-95 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs has-data-[slot=kbd]:pr-1.5 **:data-[slot=kbd]:relative **:data-[slot=kbd]:isolate **:data-[slot=kbd]:z-50 **:data-[slot=kbd]:rounded-sm bg-foreground text-background z-50 w-fit max-w-xs origin-(--reka-tooltip-content-transform-origin)",
                          props.class,
                        ),
                      },
                    ),
                    {
                      default: withCtx(() => [
                        renderSlot(_ctx.$slots, "default"),
                        createVNode(unref(TooltipArrow), {
                          class:
                            "size-2.5 rotate-45 rounded-xs bg-foreground fill-foreground z-50 translate-y-[calc(-50%_-_2px)]",
                        }),
                      ]),
                      _: 3,
                    },
                    16,
                    ["class"],
                  ),
                ];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/tooltip/TooltipContent.vue
var _sfc_setup$48 = TooltipContent_vue_vue_type_script_setup_true_lang_default.setup;
TooltipContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/tooltip/TooltipContent.vue",
  );
  return _sfc_setup$48 ? _sfc_setup$48(props, ctx) : void 0;
};
var TooltipContent_default = TooltipContent_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/tooltip/TooltipProvider.vue?vue&type=script&setup=true&lang.ts
var TooltipProvider_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "TooltipProvider",
  __ssrInlineRender: true,
  props: {
    delayDuration: { default: 0 },
    skipDelayDuration: {},
    disableHoverableContent: { type: Boolean },
    disableClosingTrigger: { type: Boolean },
    disabled: { type: Boolean },
    ignoreNonKeyboardFocus: { type: Boolean },
    content: {},
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(TooltipProvider),
          mergeProps(props, _attrs),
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
// resources/js/components/ui/tooltip/TooltipProvider.vue
var _sfc_setup$47 = TooltipProvider_vue_vue_type_script_setup_true_lang_default.setup;
TooltipProvider_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/tooltip/TooltipProvider.vue",
  );
  return _sfc_setup$47 ? _sfc_setup$47(props, ctx) : void 0;
};
// resources/js/components/ui/tooltip/TooltipTrigger.vue?vue&type=script&setup=true&lang.ts
var TooltipTrigger_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "TooltipTrigger",
  __ssrInlineRender: true,
  props: {
    reference: {},
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(TooltipTrigger),
          mergeProps({ "data-slot": "tooltip-trigger" }, props, _attrs),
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
// resources/js/components/ui/tooltip/TooltipTrigger.vue
var _sfc_setup$46 = TooltipTrigger_vue_vue_type_script_setup_true_lang_default.setup;
TooltipTrigger_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/tooltip/TooltipTrigger.vue",
  );
  return _sfc_setup$46 ? _sfc_setup$46(props, ctx) : void 0;
};
var TooltipTrigger_default = TooltipTrigger_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarMenuButtonChild.vue?vue&type=script&setup=true&lang.ts
var SidebarMenuButtonChild_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "SidebarMenuButtonChild",
    __ssrInlineRender: true,
    props: {
      variant: { default: "default" },
      size: { default: "default" },
      isActive: { type: Boolean },
      class: { type: [Boolean, null, String, Object, Array] },
      asChild: { type: Boolean },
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
                "data-slot": "sidebar-menu-button",
                "data-sidebar": "menu-button",
                "data-size": __props.size,
                "data-active": __props.isActive || void 0,
                class: unref(cn)(
                  unref(sidebarMenuButtonVariants)({
                    variant: __props.variant,
                    size: __props.size,
                  }),
                  props.class,
                ),
                as: __props.as,
                "as-child": __props.asChild,
              },
              _ctx.$attrs,
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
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
// resources/js/components/ui/sidebar/SidebarMenuButtonChild.vue
var _sfc_setup$45 = SidebarMenuButtonChild_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenuButtonChild_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenuButtonChild.vue",
  );
  return _sfc_setup$45 ? _sfc_setup$45(props, ctx) : void 0;
};
var SidebarMenuButtonChild_default =
  SidebarMenuButtonChild_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarMenuButton.vue?vue&type=script&setup=true&lang.ts
var SidebarMenuButton_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  inheritAttrs: false,
  __name: "SidebarMenuButton",
  __ssrInlineRender: true,
  props: {
    variant: { default: "default" },
    size: { default: "default" },
    isActive: { type: Boolean },
    class: { type: [Boolean, null, String, Object, Array] },
    asChild: { type: Boolean },
    as: {
      type: [String, Object, Function],
      default: "button",
    },
    tooltip: {},
  },
  setup(__props) {
    const props = __props;
    const { isMobile, state } = useSidebar();
    const delegatedProps = reactiveOmit(props, "tooltip");
    return (_ctx, _push, _parent, _attrs) => {
      if (!__props.tooltip)
        _push(
          ssrRenderComponent(
            SidebarMenuButtonChild_default,
            mergeProps(
              {
                ...unref(delegatedProps),
                ..._ctx.$attrs,
              },
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                else return [renderSlot(_ctx.$slots, "default")];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      else
        _push(
          ssrRenderComponent(
            unref(Tooltip_default),
            _attrs,
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push) {
                  _push(
                    ssrRenderComponent(
                      unref(TooltipTrigger_default),
                      { "as-child": "" },
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push)
                            _push(
                              ssrRenderComponent(
                                SidebarMenuButtonChild_default,
                                {
                                  ...unref(delegatedProps),
                                  ..._ctx.$attrs,
                                },
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push)
                                      ssrRenderSlot(
                                        _ctx.$slots,
                                        "default",
                                        {},
                                        null,
                                        _push,
                                        _parent,
                                        _scopeId,
                                      );
                                    else return [renderSlot(_ctx.$slots, "default")];
                                  }),
                                  _: 3,
                                },
                                _parent,
                                _scopeId,
                              ),
                            );
                          else
                            return [
                              createVNode(
                                SidebarMenuButtonChild_default,
                                {
                                  ...unref(delegatedProps),
                                  ..._ctx.$attrs,
                                },
                                {
                                  default: withCtx(() => [renderSlot(_ctx.$slots, "default")]),
                                  _: 3,
                                },
                                16,
                              ),
                            ];
                        }),
                        _: 3,
                      },
                      _parent,
                      _scopeId,
                    ),
                  );
                  _push(
                    ssrRenderComponent(
                      unref(TooltipContent_default),
                      {
                        side: "right",
                        align: "center",
                        hidden: unref(state) !== "collapsed" || unref(isMobile),
                      },
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push) {
                            if (typeof __props.tooltip === "string")
                              _push(`<!--[-->${ssrInterpolate(__props.tooltip)}<!--]-->`);
                            else
                              ssrRenderVNode(
                                _push,
                                createVNode(resolveDynamicComponent(__props.tooltip), null, null),
                                _parent,
                                _scopeId,
                              );
                          } else
                            return [
                              typeof __props.tooltip === "string"
                                ? (openBlock(),
                                  createBlock(
                                    Fragment,
                                    { key: 0 },
                                    [createTextVNode(toDisplayString(__props.tooltip), 1)],
                                    64,
                                  ))
                                : (openBlock(),
                                  createBlock(resolveDynamicComponent(__props.tooltip), {
                                    key: 1,
                                  })),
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
                    createVNode(
                      unref(TooltipTrigger_default),
                      { "as-child": "" },
                      {
                        default: withCtx(() => [
                          createVNode(
                            SidebarMenuButtonChild_default,
                            {
                              ...unref(delegatedProps),
                              ..._ctx.$attrs,
                            },
                            {
                              default: withCtx(() => [renderSlot(_ctx.$slots, "default")]),
                              _: 3,
                            },
                            16,
                          ),
                        ]),
                        _: 3,
                      },
                    ),
                    createVNode(
                      unref(TooltipContent_default),
                      {
                        side: "right",
                        align: "center",
                        hidden: unref(state) !== "collapsed" || unref(isMobile),
                      },
                      {
                        default: withCtx(() => [
                          typeof __props.tooltip === "string"
                            ? (openBlock(),
                              createBlock(
                                Fragment,
                                { key: 0 },
                                [createTextVNode(toDisplayString(__props.tooltip), 1)],
                                64,
                              ))
                            : (openBlock(),
                              createBlock(resolveDynamicComponent(__props.tooltip), { key: 1 })),
                        ]),
                        _: 1,
                      },
                      8,
                      ["hidden"],
                    ),
                  ];
              }),
              _: 3,
            },
            _parent,
          ),
        );
    };
  },
});
// resources/js/components/ui/sidebar/SidebarMenuButton.vue
var _sfc_setup$44 = SidebarMenuButton_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenuButton_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenuButton.vue",
  );
  return _sfc_setup$44 ? _sfc_setup$44(props, ctx) : void 0;
};
var SidebarMenuButton_default = SidebarMenuButton_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarMenuItem.vue?vue&type=script&setup=true&lang.ts
var SidebarMenuItem_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarMenuItem",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<li${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-menu-item",
              "data-sidebar": "menu-item",
              class: unref(cn)("group/menu-item relative", props.class),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</li>`);
    };
  },
});
// resources/js/components/ui/sidebar/SidebarMenuItem.vue
var _sfc_setup$43 = SidebarMenuItem_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenuItem_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenuItem.vue",
  );
  return _sfc_setup$43 ? _sfc_setup$43(props, ctx) : void 0;
};
var SidebarMenuItem_default = SidebarMenuItem_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarMenuSub.vue?vue&type=script&setup=true&lang.ts
var SidebarMenuSub_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarMenuSub",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<ul${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-menu-sub",
              "data-sidebar": "menu-sub",
              class: unref(cn)(
                "border-sidebar-border mx-3.5 translate-x-px gap-1 border-l px-2.5 py-0.5 group-data-[collapsible=icon]:hidden flex min-w-0 flex-col",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</ul>`);
    };
  },
});
// resources/js/components/ui/sidebar/SidebarMenuSub.vue
var _sfc_setup$42 = SidebarMenuSub_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenuSub_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenuSub.vue",
  );
  return _sfc_setup$42 ? _sfc_setup$42(props, ctx) : void 0;
};
// resources/js/components/ui/sidebar/SidebarMenuSubButton.vue?vue&type=script&setup=true&lang.ts
var SidebarMenuSubButton_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "SidebarMenuSubButton",
    __ssrInlineRender: true,
    props: {
      asChild: { type: Boolean },
      as: {
        type: [String, Object, Function],
        default: "a",
      },
      size: { default: "md" },
      isActive: { type: Boolean },
      class: { type: [Boolean, null, String, Object, Array] },
    },
    setup(__props) {
      const props = __props;
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(Primitive),
            mergeProps(
              {
                "data-slot": "sidebar-menu-sub-button",
                "data-sidebar": "menu-sub-button",
                as: __props.as,
                "as-child": __props.asChild,
                "data-size": __props.size,
                "data-active": __props.isActive || void 0,
                class: unref(cn)(
                  "text-sidebar-foreground ring-sidebar-ring hover:bg-sidebar-accent hover:text-sidebar-accent-foreground active:bg-sidebar-accent active:text-sidebar-accent-foreground [&>svg]:text-sidebar-accent-foreground data-active:bg-sidebar-accent data-active:text-sidebar-accent-foreground h-7 gap-2 rounded-md px-2 focus-visible:ring-2 data-[size=md]:text-sm data-[size=sm]:text-xs [&>svg]:size-4 flex min-w-0 -translate-x-px items-center overflow-hidden outline-hidden group-data-[collapsible=icon]:hidden disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 [&>span:last-child]:truncate [&>svg]:shrink-0",
                  props.class,
                ),
              },
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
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
// resources/js/components/ui/sidebar/SidebarMenuSubButton.vue
var _sfc_setup$41 = SidebarMenuSubButton_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenuSubButton_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenuSubButton.vue",
  );
  return _sfc_setup$41 ? _sfc_setup$41(props, ctx) : void 0;
};
// resources/js/components/ui/sidebar/SidebarMenuSubItem.vue?vue&type=script&setup=true&lang.ts
var SidebarMenuSubItem_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarMenuSubItem",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<li${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "sidebar-menu-sub-item",
              "data-sidebar": "menu-sub-item",
              class: unref(cn)("group/menu-sub-item relative", props.class),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</li>`);
    };
  },
});
// resources/js/components/ui/sidebar/SidebarMenuSubItem.vue
var _sfc_setup$40 = SidebarMenuSubItem_vue_vue_type_script_setup_true_lang_default.setup;
SidebarMenuSubItem_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarMenuSubItem.vue",
  );
  return _sfc_setup$40 ? _sfc_setup$40(props, ctx) : void 0;
};
// resources/js/components/ui/sidebar/SidebarProvider.vue?vue&type=script&setup=true&lang.ts
var SidebarProvider_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarProvider",
  __ssrInlineRender: true,
  props: {
    defaultOpen: {
      type: Boolean,
      default: !defaultDocument?.cookie.includes(`${SIDEBAR_COOKIE_NAME}=false`),
    },
    open: {
      type: Boolean,
      default: void 0,
    },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  emits: ["update:open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emits = __emit;
    const isMobile = useMediaQuery(`(max-width: 767px)`);
    const openMobile = ref(false);
    const open = useVModel(props, "open", emits, {
      defaultValue: props.defaultOpen ?? false,
      passive: props.open === void 0,
    });
    function setOpen(value) {
      open.value = value;
      document.cookie = `${SIDEBAR_COOKIE_NAME}=${open.value}; path=/; max-age=${SIDEBAR_COOKIE_MAX_AGE}`;
    }
    function setOpenMobile(value) {
      openMobile.value = value;
    }
    function toggleSidebar() {
      return isMobile.value ? setOpenMobile(!openMobile.value) : setOpen(!open.value);
    }
    useEventListener("keydown", (event) => {
      if (event.key === "b" && (event.metaKey || event.ctrlKey)) {
        event.preventDefault();
        toggleSidebar();
      }
    });
    provideSidebarContext({
      state: computed(() => (open.value ? "expanded" : "collapsed")),
      open,
      setOpen,
      isMobile,
      openMobile,
      setOpenMobile,
      toggleSidebar,
    });
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(TooltipProvider),
          mergeProps({ "delay-duration": 0 }, _attrs),
          {
            default: withCtx((_, _push, _parent, _scopeId) => {
              if (_push) {
                _push(
                  `<div${ssrRenderAttrs(
                    mergeProps(
                      {
                        "data-slot": "sidebar-wrapper",
                        style: {
                          "--sidebar-width": unref(SIDEBAR_WIDTH),
                          "--sidebar-width-icon": unref(SIDEBAR_WIDTH_ICON),
                        },
                        class: unref(cn)(
                          "group/sidebar-wrapper has-data-[variant=inset]:bg-sidebar flex min-h-svh w-full",
                          props.class,
                        ),
                      },
                      _ctx.$attrs,
                    ),
                  )}${_scopeId}>`,
                );
                ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                _push(`</div>`);
              } else
                return [
                  createVNode(
                    "div",
                    mergeProps(
                      {
                        "data-slot": "sidebar-wrapper",
                        style: {
                          "--sidebar-width": unref(SIDEBAR_WIDTH),
                          "--sidebar-width-icon": unref(SIDEBAR_WIDTH_ICON),
                        },
                        class: unref(cn)(
                          "group/sidebar-wrapper has-data-[variant=inset]:bg-sidebar flex min-h-svh w-full",
                          props.class,
                        ),
                      },
                      _ctx.$attrs,
                    ),
                    [renderSlot(_ctx.$slots, "default")],
                    16,
                  ),
                ];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/sidebar/SidebarProvider.vue
var _sfc_setup$39 = SidebarProvider_vue_vue_type_script_setup_true_lang_default.setup;
SidebarProvider_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarProvider.vue",
  );
  return _sfc_setup$39 ? _sfc_setup$39(props, ctx) : void 0;
};
var SidebarProvider_default = SidebarProvider_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarRail.vue?vue&type=script&setup=true&lang.ts
var SidebarRail_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarRail",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    const { toggleSidebar } = useSidebar();
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<button${ssrRenderAttrs(
          mergeProps(
            {
              "data-sidebar": "rail",
              "data-slot": "sidebar-rail",
              "aria-label": "Toggle Sidebar",
              tabindex: -1,
              title: "Toggle Sidebar",
              class: unref(cn)(
                "hover:after:bg-sidebar-border absolute inset-y-0 z-20 hidden w-4 transition-all ease-linear group-data-[side=left]:-right-4 group-data-[side=right]:left-0 after:absolute after:inset-y-0 after:start-1/2 after:w-0.5 sm:flex ltr:-translate-x-1/2 rtl:-translate-x-1/2",
                "in-data-[side=left]:cursor-w-resize in-data-[side=right]:cursor-e-resize",
                "[[data-side=left][data-state=collapsed]_&]:cursor-e-resize [[data-side=right][data-state=collapsed]_&]:cursor-w-resize",
                "group-data-[collapsible=offcanvas]:translate-x-0 group-data-[collapsible=offcanvas]:after:left-full hover:group-data-[collapsible=offcanvas]:bg-sidebar",
                "[[data-side=left][data-collapsible=offcanvas]_&]:-right-2",
                "[[data-side=right][data-collapsible=offcanvas]_&]:-left-2",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</button>`);
    };
  },
});
// resources/js/components/ui/sidebar/SidebarRail.vue
var _sfc_setup$38 = SidebarRail_vue_vue_type_script_setup_true_lang_default.setup;
SidebarRail_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarRail.vue",
  );
  return _sfc_setup$38 ? _sfc_setup$38(props, ctx) : void 0;
};
var SidebarRail_default = SidebarRail_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/separator/Separator.vue?vue&type=script&setup=true&lang.ts
var Separator_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "Separator",
  __ssrInlineRender: true,
  props: {
    orientation: { default: "horizontal" },
    decorative: {
      type: Boolean,
      default: true,
    },
    asChild: { type: Boolean },
    as: {},
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class");
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(Separator),
          mergeProps(
            { "data-slot": "separator" },
            unref(delegatedProps),
            {
              class: unref(cn)(
                "shrink-0 bg-border data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full data-[orientation=vertical]:w-px data-[orientation=vertical]:self-stretch",
                props.class,
              ),
            },
            _attrs,
          ),
          null,
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/separator/Separator.vue
var _sfc_setup$37 = Separator_vue_vue_type_script_setup_true_lang_default.setup;
Separator_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/separator/Separator.vue",
  );
  return _sfc_setup$37 ? _sfc_setup$37(props, ctx) : void 0;
};
var Separator_default = Separator_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/SidebarSeparator.vue?vue&type=script&setup=true&lang.ts
var SidebarSeparator_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarSeparator",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(Separator_default),
          mergeProps(
            {
              "data-slot": "sidebar-separator",
              "data-sidebar": "separator",
              class: unref(cn)("bg-sidebar-border mx-2 w-auto", props.class),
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
// resources/js/components/ui/sidebar/SidebarSeparator.vue
var _sfc_setup$36 = SidebarSeparator_vue_vue_type_script_setup_true_lang_default.setup;
SidebarSeparator_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarSeparator.vue",
  );
  return _sfc_setup$36 ? _sfc_setup$36(props, ctx) : void 0;
};
// resources/js/components/ui/sidebar/SidebarTrigger.vue?vue&type=script&setup=true&lang.ts
var SidebarTrigger_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "SidebarTrigger",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    const { toggleSidebar } = useSidebar();
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(Button_default),
          mergeProps(
            {
              "data-sidebar": "trigger",
              "data-slot": "sidebar-trigger",
              variant: "ghost",
              size: "icon-sm",
              class: unref(cn)("", props.class),
              onClick: unref(toggleSidebar),
            },
            _attrs,
          ),
          {
            default: withCtx((_, _push, _parent, _scopeId) => {
              if (_push) {
                _push(
                  ssrRenderComponent(
                    unref(PanelLeftIcon),
                    { class: "cn-rtl-flip" },
                    null,
                    _parent,
                    _scopeId,
                  ),
                );
                _push(`<span class="sr-only"${_scopeId}>Toggle Sidebar</span>`);
              } else
                return [
                  createVNode(unref(PanelLeftIcon), { class: "cn-rtl-flip" }),
                  createVNode("span", { class: "sr-only" }, "Toggle Sidebar"),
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
// resources/js/components/ui/sidebar/SidebarTrigger.vue
var _sfc_setup$35 = SidebarTrigger_vue_vue_type_script_setup_true_lang_default.setup;
SidebarTrigger_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/sidebar/SidebarTrigger.vue",
  );
  return _sfc_setup$35 ? _sfc_setup$35(props, ctx) : void 0;
};
var SidebarTrigger_default = SidebarTrigger_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/sidebar/index.ts
var sidebarMenuButtonVariants = cva(
  "ring-sidebar-ring hover:bg-sidebar-accent hover:text-sidebar-accent-foreground active:bg-sidebar-accent active:text-sidebar-accent-foreground data-active:bg-sidebar-accent data-active:text-sidebar-accent-foreground data-[state=open]:hover:bg-sidebar-accent data-[state=open]:hover:text-sidebar-accent-foreground gap-2 rounded-md p-2 text-left text-sm transition-[width,height,padding] group-has-data-[sidebar=menu-action]/menu-item:pr-8 group-data-[collapsible=icon]:size-8! group-data-[collapsible=icon]:p-2! focus-visible:ring-2 data-active:font-medium peer/menu-button group/menu-button flex w-full items-center overflow-hidden outline-hidden disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 [&_svg]:size-4 [&_svg]:shrink-0 [&>span:last-child]:truncate",
  {
    variants: {
      variant: {
        default: "hover:bg-sidebar-accent hover:text-sidebar-accent-foreground",
        outline:
          "bg-background hover:bg-sidebar-accent hover:text-sidebar-accent-foreground shadow-[0_0_0_1px_var(--sidebar-border)] hover:shadow-[0_0_0_1px_var(--sidebar-accent)]",
      },
      size: {
        default: "h-8 text-sm",
        sm: "h-7 text-xs",
        lg: "h-12 text-sm group-data-[collapsible=icon]:p-0!",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  },
);
// resources/js/components/dashboard/WorkspaceSwitcher.vue?vue&type=script&setup=true&lang.ts
var WorkspaceSwitcher_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "WorkspaceSwitcher",
  __ssrInlineRender: true,
  props: {
    active: {},
    workspaces: {},
    busy: { type: Boolean },
  },
  emits: ["select", "create"],
  setup(__props) {
    const { isMobile } = useSidebar();
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(SidebarMenu_default),
          _attrs,
          {
            default: withCtx((_, _push, _parent, _scopeId) => {
              if (_push)
                _push(
                  ssrRenderComponent(
                    unref(SidebarMenuItem_default),
                    null,
                    {
                      default: withCtx((_, _push, _parent, _scopeId) => {
                        if (_push)
                          _push(
                            ssrRenderComponent(
                              unref(DropdownMenu_default),
                              null,
                              {
                                default: withCtx((_, _push, _parent, _scopeId) => {
                                  if (_push) {
                                    _push(
                                      ssrRenderComponent(
                                        unref(DropdownMenuTrigger_default),
                                        { "as-child": "" },
                                        {
                                          default: withCtx((_, _push, _parent, _scopeId) => {
                                            if (_push)
                                              _push(
                                                ssrRenderComponent(
                                                  unref(SidebarMenuButton_default),
                                                  {
                                                    size: "lg",
                                                    disabled: __props.busy,
                                                    class:
                                                      "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                                  },
                                                  {
                                                    default: withCtx(
                                                      (_, _push, _parent, _scopeId) => {
                                                        if (_push) {
                                                          _push(
                                                            `<span class="sr-only"${_scopeId}>${ssrInterpolate(unref(t)("Switch workspace", "Cambiar de espacio"))}</span><div class="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground"${_scopeId}>`,
                                                          );
                                                          _push(
                                                            ssrRenderComponent(
                                                              unref(Building2),
                                                              { "aria-hidden": "true" },
                                                              null,
                                                              _parent,
                                                              _scopeId,
                                                            ),
                                                          );
                                                          _push(
                                                            `</div><div class="grid min-w-0 flex-1 text-left text-sm leading-tight"${_scopeId}><span class="truncate font-medium"${_scopeId}>${ssrInterpolate(__props.active?.name ?? unref(t)("Workspaces", "Espacios de trabajo"))}</span><span class="truncate text-xs capitalize"${_scopeId}>${ssrInterpolate(__props.active?.role ?? unref(t)("Choose a workspace", "Elige un espacio"))}</span></div>`,
                                                          );
                                                          _push(
                                                            ssrRenderComponent(
                                                              unref(ChevronsUpDown),
                                                              {
                                                                class: "ml-auto",
                                                                "aria-hidden": "true",
                                                              },
                                                              null,
                                                              _parent,
                                                              _scopeId,
                                                            ),
                                                          );
                                                        } else
                                                          return [
                                                            createVNode(
                                                              "span",
                                                              { class: "sr-only" },
                                                              toDisplayString(
                                                                unref(t)(
                                                                  "Switch workspace",
                                                                  "Cambiar de espacio",
                                                                ),
                                                              ),
                                                              1,
                                                            ),
                                                            createVNode(
                                                              "div",
                                                              {
                                                                class:
                                                                  "flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground",
                                                              },
                                                              [
                                                                createVNode(unref(Building2), {
                                                                  "aria-hidden": "true",
                                                                }),
                                                              ],
                                                            ),
                                                            createVNode(
                                                              "div",
                                                              {
                                                                class:
                                                                  "grid min-w-0 flex-1 text-left text-sm leading-tight",
                                                              },
                                                              [
                                                                createVNode(
                                                                  "span",
                                                                  { class: "truncate font-medium" },
                                                                  toDisplayString(
                                                                    __props.active?.name ??
                                                                      unref(t)(
                                                                        "Workspaces",
                                                                        "Espacios de trabajo",
                                                                      ),
                                                                  ),
                                                                  1,
                                                                ),
                                                                createVNode(
                                                                  "span",
                                                                  {
                                                                    class:
                                                                      "truncate text-xs capitalize",
                                                                  },
                                                                  toDisplayString(
                                                                    __props.active?.role ??
                                                                      unref(t)(
                                                                        "Choose a workspace",
                                                                        "Elige un espacio",
                                                                      ),
                                                                  ),
                                                                  1,
                                                                ),
                                                              ],
                                                            ),
                                                            createVNode(unref(ChevronsUpDown), {
                                                              class: "ml-auto",
                                                              "aria-hidden": "true",
                                                            }),
                                                          ];
                                                      },
                                                    ),
                                                    _: 1,
                                                  },
                                                  _parent,
                                                  _scopeId,
                                                ),
                                              );
                                            else
                                              return [
                                                createVNode(
                                                  unref(SidebarMenuButton_default),
                                                  {
                                                    size: "lg",
                                                    disabled: __props.busy,
                                                    class:
                                                      "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                                  },
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(
                                                        "span",
                                                        { class: "sr-only" },
                                                        toDisplayString(
                                                          unref(t)(
                                                            "Switch workspace",
                                                            "Cambiar de espacio",
                                                          ),
                                                        ),
                                                        1,
                                                      ),
                                                      createVNode(
                                                        "div",
                                                        {
                                                          class:
                                                            "flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground",
                                                        },
                                                        [
                                                          createVNode(unref(Building2), {
                                                            "aria-hidden": "true",
                                                          }),
                                                        ],
                                                      ),
                                                      createVNode(
                                                        "div",
                                                        {
                                                          class:
                                                            "grid min-w-0 flex-1 text-left text-sm leading-tight",
                                                        },
                                                        [
                                                          createVNode(
                                                            "span",
                                                            { class: "truncate font-medium" },
                                                            toDisplayString(
                                                              __props.active?.name ??
                                                                unref(t)(
                                                                  "Workspaces",
                                                                  "Espacios de trabajo",
                                                                ),
                                                            ),
                                                            1,
                                                          ),
                                                          createVNode(
                                                            "span",
                                                            {
                                                              class: "truncate text-xs capitalize",
                                                            },
                                                            toDisplayString(
                                                              __props.active?.role ??
                                                                unref(t)(
                                                                  "Choose a workspace",
                                                                  "Elige un espacio",
                                                                ),
                                                            ),
                                                            1,
                                                          ),
                                                        ],
                                                      ),
                                                      createVNode(unref(ChevronsUpDown), {
                                                        class: "ml-auto",
                                                        "aria-hidden": "true",
                                                      }),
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
                                        unref(DropdownMenuContent_default),
                                        {
                                          class: "min-w-56 rounded-lg",
                                          align: "start",
                                          side: unref(isMobile) ? "bottom" : "right",
                                          "side-offset": 4,
                                        },
                                        {
                                          default: withCtx((_, _push, _parent, _scopeId) => {
                                            if (_push) {
                                              _push(
                                                ssrRenderComponent(
                                                  unref(DropdownMenuLabel_default),
                                                  { class: "text-xs text-muted-foreground" },
                                                  {
                                                    default: withCtx(
                                                      (_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                          _push(
                                                            `${ssrInterpolate(unref(t)("Workspaces", "Espacios de trabajo"))}`,
                                                          );
                                                        else
                                                          return [
                                                            createTextVNode(
                                                              toDisplayString(
                                                                unref(t)(
                                                                  "Workspaces",
                                                                  "Espacios de trabajo",
                                                                ),
                                                              ),
                                                              1,
                                                            ),
                                                          ];
                                                      },
                                                    ),
                                                    _: 1,
                                                  },
                                                  _parent,
                                                  _scopeId,
                                                ),
                                              );
                                              _push(
                                                ssrRenderComponent(
                                                  unref(DropdownMenuGroup_default),
                                                  null,
                                                  {
                                                    default: withCtx(
                                                      (_, _push, _parent, _scopeId) => {
                                                        if (_push) {
                                                          _push(`<!--[-->`);
                                                          ssrRenderList(
                                                            __props.workspaces,
                                                            (space) => {
                                                              _push(
                                                                ssrRenderComponent(
                                                                  unref(DropdownMenuItem_default),
                                                                  {
                                                                    key: space.id,
                                                                    class: "gap-2 p-2",
                                                                    "aria-current":
                                                                      space.id ===
                                                                      __props.active?.id
                                                                        ? "true"
                                                                        : void 0,
                                                                    onSelect: ($event) =>
                                                                      _ctx.$emit(
                                                                        "select",
                                                                        space.id,
                                                                      ),
                                                                  },
                                                                  {
                                                                    default: withCtx(
                                                                      (
                                                                        _,
                                                                        _push,
                                                                        _parent,
                                                                        _scopeId,
                                                                      ) => {
                                                                        if (_push) {
                                                                          _push(
                                                                            `<div class="flex size-6 shrink-0 items-center justify-center rounded-sm border"${_scopeId}>`,
                                                                          );
                                                                          _push(
                                                                            ssrRenderComponent(
                                                                              unref(Building2),
                                                                              {
                                                                                class: "size-3.5",
                                                                                "aria-hidden":
                                                                                  "true",
                                                                              },
                                                                              null,
                                                                              _parent,
                                                                              _scopeId,
                                                                            ),
                                                                          );
                                                                          _push(
                                                                            `</div><span class="min-w-0 flex-1 truncate"${_scopeId}>${ssrInterpolate(space.name)}</span>`,
                                                                          );
                                                                          if (
                                                                            space.id ===
                                                                            __props.active?.id
                                                                          )
                                                                            _push(
                                                                              ssrRenderComponent(
                                                                                unref(Check),
                                                                                {
                                                                                  "aria-hidden":
                                                                                    "true",
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                              ),
                                                                            );
                                                                          else _push(`<!---->`);
                                                                        } else
                                                                          return [
                                                                            createVNode(
                                                                              "div",
                                                                              {
                                                                                class:
                                                                                  "flex size-6 shrink-0 items-center justify-center rounded-sm border",
                                                                              },
                                                                              [
                                                                                createVNode(
                                                                                  unref(Building2),
                                                                                  {
                                                                                    class:
                                                                                      "size-3.5",
                                                                                    "aria-hidden":
                                                                                      "true",
                                                                                  },
                                                                                ),
                                                                              ],
                                                                            ),
                                                                            createVNode(
                                                                              "span",
                                                                              {
                                                                                class:
                                                                                  "min-w-0 flex-1 truncate",
                                                                              },
                                                                              toDisplayString(
                                                                                space.name,
                                                                              ),
                                                                              1,
                                                                            ),
                                                                            space.id ===
                                                                            __props.active?.id
                                                                              ? (openBlock(),
                                                                                createBlock(
                                                                                  unref(Check),
                                                                                  {
                                                                                    key: 0,
                                                                                    "aria-hidden":
                                                                                      "true",
                                                                                  },
                                                                                ))
                                                                              : createCommentVNode(
                                                                                  "",
                                                                                  true,
                                                                                ),
                                                                          ];
                                                                      },
                                                                    ),
                                                                    _: 2,
                                                                  },
                                                                  _parent,
                                                                  _scopeId,
                                                                ),
                                                              );
                                                            },
                                                          );
                                                          _push(`<!--]-->`);
                                                        } else
                                                          return [
                                                            (openBlock(true),
                                                            createBlock(
                                                              Fragment,
                                                              null,
                                                              renderList(
                                                                __props.workspaces,
                                                                (space) => {
                                                                  return (
                                                                    openBlock(),
                                                                    createBlock(
                                                                      unref(
                                                                        DropdownMenuItem_default,
                                                                      ),
                                                                      {
                                                                        key: space.id,
                                                                        class: "gap-2 p-2",
                                                                        "aria-current":
                                                                          space.id ===
                                                                          __props.active?.id
                                                                            ? "true"
                                                                            : void 0,
                                                                        onSelect: ($event) =>
                                                                          _ctx.$emit(
                                                                            "select",
                                                                            space.id,
                                                                          ),
                                                                      },
                                                                      {
                                                                        default: withCtx(() => [
                                                                          createVNode(
                                                                            "div",
                                                                            {
                                                                              class:
                                                                                "flex size-6 shrink-0 items-center justify-center rounded-sm border",
                                                                            },
                                                                            [
                                                                              createVNode(
                                                                                unref(Building2),
                                                                                {
                                                                                  class: "size-3.5",
                                                                                  "aria-hidden":
                                                                                    "true",
                                                                                },
                                                                              ),
                                                                            ],
                                                                          ),
                                                                          createVNode(
                                                                            "span",
                                                                            {
                                                                              class:
                                                                                "min-w-0 flex-1 truncate",
                                                                            },
                                                                            toDisplayString(
                                                                              space.name,
                                                                            ),
                                                                            1,
                                                                          ),
                                                                          space.id ===
                                                                          __props.active?.id
                                                                            ? (openBlock(),
                                                                              createBlock(
                                                                                unref(Check),
                                                                                {
                                                                                  key: 0,
                                                                                  "aria-hidden":
                                                                                    "true",
                                                                                },
                                                                              ))
                                                                            : createCommentVNode(
                                                                                "",
                                                                                true,
                                                                              ),
                                                                        ]),
                                                                        _: 2,
                                                                      },
                                                                      1032,
                                                                      ["aria-current", "onSelect"],
                                                                    )
                                                                  );
                                                                },
                                                              ),
                                                              128,
                                                            )),
                                                          ];
                                                      },
                                                    ),
                                                    _: 1,
                                                  },
                                                  _parent,
                                                  _scopeId,
                                                ),
                                              );
                                              if (__props.workspaces.length)
                                                _push(
                                                  ssrRenderComponent(
                                                    unref(DropdownMenuSeparator_default),
                                                    null,
                                                    null,
                                                    _parent,
                                                    _scopeId,
                                                  ),
                                                );
                                              else _push(`<!---->`);
                                              _push(
                                                ssrRenderComponent(
                                                  unref(DropdownMenuGroup_default),
                                                  null,
                                                  {
                                                    default: withCtx(
                                                      (_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                          _push(
                                                            ssrRenderComponent(
                                                              unref(DropdownMenuItem_default),
                                                              {
                                                                class: "gap-2 p-2",
                                                                onSelect: ($event) =>
                                                                  _ctx.$emit("create"),
                                                              },
                                                              {
                                                                default: withCtx(
                                                                  (_, _push, _parent, _scopeId) => {
                                                                    if (_push) {
                                                                      _push(
                                                                        `<div class="flex size-6 items-center justify-center rounded-md border"${_scopeId}>`,
                                                                      );
                                                                      _push(
                                                                        ssrRenderComponent(
                                                                          unref(Plus),
                                                                          { "aria-hidden": "true" },
                                                                          null,
                                                                          _parent,
                                                                          _scopeId,
                                                                        ),
                                                                      );
                                                                      _push(
                                                                        `</div><span class="font-medium text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Add workspace", "Añadir espacio"))}</span>`,
                                                                      );
                                                                    } else
                                                                      return [
                                                                        createVNode(
                                                                          "div",
                                                                          {
                                                                            class:
                                                                              "flex size-6 items-center justify-center rounded-md border",
                                                                          },
                                                                          [
                                                                            createVNode(
                                                                              unref(Plus),
                                                                              {
                                                                                "aria-hidden":
                                                                                  "true",
                                                                              },
                                                                            ),
                                                                          ],
                                                                        ),
                                                                        createVNode(
                                                                          "span",
                                                                          {
                                                                            class:
                                                                              "font-medium text-muted-foreground",
                                                                          },
                                                                          toDisplayString(
                                                                            unref(t)(
                                                                              "Add workspace",
                                                                              "Añadir espacio",
                                                                            ),
                                                                          ),
                                                                          1,
                                                                        ),
                                                                      ];
                                                                  },
                                                                ),
                                                                _: 1,
                                                              },
                                                              _parent,
                                                              _scopeId,
                                                            ),
                                                          );
                                                        else
                                                          return [
                                                            createVNode(
                                                              unref(DropdownMenuItem_default),
                                                              {
                                                                class: "gap-2 p-2",
                                                                onSelect: ($event) =>
                                                                  _ctx.$emit("create"),
                                                              },
                                                              {
                                                                default: withCtx(() => [
                                                                  createVNode(
                                                                    "div",
                                                                    {
                                                                      class:
                                                                        "flex size-6 items-center justify-center rounded-md border",
                                                                    },
                                                                    [
                                                                      createVNode(unref(Plus), {
                                                                        "aria-hidden": "true",
                                                                      }),
                                                                    ],
                                                                  ),
                                                                  createVNode(
                                                                    "span",
                                                                    {
                                                                      class:
                                                                        "font-medium text-muted-foreground",
                                                                    },
                                                                    toDisplayString(
                                                                      unref(t)(
                                                                        "Add workspace",
                                                                        "Añadir espacio",
                                                                      ),
                                                                    ),
                                                                    1,
                                                                  ),
                                                                ]),
                                                                _: 1,
                                                              },
                                                              8,
                                                              ["onSelect"],
                                                            ),
                                                          ];
                                                      },
                                                    ),
                                                    _: 1,
                                                  },
                                                  _parent,
                                                  _scopeId,
                                                ),
                                              );
                                            } else
                                              return [
                                                createVNode(
                                                  unref(DropdownMenuLabel_default),
                                                  { class: "text-xs text-muted-foreground" },
                                                  {
                                                    default: withCtx(() => [
                                                      createTextVNode(
                                                        toDisplayString(
                                                          unref(t)(
                                                            "Workspaces",
                                                            "Espacios de trabajo",
                                                          ),
                                                        ),
                                                        1,
                                                      ),
                                                    ]),
                                                    _: 1,
                                                  },
                                                ),
                                                createVNode(
                                                  unref(DropdownMenuGroup_default),
                                                  null,
                                                  {
                                                    default: withCtx(() => [
                                                      (openBlock(true),
                                                      createBlock(
                                                        Fragment,
                                                        null,
                                                        renderList(__props.workspaces, (space) => {
                                                          return (
                                                            openBlock(),
                                                            createBlock(
                                                              unref(DropdownMenuItem_default),
                                                              {
                                                                key: space.id,
                                                                class: "gap-2 p-2",
                                                                "aria-current":
                                                                  space.id === __props.active?.id
                                                                    ? "true"
                                                                    : void 0,
                                                                onSelect: ($event) =>
                                                                  _ctx.$emit("select", space.id),
                                                              },
                                                              {
                                                                default: withCtx(() => [
                                                                  createVNode(
                                                                    "div",
                                                                    {
                                                                      class:
                                                                        "flex size-6 shrink-0 items-center justify-center rounded-sm border",
                                                                    },
                                                                    [
                                                                      createVNode(
                                                                        unref(Building2),
                                                                        {
                                                                          class: "size-3.5",
                                                                          "aria-hidden": "true",
                                                                        },
                                                                      ),
                                                                    ],
                                                                  ),
                                                                  createVNode(
                                                                    "span",
                                                                    {
                                                                      class:
                                                                        "min-w-0 flex-1 truncate",
                                                                    },
                                                                    toDisplayString(space.name),
                                                                    1,
                                                                  ),
                                                                  space.id === __props.active?.id
                                                                    ? (openBlock(),
                                                                      createBlock(unref(Check), {
                                                                        key: 0,
                                                                        "aria-hidden": "true",
                                                                      }))
                                                                    : createCommentVNode("", true),
                                                                ]),
                                                                _: 2,
                                                              },
                                                              1032,
                                                              ["aria-current", "onSelect"],
                                                            )
                                                          );
                                                        }),
                                                        128,
                                                      )),
                                                    ]),
                                                    _: 1,
                                                  },
                                                ),
                                                __props.workspaces.length
                                                  ? (openBlock(),
                                                    createBlock(
                                                      unref(DropdownMenuSeparator_default),
                                                      { key: 0 },
                                                    ))
                                                  : createCommentVNode("", true),
                                                createVNode(
                                                  unref(DropdownMenuGroup_default),
                                                  null,
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(
                                                        unref(DropdownMenuItem_default),
                                                        {
                                                          class: "gap-2 p-2",
                                                          onSelect: ($event) =>
                                                            _ctx.$emit("create"),
                                                        },
                                                        {
                                                          default: withCtx(() => [
                                                            createVNode(
                                                              "div",
                                                              {
                                                                class:
                                                                  "flex size-6 items-center justify-center rounded-md border",
                                                              },
                                                              [
                                                                createVNode(unref(Plus), {
                                                                  "aria-hidden": "true",
                                                                }),
                                                              ],
                                                            ),
                                                            createVNode(
                                                              "span",
                                                              {
                                                                class:
                                                                  "font-medium text-muted-foreground",
                                                              },
                                                              toDisplayString(
                                                                unref(t)(
                                                                  "Add workspace",
                                                                  "Añadir espacio",
                                                                ),
                                                              ),
                                                              1,
                                                            ),
                                                          ]),
                                                          _: 1,
                                                        },
                                                        8,
                                                        ["onSelect"],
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
                                  } else
                                    return [
                                      createVNode(
                                        unref(DropdownMenuTrigger_default),
                                        { "as-child": "" },
                                        {
                                          default: withCtx(() => [
                                            createVNode(
                                              unref(SidebarMenuButton_default),
                                              {
                                                size: "lg",
                                                disabled: __props.busy,
                                                class:
                                                  "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                              },
                                              {
                                                default: withCtx(() => [
                                                  createVNode(
                                                    "span",
                                                    { class: "sr-only" },
                                                    toDisplayString(
                                                      unref(t)(
                                                        "Switch workspace",
                                                        "Cambiar de espacio",
                                                      ),
                                                    ),
                                                    1,
                                                  ),
                                                  createVNode(
                                                    "div",
                                                    {
                                                      class:
                                                        "flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground",
                                                    },
                                                    [
                                                      createVNode(unref(Building2), {
                                                        "aria-hidden": "true",
                                                      }),
                                                    ],
                                                  ),
                                                  createVNode(
                                                    "div",
                                                    {
                                                      class:
                                                        "grid min-w-0 flex-1 text-left text-sm leading-tight",
                                                    },
                                                    [
                                                      createVNode(
                                                        "span",
                                                        { class: "truncate font-medium" },
                                                        toDisplayString(
                                                          __props.active?.name ??
                                                            unref(t)(
                                                              "Workspaces",
                                                              "Espacios de trabajo",
                                                            ),
                                                        ),
                                                        1,
                                                      ),
                                                      createVNode(
                                                        "span",
                                                        { class: "truncate text-xs capitalize" },
                                                        toDisplayString(
                                                          __props.active?.role ??
                                                            unref(t)(
                                                              "Choose a workspace",
                                                              "Elige un espacio",
                                                            ),
                                                        ),
                                                        1,
                                                      ),
                                                    ],
                                                  ),
                                                  createVNode(unref(ChevronsUpDown), {
                                                    class: "ml-auto",
                                                    "aria-hidden": "true",
                                                  }),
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
                                        unref(DropdownMenuContent_default),
                                        {
                                          class: "min-w-56 rounded-lg",
                                          align: "start",
                                          side: unref(isMobile) ? "bottom" : "right",
                                          "side-offset": 4,
                                        },
                                        {
                                          default: withCtx(() => [
                                            createVNode(
                                              unref(DropdownMenuLabel_default),
                                              { class: "text-xs text-muted-foreground" },
                                              {
                                                default: withCtx(() => [
                                                  createTextVNode(
                                                    toDisplayString(
                                                      unref(t)("Workspaces", "Espacios de trabajo"),
                                                    ),
                                                    1,
                                                  ),
                                                ]),
                                                _: 1,
                                              },
                                            ),
                                            createVNode(unref(DropdownMenuGroup_default), null, {
                                              default: withCtx(() => [
                                                (openBlock(true),
                                                createBlock(
                                                  Fragment,
                                                  null,
                                                  renderList(__props.workspaces, (space) => {
                                                    return (
                                                      openBlock(),
                                                      createBlock(
                                                        unref(DropdownMenuItem_default),
                                                        {
                                                          key: space.id,
                                                          class: "gap-2 p-2",
                                                          "aria-current":
                                                            space.id === __props.active?.id
                                                              ? "true"
                                                              : void 0,
                                                          onSelect: ($event) =>
                                                            _ctx.$emit("select", space.id),
                                                        },
                                                        {
                                                          default: withCtx(() => [
                                                            createVNode(
                                                              "div",
                                                              {
                                                                class:
                                                                  "flex size-6 shrink-0 items-center justify-center rounded-sm border",
                                                              },
                                                              [
                                                                createVNode(unref(Building2), {
                                                                  class: "size-3.5",
                                                                  "aria-hidden": "true",
                                                                }),
                                                              ],
                                                            ),
                                                            createVNode(
                                                              "span",
                                                              { class: "min-w-0 flex-1 truncate" },
                                                              toDisplayString(space.name),
                                                              1,
                                                            ),
                                                            space.id === __props.active?.id
                                                              ? (openBlock(),
                                                                createBlock(unref(Check), {
                                                                  key: 0,
                                                                  "aria-hidden": "true",
                                                                }))
                                                              : createCommentVNode("", true),
                                                          ]),
                                                          _: 2,
                                                        },
                                                        1032,
                                                        ["aria-current", "onSelect"],
                                                      )
                                                    );
                                                  }),
                                                  128,
                                                )),
                                              ]),
                                              _: 1,
                                            }),
                                            __props.workspaces.length
                                              ? (openBlock(),
                                                createBlock(unref(DropdownMenuSeparator_default), {
                                                  key: 0,
                                                }))
                                              : createCommentVNode("", true),
                                            createVNode(unref(DropdownMenuGroup_default), null, {
                                              default: withCtx(() => [
                                                createVNode(
                                                  unref(DropdownMenuItem_default),
                                                  {
                                                    class: "gap-2 p-2",
                                                    onSelect: ($event) => _ctx.$emit("create"),
                                                  },
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(
                                                        "div",
                                                        {
                                                          class:
                                                            "flex size-6 items-center justify-center rounded-md border",
                                                        },
                                                        [
                                                          createVNode(unref(Plus), {
                                                            "aria-hidden": "true",
                                                          }),
                                                        ],
                                                      ),
                                                      createVNode(
                                                        "span",
                                                        {
                                                          class:
                                                            "font-medium text-muted-foreground",
                                                        },
                                                        toDisplayString(
                                                          unref(t)(
                                                            "Add workspace",
                                                            "Añadir espacio",
                                                          ),
                                                        ),
                                                        1,
                                                      ),
                                                    ]),
                                                    _: 1,
                                                  },
                                                  8,
                                                  ["onSelect"],
                                                ),
                                              ]),
                                              _: 1,
                                            }),
                                          ]),
                                          _: 1,
                                        },
                                        8,
                                        ["side"],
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
                            createVNode(unref(DropdownMenu_default), null, {
                              default: withCtx(() => [
                                createVNode(
                                  unref(DropdownMenuTrigger_default),
                                  { "as-child": "" },
                                  {
                                    default: withCtx(() => [
                                      createVNode(
                                        unref(SidebarMenuButton_default),
                                        {
                                          size: "lg",
                                          disabled: __props.busy,
                                          class:
                                            "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                        },
                                        {
                                          default: withCtx(() => [
                                            createVNode(
                                              "span",
                                              { class: "sr-only" },
                                              toDisplayString(
                                                unref(t)("Switch workspace", "Cambiar de espacio"),
                                              ),
                                              1,
                                            ),
                                            createVNode(
                                              "div",
                                              {
                                                class:
                                                  "flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground",
                                              },
                                              [
                                                createVNode(unref(Building2), {
                                                  "aria-hidden": "true",
                                                }),
                                              ],
                                            ),
                                            createVNode(
                                              "div",
                                              {
                                                class:
                                                  "grid min-w-0 flex-1 text-left text-sm leading-tight",
                                              },
                                              [
                                                createVNode(
                                                  "span",
                                                  { class: "truncate font-medium" },
                                                  toDisplayString(
                                                    __props.active?.name ??
                                                      unref(t)("Workspaces", "Espacios de trabajo"),
                                                  ),
                                                  1,
                                                ),
                                                createVNode(
                                                  "span",
                                                  { class: "truncate text-xs capitalize" },
                                                  toDisplayString(
                                                    __props.active?.role ??
                                                      unref(t)(
                                                        "Choose a workspace",
                                                        "Elige un espacio",
                                                      ),
                                                  ),
                                                  1,
                                                ),
                                              ],
                                            ),
                                            createVNode(unref(ChevronsUpDown), {
                                              class: "ml-auto",
                                              "aria-hidden": "true",
                                            }),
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
                                  unref(DropdownMenuContent_default),
                                  {
                                    class: "min-w-56 rounded-lg",
                                    align: "start",
                                    side: unref(isMobile) ? "bottom" : "right",
                                    "side-offset": 4,
                                  },
                                  {
                                    default: withCtx(() => [
                                      createVNode(
                                        unref(DropdownMenuLabel_default),
                                        { class: "text-xs text-muted-foreground" },
                                        {
                                          default: withCtx(() => [
                                            createTextVNode(
                                              toDisplayString(
                                                unref(t)("Workspaces", "Espacios de trabajo"),
                                              ),
                                              1,
                                            ),
                                          ]),
                                          _: 1,
                                        },
                                      ),
                                      createVNode(unref(DropdownMenuGroup_default), null, {
                                        default: withCtx(() => [
                                          (openBlock(true),
                                          createBlock(
                                            Fragment,
                                            null,
                                            renderList(__props.workspaces, (space) => {
                                              return (
                                                openBlock(),
                                                createBlock(
                                                  unref(DropdownMenuItem_default),
                                                  {
                                                    key: space.id,
                                                    class: "gap-2 p-2",
                                                    "aria-current":
                                                      space.id === __props.active?.id
                                                        ? "true"
                                                        : void 0,
                                                    onSelect: ($event) =>
                                                      _ctx.$emit("select", space.id),
                                                  },
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(
                                                        "div",
                                                        {
                                                          class:
                                                            "flex size-6 shrink-0 items-center justify-center rounded-sm border",
                                                        },
                                                        [
                                                          createVNode(unref(Building2), {
                                                            class: "size-3.5",
                                                            "aria-hidden": "true",
                                                          }),
                                                        ],
                                                      ),
                                                      createVNode(
                                                        "span",
                                                        { class: "min-w-0 flex-1 truncate" },
                                                        toDisplayString(space.name),
                                                        1,
                                                      ),
                                                      space.id === __props.active?.id
                                                        ? (openBlock(),
                                                          createBlock(unref(Check), {
                                                            key: 0,
                                                            "aria-hidden": "true",
                                                          }))
                                                        : createCommentVNode("", true),
                                                    ]),
                                                    _: 2,
                                                  },
                                                  1032,
                                                  ["aria-current", "onSelect"],
                                                )
                                              );
                                            }),
                                            128,
                                          )),
                                        ]),
                                        _: 1,
                                      }),
                                      __props.workspaces.length
                                        ? (openBlock(),
                                          createBlock(unref(DropdownMenuSeparator_default), {
                                            key: 0,
                                          }))
                                        : createCommentVNode("", true),
                                      createVNode(unref(DropdownMenuGroup_default), null, {
                                        default: withCtx(() => [
                                          createVNode(
                                            unref(DropdownMenuItem_default),
                                            {
                                              class: "gap-2 p-2",
                                              onSelect: ($event) => _ctx.$emit("create"),
                                            },
                                            {
                                              default: withCtx(() => [
                                                createVNode(
                                                  "div",
                                                  {
                                                    class:
                                                      "flex size-6 items-center justify-center rounded-md border",
                                                  },
                                                  [
                                                    createVNode(unref(Plus), {
                                                      "aria-hidden": "true",
                                                    }),
                                                  ],
                                                ),
                                                createVNode(
                                                  "span",
                                                  { class: "font-medium text-muted-foreground" },
                                                  toDisplayString(
                                                    unref(t)("Add workspace", "Añadir espacio"),
                                                  ),
                                                  1,
                                                ),
                                              ]),
                                              _: 1,
                                            },
                                            8,
                                            ["onSelect"],
                                          ),
                                        ]),
                                        _: 1,
                                      }),
                                    ]),
                                    _: 1,
                                  },
                                  8,
                                  ["side"],
                                ),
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
              else
                return [
                  createVNode(unref(SidebarMenuItem_default), null, {
                    default: withCtx(() => [
                      createVNode(unref(DropdownMenu_default), null, {
                        default: withCtx(() => [
                          createVNode(
                            unref(DropdownMenuTrigger_default),
                            { "as-child": "" },
                            {
                              default: withCtx(() => [
                                createVNode(
                                  unref(SidebarMenuButton_default),
                                  {
                                    size: "lg",
                                    disabled: __props.busy,
                                    class:
                                      "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                  },
                                  {
                                    default: withCtx(() => [
                                      createVNode(
                                        "span",
                                        { class: "sr-only" },
                                        toDisplayString(
                                          unref(t)("Switch workspace", "Cambiar de espacio"),
                                        ),
                                        1,
                                      ),
                                      createVNode(
                                        "div",
                                        {
                                          class:
                                            "flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground",
                                        },
                                        [createVNode(unref(Building2), { "aria-hidden": "true" })],
                                      ),
                                      createVNode(
                                        "div",
                                        {
                                          class:
                                            "grid min-w-0 flex-1 text-left text-sm leading-tight",
                                        },
                                        [
                                          createVNode(
                                            "span",
                                            { class: "truncate font-medium" },
                                            toDisplayString(
                                              __props.active?.name ??
                                                unref(t)("Workspaces", "Espacios de trabajo"),
                                            ),
                                            1,
                                          ),
                                          createVNode(
                                            "span",
                                            { class: "truncate text-xs capitalize" },
                                            toDisplayString(
                                              __props.active?.role ??
                                                unref(t)("Choose a workspace", "Elige un espacio"),
                                            ),
                                            1,
                                          ),
                                        ],
                                      ),
                                      createVNode(unref(ChevronsUpDown), {
                                        class: "ml-auto",
                                        "aria-hidden": "true",
                                      }),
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
                            unref(DropdownMenuContent_default),
                            {
                              class: "min-w-56 rounded-lg",
                              align: "start",
                              side: unref(isMobile) ? "bottom" : "right",
                              "side-offset": 4,
                            },
                            {
                              default: withCtx(() => [
                                createVNode(
                                  unref(DropdownMenuLabel_default),
                                  { class: "text-xs text-muted-foreground" },
                                  {
                                    default: withCtx(() => [
                                      createTextVNode(
                                        toDisplayString(
                                          unref(t)("Workspaces", "Espacios de trabajo"),
                                        ),
                                        1,
                                      ),
                                    ]),
                                    _: 1,
                                  },
                                ),
                                createVNode(unref(DropdownMenuGroup_default), null, {
                                  default: withCtx(() => [
                                    (openBlock(true),
                                    createBlock(
                                      Fragment,
                                      null,
                                      renderList(__props.workspaces, (space) => {
                                        return (
                                          openBlock(),
                                          createBlock(
                                            unref(DropdownMenuItem_default),
                                            {
                                              key: space.id,
                                              class: "gap-2 p-2",
                                              "aria-current":
                                                space.id === __props.active?.id ? "true" : void 0,
                                              onSelect: ($event) => _ctx.$emit("select", space.id),
                                            },
                                            {
                                              default: withCtx(() => [
                                                createVNode(
                                                  "div",
                                                  {
                                                    class:
                                                      "flex size-6 shrink-0 items-center justify-center rounded-sm border",
                                                  },
                                                  [
                                                    createVNode(unref(Building2), {
                                                      class: "size-3.5",
                                                      "aria-hidden": "true",
                                                    }),
                                                  ],
                                                ),
                                                createVNode(
                                                  "span",
                                                  { class: "min-w-0 flex-1 truncate" },
                                                  toDisplayString(space.name),
                                                  1,
                                                ),
                                                space.id === __props.active?.id
                                                  ? (openBlock(),
                                                    createBlock(unref(Check), {
                                                      key: 0,
                                                      "aria-hidden": "true",
                                                    }))
                                                  : createCommentVNode("", true),
                                              ]),
                                              _: 2,
                                            },
                                            1032,
                                            ["aria-current", "onSelect"],
                                          )
                                        );
                                      }),
                                      128,
                                    )),
                                  ]),
                                  _: 1,
                                }),
                                __props.workspaces.length
                                  ? (openBlock(),
                                    createBlock(unref(DropdownMenuSeparator_default), { key: 0 }))
                                  : createCommentVNode("", true),
                                createVNode(unref(DropdownMenuGroup_default), null, {
                                  default: withCtx(() => [
                                    createVNode(
                                      unref(DropdownMenuItem_default),
                                      {
                                        class: "gap-2 p-2",
                                        onSelect: ($event) => _ctx.$emit("create"),
                                      },
                                      {
                                        default: withCtx(() => [
                                          createVNode(
                                            "div",
                                            {
                                              class:
                                                "flex size-6 items-center justify-center rounded-md border",
                                            },
                                            [createVNode(unref(Plus), { "aria-hidden": "true" })],
                                          ),
                                          createVNode(
                                            "span",
                                            { class: "font-medium text-muted-foreground" },
                                            toDisplayString(
                                              unref(t)("Add workspace", "Añadir espacio"),
                                            ),
                                            1,
                                          ),
                                        ]),
                                        _: 1,
                                      },
                                      8,
                                      ["onSelect"],
                                    ),
                                  ]),
                                  _: 1,
                                }),
                              ]),
                              _: 1,
                            },
                            8,
                            ["side"],
                          ),
                        ]),
                        _: 1,
                      }),
                    ]),
                    _: 1,
                  }),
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
// resources/js/components/dashboard/WorkspaceSwitcher.vue
var _sfc_setup$34 = WorkspaceSwitcher_vue_vue_type_script_setup_true_lang_default.setup;
WorkspaceSwitcher_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/dashboard/WorkspaceSwitcher.vue",
  );
  return _sfc_setup$34 ? _sfc_setup$34(props, ctx) : void 0;
};
var WorkspaceSwitcher_default = WorkspaceSwitcher_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/alert/Alert.vue?vue&type=script&setup=true&lang.ts
var Alert_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "Alert",
  __ssrInlineRender: true,
  props: {
    class: { type: [Boolean, null, String, Object, Array] },
    variant: {},
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "alert",
              class: unref(cn)(unref(alertVariants)({ variant: __props.variant }), props.class),
              role: "alert",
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
// resources/js/components/ui/alert/Alert.vue
var _sfc_setup$33 = Alert_vue_vue_type_script_setup_true_lang_default.setup;
Alert_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/alert/Alert.vue",
  );
  return _sfc_setup$33 ? _sfc_setup$33(props, ctx) : void 0;
};
var Alert_default = Alert_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/alert/AlertAction.vue?vue&type=script&setup=true&lang.ts
var AlertAction_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "AlertAction",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "alert-action",
              class: unref(cn)("absolute top-2 right-2", props.class),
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
// resources/js/components/ui/alert/AlertAction.vue
var _sfc_setup$32 = AlertAction_vue_vue_type_script_setup_true_lang_default.setup;
AlertAction_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/alert/AlertAction.vue",
  );
  return _sfc_setup$32 ? _sfc_setup$32(props, ctx) : void 0;
};
// resources/js/components/ui/alert/AlertDescription.vue?vue&type=script&setup=true&lang.ts
var AlertDescription_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "AlertDescription",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "alert-description",
              class: unref(cn)(
                "text-muted-foreground text-sm text-balance md:text-pretty [&_p:not(:last-child)]:mb-4 [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground",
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
// resources/js/components/ui/alert/AlertDescription.vue
var _sfc_setup$31 = AlertDescription_vue_vue_type_script_setup_true_lang_default.setup;
AlertDescription_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/alert/AlertDescription.vue",
  );
  return _sfc_setup$31 ? _sfc_setup$31(props, ctx) : void 0;
};
var AlertDescription_default = AlertDescription_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/alert/AlertTitle.vue?vue&type=script&setup=true&lang.ts
var AlertTitle_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "AlertTitle",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "alert-title",
              class: unref(cn)(
                "font-medium group-has-[>svg]/alert:col-start-2 cn-font-heading [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground",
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
// resources/js/components/ui/alert/AlertTitle.vue
var _sfc_setup$30 = AlertTitle_vue_vue_type_script_setup_true_lang_default.setup;
AlertTitle_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/alert/AlertTitle.vue",
  );
  return _sfc_setup$30 ? _sfc_setup$30(props, ctx) : void 0;
};
// resources/js/components/ui/alert/index.ts
var alertVariants = cva(
  "grid gap-0.5 rounded-lg border px-2.5 py-2 text-left text-sm has-data-[slot=alert-action]:relative has-data-[slot=alert-action]:pr-18 has-[>svg]:grid-cols-[auto_1fr] has-[>svg]:gap-x-2 *:[svg]:row-span-2 *:[svg]:translate-y-0.5 *:[svg]:text-current *:[svg:not([class*=size-])]:size-4 group/alert relative w-full",
  {
    variants: {
      variant: {
        default: "bg-card text-card-foreground",
        destructive:
          "text-destructive bg-card *:data-[slot=alert-description]:text-destructive/90 *:[svg]:text-current",
      },
    },
    defaultVariants: { variant: "default" },
  },
);
// resources/js/components/ui/avatar/Avatar.vue?vue&type=script&setup=true&lang.ts
var Avatar_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "Avatar",
  __ssrInlineRender: true,
  props: {
    class: { type: [Boolean, null, String, Object, Array] },
    size: {},
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(AvatarRoot),
          mergeProps(
            {
              "data-slot": "avatar",
              "data-size": __props.size ?? "default",
              class: unref(cn)(unref(avatarVariants)({ size: __props.size }), props.class),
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
// resources/js/components/ui/avatar/Avatar.vue
var _sfc_setup$29 = Avatar_vue_vue_type_script_setup_true_lang_default.setup;
Avatar_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/avatar/Avatar.vue",
  );
  return _sfc_setup$29 ? _sfc_setup$29(props, ctx) : void 0;
};
var Avatar_default = Avatar_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/avatar/AvatarBadge.vue?vue&type=script&setup=true&lang.ts
var AvatarBadge_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "AvatarBadge",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<span${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "avatar-badge",
              class: unref(cn)(
                "bg-primary text-primary-foreground ring-background absolute right-0 bottom-0 z-10 inline-flex items-center justify-center rounded-full bg-blend-color ring-2 select-none",
                "group-data-[size=sm]/avatar:size-2 group-data-[size=sm]/avatar:[&>svg]:hidden",
                "group-data-[size=default]/avatar:size-2.5 group-data-[size=default]/avatar:[&>svg]:size-2",
                "group-data-[size=lg]/avatar:size-3 group-data-[size=lg]/avatar:[&>svg]:size-2",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</span>`);
    };
  },
});
// resources/js/components/ui/avatar/AvatarBadge.vue
var _sfc_setup$28 = AvatarBadge_vue_vue_type_script_setup_true_lang_default.setup;
AvatarBadge_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/avatar/AvatarBadge.vue",
  );
  return _sfc_setup$28 ? _sfc_setup$28(props, ctx) : void 0;
};
// resources/js/components/ui/avatar/AvatarFallback.vue?vue&type=script&setup=true&lang.ts
var AvatarFallback_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "AvatarFallback",
  __ssrInlineRender: true,
  props: {
    delayMs: {},
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class");
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(AvatarFallback),
          mergeProps(
            { "data-slot": "avatar-fallback" },
            unref(delegatedProps),
            {
              class: unref(cn)(
                "bg-muted text-muted-foreground rounded-full flex size-full items-center justify-center text-sm group-data-[size=sm]/avatar:text-xs",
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
// resources/js/components/ui/avatar/AvatarFallback.vue
var _sfc_setup$27 = AvatarFallback_vue_vue_type_script_setup_true_lang_default.setup;
AvatarFallback_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/avatar/AvatarFallback.vue",
  );
  return _sfc_setup$27 ? _sfc_setup$27(props, ctx) : void 0;
};
var AvatarFallback_default = AvatarFallback_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/avatar/AvatarGroup.vue?vue&type=script&setup=true&lang.ts
var AvatarGroup_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "AvatarGroup",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "avatar-group",
              class: unref(cn)(
                "group/avatar-group flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background",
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
// resources/js/components/ui/avatar/AvatarGroup.vue
var _sfc_setup$26 = AvatarGroup_vue_vue_type_script_setup_true_lang_default.setup;
AvatarGroup_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/avatar/AvatarGroup.vue",
  );
  return _sfc_setup$26 ? _sfc_setup$26(props, ctx) : void 0;
};
// resources/js/components/ui/avatar/AvatarGroupCount.vue?vue&type=script&setup=true&lang.ts
var AvatarGroupCount_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "AvatarGroupCount",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "avatar-group-count",
              class: unref(cn)(
                "bg-muted text-muted-foreground size-8 rounded-full text-sm group-has-data-[size=lg]/avatar-group:size-10 group-has-data-[size=sm]/avatar-group:size-6 [&>svg]:size-4 group-has-data-[size=lg]/avatar-group:[&>svg]:size-5 group-has-data-[size=sm]/avatar-group:[&>svg]:size-3 relative flex shrink-0 items-center justify-center ring-2 ring-background",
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
// resources/js/components/ui/avatar/AvatarGroupCount.vue
var _sfc_setup$25 = AvatarGroupCount_vue_vue_type_script_setup_true_lang_default.setup;
AvatarGroupCount_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/avatar/AvatarGroupCount.vue",
  );
  return _sfc_setup$25 ? _sfc_setup$25(props, ctx) : void 0;
};
// resources/js/components/ui/avatar/AvatarImage.vue?vue&type=script&setup=true&lang.ts
var AvatarImage_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "AvatarImage",
  __ssrInlineRender: true,
  props: {
    src: {},
    referrerPolicy: {},
    crossOrigin: {},
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(AvatarImage),
          mergeProps(
            { "data-slot": "avatar-image" },
            props,
            { class: "rounded-full aspect-square size-full object-cover" },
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
// resources/js/components/ui/avatar/AvatarImage.vue
var _sfc_setup$24 = AvatarImage_vue_vue_type_script_setup_true_lang_default.setup;
AvatarImage_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/avatar/AvatarImage.vue",
  );
  return _sfc_setup$24 ? _sfc_setup$24(props, ctx) : void 0;
};
// resources/js/components/ui/avatar/index.ts
var avatarVariants = cva(
  "size-8 rounded-full after:rounded-full data-[size=lg]:size-10 data-[size=sm]:size-6 group/avatar relative flex shrink-0 select-none after:absolute after:inset-0 after:border after:border-border after:mix-blend-darken dark:after:mix-blend-lighten",
  {
    variants: {
      size: {
        sm: "",
        default: "",
        lg: "",
      },
    },
    defaultVariants: { size: "default" },
  },
);
// resources/js/components/ui/dialog/Dialog.vue?vue&type=script&setup=true&lang.ts
var Dialog_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "Dialog",
  __ssrInlineRender: true,
  props: {
    open: { type: Boolean },
    defaultOpen: { type: Boolean },
    modal: { type: Boolean },
    unmountOnHide: { type: Boolean },
  },
  emits: ["update:open"],
  setup(__props, { emit: __emit }) {
    const forwarded = useForwardPropsEmits(__props, __emit);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogRoot),
          mergeProps({ "data-slot": "dialog" }, unref(forwarded), _attrs),
          {
            default: withCtx((slotProps, _push, _parent, _scopeId) => {
              if (_push)
                ssrRenderSlot(_ctx.$slots, "default", slotProps, null, _push, _parent, _scopeId);
              else return [renderSlot(_ctx.$slots, "default", slotProps)];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/dialog/Dialog.vue
var _sfc_setup$23 = Dialog_vue_vue_type_script_setup_true_lang_default.setup;
Dialog_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/Dialog.vue",
  );
  return _sfc_setup$23 ? _sfc_setup$23(props, ctx) : void 0;
};
var Dialog_default = Dialog_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dialog/DialogClose.vue?vue&type=script&setup=true&lang.ts
var DialogClose_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DialogClose",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogClose),
          mergeProps({ "data-slot": "dialog-close" }, props, _attrs),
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
// resources/js/components/ui/dialog/DialogClose.vue
var _sfc_setup$22 = DialogClose_vue_vue_type_script_setup_true_lang_default.setup;
DialogClose_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogClose.vue",
  );
  return _sfc_setup$22 ? _sfc_setup$22(props, ctx) : void 0;
};
// resources/js/components/ui/dialog/DialogOverlay.vue?vue&type=script&setup=true&lang.ts
var DialogOverlay_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DialogOverlay",
  __ssrInlineRender: true,
  props: {
    forceMount: { type: Boolean },
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class");
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogOverlay),
          mergeProps(
            { "data-slot": "dialog-overlay" },
            unref(delegatedProps),
            {
              class: unref(cn)(
                "data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 bg-black/10 duration-100 supports-backdrop-filter:backdrop-blur-xs fixed inset-0 isolate z-50",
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
// resources/js/components/ui/dialog/DialogOverlay.vue
var _sfc_setup$21 = DialogOverlay_vue_vue_type_script_setup_true_lang_default.setup;
DialogOverlay_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogOverlay.vue",
  );
  return _sfc_setup$21 ? _sfc_setup$21(props, ctx) : void 0;
};
var DialogOverlay_default = DialogOverlay_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dialog/DialogContent.vue?vue&type=script&setup=true&lang.ts
var DialogContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  inheritAttrs: false,
  __name: "DialogContent",
  __ssrInlineRender: true,
  props: {
    forceMount: { type: Boolean },
    disableOutsidePointerEvents: { type: Boolean },
    asChild: { type: Boolean },
    as: {},
    class: { type: [Boolean, null, String, Object, Array] },
    showCloseButton: {
      type: Boolean,
      default: true,
    },
  },
  emits: [
    "escapeKeyDown",
    "pointerDownOutside",
    "focusOutside",
    "interactOutside",
    "openAutoFocus",
    "closeAutoFocus",
  ],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emits = __emit;
    const delegatedProps = reactiveOmit(props, "class");
    const forwarded = useForwardPropsEmits(delegatedProps, emits);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogPortal),
          _attrs,
          {
            default: withCtx((_, _push, _parent, _scopeId) => {
              if (_push) {
                _push(ssrRenderComponent(DialogOverlay_default, null, null, _parent, _scopeId));
                _push(
                  ssrRenderComponent(
                    unref(DialogContent),
                    mergeProps(
                      { "data-slot": "dialog-content" },
                      {
                        ..._ctx.$attrs,
                        ...unref(forwarded),
                      },
                      {
                        class: unref(cn)(
                          "bg-popover text-popover-foreground data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 data-[state=closed]:zoom-out-95 data-[state=open]:zoom-in-95 ring-foreground/10 grid max-w-[calc(100%-2rem)] gap-4 rounded-xl p-4 text-sm ring-1 duration-100 sm:max-w-sm fixed top-1/2 left-1/2 z-50 w-full -translate-x-1/2 -translate-y-1/2 outline-none",
                          props.class,
                        ),
                      },
                    ),
                    {
                      default: withCtx((_, _push, _parent, _scopeId) => {
                        if (_push) {
                          ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                          if (__props.showCloseButton)
                            _push(
                              ssrRenderComponent(
                                unref(DialogClose),
                                {
                                  "data-slot": "dialog-close",
                                  "as-child": "",
                                },
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push)
                                      _push(
                                        ssrRenderComponent(
                                          unref(Button_default),
                                          {
                                            variant: "ghost",
                                            class: "absolute top-2 right-2",
                                            size: "icon-sm",
                                          },
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push) {
                                                _push(
                                                  ssrRenderComponent(
                                                    unref(XIcon),
                                                    null,
                                                    null,
                                                    _parent,
                                                    _scopeId,
                                                  ),
                                                );
                                                _push(
                                                  `<span class="sr-only"${_scopeId}>Close</span>`,
                                                );
                                              } else
                                                return [
                                                  createVNode(unref(XIcon)),
                                                  createVNode(
                                                    "span",
                                                    { class: "sr-only" },
                                                    "Close",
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
                                          unref(Button_default),
                                          {
                                            variant: "ghost",
                                            class: "absolute top-2 right-2",
                                            size: "icon-sm",
                                          },
                                          {
                                            default: withCtx(() => [
                                              createVNode(unref(XIcon)),
                                              createVNode("span", { class: "sr-only" }, "Close"),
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
                          else _push(`<!---->`);
                        } else
                          return [
                            renderSlot(_ctx.$slots, "default"),
                            __props.showCloseButton
                              ? (openBlock(),
                                createBlock(
                                  unref(DialogClose),
                                  {
                                    key: 0,
                                    "data-slot": "dialog-close",
                                    "as-child": "",
                                  },
                                  {
                                    default: withCtx(() => [
                                      createVNode(
                                        unref(Button_default),
                                        {
                                          variant: "ghost",
                                          class: "absolute top-2 right-2",
                                          size: "icon-sm",
                                        },
                                        {
                                          default: withCtx(() => [
                                            createVNode(unref(XIcon)),
                                            createVNode("span", { class: "sr-only" }, "Close"),
                                          ]),
                                          _: 1,
                                        },
                                      ),
                                    ]),
                                    _: 1,
                                  },
                                ))
                              : createCommentVNode("", true),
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
                  createVNode(DialogOverlay_default),
                  createVNode(
                    unref(DialogContent),
                    mergeProps(
                      { "data-slot": "dialog-content" },
                      {
                        ..._ctx.$attrs,
                        ...unref(forwarded),
                      },
                      {
                        class: unref(cn)(
                          "bg-popover text-popover-foreground data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 data-[state=closed]:zoom-out-95 data-[state=open]:zoom-in-95 ring-foreground/10 grid max-w-[calc(100%-2rem)] gap-4 rounded-xl p-4 text-sm ring-1 duration-100 sm:max-w-sm fixed top-1/2 left-1/2 z-50 w-full -translate-x-1/2 -translate-y-1/2 outline-none",
                          props.class,
                        ),
                      },
                    ),
                    {
                      default: withCtx(() => [
                        renderSlot(_ctx.$slots, "default"),
                        __props.showCloseButton
                          ? (openBlock(),
                            createBlock(
                              unref(DialogClose),
                              {
                                key: 0,
                                "data-slot": "dialog-close",
                                "as-child": "",
                              },
                              {
                                default: withCtx(() => [
                                  createVNode(
                                    unref(Button_default),
                                    {
                                      variant: "ghost",
                                      class: "absolute top-2 right-2",
                                      size: "icon-sm",
                                    },
                                    {
                                      default: withCtx(() => [
                                        createVNode(unref(XIcon)),
                                        createVNode("span", { class: "sr-only" }, "Close"),
                                      ]),
                                      _: 1,
                                    },
                                  ),
                                ]),
                                _: 1,
                              },
                            ))
                          : createCommentVNode("", true),
                      ]),
                      _: 3,
                    },
                    16,
                    ["class"],
                  ),
                ];
            }),
            _: 3,
          },
          _parent,
        ),
      );
    };
  },
});
// resources/js/components/ui/dialog/DialogContent.vue
var _sfc_setup$20 = DialogContent_vue_vue_type_script_setup_true_lang_default.setup;
DialogContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogContent.vue",
  );
  return _sfc_setup$20 ? _sfc_setup$20(props, ctx) : void 0;
};
var DialogContent_default = DialogContent_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dialog/DialogDescription.vue?vue&type=script&setup=true&lang.ts
var DialogDescription_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DialogDescription",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class");
    const forwardedProps = useForwardProps(delegatedProps);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogDescription),
          mergeProps(
            { "data-slot": "dialog-description" },
            unref(forwardedProps),
            {
              class: unref(cn)(
                "text-muted-foreground *:[a]:hover:text-foreground text-sm *:[a]:underline *:[a]:underline-offset-3",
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
// resources/js/components/ui/dialog/DialogDescription.vue
var _sfc_setup$19 = DialogDescription_vue_vue_type_script_setup_true_lang_default.setup;
DialogDescription_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogDescription.vue",
  );
  return _sfc_setup$19 ? _sfc_setup$19(props, ctx) : void 0;
};
var DialogDescription_default = DialogDescription_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dialog/DialogFooter.vue?vue&type=script&setup=true&lang.ts
var DialogFooter_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DialogFooter",
  __ssrInlineRender: true,
  props: {
    class: { type: [Boolean, null, String, Object, Array] },
    showCloseButton: {
      type: Boolean,
      default: false,
    },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "dialog-footer",
              class: unref(cn)(
                "bg-muted/50 -mx-4 -mb-4 rounded-b-xl border-t p-4 flex flex-col-reverse gap-2 sm:flex-row sm:justify-end",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      if (__props.showCloseButton)
        _push(
          ssrRenderComponent(
            unref(DialogClose),
            { "as-child": "" },
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  _push(
                    ssrRenderComponent(
                      unref(Button_default),
                      { variant: "outline" },
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push) _push(` Close `);
                          else return [createTextVNode(" Close ")];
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
                      unref(Button_default),
                      { variant: "outline" },
                      {
                        default: withCtx(() => [createTextVNode(" Close ")]),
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
      else _push(`<!---->`);
      _push(`</div>`);
    };
  },
});
// resources/js/components/ui/dialog/DialogFooter.vue
var _sfc_setup$18 = DialogFooter_vue_vue_type_script_setup_true_lang_default.setup;
DialogFooter_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogFooter.vue",
  );
  return _sfc_setup$18 ? _sfc_setup$18(props, ctx) : void 0;
};
var DialogFooter_default = DialogFooter_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dialog/DialogHeader.vue?vue&type=script&setup=true&lang.ts
var DialogHeader_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DialogHeader",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "dialog-header",
              class: unref(cn)("gap-2 flex flex-col", props.class),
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
// resources/js/components/ui/dialog/DialogHeader.vue
var _sfc_setup$17 = DialogHeader_vue_vue_type_script_setup_true_lang_default.setup;
DialogHeader_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogHeader.vue",
  );
  return _sfc_setup$17 ? _sfc_setup$17(props, ctx) : void 0;
};
var DialogHeader_default = DialogHeader_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dialog/DialogScrollContent.vue?vue&type=script&setup=true&lang.ts
var DialogScrollContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent(
  {
    inheritAttrs: false,
    __name: "DialogScrollContent",
    __ssrInlineRender: true,
    props: {
      forceMount: { type: Boolean },
      disableOutsidePointerEvents: { type: Boolean },
      asChild: { type: Boolean },
      as: { type: [String, Object, Function] },
      class: { type: [Boolean, null, String, Object, Array] },
    },
    emits: [
      "escapeKeyDown",
      "pointerDownOutside",
      "focusOutside",
      "interactOutside",
      "openAutoFocus",
      "closeAutoFocus",
    ],
    setup(__props, { emit: __emit }) {
      const props = __props;
      const emits = __emit;
      const delegatedProps = reactiveOmit(props, "class");
      const forwarded = useForwardPropsEmits(delegatedProps, emits);
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(DialogPortal),
            _attrs,
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push)
                  _push(
                    ssrRenderComponent(
                      unref(DialogOverlay),
                      {
                        class:
                          "fixed inset-0 z-50 grid place-items-center overflow-y-auto bg-black/80 data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0",
                      },
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push)
                            _push(
                              ssrRenderComponent(
                                unref(DialogContent),
                                mergeProps(
                                  {
                                    class: unref(cn)(
                                      "relative z-50 grid w-full max-w-lg my-8 gap-4 border border-border bg-background p-6 shadow-lg duration-200 sm:rounded-lg md:w-full",
                                      props.class,
                                    ),
                                  },
                                  {
                                    ..._ctx.$attrs,
                                    ...unref(forwarded),
                                  },
                                  {
                                    onPointerDownOutside: (event) => {
                                      const originalEvent = event.detail.originalEvent;
                                      const target = originalEvent.target;
                                      if (
                                        originalEvent.offsetX > target.clientWidth ||
                                        originalEvent.offsetY > target.clientHeight
                                      )
                                        event.preventDefault();
                                    },
                                  },
                                ),
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push) {
                                      ssrRenderSlot(
                                        _ctx.$slots,
                                        "default",
                                        {},
                                        null,
                                        _push,
                                        _parent,
                                        _scopeId,
                                      );
                                      _push(
                                        ssrRenderComponent(
                                          unref(DialogClose),
                                          {
                                            class:
                                              "absolute top-4 right-4 p-0.5 transition-colors rounded-md hover:bg-secondary",
                                          },
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push) {
                                                _push(
                                                  ssrRenderComponent(
                                                    unref(XIcon),
                                                    { class: "w-4 h-4" },
                                                    null,
                                                    _parent,
                                                    _scopeId,
                                                  ),
                                                );
                                                _push(
                                                  `<span class="sr-only"${_scopeId}>Close</span>`,
                                                );
                                              } else
                                                return [
                                                  createVNode(unref(XIcon), { class: "w-4 h-4" }),
                                                  createVNode(
                                                    "span",
                                                    { class: "sr-only" },
                                                    "Close",
                                                  ),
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
                                        renderSlot(_ctx.$slots, "default"),
                                        createVNode(
                                          unref(DialogClose),
                                          {
                                            class:
                                              "absolute top-4 right-4 p-0.5 transition-colors rounded-md hover:bg-secondary",
                                          },
                                          {
                                            default: withCtx(() => [
                                              createVNode(unref(XIcon), { class: "w-4 h-4" }),
                                              createVNode("span", { class: "sr-only" }, "Close"),
                                            ]),
                                            _: 1,
                                          },
                                        ),
                                      ];
                                  }),
                                  _: 3,
                                },
                                _parent,
                                _scopeId,
                              ),
                            );
                          else
                            return [
                              createVNode(
                                unref(DialogContent),
                                mergeProps(
                                  {
                                    class: unref(cn)(
                                      "relative z-50 grid w-full max-w-lg my-8 gap-4 border border-border bg-background p-6 shadow-lg duration-200 sm:rounded-lg md:w-full",
                                      props.class,
                                    ),
                                  },
                                  {
                                    ..._ctx.$attrs,
                                    ...unref(forwarded),
                                  },
                                  {
                                    onPointerDownOutside: (event) => {
                                      const originalEvent = event.detail.originalEvent;
                                      const target = originalEvent.target;
                                      if (
                                        originalEvent.offsetX > target.clientWidth ||
                                        originalEvent.offsetY > target.clientHeight
                                      )
                                        event.preventDefault();
                                    },
                                  },
                                ),
                                {
                                  default: withCtx(() => [
                                    renderSlot(_ctx.$slots, "default"),
                                    createVNode(
                                      unref(DialogClose),
                                      {
                                        class:
                                          "absolute top-4 right-4 p-0.5 transition-colors rounded-md hover:bg-secondary",
                                      },
                                      {
                                        default: withCtx(() => [
                                          createVNode(unref(XIcon), { class: "w-4 h-4" }),
                                          createVNode("span", { class: "sr-only" }, "Close"),
                                        ]),
                                        _: 1,
                                      },
                                    ),
                                  ]),
                                  _: 3,
                                },
                                16,
                                ["class", "onPointerDownOutside"],
                              ),
                            ];
                        }),
                        _: 3,
                      },
                      _parent,
                      _scopeId,
                    ),
                  );
                else
                  return [
                    createVNode(
                      unref(DialogOverlay),
                      {
                        class:
                          "fixed inset-0 z-50 grid place-items-center overflow-y-auto bg-black/80 data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0",
                      },
                      {
                        default: withCtx(() => [
                          createVNode(
                            unref(DialogContent),
                            mergeProps(
                              {
                                class: unref(cn)(
                                  "relative z-50 grid w-full max-w-lg my-8 gap-4 border border-border bg-background p-6 shadow-lg duration-200 sm:rounded-lg md:w-full",
                                  props.class,
                                ),
                              },
                              {
                                ..._ctx.$attrs,
                                ...unref(forwarded),
                              },
                              {
                                onPointerDownOutside: (event) => {
                                  const originalEvent = event.detail.originalEvent;
                                  const target = originalEvent.target;
                                  if (
                                    originalEvent.offsetX > target.clientWidth ||
                                    originalEvent.offsetY > target.clientHeight
                                  )
                                    event.preventDefault();
                                },
                              },
                            ),
                            {
                              default: withCtx(() => [
                                renderSlot(_ctx.$slots, "default"),
                                createVNode(
                                  unref(DialogClose),
                                  {
                                    class:
                                      "absolute top-4 right-4 p-0.5 transition-colors rounded-md hover:bg-secondary",
                                  },
                                  {
                                    default: withCtx(() => [
                                      createVNode(unref(XIcon), { class: "w-4 h-4" }),
                                      createVNode("span", { class: "sr-only" }, "Close"),
                                    ]),
                                    _: 1,
                                  },
                                ),
                              ]),
                              _: 3,
                            },
                            16,
                            ["class", "onPointerDownOutside"],
                          ),
                        ]),
                        _: 3,
                      },
                    ),
                  ];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      };
    },
  },
);
// resources/js/components/ui/dialog/DialogScrollContent.vue
var _sfc_setup$16 = DialogScrollContent_vue_vue_type_script_setup_true_lang_default.setup;
DialogScrollContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogScrollContent.vue",
  );
  return _sfc_setup$16 ? _sfc_setup$16(props, ctx) : void 0;
};
// resources/js/components/ui/dialog/DialogTitle.vue?vue&type=script&setup=true&lang.ts
var DialogTitle_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DialogTitle",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
    class: { type: [Boolean, null, String, Object, Array] },
  },
  setup(__props) {
    const props = __props;
    const delegatedProps = reactiveOmit(props, "class");
    const forwardedProps = useForwardProps(delegatedProps);
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogTitle),
          mergeProps(
            { "data-slot": "dialog-title" },
            unref(forwardedProps),
            { class: unref(cn)("text-base leading-none font-medium cn-font-heading", props.class) },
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
// resources/js/components/ui/dialog/DialogTitle.vue
var _sfc_setup$15 = DialogTitle_vue_vue_type_script_setup_true_lang_default.setup;
DialogTitle_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogTitle.vue",
  );
  return _sfc_setup$15 ? _sfc_setup$15(props, ctx) : void 0;
};
var DialogTitle_default = DialogTitle_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/dialog/DialogTrigger.vue?vue&type=script&setup=true&lang.ts
var DialogTrigger_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DialogTrigger",
  __ssrInlineRender: true,
  props: {
    asChild: { type: Boolean },
    as: { type: [String, Object, Function] },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        ssrRenderComponent(
          unref(DialogTrigger),
          mergeProps({ "data-slot": "dialog-trigger" }, props, _attrs),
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
// resources/js/components/ui/dialog/DialogTrigger.vue
var _sfc_setup$14 = DialogTrigger_vue_vue_type_script_setup_true_lang_default.setup;
DialogTrigger_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/dialog/DialogTrigger.vue",
  );
  return _sfc_setup$14 ? _sfc_setup$14(props, ctx) : void 0;
};
var DialogTrigger_default = DialogTrigger_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/field/Field.vue?vue&type=script&setup=true&lang.ts
var Field_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "Field",
  __ssrInlineRender: true,
  props: {
    class: { type: [Boolean, null, String, Object, Array] },
    orientation: { default: "vertical" },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<fieldset${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "field",
              "data-orientation": __props.orientation,
              class: unref(cn)(
                unref(fieldVariants)({ orientation: __props.orientation }),
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</fieldset>`);
    };
  },
});
// resources/js/components/ui/field/Field.vue
var _sfc_setup$13 = Field_vue_vue_type_script_setup_true_lang_default.setup;
Field_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/Field.vue",
  );
  return _sfc_setup$13 ? _sfc_setup$13(props, ctx) : void 0;
};
var Field_default = Field_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/field/FieldContent.vue?vue&type=script&setup=true&lang.ts
var FieldContent_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldContent",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "field-content",
              class: unref(cn)(
                "gap-0.5 group/field-content flex flex-1 flex-col leading-snug",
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
// resources/js/components/ui/field/FieldContent.vue
var _sfc_setup$12 = FieldContent_vue_vue_type_script_setup_true_lang_default.setup;
FieldContent_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldContent.vue",
  );
  return _sfc_setup$12 ? _sfc_setup$12(props, ctx) : void 0;
};
// resources/js/components/ui/field/FieldDescription.vue?vue&type=script&setup=true&lang.ts
var FieldDescription_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldDescription",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<p${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "field-description",
              class: unref(cn)(
                "text-muted-foreground text-left text-sm [[data-variant=legend]+&]:-mt-1.5 leading-normal font-normal group-has-data-horizontal/field:text-balance",
                "last:mt-0 nth-last-2:-mt-1",
                "[&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary",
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
// resources/js/components/ui/field/FieldDescription.vue
var _sfc_setup$11 = FieldDescription_vue_vue_type_script_setup_true_lang_default.setup;
FieldDescription_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldDescription.vue",
  );
  return _sfc_setup$11 ? _sfc_setup$11(props, ctx) : void 0;
};
// resources/js/components/ui/field/FieldError.vue?vue&type=script&setup=true&lang.ts
var FieldError_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldError",
  __ssrInlineRender: true,
  props: {
    class: { type: [Boolean, null, String, Object, Array] },
    errors: {},
  },
  setup(__props) {
    const props = __props;
    const content = computed(() => {
      if (!props.errors || props.errors.length === 0) return null;
      const uniqueErrors = [
        ...new Map(
          props.errors.filter(Boolean).map((error) => {
            return [typeof error === "string" ? error : error?.message, error];
          }),
        ).values(),
      ];
      if (uniqueErrors.length === 1 && uniqueErrors[0])
        return typeof uniqueErrors[0] === "string" ? uniqueErrors[0] : uniqueErrors[0].message;
      return uniqueErrors.map((error) => (typeof error === "string" ? error : error?.message));
    });
    return (_ctx, _push, _parent, _attrs) => {
      if (_ctx.$slots.default || content.value) {
        _push(
          `<div${ssrRenderAttrs(
            mergeProps(
              {
                role: "alert",
                "data-slot": "field-error",
                class: unref(cn)("text-destructive text-sm font-normal", props.class),
              },
              _attrs,
            ),
          )}>`,
        );
        if (_ctx.$slots.default) ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
        else if (typeof content.value === "string")
          _push(`<!--[-->${ssrInterpolate(content.value)}<!--]-->`);
        else if (Array.isArray(content.value)) {
          _push(`<ul class="ml-4 flex list-disc flex-col gap-1"><!--[-->`);
          ssrRenderList(content.value, (error, index) => {
            _push(`<li>${ssrInterpolate(error)}</li>`);
          });
          _push(`<!--]--></ul>`);
        } else _push(`<!---->`);
        _push(`</div>`);
      } else _push(`<!---->`);
    };
  },
});
// resources/js/components/ui/field/FieldError.vue
var _sfc_setup$10 = FieldError_vue_vue_type_script_setup_true_lang_default.setup;
FieldError_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldError.vue",
  );
  return _sfc_setup$10 ? _sfc_setup$10(props, ctx) : void 0;
};
var FieldError_default = FieldError_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/field/FieldGroup.vue?vue&type=script&setup=true&lang.ts
var FieldGroup_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldGroup",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "field-group",
              class: unref(cn)(
                "gap-5 data-[slot=checkbox-group]:gap-3 *:data-[slot=field-group]:gap-4 group/field-group @container/field-group flex w-full flex-col",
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
// resources/js/components/ui/field/FieldGroup.vue
var _sfc_setup$9 = FieldGroup_vue_vue_type_script_setup_true_lang_default.setup;
FieldGroup_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldGroup.vue",
  );
  return _sfc_setup$9 ? _sfc_setup$9(props, ctx) : void 0;
};
// resources/js/components/ui/field/FieldLabel.vue?vue&type=script&setup=true&lang.ts
var FieldLabel_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldLabel",
  __ssrInlineRender: true,
  props: {
    class: { type: [Boolean, null, String, Object, Array] },
    for: {},
    text: {},
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<label${ssrRenderAttrs(
          mergeProps(
            {
              for: props.for,
              "data-slot": "field-label",
              class: unref(cn)(
                "has-data-checked:bg-primary/5 has-data-checked:border-primary/30 dark:has-data-checked:border-primary/20 dark:has-data-checked:bg-primary/10 gap-2 text-sm font-medium group-data-[disabled=true]/field:opacity-50 has-[>[data-slot=field]]:rounded-lg has-[>[data-slot=field]]:border *:data-[slot=field]:p-2.5 group/field-label peer/field-label flex w-fit leading-snug",
                "has-[>[data-slot=field]]:w-full has-[>[data-slot=field]]:flex-col",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>${ssrInterpolate(props.text)}</label>`,
      );
    };
  },
});
// resources/js/components/ui/field/FieldLabel.vue
var _sfc_setup$8 = FieldLabel_vue_vue_type_script_setup_true_lang_default.setup;
FieldLabel_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldLabel.vue",
  );
  return _sfc_setup$8 ? _sfc_setup$8(props, ctx) : void 0;
};
var FieldLabel_default = FieldLabel_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/ui/field/FieldLegend.vue?vue&type=script&setup=true&lang.ts
var FieldLegend_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldLegend",
  __ssrInlineRender: true,
  props: {
    class: { type: [Boolean, null, String, Object, Array] },
    variant: { default: "legend" },
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<legend${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "field-legend",
              "data-variant": __props.variant,
              class: unref(cn)(
                "mb-1.5 font-medium data-[variant=label]:text-sm data-[variant=legend]:text-base",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</legend>`);
    };
  },
});
// resources/js/components/ui/field/FieldLegend.vue
var _sfc_setup$7 = FieldLegend_vue_vue_type_script_setup_true_lang_default.setup;
FieldLegend_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldLegend.vue",
  );
  return _sfc_setup$7 ? _sfc_setup$7(props, ctx) : void 0;
};
// resources/js/components/ui/field/FieldSeparator.vue?vue&type=script&setup=true&lang.ts
var FieldSeparator_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldSeparator",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "field-separator",
              "data-content": !!_ctx.$slots.default,
              class: unref(cn)(
                "-my-2 h-5 text-sm group-data-[variant=outline]/field-group:-mb-2 relative",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      _push(
        ssrRenderComponent(
          unref(Separator_default),
          { class: "absolute inset-0 top-1/2" },
          null,
          _parent,
        ),
      );
      if (_ctx.$slots.default) {
        _push(
          `<span class="text-muted-foreground px-2 relative mx-auto block w-fit bg-background" data-slot="field-separator-content">`,
        );
        ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
        _push(`</span>`);
      } else _push(`<!---->`);
      _push(`</div>`);
    };
  },
});
// resources/js/components/ui/field/FieldSeparator.vue
var _sfc_setup$6 = FieldSeparator_vue_vue_type_script_setup_true_lang_default.setup;
FieldSeparator_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldSeparator.vue",
  );
  return _sfc_setup$6 ? _sfc_setup$6(props, ctx) : void 0;
};
// resources/js/components/ui/field/FieldSet.vue?vue&type=script&setup=true&lang.ts
var FieldSet_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldSet",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<fieldset${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "field-set",
              class: unref(cn)(
                "gap-4 has-[>[data-slot=checkbox-group]]:gap-3 has-[>[data-slot=radio-group]]:gap-3 flex flex-col",
                props.class,
              ),
            },
            _attrs,
          ),
        )}>`,
      );
      ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent);
      _push(`</fieldset>`);
    };
  },
});
// resources/js/components/ui/field/FieldSet.vue
var _sfc_setup$5 = FieldSet_vue_vue_type_script_setup_true_lang_default.setup;
FieldSet_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldSet.vue",
  );
  return _sfc_setup$5 ? _sfc_setup$5(props, ctx) : void 0;
};
// resources/js/components/ui/field/FieldTitle.vue?vue&type=script&setup=true&lang.ts
var FieldTitle_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "FieldTitle",
  __ssrInlineRender: true,
  props: { class: { type: [Boolean, null, String, Object, Array] } },
  setup(__props) {
    const props = __props;
    return (_ctx, _push, _parent, _attrs) => {
      _push(
        `<div${ssrRenderAttrs(
          mergeProps(
            {
              "data-slot": "field-label",
              class: unref(cn)(
                "gap-2 text-sm font-medium group-data-[disabled=true]/field:opacity-50 flex w-fit items-center leading-snug",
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
// resources/js/components/ui/field/FieldTitle.vue
var _sfc_setup$4 = FieldTitle_vue_vue_type_script_setup_true_lang_default.setup;
FieldTitle_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/field/FieldTitle.vue",
  );
  return _sfc_setup$4 ? _sfc_setup$4(props, ctx) : void 0;
};
// resources/js/components/ui/field/index.ts
var fieldVariants = cva("data-[invalid=true]:text-destructive gap-2 group/field flex w-full", {
  variants: {
    orientation: {
      vertical: "flex-col *:w-full [&>.sr-only]:w-auto",
      horizontal:
        "flex-row items-center has-[>[data-slot=field-content]]:items-start *:data-[slot=field-label]:flex-auto has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px",
      responsive:
        "flex-col *:w-full @md/field-group:flex-row @md/field-group:items-center @md/field-group:*:w-auto @md/field-group:has-[>[data-slot=field-content]]:items-start @md/field-group:*:data-[slot=field-label]:flex-auto [&>.sr-only]:w-auto @md/field-group:has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px",
    },
  },
  defaultVariants: { orientation: "vertical" },
});
// resources/js/components/ui/input/Input.vue?vue&type=script&setup=true&lang.ts
var Input_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "Input",
  __ssrInlineRender: true,
  props: {
    id: {},
    defaultValue: {},
    modelValue: {},
    class: { type: [Boolean, null, String, Object, Array] },
  },
  emits: ["update:modelValue"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emits = __emit;
    const fallbackId = useId();
    const modelValue = useVModel(props, "modelValue", emits, {
      passive: true,
      defaultValue: props.defaultValue,
    });
    return (_ctx, _push, _parent, _attrs) => {
      let _temp0;
      _push(
        `<input${ssrRenderAttrs(
          ((_temp0 = mergeProps(
            {
              id: props.id ?? unref(fallbackId),
              "data-slot": "input",
              class: unref(cn)(
                "dark:bg-input/30 border-input focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 disabled:bg-input/50 dark:disabled:bg-input/80 h-8 rounded-lg border bg-transparent px-2.5 py-1 text-base transition-colors file:h-6 file:text-sm file:font-medium focus-visible:ring-3 aria-invalid:ring-3 md:text-sm w-full min-w-0 outline-none file:inline-flex file:border-0 file:bg-transparent file:text-foreground placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
                props.class,
              ),
            },
            _attrs,
          )),
          mergeProps(_temp0, ssrGetDynamicModelProps(_temp0, unref(modelValue)))),
        )}>`,
      );
    };
  },
});
// resources/js/components/ui/input/Input.vue
var _sfc_setup$3 = Input_vue_vue_type_script_setup_true_lang_default.setup;
Input_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/ui/input/Input.vue",
  );
  return _sfc_setup$3 ? _sfc_setup$3(props, ctx) : void 0;
};
var Input_default = Input_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/dashboard/CreateWorkspaceDialog.vue?vue&type=script&setup=true&lang.ts
var CreateWorkspaceDialog_vue_vue_type_script_setup_true_lang_default =
  /*@__PURE__*/ defineComponent({
    __name: "CreateWorkspaceDialog",
    __ssrInlineRender: true,
    props: /*@__PURE__*/ mergeModels(
      {
        csrfToken: {},
        inputId: {},
      },
      {
        open: {
          type: Boolean,
          required: true,
        },
        openModifiers: {},
      },
    ),
    emits: ["update:open"],
    setup(__props) {
      const props = __props;
      const open = useModel(__props, "open");
      const name = ref("");
      const error = ref("");
      const busy = ref(false);
      watch(open, (value) => {
        if (value) {
          name.value = "";
          error.value = "";
        }
      });
      async function create() {
        if (busy.value) return;
        busy.value = true;
        error.value = "";
        try {
          const { next } = await post("/workspaces", { name: name.value }, props.csrfToken);
          open.value = false;
          if (next) router.visit(next);
        } catch (reason) {
          error.value = message(reason);
        } finally {
          busy.value = false;
        }
      }
      return (_ctx, _push, _parent, _attrs) => {
        _push(
          ssrRenderComponent(
            unref(Dialog_default),
            mergeProps(
              {
                open: open.value,
                "onUpdate:open": ($event) => (open.value = $event),
              },
              _attrs,
            ),
            {
              default: withCtx((_, _push, _parent, _scopeId) => {
                if (_push) {
                  ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                  _push(
                    ssrRenderComponent(
                      unref(DialogContent_default),
                      null,
                      {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                          if (_push) {
                            _push(
                              ssrRenderComponent(
                                unref(DialogHeader_default),
                                null,
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push) {
                                      _push(
                                        ssrRenderComponent(
                                          unref(DialogTitle_default),
                                          null,
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push)
                                                _push(
                                                  `${ssrInterpolate(unref(t)("Create workspace", "Crear espacio de trabajo"))}`,
                                                );
                                              else
                                                return [
                                                  createTextVNode(
                                                    toDisplayString(
                                                      unref(t)(
                                                        "Create workspace",
                                                        "Crear espacio de trabajo",
                                                      ),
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
                                        ssrRenderComponent(
                                          unref(DialogDescription_default),
                                          null,
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push)
                                                _push(
                                                  `${ssrInterpolate(unref(t)("Start a new workspace for your team.", "Crea un espacio de trabajo para tu equipo."))}`,
                                                );
                                              else
                                                return [
                                                  createTextVNode(
                                                    toDisplayString(
                                                      unref(t)(
                                                        "Start a new workspace for your team.",
                                                        "Crea un espacio de trabajo para tu equipo.",
                                                      ),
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
                                    } else
                                      return [
                                        createVNode(unref(DialogTitle_default), null, {
                                          default: withCtx(() => [
                                            createTextVNode(
                                              toDisplayString(
                                                unref(t)(
                                                  "Create workspace",
                                                  "Crear espacio de trabajo",
                                                ),
                                              ),
                                              1,
                                            ),
                                          ]),
                                          _: 1,
                                        }),
                                        createVNode(unref(DialogDescription_default), null, {
                                          default: withCtx(() => [
                                            createTextVNode(
                                              toDisplayString(
                                                unref(t)(
                                                  "Start a new workspace for your team.",
                                                  "Crea un espacio de trabajo para tu equipo.",
                                                ),
                                              ),
                                              1,
                                            ),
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
                            _push(`<form class="flex flex-col gap-5"${_scopeId}>`);
                            _push(
                              ssrRenderComponent(
                                unref(Field_default),
                                { "data-invalid": Boolean(error.value) },
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push) {
                                      _push(
                                        ssrRenderComponent(
                                          unref(FieldLabel_default),
                                          {
                                            for: __props.inputId,
                                            text: unref(t)(
                                              "New workspace name",
                                              "Nombre del espacio",
                                            ),
                                          },
                                          null,
                                          _parent,
                                          _scopeId,
                                        ),
                                      );
                                      _push(
                                        ssrRenderComponent(
                                          unref(Input_default),
                                          {
                                            id: __props.inputId,
                                            modelValue: name.value,
                                            "onUpdate:modelValue": ($event) =>
                                              (name.value = $event),
                                            required: "",
                                            maxlength: 120,
                                            "aria-invalid": Boolean(error.value),
                                          },
                                          null,
                                          _parent,
                                          _scopeId,
                                        ),
                                      );
                                      if (error.value)
                                        _push(
                                          ssrRenderComponent(
                                            unref(FieldError_default),
                                            { role: "alert" },
                                            {
                                              default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) _push(`${ssrInterpolate(error.value)}`);
                                                else
                                                  return [
                                                    createTextVNode(
                                                      toDisplayString(error.value),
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
                                      else _push(`<!---->`);
                                    } else
                                      return [
                                        createVNode(
                                          unref(FieldLabel_default),
                                          {
                                            for: __props.inputId,
                                            text: unref(t)(
                                              "New workspace name",
                                              "Nombre del espacio",
                                            ),
                                          },
                                          null,
                                          8,
                                          ["for", "text"],
                                        ),
                                        createVNode(
                                          unref(Input_default),
                                          {
                                            id: __props.inputId,
                                            modelValue: name.value,
                                            "onUpdate:modelValue": ($event) =>
                                              (name.value = $event),
                                            required: "",
                                            maxlength: 120,
                                            "aria-invalid": Boolean(error.value),
                                          },
                                          null,
                                          8,
                                          [
                                            "id",
                                            "modelValue",
                                            "onUpdate:modelValue",
                                            "aria-invalid",
                                          ],
                                        ),
                                        error.value
                                          ? (openBlock(),
                                            createBlock(
                                              unref(FieldError_default),
                                              {
                                                key: 0,
                                                role: "alert",
                                              },
                                              {
                                                default: withCtx(() => [
                                                  createTextVNode(toDisplayString(error.value), 1),
                                                ]),
                                                _: 1,
                                              },
                                            ))
                                          : createCommentVNode("", true),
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
                                unref(DialogFooter_default),
                                null,
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push)
                                      _push(
                                        ssrRenderComponent(
                                          unref(Button_default),
                                          { disabled: busy.value },
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push)
                                                _push(
                                                  `${ssrInterpolate(unref(t)("Create workspace", "Crear espacio de trabajo"))}`,
                                                );
                                              else
                                                return [
                                                  createTextVNode(
                                                    toDisplayString(
                                                      unref(t)(
                                                        "Create workspace",
                                                        "Crear espacio de trabajo",
                                                      ),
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
                                    else
                                      return [
                                        createVNode(
                                          unref(Button_default),
                                          { disabled: busy.value },
                                          {
                                            default: withCtx(() => [
                                              createTextVNode(
                                                toDisplayString(
                                                  unref(t)(
                                                    "Create workspace",
                                                    "Crear espacio de trabajo",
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
                            _push(`</form>`);
                          } else
                            return [
                              createVNode(unref(DialogHeader_default), null, {
                                default: withCtx(() => [
                                  createVNode(unref(DialogTitle_default), null, {
                                    default: withCtx(() => [
                                      createTextVNode(
                                        toDisplayString(
                                          unref(t)("Create workspace", "Crear espacio de trabajo"),
                                        ),
                                        1,
                                      ),
                                    ]),
                                    _: 1,
                                  }),
                                  createVNode(unref(DialogDescription_default), null, {
                                    default: withCtx(() => [
                                      createTextVNode(
                                        toDisplayString(
                                          unref(t)(
                                            "Start a new workspace for your team.",
                                            "Crea un espacio de trabajo para tu equipo.",
                                          ),
                                        ),
                                        1,
                                      ),
                                    ]),
                                    _: 1,
                                  }),
                                ]),
                                _: 1,
                              }),
                              createVNode(
                                "form",
                                {
                                  class: "flex flex-col gap-5",
                                  onSubmit: withModifiers(create, ["prevent"]),
                                },
                                [
                                  createVNode(
                                    unref(Field_default),
                                    { "data-invalid": Boolean(error.value) },
                                    {
                                      default: withCtx(() => [
                                        createVNode(
                                          unref(FieldLabel_default),
                                          {
                                            for: __props.inputId,
                                            text: unref(t)(
                                              "New workspace name",
                                              "Nombre del espacio",
                                            ),
                                          },
                                          null,
                                          8,
                                          ["for", "text"],
                                        ),
                                        createVNode(
                                          unref(Input_default),
                                          {
                                            id: __props.inputId,
                                            modelValue: name.value,
                                            "onUpdate:modelValue": ($event) =>
                                              (name.value = $event),
                                            required: "",
                                            maxlength: 120,
                                            "aria-invalid": Boolean(error.value),
                                          },
                                          null,
                                          8,
                                          [
                                            "id",
                                            "modelValue",
                                            "onUpdate:modelValue",
                                            "aria-invalid",
                                          ],
                                        ),
                                        error.value
                                          ? (openBlock(),
                                            createBlock(
                                              unref(FieldError_default),
                                              {
                                                key: 0,
                                                role: "alert",
                                              },
                                              {
                                                default: withCtx(() => [
                                                  createTextVNode(toDisplayString(error.value), 1),
                                                ]),
                                                _: 1,
                                              },
                                            ))
                                          : createCommentVNode("", true),
                                      ]),
                                      _: 1,
                                    },
                                    8,
                                    ["data-invalid"],
                                  ),
                                  createVNode(unref(DialogFooter_default), null, {
                                    default: withCtx(() => [
                                      createVNode(
                                        unref(Button_default),
                                        { disabled: busy.value },
                                        {
                                          default: withCtx(() => [
                                            createTextVNode(
                                              toDisplayString(
                                                unref(t)(
                                                  "Create workspace",
                                                  "Crear espacio de trabajo",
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
                                  }),
                                ],
                                32,
                              ),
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
                    renderSlot(_ctx.$slots, "default"),
                    createVNode(unref(DialogContent_default), null, {
                      default: withCtx(() => [
                        createVNode(unref(DialogHeader_default), null, {
                          default: withCtx(() => [
                            createVNode(unref(DialogTitle_default), null, {
                              default: withCtx(() => [
                                createTextVNode(
                                  toDisplayString(
                                    unref(t)("Create workspace", "Crear espacio de trabajo"),
                                  ),
                                  1,
                                ),
                              ]),
                              _: 1,
                            }),
                            createVNode(unref(DialogDescription_default), null, {
                              default: withCtx(() => [
                                createTextVNode(
                                  toDisplayString(
                                    unref(t)(
                                      "Start a new workspace for your team.",
                                      "Crea un espacio de trabajo para tu equipo.",
                                    ),
                                  ),
                                  1,
                                ),
                              ]),
                              _: 1,
                            }),
                          ]),
                          _: 1,
                        }),
                        createVNode(
                          "form",
                          {
                            class: "flex flex-col gap-5",
                            onSubmit: withModifiers(create, ["prevent"]),
                          },
                          [
                            createVNode(
                              unref(Field_default),
                              { "data-invalid": Boolean(error.value) },
                              {
                                default: withCtx(() => [
                                  createVNode(
                                    unref(FieldLabel_default),
                                    {
                                      for: __props.inputId,
                                      text: unref(t)("New workspace name", "Nombre del espacio"),
                                    },
                                    null,
                                    8,
                                    ["for", "text"],
                                  ),
                                  createVNode(
                                    unref(Input_default),
                                    {
                                      id: __props.inputId,
                                      modelValue: name.value,
                                      "onUpdate:modelValue": ($event) => (name.value = $event),
                                      required: "",
                                      maxlength: 120,
                                      "aria-invalid": Boolean(error.value),
                                    },
                                    null,
                                    8,
                                    ["id", "modelValue", "onUpdate:modelValue", "aria-invalid"],
                                  ),
                                  error.value
                                    ? (openBlock(),
                                      createBlock(
                                        unref(FieldError_default),
                                        {
                                          key: 0,
                                          role: "alert",
                                        },
                                        {
                                          default: withCtx(() => [
                                            createTextVNode(toDisplayString(error.value), 1),
                                          ]),
                                          _: 1,
                                        },
                                      ))
                                    : createCommentVNode("", true),
                                ]),
                                _: 1,
                              },
                              8,
                              ["data-invalid"],
                            ),
                            createVNode(unref(DialogFooter_default), null, {
                              default: withCtx(() => [
                                createVNode(
                                  unref(Button_default),
                                  { disabled: busy.value },
                                  {
                                    default: withCtx(() => [
                                      createTextVNode(
                                        toDisplayString(
                                          unref(t)("Create workspace", "Crear espacio de trabajo"),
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
                            }),
                          ],
                          32,
                        ),
                      ]),
                      _: 1,
                    }),
                  ];
              }),
              _: 3,
            },
            _parent,
          ),
        );
      };
    },
  });
// resources/js/components/dashboard/CreateWorkspaceDialog.vue
var _sfc_setup$2 = CreateWorkspaceDialog_vue_vue_type_script_setup_true_lang_default.setup;
CreateWorkspaceDialog_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/dashboard/CreateWorkspaceDialog.vue",
  );
  return _sfc_setup$2 ? _sfc_setup$2(props, ctx) : void 0;
};
var CreateWorkspaceDialog_default =
  CreateWorkspaceDialog_vue_vue_type_script_setup_true_lang_default;
// resources/js/lib/theme.ts
function savedTheme() {
  try {
    return typeof window !== "undefined" && window.localStorage.getItem("theme") === "dark";
  } catch {
    return false;
  }
}
var dark = ref(savedTheme());
function applyTheme(value) {
  dark.value = value;
  if (typeof document === "undefined") return;
  document.documentElement.classList.toggle("dark", value);
  document.documentElement.style.colorScheme = value ? "dark" : "light";
}
function setTheme(value) {
  applyTheme(value === "dark");
  try {
    window.localStorage.setItem("theme", value);
  } catch {
    return;
  }
}
function toggleTheme() {
  setTheme(dark.value ? "light" : "dark");
}
if (typeof document !== "undefined") applyTheme(dark.value);
// resources/js/components/dashboard/DashboardSidebar.vue?vue&type=script&setup=true&lang.ts
var DashboardSidebar_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "DashboardSidebar",
  __ssrInlineRender: true,
  setup(__props) {
    const page = usePage();
    const { isMobile, setOpenMobile } = useSidebar();
    const createOpen = ref(false);
    const busy = ref(false);
    const error = ref("");
    const initials = computed(() =>
      (page.props.accountName ?? "")
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0])
        .join("")
        .toUpperCase(),
    );
    const current = computed(() => page.url.split(/[?#]/)[0]);
    function createWorkspace() {
      setOpenMobile(false);
      createOpen.value = true;
    }
    async function selectWorkspace(id) {
      if (busy.value) return;
      busy.value = true;
      error.value = "";
      try {
        await post("/workspaces/" + id + "/select", {}, page.props.csrfToken);
        setOpenMobile(false);
        router.visit("/");
      } catch (reason) {
        error.value = message(reason);
      } finally {
        busy.value = false;
      }
    }
    return (_ctx, _push, _parent, _attrs) => {
      _push(`<!--[-->`);
      _push(
        ssrRenderComponent(
          unref(Sidebar_default),
          {
            collapsible: "icon",
            variant: "inset",
          },
          {
            default: withCtx((_, _push, _parent, _scopeId) => {
              if (_push) {
                _push(
                  ssrRenderComponent(
                    unref(SidebarHeader_default),
                    null,
                    {
                      default: withCtx((_, _push, _parent, _scopeId) => {
                        if (_push) {
                          _push(
                            ssrRenderComponent(
                              WorkspaceSwitcher_default,
                              {
                                active: unref(page).props.activeWorkspace,
                                workspaces: unref(page).props.workspaces ?? [],
                                busy: busy.value,
                                onSelect: selectWorkspace,
                                onCreate: createWorkspace,
                              },
                              null,
                              _parent,
                              _scopeId,
                            ),
                          );
                          if (error.value)
                            _push(
                              ssrRenderComponent(
                                unref(Alert_default),
                                { variant: "destructive" },
                                {
                                  default: withCtx((_, _push, _parent, _scopeId) => {
                                    if (_push)
                                      _push(
                                        ssrRenderComponent(
                                          unref(AlertDescription_default),
                                          null,
                                          {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                              if (_push) _push(`${ssrInterpolate(error.value)}`);
                                              else
                                                return [
                                                  createTextVNode(toDisplayString(error.value), 1),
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
                                        createVNode(unref(AlertDescription_default), null, {
                                          default: withCtx(() => [
                                            createTextVNode(toDisplayString(error.value), 1),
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
                          else _push(`<!---->`);
                        } else
                          return [
                            createVNode(
                              WorkspaceSwitcher_default,
                              {
                                active: unref(page).props.activeWorkspace,
                                workspaces: unref(page).props.workspaces ?? [],
                                busy: busy.value,
                                onSelect: selectWorkspace,
                                onCreate: createWorkspace,
                              },
                              null,
                              8,
                              ["active", "workspaces", "busy"],
                            ),
                            error.value
                              ? (openBlock(),
                                createBlock(
                                  unref(Alert_default),
                                  {
                                    key: 0,
                                    variant: "destructive",
                                  },
                                  {
                                    default: withCtx(() => [
                                      createVNode(unref(AlertDescription_default), null, {
                                        default: withCtx(() => [
                                          createTextVNode(toDisplayString(error.value), 1),
                                        ]),
                                        _: 1,
                                      }),
                                    ]),
                                    _: 1,
                                  },
                                ))
                              : createCommentVNode("", true),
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
                    unref(SidebarContent_default),
                    {
                      role: "navigation",
                      "aria-label": unref(t)("Workspace navigation", "Navegación del espacio"),
                    },
                    {
                      default: withCtx((_, _push, _parent, _scopeId) => {
                        if (_push)
                          _push(
                            ssrRenderComponent(
                              unref(SidebarGroup_default),
                              null,
                              {
                                default: withCtx((_, _push, _parent, _scopeId) => {
                                  if (_push) {
                                    _push(
                                      ssrRenderComponent(
                                        unref(SidebarGroupLabel_default),
                                        null,
                                        {
                                          default: withCtx((_, _push, _parent, _scopeId) => {
                                            if (_push)
                                              _push(
                                                `${ssrInterpolate(unref(t)("Platform", "Plataforma"))}`,
                                              );
                                            else
                                              return [
                                                createTextVNode(
                                                  toDisplayString(
                                                    unref(t)("Platform", "Plataforma"),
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
                                      ssrRenderComponent(
                                        unref(SidebarMenu_default),
                                        null,
                                        {
                                          default: withCtx((_, _push, _parent, _scopeId) => {
                                            if (_push) {
                                              _push(
                                                ssrRenderComponent(
                                                  unref(SidebarMenuItem_default),
                                                  null,
                                                  {
                                                    default: withCtx(
                                                      (_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                          _push(
                                                            ssrRenderComponent(
                                                              unref(SidebarMenuButton_default),
                                                              {
                                                                "as-child": "",
                                                                tooltip: unref(t)(
                                                                  "Overview",
                                                                  "Resumen",
                                                                ),
                                                                "is-active": current.value === "/",
                                                              },
                                                              {
                                                                default: withCtx(
                                                                  (_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                      _push(
                                                                        ssrRenderComponent(
                                                                          unref(Link),
                                                                          {
                                                                            href: "/",
                                                                            "on-success": () =>
                                                                              unref(setOpenMobile)(
                                                                                false,
                                                                              ),
                                                                          },
                                                                          {
                                                                            default: withCtx(
                                                                              (
                                                                                _,
                                                                                _push,
                                                                                _parent,
                                                                                _scopeId,
                                                                              ) => {
                                                                                if (_push) {
                                                                                  _push(
                                                                                    ssrRenderComponent(
                                                                                      unref(
                                                                                        LayoutDashboard,
                                                                                      ),
                                                                                      null,
                                                                                      null,
                                                                                      _parent,
                                                                                      _scopeId,
                                                                                    ),
                                                                                  );
                                                                                  _push(
                                                                                    `<span${_scopeId}>${ssrInterpolate(unref(t)("Overview", "Resumen"))}</span>`,
                                                                                  );
                                                                                } else
                                                                                  return [
                                                                                    createVNode(
                                                                                      unref(
                                                                                        LayoutDashboard,
                                                                                      ),
                                                                                    ),
                                                                                    createVNode(
                                                                                      "span",
                                                                                      null,
                                                                                      toDisplayString(
                                                                                        unref(t)(
                                                                                          "Overview",
                                                                                          "Resumen",
                                                                                        ),
                                                                                      ),
                                                                                      1,
                                                                                    ),
                                                                                  ];
                                                                              },
                                                                            ),
                                                                            _: 1,
                                                                          },
                                                                          _parent,
                                                                          _scopeId,
                                                                        ),
                                                                      );
                                                                    else
                                                                      return [
                                                                        createVNode(
                                                                          unref(Link),
                                                                          {
                                                                            href: "/",
                                                                            "on-success": () =>
                                                                              unref(setOpenMobile)(
                                                                                false,
                                                                              ),
                                                                          },
                                                                          {
                                                                            default: withCtx(() => [
                                                                              createVNode(
                                                                                unref(
                                                                                  LayoutDashboard,
                                                                                ),
                                                                              ),
                                                                              createVNode(
                                                                                "span",
                                                                                null,
                                                                                toDisplayString(
                                                                                  unref(t)(
                                                                                    "Overview",
                                                                                    "Resumen",
                                                                                  ),
                                                                                ),
                                                                                1,
                                                                              ),
                                                                            ]),
                                                                            _: 1,
                                                                          },
                                                                          8,
                                                                          ["on-success"],
                                                                        ),
                                                                      ];
                                                                  },
                                                                ),
                                                                _: 1,
                                                              },
                                                              _parent,
                                                              _scopeId,
                                                            ),
                                                          );
                                                        else
                                                          return [
                                                            createVNode(
                                                              unref(SidebarMenuButton_default),
                                                              {
                                                                "as-child": "",
                                                                tooltip: unref(t)(
                                                                  "Overview",
                                                                  "Resumen",
                                                                ),
                                                                "is-active": current.value === "/",
                                                              },
                                                              {
                                                                default: withCtx(() => [
                                                                  createVNode(
                                                                    unref(Link),
                                                                    {
                                                                      href: "/",
                                                                      "on-success": () =>
                                                                        unref(setOpenMobile)(false),
                                                                    },
                                                                    {
                                                                      default: withCtx(() => [
                                                                        createVNode(
                                                                          unref(LayoutDashboard),
                                                                        ),
                                                                        createVNode(
                                                                          "span",
                                                                          null,
                                                                          toDisplayString(
                                                                            unref(t)(
                                                                              "Overview",
                                                                              "Resumen",
                                                                            ),
                                                                          ),
                                                                          1,
                                                                        ),
                                                                      ]),
                                                                      _: 1,
                                                                    },
                                                                    8,
                                                                    ["on-success"],
                                                                  ),
                                                                ]),
                                                                _: 1,
                                                              },
                                                              8,
                                                              ["tooltip", "is-active"],
                                                            ),
                                                          ];
                                                      },
                                                    ),
                                                    _: 1,
                                                  },
                                                  _parent,
                                                  _scopeId,
                                                ),
                                              );
                                              if (unref(page).props.activeWorkspace)
                                                _push(
                                                  ssrRenderComponent(
                                                    unref(SidebarMenuItem_default),
                                                    null,
                                                    {
                                                      default: withCtx(
                                                        (_, _push, _parent, _scopeId) => {
                                                          if (_push)
                                                            _push(
                                                              ssrRenderComponent(
                                                                unref(SidebarMenuButton_default),
                                                                {
                                                                  "as-child": "",
                                                                  tooltip: unref(t)(
                                                                    "Publishing",
                                                                    "Publicaciones",
                                                                  ),
                                                                  "is-active":
                                                                    current.value.startsWith(
                                                                      "/w/" +
                                                                        unref(page).props
                                                                          .activeWorkspace.id +
                                                                        "/publishing",
                                                                    ),
                                                                },
                                                                {
                                                                  default: withCtx(
                                                                    (
                                                                      _,
                                                                      _push,
                                                                      _parent,
                                                                      _scopeId,
                                                                    ) => {
                                                                      if (_push)
                                                                        _push(
                                                                          ssrRenderComponent(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/w/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id +
                                                                                "/publishing",
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                (
                                                                                  _,
                                                                                  _push,
                                                                                  _parent,
                                                                                  _scopeId,
                                                                                ) => {
                                                                                  if (_push) {
                                                                                    _push(
                                                                                      ssrRenderComponent(
                                                                                        unref(Send),
                                                                                        null,
                                                                                        null,
                                                                                        _parent,
                                                                                        _scopeId,
                                                                                      ),
                                                                                    );
                                                                                    _push(
                                                                                      `<span${_scopeId}>${ssrInterpolate(unref(t)("Publishing", "Publicaciones"))}</span>`,
                                                                                    );
                                                                                  } else
                                                                                    return [
                                                                                      createVNode(
                                                                                        unref(Send),
                                                                                      ),
                                                                                      createVNode(
                                                                                        "span",
                                                                                        null,
                                                                                        toDisplayString(
                                                                                          unref(t)(
                                                                                            "Publishing",
                                                                                            "Publicaciones",
                                                                                          ),
                                                                                        ),
                                                                                        1,
                                                                                      ),
                                                                                    ];
                                                                                },
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            _parent,
                                                                            _scopeId,
                                                                          ),
                                                                        );
                                                                      else
                                                                        return [
                                                                          createVNode(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/w/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id +
                                                                                "/publishing",
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                () => [
                                                                                  createVNode(
                                                                                    unref(Send),
                                                                                  ),
                                                                                  createVNode(
                                                                                    "span",
                                                                                    null,
                                                                                    toDisplayString(
                                                                                      unref(t)(
                                                                                        "Publishing",
                                                                                        "Publicaciones",
                                                                                      ),
                                                                                    ),
                                                                                    1,
                                                                                  ),
                                                                                ],
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            8,
                                                                            ["href", "on-success"],
                                                                          ),
                                                                        ];
                                                                    },
                                                                  ),
                                                                  _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                              ),
                                                            );
                                                          else
                                                            return [
                                                              createVNode(
                                                                unref(SidebarMenuButton_default),
                                                                {
                                                                  "as-child": "",
                                                                  tooltip: unref(t)(
                                                                    "Publishing",
                                                                    "Publicaciones",
                                                                  ),
                                                                  "is-active":
                                                                    current.value.startsWith(
                                                                      "/w/" +
                                                                        unref(page).props
                                                                          .activeWorkspace.id +
                                                                        "/publishing",
                                                                    ),
                                                                },
                                                                {
                                                                  default: withCtx(() => [
                                                                    createVNode(
                                                                      unref(Link),
                                                                      {
                                                                        href:
                                                                          "/w/" +
                                                                          unref(page).props
                                                                            .activeWorkspace.id +
                                                                          "/publishing",
                                                                        "on-success": () =>
                                                                          unref(setOpenMobile)(
                                                                            false,
                                                                          ),
                                                                      },
                                                                      {
                                                                        default: withCtx(() => [
                                                                          createVNode(unref(Send)),
                                                                          createVNode(
                                                                            "span",
                                                                            null,
                                                                            toDisplayString(
                                                                              unref(t)(
                                                                                "Publishing",
                                                                                "Publicaciones",
                                                                              ),
                                                                            ),
                                                                            1,
                                                                          ),
                                                                        ]),
                                                                        _: 1,
                                                                      },
                                                                      8,
                                                                      ["href", "on-success"],
                                                                    ),
                                                                  ]),
                                                                  _: 1,
                                                                },
                                                                8,
                                                                ["tooltip", "is-active"],
                                                              ),
                                                            ];
                                                        },
                                                      ),
                                                      _: 1,
                                                    },
                                                    _parent,
                                                    _scopeId,
                                                  ),
                                                );
                                              else _push(`<!---->`);
                                              if (unref(page).props.activeWorkspace)
                                                _push(
                                                  ssrRenderComponent(
                                                    unref(SidebarMenuItem_default),
                                                    null,
                                                    {
                                                      default: withCtx(
                                                        (_, _push, _parent, _scopeId) => {
                                                          if (_push)
                                                            _push(
                                                              ssrRenderComponent(
                                                                unref(SidebarMenuButton_default),
                                                                {
                                                                  "as-child": "",
                                                                  tooltip: unref(t)(
                                                                    "Newsletters",
                                                                    "Boletines",
                                                                  ),
                                                                  "is-active":
                                                                    current.value.endsWith(
                                                                      "/newsletters",
                                                                    ),
                                                                },
                                                                {
                                                                  default: withCtx(
                                                                    (
                                                                      _,
                                                                      _push,
                                                                      _parent,
                                                                      _scopeId,
                                                                    ) => {
                                                                      if (_push)
                                                                        _push(
                                                                          ssrRenderComponent(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/w/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id +
                                                                                "/newsletters",
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                (
                                                                                  _,
                                                                                  _push,
                                                                                  _parent,
                                                                                  _scopeId,
                                                                                ) => {
                                                                                  if (_push) {
                                                                                    _push(
                                                                                      ssrRenderComponent(
                                                                                        unref(Mail),
                                                                                        null,
                                                                                        null,
                                                                                        _parent,
                                                                                        _scopeId,
                                                                                      ),
                                                                                    );
                                                                                    _push(
                                                                                      `<span${_scopeId}>${ssrInterpolate(unref(t)("Newsletters", "Boletines"))}</span>`,
                                                                                    );
                                                                                  } else
                                                                                    return [
                                                                                      createVNode(
                                                                                        unref(Mail),
                                                                                      ),
                                                                                      createVNode(
                                                                                        "span",
                                                                                        null,
                                                                                        toDisplayString(
                                                                                          unref(t)(
                                                                                            "Newsletters",
                                                                                            "Boletines",
                                                                                          ),
                                                                                        ),
                                                                                        1,
                                                                                      ),
                                                                                    ];
                                                                                },
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            _parent,
                                                                            _scopeId,
                                                                          ),
                                                                        );
                                                                      else
                                                                        return [
                                                                          createVNode(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/w/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id +
                                                                                "/newsletters",
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                () => [
                                                                                  createVNode(
                                                                                    unref(Mail),
                                                                                  ),
                                                                                  createVNode(
                                                                                    "span",
                                                                                    null,
                                                                                    toDisplayString(
                                                                                      unref(t)(
                                                                                        "Newsletters",
                                                                                        "Boletines",
                                                                                      ),
                                                                                    ),
                                                                                    1,
                                                                                  ),
                                                                                ],
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            8,
                                                                            ["href", "on-success"],
                                                                          ),
                                                                        ];
                                                                    },
                                                                  ),
                                                                  _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                              ),
                                                            );
                                                          else
                                                            return [
                                                              createVNode(
                                                                unref(SidebarMenuButton_default),
                                                                {
                                                                  "as-child": "",
                                                                  tooltip: unref(t)(
                                                                    "Newsletters",
                                                                    "Boletines",
                                                                  ),
                                                                  "is-active":
                                                                    current.value.endsWith(
                                                                      "/newsletters",
                                                                    ),
                                                                },
                                                                {
                                                                  default: withCtx(() => [
                                                                    createVNode(
                                                                      unref(Link),
                                                                      {
                                                                        href:
                                                                          "/w/" +
                                                                          unref(page).props
                                                                            .activeWorkspace.id +
                                                                          "/newsletters",
                                                                        "on-success": () =>
                                                                          unref(setOpenMobile)(
                                                                            false,
                                                                          ),
                                                                      },
                                                                      {
                                                                        default: withCtx(() => [
                                                                          createVNode(unref(Mail)),
                                                                          createVNode(
                                                                            "span",
                                                                            null,
                                                                            toDisplayString(
                                                                              unref(t)(
                                                                                "Newsletters",
                                                                                "Boletines",
                                                                              ),
                                                                            ),
                                                                            1,
                                                                          ),
                                                                        ]),
                                                                        _: 1,
                                                                      },
                                                                      8,
                                                                      ["href", "on-success"],
                                                                    ),
                                                                  ]),
                                                                  _: 1,
                                                                },
                                                                8,
                                                                ["tooltip", "is-active"],
                                                              ),
                                                            ];
                                                        },
                                                      ),
                                                      _: 1,
                                                    },
                                                    _parent,
                                                    _scopeId,
                                                  ),
                                                );
                                              else _push(`<!---->`);
                                              if (unref(page).props.activeWorkspace)
                                                _push(
                                                  ssrRenderComponent(
                                                    unref(SidebarMenuItem_default),
                                                    null,
                                                    {
                                                      default: withCtx(
                                                        (_, _push, _parent, _scopeId) => {
                                                          if (_push)
                                                            _push(
                                                              ssrRenderComponent(
                                                                unref(SidebarMenuButton_default),
                                                                {
                                                                  "as-child": "",
                                                                  tooltip: "Margindrop",
                                                                  "is-active":
                                                                    current.value.endsWith(
                                                                      "/feedback",
                                                                    ),
                                                                },
                                                                {
                                                                  default: withCtx(
                                                                    (
                                                                      _,
                                                                      _push,
                                                                      _parent,
                                                                      _scopeId,
                                                                    ) => {
                                                                      if (_push)
                                                                        _push(
                                                                          ssrRenderComponent(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/w/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id +
                                                                                "/feedback",
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                (
                                                                                  _,
                                                                                  _push,
                                                                                  _parent,
                                                                                  _scopeId,
                                                                                ) => {
                                                                                  if (_push) {
                                                                                    _push(
                                                                                      ssrRenderComponent(
                                                                                        unref(
                                                                                          MessageCircle,
                                                                                        ),
                                                                                        null,
                                                                                        null,
                                                                                        _parent,
                                                                                        _scopeId,
                                                                                      ),
                                                                                    );
                                                                                    _push(
                                                                                      `<span${_scopeId}>Margindrop</span>`,
                                                                                    );
                                                                                  } else
                                                                                    return [
                                                                                      createVNode(
                                                                                        unref(
                                                                                          MessageCircle,
                                                                                        ),
                                                                                      ),
                                                                                      createVNode(
                                                                                        "span",
                                                                                        null,
                                                                                        "Margindrop",
                                                                                      ),
                                                                                    ];
                                                                                },
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            _parent,
                                                                            _scopeId,
                                                                          ),
                                                                        );
                                                                      else
                                                                        return [
                                                                          createVNode(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/w/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id +
                                                                                "/feedback",
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                () => [
                                                                                  createVNode(
                                                                                    unref(
                                                                                      MessageCircle,
                                                                                    ),
                                                                                  ),
                                                                                  createVNode(
                                                                                    "span",
                                                                                    null,
                                                                                    "Margindrop",
                                                                                  ),
                                                                                ],
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            8,
                                                                            ["href", "on-success"],
                                                                          ),
                                                                        ];
                                                                    },
                                                                  ),
                                                                  _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                              ),
                                                            );
                                                          else
                                                            return [
                                                              createVNode(
                                                                unref(SidebarMenuButton_default),
                                                                {
                                                                  "as-child": "",
                                                                  tooltip: "Margindrop",
                                                                  "is-active":
                                                                    current.value.endsWith(
                                                                      "/feedback",
                                                                    ),
                                                                },
                                                                {
                                                                  default: withCtx(() => [
                                                                    createVNode(
                                                                      unref(Link),
                                                                      {
                                                                        href:
                                                                          "/w/" +
                                                                          unref(page).props
                                                                            .activeWorkspace.id +
                                                                          "/feedback",
                                                                        "on-success": () =>
                                                                          unref(setOpenMobile)(
                                                                            false,
                                                                          ),
                                                                      },
                                                                      {
                                                                        default: withCtx(() => [
                                                                          createVNode(
                                                                            unref(MessageCircle),
                                                                          ),
                                                                          createVNode(
                                                                            "span",
                                                                            null,
                                                                            "Margindrop",
                                                                          ),
                                                                        ]),
                                                                        _: 1,
                                                                      },
                                                                      8,
                                                                      ["href", "on-success"],
                                                                    ),
                                                                  ]),
                                                                  _: 1,
                                                                },
                                                                8,
                                                                ["is-active"],
                                                              ),
                                                            ];
                                                        },
                                                      ),
                                                      _: 1,
                                                    },
                                                    _parent,
                                                    _scopeId,
                                                  ),
                                                );
                                              else _push(`<!---->`);
                                              if (unref(page).props.activeWorkspace)
                                                _push(
                                                  ssrRenderComponent(
                                                    unref(SidebarMenuItem_default),
                                                    null,
                                                    {
                                                      default: withCtx(
                                                        (_, _push, _parent, _scopeId) => {
                                                          if (_push)
                                                            _push(
                                                              ssrRenderComponent(
                                                                unref(SidebarMenuButton_default),
                                                                {
                                                                  "as-child": "",
                                                                  tooltip: unref(t)(
                                                                    "Links",
                                                                    "Enlaces",
                                                                  ),
                                                                  "is-active":
                                                                    current.value.endsWith(
                                                                      "/links",
                                                                    ),
                                                                },
                                                                {
                                                                  default: withCtx(
                                                                    (
                                                                      _,
                                                                      _push,
                                                                      _parent,
                                                                      _scopeId,
                                                                    ) => {
                                                                      if (_push)
                                                                        _push(
                                                                          ssrRenderComponent(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/w/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id +
                                                                                "/links",
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                (
                                                                                  _,
                                                                                  _push,
                                                                                  _parent,
                                                                                  _scopeId,
                                                                                ) => {
                                                                                  if (_push) {
                                                                                    _push(
                                                                                      ssrRenderComponent(
                                                                                        unref(
                                                                                          Link2,
                                                                                        ),
                                                                                        null,
                                                                                        null,
                                                                                        _parent,
                                                                                        _scopeId,
                                                                                      ),
                                                                                    );
                                                                                    _push(
                                                                                      `<span${_scopeId}>${ssrInterpolate(unref(t)("Links", "Enlaces"))}</span>`,
                                                                                    );
                                                                                  } else
                                                                                    return [
                                                                                      createVNode(
                                                                                        unref(
                                                                                          Link2,
                                                                                        ),
                                                                                      ),
                                                                                      createVNode(
                                                                                        "span",
                                                                                        null,
                                                                                        toDisplayString(
                                                                                          unref(t)(
                                                                                            "Links",
                                                                                            "Enlaces",
                                                                                          ),
                                                                                        ),
                                                                                        1,
                                                                                      ),
                                                                                    ];
                                                                                },
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            _parent,
                                                                            _scopeId,
                                                                          ),
                                                                        );
                                                                      else
                                                                        return [
                                                                          createVNode(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/w/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id +
                                                                                "/links",
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                () => [
                                                                                  createVNode(
                                                                                    unref(Link2),
                                                                                  ),
                                                                                  createVNode(
                                                                                    "span",
                                                                                    null,
                                                                                    toDisplayString(
                                                                                      unref(t)(
                                                                                        "Links",
                                                                                        "Enlaces",
                                                                                      ),
                                                                                    ),
                                                                                    1,
                                                                                  ),
                                                                                ],
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            8,
                                                                            ["href", "on-success"],
                                                                          ),
                                                                        ];
                                                                    },
                                                                  ),
                                                                  _: 1,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                              ),
                                                            );
                                                          else
                                                            return [
                                                              createVNode(
                                                                unref(SidebarMenuButton_default),
                                                                {
                                                                  "as-child": "",
                                                                  tooltip: unref(t)(
                                                                    "Links",
                                                                    "Enlaces",
                                                                  ),
                                                                  "is-active":
                                                                    current.value.endsWith(
                                                                      "/links",
                                                                    ),
                                                                },
                                                                {
                                                                  default: withCtx(() => [
                                                                    createVNode(
                                                                      unref(Link),
                                                                      {
                                                                        href:
                                                                          "/w/" +
                                                                          unref(page).props
                                                                            .activeWorkspace.id +
                                                                          "/links",
                                                                        "on-success": () =>
                                                                          unref(setOpenMobile)(
                                                                            false,
                                                                          ),
                                                                      },
                                                                      {
                                                                        default: withCtx(() => [
                                                                          createVNode(unref(Link2)),
                                                                          createVNode(
                                                                            "span",
                                                                            null,
                                                                            toDisplayString(
                                                                              unref(t)(
                                                                                "Links",
                                                                                "Enlaces",
                                                                              ),
                                                                            ),
                                                                            1,
                                                                          ),
                                                                        ]),
                                                                        _: 1,
                                                                      },
                                                                      8,
                                                                      ["href", "on-success"],
                                                                    ),
                                                                  ]),
                                                                  _: 1,
                                                                },
                                                                8,
                                                                ["tooltip", "is-active"],
                                                              ),
                                                            ];
                                                        },
                                                      ),
                                                      _: 1,
                                                    },
                                                    _parent,
                                                    _scopeId,
                                                  ),
                                                );
                                              else _push(`<!---->`);
                                              _push(
                                                ssrRenderComponent(
                                                  unref(SidebarMenuItem_default),
                                                  null,
                                                  {
                                                    default: withCtx(
                                                      (_, _push, _parent, _scopeId) => {
                                                        if (_push)
                                                          _push(
                                                            ssrRenderComponent(
                                                              unref(SidebarMenuButton_default),
                                                              {
                                                                "as-child": "",
                                                                tooltip: unref(t)(
                                                                  "Workspaces",
                                                                  "Espacios de trabajo",
                                                                ),
                                                                "is-active":
                                                                  current.value.startsWith(
                                                                    "/workspaces",
                                                                  ),
                                                              },
                                                              {
                                                                default: withCtx(
                                                                  (_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                      _push(
                                                                        ssrRenderComponent(
                                                                          unref(Link),
                                                                          {
                                                                            href: "/workspaces",
                                                                            "on-success": () =>
                                                                              unref(setOpenMobile)(
                                                                                false,
                                                                              ),
                                                                          },
                                                                          {
                                                                            default: withCtx(
                                                                              (
                                                                                _,
                                                                                _push,
                                                                                _parent,
                                                                                _scopeId,
                                                                              ) => {
                                                                                if (_push) {
                                                                                  _push(
                                                                                    ssrRenderComponent(
                                                                                      unref(
                                                                                        UsersRound,
                                                                                      ),
                                                                                      null,
                                                                                      null,
                                                                                      _parent,
                                                                                      _scopeId,
                                                                                    ),
                                                                                  );
                                                                                  _push(
                                                                                    `<span${_scopeId}>${ssrInterpolate(unref(t)("Workspaces", "Espacios de trabajo"))}</span>`,
                                                                                  );
                                                                                } else
                                                                                  return [
                                                                                    createVNode(
                                                                                      unref(
                                                                                        UsersRound,
                                                                                      ),
                                                                                    ),
                                                                                    createVNode(
                                                                                      "span",
                                                                                      null,
                                                                                      toDisplayString(
                                                                                        unref(t)(
                                                                                          "Workspaces",
                                                                                          "Espacios de trabajo",
                                                                                        ),
                                                                                      ),
                                                                                      1,
                                                                                    ),
                                                                                  ];
                                                                              },
                                                                            ),
                                                                            _: 1,
                                                                          },
                                                                          _parent,
                                                                          _scopeId,
                                                                        ),
                                                                      );
                                                                    else
                                                                      return [
                                                                        createVNode(
                                                                          unref(Link),
                                                                          {
                                                                            href: "/workspaces",
                                                                            "on-success": () =>
                                                                              unref(setOpenMobile)(
                                                                                false,
                                                                              ),
                                                                          },
                                                                          {
                                                                            default: withCtx(() => [
                                                                              createVNode(
                                                                                unref(UsersRound),
                                                                              ),
                                                                              createVNode(
                                                                                "span",
                                                                                null,
                                                                                toDisplayString(
                                                                                  unref(t)(
                                                                                    "Workspaces",
                                                                                    "Espacios de trabajo",
                                                                                  ),
                                                                                ),
                                                                                1,
                                                                              ),
                                                                            ]),
                                                                            _: 1,
                                                                          },
                                                                          8,
                                                                          ["on-success"],
                                                                        ),
                                                                      ];
                                                                  },
                                                                ),
                                                                _: 1,
                                                              },
                                                              _parent,
                                                              _scopeId,
                                                            ),
                                                          );
                                                        else
                                                          return [
                                                            createVNode(
                                                              unref(SidebarMenuButton_default),
                                                              {
                                                                "as-child": "",
                                                                tooltip: unref(t)(
                                                                  "Workspaces",
                                                                  "Espacios de trabajo",
                                                                ),
                                                                "is-active":
                                                                  current.value.startsWith(
                                                                    "/workspaces",
                                                                  ),
                                                              },
                                                              {
                                                                default: withCtx(() => [
                                                                  createVNode(
                                                                    unref(Link),
                                                                    {
                                                                      href: "/workspaces",
                                                                      "on-success": () =>
                                                                        unref(setOpenMobile)(false),
                                                                    },
                                                                    {
                                                                      default: withCtx(() => [
                                                                        createVNode(
                                                                          unref(UsersRound),
                                                                        ),
                                                                        createVNode(
                                                                          "span",
                                                                          null,
                                                                          toDisplayString(
                                                                            unref(t)(
                                                                              "Workspaces",
                                                                              "Espacios de trabajo",
                                                                            ),
                                                                          ),
                                                                          1,
                                                                        ),
                                                                      ]),
                                                                      _: 1,
                                                                    },
                                                                    8,
                                                                    ["on-success"],
                                                                  ),
                                                                ]),
                                                                _: 1,
                                                              },
                                                              8,
                                                              ["tooltip", "is-active"],
                                                            ),
                                                          ];
                                                      },
                                                    ),
                                                    _: 1,
                                                  },
                                                  _parent,
                                                  _scopeId,
                                                ),
                                              );
                                            } else
                                              return [
                                                createVNode(unref(SidebarMenuItem_default), null, {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(SidebarMenuButton_default),
                                                      {
                                                        "as-child": "",
                                                        tooltip: unref(t)("Overview", "Resumen"),
                                                        "is-active": current.value === "/",
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(Link),
                                                            {
                                                              href: "/",
                                                              "on-success": () =>
                                                                unref(setOpenMobile)(false),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(unref(LayoutDashboard)),
                                                                createVNode(
                                                                  "span",
                                                                  null,
                                                                  toDisplayString(
                                                                    unref(t)("Overview", "Resumen"),
                                                                  ),
                                                                  1,
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["on-success"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["tooltip", "is-active"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                }),
                                                unref(page).props.activeWorkspace
                                                  ? (openBlock(),
                                                    createBlock(
                                                      unref(SidebarMenuItem_default),
                                                      { key: 0 },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(SidebarMenuButton_default),
                                                            {
                                                              "as-child": "",
                                                              tooltip: unref(t)(
                                                                "Publishing",
                                                                "Publicaciones",
                                                              ),
                                                              "is-active": current.value.startsWith(
                                                                "/w/" +
                                                                  unref(page).props.activeWorkspace
                                                                    .id +
                                                                  "/publishing",
                                                              ),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(
                                                                  unref(Link),
                                                                  {
                                                                    href:
                                                                      "/w/" +
                                                                      unref(page).props
                                                                        .activeWorkspace.id +
                                                                      "/publishing",
                                                                    "on-success": () =>
                                                                      unref(setOpenMobile)(false),
                                                                  },
                                                                  {
                                                                    default: withCtx(() => [
                                                                      createVNode(unref(Send)),
                                                                      createVNode(
                                                                        "span",
                                                                        null,
                                                                        toDisplayString(
                                                                          unref(t)(
                                                                            "Publishing",
                                                                            "Publicaciones",
                                                                          ),
                                                                        ),
                                                                        1,
                                                                      ),
                                                                    ]),
                                                                    _: 1,
                                                                  },
                                                                  8,
                                                                  ["href", "on-success"],
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["tooltip", "is-active"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                    ))
                                                  : createCommentVNode("", true),
                                                unref(page).props.activeWorkspace
                                                  ? (openBlock(),
                                                    createBlock(
                                                      unref(SidebarMenuItem_default),
                                                      { key: 1 },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(SidebarMenuButton_default),
                                                            {
                                                              "as-child": "",
                                                              tooltip: unref(t)(
                                                                "Newsletters",
                                                                "Boletines",
                                                              ),
                                                              "is-active":
                                                                current.value.endsWith(
                                                                  "/newsletters",
                                                                ),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(
                                                                  unref(Link),
                                                                  {
                                                                    href:
                                                                      "/w/" +
                                                                      unref(page).props
                                                                        .activeWorkspace.id +
                                                                      "/newsletters",
                                                                    "on-success": () =>
                                                                      unref(setOpenMobile)(false),
                                                                  },
                                                                  {
                                                                    default: withCtx(() => [
                                                                      createVNode(unref(Mail)),
                                                                      createVNode(
                                                                        "span",
                                                                        null,
                                                                        toDisplayString(
                                                                          unref(t)(
                                                                            "Newsletters",
                                                                            "Boletines",
                                                                          ),
                                                                        ),
                                                                        1,
                                                                      ),
                                                                    ]),
                                                                    _: 1,
                                                                  },
                                                                  8,
                                                                  ["href", "on-success"],
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["tooltip", "is-active"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                    ))
                                                  : createCommentVNode("", true),
                                                unref(page).props.activeWorkspace
                                                  ? (openBlock(),
                                                    createBlock(
                                                      unref(SidebarMenuItem_default),
                                                      { key: 2 },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(SidebarMenuButton_default),
                                                            {
                                                              "as-child": "",
                                                              tooltip: "Margindrop",
                                                              "is-active":
                                                                current.value.endsWith("/feedback"),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(
                                                                  unref(Link),
                                                                  {
                                                                    href:
                                                                      "/w/" +
                                                                      unref(page).props
                                                                        .activeWorkspace.id +
                                                                      "/feedback",
                                                                    "on-success": () =>
                                                                      unref(setOpenMobile)(false),
                                                                  },
                                                                  {
                                                                    default: withCtx(() => [
                                                                      createVNode(
                                                                        unref(MessageCircle),
                                                                      ),
                                                                      createVNode(
                                                                        "span",
                                                                        null,
                                                                        "Margindrop",
                                                                      ),
                                                                    ]),
                                                                    _: 1,
                                                                  },
                                                                  8,
                                                                  ["href", "on-success"],
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["is-active"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                    ))
                                                  : createCommentVNode("", true),
                                                unref(page).props.activeWorkspace
                                                  ? (openBlock(),
                                                    createBlock(
                                                      unref(SidebarMenuItem_default),
                                                      { key: 3 },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(SidebarMenuButton_default),
                                                            {
                                                              "as-child": "",
                                                              tooltip: unref(t)("Links", "Enlaces"),
                                                              "is-active":
                                                                current.value.endsWith("/links"),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(
                                                                  unref(Link),
                                                                  {
                                                                    href:
                                                                      "/w/" +
                                                                      unref(page).props
                                                                        .activeWorkspace.id +
                                                                      "/links",
                                                                    "on-success": () =>
                                                                      unref(setOpenMobile)(false),
                                                                  },
                                                                  {
                                                                    default: withCtx(() => [
                                                                      createVNode(unref(Link2)),
                                                                      createVNode(
                                                                        "span",
                                                                        null,
                                                                        toDisplayString(
                                                                          unref(t)(
                                                                            "Links",
                                                                            "Enlaces",
                                                                          ),
                                                                        ),
                                                                        1,
                                                                      ),
                                                                    ]),
                                                                    _: 1,
                                                                  },
                                                                  8,
                                                                  ["href", "on-success"],
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["tooltip", "is-active"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                    ))
                                                  : createCommentVNode("", true),
                                                createVNode(unref(SidebarMenuItem_default), null, {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(SidebarMenuButton_default),
                                                      {
                                                        "as-child": "",
                                                        tooltip: unref(t)(
                                                          "Workspaces",
                                                          "Espacios de trabajo",
                                                        ),
                                                        "is-active":
                                                          current.value.startsWith("/workspaces"),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(Link),
                                                            {
                                                              href: "/workspaces",
                                                              "on-success": () =>
                                                                unref(setOpenMobile)(false),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(unref(UsersRound)),
                                                                createVNode(
                                                                  "span",
                                                                  null,
                                                                  toDisplayString(
                                                                    unref(t)(
                                                                      "Workspaces",
                                                                      "Espacios de trabajo",
                                                                    ),
                                                                  ),
                                                                  1,
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["on-success"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["tooltip", "is-active"],
                                                    ),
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
                                  } else
                                    return [
                                      createVNode(unref(SidebarGroupLabel_default), null, {
                                        default: withCtx(() => [
                                          createTextVNode(
                                            toDisplayString(unref(t)("Platform", "Plataforma")),
                                            1,
                                          ),
                                        ]),
                                        _: 1,
                                      }),
                                      createVNode(unref(SidebarMenu_default), null, {
                                        default: withCtx(() => [
                                          createVNode(unref(SidebarMenuItem_default), null, {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(SidebarMenuButton_default),
                                                {
                                                  "as-child": "",
                                                  tooltip: unref(t)("Overview", "Resumen"),
                                                  "is-active": current.value === "/",
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(Link),
                                                      {
                                                        href: "/",
                                                        "on-success": () =>
                                                          unref(setOpenMobile)(false),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(unref(LayoutDashboard)),
                                                          createVNode(
                                                            "span",
                                                            null,
                                                            toDisplayString(
                                                              unref(t)("Overview", "Resumen"),
                                                            ),
                                                            1,
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["on-success"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["tooltip", "is-active"],
                                              ),
                                            ]),
                                            _: 1,
                                          }),
                                          unref(page).props.activeWorkspace
                                            ? (openBlock(),
                                              createBlock(
                                                unref(SidebarMenuItem_default),
                                                { key: 0 },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(SidebarMenuButton_default),
                                                      {
                                                        "as-child": "",
                                                        tooltip: unref(t)(
                                                          "Publishing",
                                                          "Publicaciones",
                                                        ),
                                                        "is-active": current.value.startsWith(
                                                          "/w/" +
                                                            unref(page).props.activeWorkspace.id +
                                                            "/publishing",
                                                        ),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(Link),
                                                            {
                                                              href:
                                                                "/w/" +
                                                                unref(page).props.activeWorkspace
                                                                  .id +
                                                                "/publishing",
                                                              "on-success": () =>
                                                                unref(setOpenMobile)(false),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(unref(Send)),
                                                                createVNode(
                                                                  "span",
                                                                  null,
                                                                  toDisplayString(
                                                                    unref(t)(
                                                                      "Publishing",
                                                                      "Publicaciones",
                                                                    ),
                                                                  ),
                                                                  1,
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["href", "on-success"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["tooltip", "is-active"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                              ))
                                            : createCommentVNode("", true),
                                          unref(page).props.activeWorkspace
                                            ? (openBlock(),
                                              createBlock(
                                                unref(SidebarMenuItem_default),
                                                { key: 1 },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(SidebarMenuButton_default),
                                                      {
                                                        "as-child": "",
                                                        tooltip: unref(t)(
                                                          "Newsletters",
                                                          "Boletines",
                                                        ),
                                                        "is-active":
                                                          current.value.endsWith("/newsletters"),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(Link),
                                                            {
                                                              href:
                                                                "/w/" +
                                                                unref(page).props.activeWorkspace
                                                                  .id +
                                                                "/newsletters",
                                                              "on-success": () =>
                                                                unref(setOpenMobile)(false),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(unref(Mail)),
                                                                createVNode(
                                                                  "span",
                                                                  null,
                                                                  toDisplayString(
                                                                    unref(t)(
                                                                      "Newsletters",
                                                                      "Boletines",
                                                                    ),
                                                                  ),
                                                                  1,
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["href", "on-success"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["tooltip", "is-active"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                              ))
                                            : createCommentVNode("", true),
                                          unref(page).props.activeWorkspace
                                            ? (openBlock(),
                                              createBlock(
                                                unref(SidebarMenuItem_default),
                                                { key: 2 },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(SidebarMenuButton_default),
                                                      {
                                                        "as-child": "",
                                                        tooltip: "Margindrop",
                                                        "is-active":
                                                          current.value.endsWith("/feedback"),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(Link),
                                                            {
                                                              href:
                                                                "/w/" +
                                                                unref(page).props.activeWorkspace
                                                                  .id +
                                                                "/feedback",
                                                              "on-success": () =>
                                                                unref(setOpenMobile)(false),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(unref(MessageCircle)),
                                                                createVNode(
                                                                  "span",
                                                                  null,
                                                                  "Margindrop",
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["href", "on-success"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["is-active"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                              ))
                                            : createCommentVNode("", true),
                                          unref(page).props.activeWorkspace
                                            ? (openBlock(),
                                              createBlock(
                                                unref(SidebarMenuItem_default),
                                                { key: 3 },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(SidebarMenuButton_default),
                                                      {
                                                        "as-child": "",
                                                        tooltip: unref(t)("Links", "Enlaces"),
                                                        "is-active":
                                                          current.value.endsWith("/links"),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(Link),
                                                            {
                                                              href:
                                                                "/w/" +
                                                                unref(page).props.activeWorkspace
                                                                  .id +
                                                                "/links",
                                                              "on-success": () =>
                                                                unref(setOpenMobile)(false),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(unref(Link2)),
                                                                createVNode(
                                                                  "span",
                                                                  null,
                                                                  toDisplayString(
                                                                    unref(t)("Links", "Enlaces"),
                                                                  ),
                                                                  1,
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["href", "on-success"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["tooltip", "is-active"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                              ))
                                            : createCommentVNode("", true),
                                          createVNode(unref(SidebarMenuItem_default), null, {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(SidebarMenuButton_default),
                                                {
                                                  "as-child": "",
                                                  tooltip: unref(t)(
                                                    "Workspaces",
                                                    "Espacios de trabajo",
                                                  ),
                                                  "is-active":
                                                    current.value.startsWith("/workspaces"),
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(Link),
                                                      {
                                                        href: "/workspaces",
                                                        "on-success": () =>
                                                          unref(setOpenMobile)(false),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(unref(UsersRound)),
                                                          createVNode(
                                                            "span",
                                                            null,
                                                            toDisplayString(
                                                              unref(t)(
                                                                "Workspaces",
                                                                "Espacios de trabajo",
                                                              ),
                                                            ),
                                                            1,
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["on-success"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["tooltip", "is-active"],
                                              ),
                                            ]),
                                            _: 1,
                                          }),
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
                        else
                          return [
                            createVNode(unref(SidebarGroup_default), null, {
                              default: withCtx(() => [
                                createVNode(unref(SidebarGroupLabel_default), null, {
                                  default: withCtx(() => [
                                    createTextVNode(
                                      toDisplayString(unref(t)("Platform", "Plataforma")),
                                      1,
                                    ),
                                  ]),
                                  _: 1,
                                }),
                                createVNode(unref(SidebarMenu_default), null, {
                                  default: withCtx(() => [
                                    createVNode(unref(SidebarMenuItem_default), null, {
                                      default: withCtx(() => [
                                        createVNode(
                                          unref(SidebarMenuButton_default),
                                          {
                                            "as-child": "",
                                            tooltip: unref(t)("Overview", "Resumen"),
                                            "is-active": current.value === "/",
                                          },
                                          {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(Link),
                                                {
                                                  href: "/",
                                                  "on-success": () => unref(setOpenMobile)(false),
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(unref(LayoutDashboard)),
                                                    createVNode(
                                                      "span",
                                                      null,
                                                      toDisplayString(
                                                        unref(t)("Overview", "Resumen"),
                                                      ),
                                                      1,
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["on-success"],
                                              ),
                                            ]),
                                            _: 1,
                                          },
                                          8,
                                          ["tooltip", "is-active"],
                                        ),
                                      ]),
                                      _: 1,
                                    }),
                                    unref(page).props.activeWorkspace
                                      ? (openBlock(),
                                        createBlock(
                                          unref(SidebarMenuItem_default),
                                          { key: 0 },
                                          {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(SidebarMenuButton_default),
                                                {
                                                  "as-child": "",
                                                  tooltip: unref(t)("Publishing", "Publicaciones"),
                                                  "is-active": current.value.startsWith(
                                                    "/w/" +
                                                      unref(page).props.activeWorkspace.id +
                                                      "/publishing",
                                                  ),
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(Link),
                                                      {
                                                        href:
                                                          "/w/" +
                                                          unref(page).props.activeWorkspace.id +
                                                          "/publishing",
                                                        "on-success": () =>
                                                          unref(setOpenMobile)(false),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(unref(Send)),
                                                          createVNode(
                                                            "span",
                                                            null,
                                                            toDisplayString(
                                                              unref(t)(
                                                                "Publishing",
                                                                "Publicaciones",
                                                              ),
                                                            ),
                                                            1,
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["href", "on-success"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["tooltip", "is-active"],
                                              ),
                                            ]),
                                            _: 1,
                                          },
                                        ))
                                      : createCommentVNode("", true),
                                    unref(page).props.activeWorkspace
                                      ? (openBlock(),
                                        createBlock(
                                          unref(SidebarMenuItem_default),
                                          { key: 1 },
                                          {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(SidebarMenuButton_default),
                                                {
                                                  "as-child": "",
                                                  tooltip: unref(t)("Newsletters", "Boletines"),
                                                  "is-active":
                                                    current.value.endsWith("/newsletters"),
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(Link),
                                                      {
                                                        href:
                                                          "/w/" +
                                                          unref(page).props.activeWorkspace.id +
                                                          "/newsletters",
                                                        "on-success": () =>
                                                          unref(setOpenMobile)(false),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(unref(Mail)),
                                                          createVNode(
                                                            "span",
                                                            null,
                                                            toDisplayString(
                                                              unref(t)("Newsletters", "Boletines"),
                                                            ),
                                                            1,
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["href", "on-success"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["tooltip", "is-active"],
                                              ),
                                            ]),
                                            _: 1,
                                          },
                                        ))
                                      : createCommentVNode("", true),
                                    unref(page).props.activeWorkspace
                                      ? (openBlock(),
                                        createBlock(
                                          unref(SidebarMenuItem_default),
                                          { key: 2 },
                                          {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(SidebarMenuButton_default),
                                                {
                                                  "as-child": "",
                                                  tooltip: "Margindrop",
                                                  "is-active": current.value.endsWith("/feedback"),
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(Link),
                                                      {
                                                        href:
                                                          "/w/" +
                                                          unref(page).props.activeWorkspace.id +
                                                          "/feedback",
                                                        "on-success": () =>
                                                          unref(setOpenMobile)(false),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(unref(MessageCircle)),
                                                          createVNode("span", null, "Margindrop"),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["href", "on-success"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["is-active"],
                                              ),
                                            ]),
                                            _: 1,
                                          },
                                        ))
                                      : createCommentVNode("", true),
                                    unref(page).props.activeWorkspace
                                      ? (openBlock(),
                                        createBlock(
                                          unref(SidebarMenuItem_default),
                                          { key: 3 },
                                          {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(SidebarMenuButton_default),
                                                {
                                                  "as-child": "",
                                                  tooltip: unref(t)("Links", "Enlaces"),
                                                  "is-active": current.value.endsWith("/links"),
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(Link),
                                                      {
                                                        href:
                                                          "/w/" +
                                                          unref(page).props.activeWorkspace.id +
                                                          "/links",
                                                        "on-success": () =>
                                                          unref(setOpenMobile)(false),
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(unref(Link2)),
                                                          createVNode(
                                                            "span",
                                                            null,
                                                            toDisplayString(
                                                              unref(t)("Links", "Enlaces"),
                                                            ),
                                                            1,
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["href", "on-success"],
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["tooltip", "is-active"],
                                              ),
                                            ]),
                                            _: 1,
                                          },
                                        ))
                                      : createCommentVNode("", true),
                                    createVNode(unref(SidebarMenuItem_default), null, {
                                      default: withCtx(() => [
                                        createVNode(
                                          unref(SidebarMenuButton_default),
                                          {
                                            "as-child": "",
                                            tooltip: unref(t)("Workspaces", "Espacios de trabajo"),
                                            "is-active": current.value.startsWith("/workspaces"),
                                          },
                                          {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(Link),
                                                {
                                                  href: "/workspaces",
                                                  "on-success": () => unref(setOpenMobile)(false),
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(unref(UsersRound)),
                                                    createVNode(
                                                      "span",
                                                      null,
                                                      toDisplayString(
                                                        unref(t)(
                                                          "Workspaces",
                                                          "Espacios de trabajo",
                                                        ),
                                                      ),
                                                      1,
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["on-success"],
                                              ),
                                            ]),
                                            _: 1,
                                          },
                                          8,
                                          ["tooltip", "is-active"],
                                        ),
                                      ]),
                                      _: 1,
                                    }),
                                  ]),
                                  _: 1,
                                }),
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
                    unref(SidebarFooter_default),
                    null,
                    {
                      default: withCtx((_, _push, _parent, _scopeId) => {
                        if (_push)
                          _push(
                            ssrRenderComponent(
                              unref(SidebarMenu_default),
                              null,
                              {
                                default: withCtx((_, _push, _parent, _scopeId) => {
                                  if (_push)
                                    _push(
                                      ssrRenderComponent(
                                        unref(SidebarMenuItem_default),
                                        null,
                                        {
                                          default: withCtx((_, _push, _parent, _scopeId) => {
                                            if (_push)
                                              _push(
                                                ssrRenderComponent(
                                                  unref(DropdownMenu_default),
                                                  null,
                                                  {
                                                    default: withCtx(
                                                      (_, _push, _parent, _scopeId) => {
                                                        if (_push) {
                                                          _push(
                                                            ssrRenderComponent(
                                                              unref(DropdownMenuTrigger_default),
                                                              { "as-child": "" },
                                                              {
                                                                default: withCtx(
                                                                  (_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                      _push(
                                                                        ssrRenderComponent(
                                                                          unref(
                                                                            SidebarMenuButton_default,
                                                                          ),
                                                                          {
                                                                            size: "lg",
                                                                            class:
                                                                              "data-[state=open]:bg-sidebar-accent",
                                                                          },
                                                                          {
                                                                            default: withCtx(
                                                                              (
                                                                                _,
                                                                                _push,
                                                                                _parent,
                                                                                _scopeId,
                                                                              ) => {
                                                                                if (_push) {
                                                                                  _push(
                                                                                    `<span class="sr-only"${_scopeId}>${ssrInterpolate(unref(t)("Open account menu", "Abrir menú de cuenta"))}</span>`,
                                                                                  );
                                                                                  _push(
                                                                                    ssrRenderComponent(
                                                                                      unref(
                                                                                        Avatar_default,
                                                                                      ),
                                                                                      {
                                                                                        class:
                                                                                          "size-8 rounded-lg",
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            (
                                                                                              _,
                                                                                              _push,
                                                                                              _parent,
                                                                                              _scopeId,
                                                                                            ) => {
                                                                                              if (
                                                                                                _push
                                                                                              )
                                                                                                _push(
                                                                                                  ssrRenderComponent(
                                                                                                    unref(
                                                                                                      AvatarFallback_default,
                                                                                                    ),
                                                                                                    null,
                                                                                                    {
                                                                                                      default:
                                                                                                        withCtx(
                                                                                                          (
                                                                                                            _,
                                                                                                            _push,
                                                                                                            _parent,
                                                                                                            _scopeId,
                                                                                                          ) => {
                                                                                                            if (
                                                                                                              _push
                                                                                                            )
                                                                                                              _push(
                                                                                                                `${ssrInterpolate(initials.value)}`,
                                                                                                              );
                                                                                                            else
                                                                                                              return [
                                                                                                                createTextVNode(
                                                                                                                  toDisplayString(
                                                                                                                    initials.value,
                                                                                                                  ),
                                                                                                                  1,
                                                                                                                ),
                                                                                                              ];
                                                                                                          },
                                                                                                        ),
                                                                                                      _: 1,
                                                                                                    },
                                                                                                    _parent,
                                                                                                    _scopeId,
                                                                                                  ),
                                                                                                );
                                                                                              else
                                                                                                return [
                                                                                                  createVNode(
                                                                                                    unref(
                                                                                                      AvatarFallback_default,
                                                                                                    ),
                                                                                                    null,
                                                                                                    {
                                                                                                      default:
                                                                                                        withCtx(
                                                                                                          () => [
                                                                                                            createTextVNode(
                                                                                                              toDisplayString(
                                                                                                                initials.value,
                                                                                                              ),
                                                                                                              1,
                                                                                                            ),
                                                                                                          ],
                                                                                                        ),
                                                                                                      _: 1,
                                                                                                    },
                                                                                                  ),
                                                                                                ];
                                                                                            },
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                      _parent,
                                                                                      _scopeId,
                                                                                    ),
                                                                                  );
                                                                                  _push(
                                                                                    `<span class="min-w-0 flex-1 truncate text-sm font-medium"${_scopeId}>${ssrInterpolate(unref(page).props.accountName)}</span>`,
                                                                                  );
                                                                                  _push(
                                                                                    ssrRenderComponent(
                                                                                      unref(
                                                                                        ChevronsUpDown,
                                                                                      ),
                                                                                      {
                                                                                        class:
                                                                                          "ml-auto",
                                                                                        "aria-hidden":
                                                                                          "true",
                                                                                      },
                                                                                      null,
                                                                                      _parent,
                                                                                      _scopeId,
                                                                                    ),
                                                                                  );
                                                                                } else
                                                                                  return [
                                                                                    createVNode(
                                                                                      "span",
                                                                                      {
                                                                                        class:
                                                                                          "sr-only",
                                                                                      },
                                                                                      toDisplayString(
                                                                                        unref(t)(
                                                                                          "Open account menu",
                                                                                          "Abrir menú de cuenta",
                                                                                        ),
                                                                                      ),
                                                                                      1,
                                                                                    ),
                                                                                    createVNode(
                                                                                      unref(
                                                                                        Avatar_default,
                                                                                      ),
                                                                                      {
                                                                                        class:
                                                                                          "size-8 rounded-lg",
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            () => [
                                                                                              createVNode(
                                                                                                unref(
                                                                                                  AvatarFallback_default,
                                                                                                ),
                                                                                                null,
                                                                                                {
                                                                                                  default:
                                                                                                    withCtx(
                                                                                                      () => [
                                                                                                        createTextVNode(
                                                                                                          toDisplayString(
                                                                                                            initials.value,
                                                                                                          ),
                                                                                                          1,
                                                                                                        ),
                                                                                                      ],
                                                                                                    ),
                                                                                                  _: 1,
                                                                                                },
                                                                                              ),
                                                                                            ],
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                    ),
                                                                                    createVNode(
                                                                                      "span",
                                                                                      {
                                                                                        class:
                                                                                          "min-w-0 flex-1 truncate text-sm font-medium",
                                                                                      },
                                                                                      toDisplayString(
                                                                                        unref(page)
                                                                                          .props
                                                                                          .accountName,
                                                                                      ),
                                                                                      1,
                                                                                    ),
                                                                                    createVNode(
                                                                                      unref(
                                                                                        ChevronsUpDown,
                                                                                      ),
                                                                                      {
                                                                                        class:
                                                                                          "ml-auto",
                                                                                        "aria-hidden":
                                                                                          "true",
                                                                                      },
                                                                                    ),
                                                                                  ];
                                                                              },
                                                                            ),
                                                                            _: 1,
                                                                          },
                                                                          _parent,
                                                                          _scopeId,
                                                                        ),
                                                                      );
                                                                    else
                                                                      return [
                                                                        createVNode(
                                                                          unref(
                                                                            SidebarMenuButton_default,
                                                                          ),
                                                                          {
                                                                            size: "lg",
                                                                            class:
                                                                              "data-[state=open]:bg-sidebar-accent",
                                                                          },
                                                                          {
                                                                            default: withCtx(() => [
                                                                              createVNode(
                                                                                "span",
                                                                                {
                                                                                  class: "sr-only",
                                                                                },
                                                                                toDisplayString(
                                                                                  unref(t)(
                                                                                    "Open account menu",
                                                                                    "Abrir menú de cuenta",
                                                                                  ),
                                                                                ),
                                                                                1,
                                                                              ),
                                                                              createVNode(
                                                                                unref(
                                                                                  Avatar_default,
                                                                                ),
                                                                                {
                                                                                  class:
                                                                                    "size-8 rounded-lg",
                                                                                },
                                                                                {
                                                                                  default: withCtx(
                                                                                    () => [
                                                                                      createVNode(
                                                                                        unref(
                                                                                          AvatarFallback_default,
                                                                                        ),
                                                                                        null,
                                                                                        {
                                                                                          default:
                                                                                            withCtx(
                                                                                              () => [
                                                                                                createTextVNode(
                                                                                                  toDisplayString(
                                                                                                    initials.value,
                                                                                                  ),
                                                                                                  1,
                                                                                                ),
                                                                                              ],
                                                                                            ),
                                                                                          _: 1,
                                                                                        },
                                                                                      ),
                                                                                    ],
                                                                                  ),
                                                                                  _: 1,
                                                                                },
                                                                              ),
                                                                              createVNode(
                                                                                "span",
                                                                                {
                                                                                  class:
                                                                                    "min-w-0 flex-1 truncate text-sm font-medium",
                                                                                },
                                                                                toDisplayString(
                                                                                  unref(page).props
                                                                                    .accountName,
                                                                                ),
                                                                                1,
                                                                              ),
                                                                              createVNode(
                                                                                unref(
                                                                                  ChevronsUpDown,
                                                                                ),
                                                                                {
                                                                                  class: "ml-auto",
                                                                                  "aria-hidden":
                                                                                    "true",
                                                                                },
                                                                              ),
                                                                            ]),
                                                                            _: 1,
                                                                          },
                                                                        ),
                                                                      ];
                                                                  },
                                                                ),
                                                                _: 1,
                                                              },
                                                              _parent,
                                                              _scopeId,
                                                            ),
                                                          );
                                                          _push(
                                                            ssrRenderComponent(
                                                              unref(DropdownMenuContent_default),
                                                              {
                                                                align: "end",
                                                                side: unref(isMobile)
                                                                  ? "bottom"
                                                                  : "right",
                                                                class: "min-w-48",
                                                              },
                                                              {
                                                                default: withCtx(
                                                                  (_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                      _push(
                                                                        ssrRenderComponent(
                                                                          unref(
                                                                            DropdownMenuGroup_default,
                                                                          ),
                                                                          null,
                                                                          {
                                                                            default: withCtx(
                                                                              (
                                                                                _,
                                                                                _push,
                                                                                _parent,
                                                                                _scopeId,
                                                                              ) => {
                                                                                if (_push) {
                                                                                  if (
                                                                                    unref(page)
                                                                                      .props
                                                                                      .activeWorkspace
                                                                                  )
                                                                                    _push(
                                                                                      ssrRenderComponent(
                                                                                        unref(
                                                                                          DropdownMenuItem_default,
                                                                                        ),
                                                                                        {
                                                                                          "as-child":
                                                                                            "",
                                                                                        },
                                                                                        {
                                                                                          default:
                                                                                            withCtx(
                                                                                              (
                                                                                                _,
                                                                                                _push,
                                                                                                _parent,
                                                                                                _scopeId,
                                                                                              ) => {
                                                                                                if (
                                                                                                  _push
                                                                                                )
                                                                                                  _push(
                                                                                                    ssrRenderComponent(
                                                                                                      unref(
                                                                                                        Link,
                                                                                                      ),
                                                                                                      {
                                                                                                        href:
                                                                                                          "/workspaces/" +
                                                                                                          unref(
                                                                                                            page,
                                                                                                          )
                                                                                                            .props
                                                                                                            .activeWorkspace
                                                                                                            .id,
                                                                                                        "on-success":
                                                                                                          () =>
                                                                                                            unref(
                                                                                                              setOpenMobile,
                                                                                                            )(
                                                                                                              false,
                                                                                                            ),
                                                                                                      },
                                                                                                      {
                                                                                                        default:
                                                                                                          withCtx(
                                                                                                            (
                                                                                                              _,
                                                                                                              _push,
                                                                                                              _parent,
                                                                                                              _scopeId,
                                                                                                            ) => {
                                                                                                              if (
                                                                                                                _push
                                                                                                              ) {
                                                                                                                _push(
                                                                                                                  ssrRenderComponent(
                                                                                                                    unref(
                                                                                                                      Settings2,
                                                                                                                    ),
                                                                                                                    null,
                                                                                                                    null,
                                                                                                                    _parent,
                                                                                                                    _scopeId,
                                                                                                                  ),
                                                                                                                );
                                                                                                                _push(
                                                                                                                  `${ssrInterpolate(unref(t)("Workspace settings", "Configuración del espacio"))}`,
                                                                                                                );
                                                                                                              } else
                                                                                                                return [
                                                                                                                  createVNode(
                                                                                                                    unref(
                                                                                                                      Settings2,
                                                                                                                    ),
                                                                                                                  ),
                                                                                                                  createTextVNode(
                                                                                                                    toDisplayString(
                                                                                                                      unref(
                                                                                                                        t,
                                                                                                                      )(
                                                                                                                        "Workspace settings",
                                                                                                                        "Configuración del espacio",
                                                                                                                      ),
                                                                                                                    ),
                                                                                                                    1,
                                                                                                                  ),
                                                                                                                ];
                                                                                                            },
                                                                                                          ),
                                                                                                        _: 1,
                                                                                                      },
                                                                                                      _parent,
                                                                                                      _scopeId,
                                                                                                    ),
                                                                                                  );
                                                                                                else
                                                                                                  return [
                                                                                                    createVNode(
                                                                                                      unref(
                                                                                                        Link,
                                                                                                      ),
                                                                                                      {
                                                                                                        href:
                                                                                                          "/workspaces/" +
                                                                                                          unref(
                                                                                                            page,
                                                                                                          )
                                                                                                            .props
                                                                                                            .activeWorkspace
                                                                                                            .id,
                                                                                                        "on-success":
                                                                                                          () =>
                                                                                                            unref(
                                                                                                              setOpenMobile,
                                                                                                            )(
                                                                                                              false,
                                                                                                            ),
                                                                                                      },
                                                                                                      {
                                                                                                        default:
                                                                                                          withCtx(
                                                                                                            () => [
                                                                                                              createVNode(
                                                                                                                unref(
                                                                                                                  Settings2,
                                                                                                                ),
                                                                                                              ),
                                                                                                              createTextVNode(
                                                                                                                toDisplayString(
                                                                                                                  unref(
                                                                                                                    t,
                                                                                                                  )(
                                                                                                                    "Workspace settings",
                                                                                                                    "Configuración del espacio",
                                                                                                                  ),
                                                                                                                ),
                                                                                                                1,
                                                                                                              ),
                                                                                                            ],
                                                                                                          ),
                                                                                                        _: 1,
                                                                                                      },
                                                                                                      8,
                                                                                                      [
                                                                                                        "href",
                                                                                                        "on-success",
                                                                                                      ],
                                                                                                    ),
                                                                                                  ];
                                                                                              },
                                                                                            ),
                                                                                          _: 1,
                                                                                        },
                                                                                        _parent,
                                                                                        _scopeId,
                                                                                      ),
                                                                                    );
                                                                                  else
                                                                                    _push(
                                                                                      `<!---->`,
                                                                                    );
                                                                                  _push(
                                                                                    ssrRenderComponent(
                                                                                      unref(
                                                                                        DropdownMenuItem_default,
                                                                                      ),
                                                                                      {
                                                                                        "aria-label":
                                                                                          unref(t)(
                                                                                            "Español. Switch language to Spanish",
                                                                                            "English. Cambiar idioma a inglés",
                                                                                          ),
                                                                                        onSelect:
                                                                                          unref(
                                                                                            changeLanguage,
                                                                                          ),
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            (
                                                                                              _,
                                                                                              _push,
                                                                                              _parent,
                                                                                              _scopeId,
                                                                                            ) => {
                                                                                              if (
                                                                                                _push
                                                                                              ) {
                                                                                                _push(
                                                                                                  ssrRenderComponent(
                                                                                                    unref(
                                                                                                      Languages,
                                                                                                    ),
                                                                                                    {
                                                                                                      "aria-hidden":
                                                                                                        "true",
                                                                                                    },
                                                                                                    null,
                                                                                                    _parent,
                                                                                                    _scopeId,
                                                                                                  ),
                                                                                                );
                                                                                                _push(
                                                                                                  `${ssrInterpolate(unref(t)("Español", "English"))}`,
                                                                                                );
                                                                                              } else
                                                                                                return [
                                                                                                  createVNode(
                                                                                                    unref(
                                                                                                      Languages,
                                                                                                    ),
                                                                                                    {
                                                                                                      "aria-hidden":
                                                                                                        "true",
                                                                                                    },
                                                                                                  ),
                                                                                                  createTextVNode(
                                                                                                    toDisplayString(
                                                                                                      unref(
                                                                                                        t,
                                                                                                      )(
                                                                                                        "Español",
                                                                                                        "English",
                                                                                                      ),
                                                                                                    ),
                                                                                                    1,
                                                                                                  ),
                                                                                                ];
                                                                                            },
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                      _parent,
                                                                                      _scopeId,
                                                                                    ),
                                                                                  );
                                                                                  _push(
                                                                                    ssrRenderComponent(
                                                                                      unref(
                                                                                        DropdownMenuItem_default,
                                                                                      ),
                                                                                      {
                                                                                        "aria-label":
                                                                                          unref(
                                                                                            dark,
                                                                                          )
                                                                                            ? unref(
                                                                                                t,
                                                                                              )(
                                                                                                "Light theme. Switch to light theme",
                                                                                                "Tema claro. Cambiar al tema claro",
                                                                                              )
                                                                                            : unref(
                                                                                                t,
                                                                                              )(
                                                                                                "Dark theme. Switch to dark theme",
                                                                                                "Tema oscuro. Cambiar al tema oscuro",
                                                                                              ),
                                                                                        onSelect:
                                                                                          unref(
                                                                                            toggleTheme,
                                                                                          ),
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            (
                                                                                              _,
                                                                                              _push,
                                                                                              _parent,
                                                                                              _scopeId,
                                                                                            ) => {
                                                                                              if (
                                                                                                _push
                                                                                              ) {
                                                                                                if (
                                                                                                  unref(
                                                                                                    dark,
                                                                                                  )
                                                                                                )
                                                                                                  _push(
                                                                                                    ssrRenderComponent(
                                                                                                      unref(
                                                                                                        Sun,
                                                                                                      ),
                                                                                                      {
                                                                                                        "aria-hidden":
                                                                                                          "true",
                                                                                                      },
                                                                                                      null,
                                                                                                      _parent,
                                                                                                      _scopeId,
                                                                                                    ),
                                                                                                  );
                                                                                                else
                                                                                                  _push(
                                                                                                    ssrRenderComponent(
                                                                                                      unref(
                                                                                                        Moon,
                                                                                                      ),
                                                                                                      {
                                                                                                        "aria-hidden":
                                                                                                          "true",
                                                                                                      },
                                                                                                      null,
                                                                                                      _parent,
                                                                                                      _scopeId,
                                                                                                    ),
                                                                                                  );
                                                                                                _push(
                                                                                                  ` ${ssrInterpolate(unref(dark) ? unref(t)("Light theme", "Tema claro") : unref(t)("Dark theme", "Tema oscuro"))}`,
                                                                                                );
                                                                                              } else
                                                                                                return [
                                                                                                  unref(
                                                                                                    dark,
                                                                                                  )
                                                                                                    ? (openBlock(),
                                                                                                      createBlock(
                                                                                                        unref(
                                                                                                          Sun,
                                                                                                        ),
                                                                                                        {
                                                                                                          key: 0,
                                                                                                          "aria-hidden":
                                                                                                            "true",
                                                                                                        },
                                                                                                      ))
                                                                                                    : (openBlock(),
                                                                                                      createBlock(
                                                                                                        unref(
                                                                                                          Moon,
                                                                                                        ),
                                                                                                        {
                                                                                                          key: 1,
                                                                                                          "aria-hidden":
                                                                                                            "true",
                                                                                                        },
                                                                                                      )),
                                                                                                  createTextVNode(
                                                                                                    " " +
                                                                                                      toDisplayString(
                                                                                                        unref(
                                                                                                          dark,
                                                                                                        )
                                                                                                          ? unref(
                                                                                                              t,
                                                                                                            )(
                                                                                                              "Light theme",
                                                                                                              "Tema claro",
                                                                                                            )
                                                                                                          : unref(
                                                                                                              t,
                                                                                                            )(
                                                                                                              "Dark theme",
                                                                                                              "Tema oscuro",
                                                                                                            ),
                                                                                                      ),
                                                                                                    1,
                                                                                                  ),
                                                                                                ];
                                                                                            },
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                      _parent,
                                                                                      _scopeId,
                                                                                    ),
                                                                                  );
                                                                                  _push(
                                                                                    ssrRenderComponent(
                                                                                      unref(
                                                                                        DropdownMenuItem_default,
                                                                                      ),
                                                                                      {
                                                                                        onSelect: (
                                                                                          $event,
                                                                                        ) =>
                                                                                          unref(
                                                                                            router,
                                                                                          ).post(
                                                                                            "/logout",
                                                                                          ),
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            (
                                                                                              _,
                                                                                              _push,
                                                                                              _parent,
                                                                                              _scopeId,
                                                                                            ) => {
                                                                                              if (
                                                                                                _push
                                                                                              ) {
                                                                                                _push(
                                                                                                  ssrRenderComponent(
                                                                                                    unref(
                                                                                                      LogOut,
                                                                                                    ),
                                                                                                    null,
                                                                                                    null,
                                                                                                    _parent,
                                                                                                    _scopeId,
                                                                                                  ),
                                                                                                );
                                                                                                _push(
                                                                                                  `${ssrInterpolate(unref(t)("Sign out", "Cerrar sesión"))}`,
                                                                                                );
                                                                                              } else
                                                                                                return [
                                                                                                  createVNode(
                                                                                                    unref(
                                                                                                      LogOut,
                                                                                                    ),
                                                                                                  ),
                                                                                                  createTextVNode(
                                                                                                    toDisplayString(
                                                                                                      unref(
                                                                                                        t,
                                                                                                      )(
                                                                                                        "Sign out",
                                                                                                        "Cerrar sesión",
                                                                                                      ),
                                                                                                    ),
                                                                                                    1,
                                                                                                  ),
                                                                                                ];
                                                                                            },
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                      _parent,
                                                                                      _scopeId,
                                                                                    ),
                                                                                  );
                                                                                } else
                                                                                  return [
                                                                                    unref(page)
                                                                                      .props
                                                                                      .activeWorkspace
                                                                                      ? (openBlock(),
                                                                                        createBlock(
                                                                                          unref(
                                                                                            DropdownMenuItem_default,
                                                                                          ),
                                                                                          {
                                                                                            key: 0,
                                                                                            "as-child":
                                                                                              "",
                                                                                          },
                                                                                          {
                                                                                            default:
                                                                                              withCtx(
                                                                                                () => [
                                                                                                  createVNode(
                                                                                                    unref(
                                                                                                      Link,
                                                                                                    ),
                                                                                                    {
                                                                                                      href:
                                                                                                        "/workspaces/" +
                                                                                                        unref(
                                                                                                          page,
                                                                                                        )
                                                                                                          .props
                                                                                                          .activeWorkspace
                                                                                                          .id,
                                                                                                      "on-success":
                                                                                                        () =>
                                                                                                          unref(
                                                                                                            setOpenMobile,
                                                                                                          )(
                                                                                                            false,
                                                                                                          ),
                                                                                                    },
                                                                                                    {
                                                                                                      default:
                                                                                                        withCtx(
                                                                                                          () => [
                                                                                                            createVNode(
                                                                                                              unref(
                                                                                                                Settings2,
                                                                                                              ),
                                                                                                            ),
                                                                                                            createTextVNode(
                                                                                                              toDisplayString(
                                                                                                                unref(
                                                                                                                  t,
                                                                                                                )(
                                                                                                                  "Workspace settings",
                                                                                                                  "Configuración del espacio",
                                                                                                                ),
                                                                                                              ),
                                                                                                              1,
                                                                                                            ),
                                                                                                          ],
                                                                                                        ),
                                                                                                      _: 1,
                                                                                                    },
                                                                                                    8,
                                                                                                    [
                                                                                                      "href",
                                                                                                      "on-success",
                                                                                                    ],
                                                                                                  ),
                                                                                                ],
                                                                                              ),
                                                                                            _: 1,
                                                                                          },
                                                                                        ))
                                                                                      : createCommentVNode(
                                                                                          "",
                                                                                          true,
                                                                                        ),
                                                                                    createVNode(
                                                                                      unref(
                                                                                        DropdownMenuItem_default,
                                                                                      ),
                                                                                      {
                                                                                        "aria-label":
                                                                                          unref(t)(
                                                                                            "Español. Switch language to Spanish",
                                                                                            "English. Cambiar idioma a inglés",
                                                                                          ),
                                                                                        onSelect:
                                                                                          unref(
                                                                                            changeLanguage,
                                                                                          ),
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            () => [
                                                                                              createVNode(
                                                                                                unref(
                                                                                                  Languages,
                                                                                                ),
                                                                                                {
                                                                                                  "aria-hidden":
                                                                                                    "true",
                                                                                                },
                                                                                              ),
                                                                                              createTextVNode(
                                                                                                toDisplayString(
                                                                                                  unref(
                                                                                                    t,
                                                                                                  )(
                                                                                                    "Español",
                                                                                                    "English",
                                                                                                  ),
                                                                                                ),
                                                                                                1,
                                                                                              ),
                                                                                            ],
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                      8,
                                                                                      [
                                                                                        "aria-label",
                                                                                        "onSelect",
                                                                                      ],
                                                                                    ),
                                                                                    createVNode(
                                                                                      unref(
                                                                                        DropdownMenuItem_default,
                                                                                      ),
                                                                                      {
                                                                                        "aria-label":
                                                                                          unref(
                                                                                            dark,
                                                                                          )
                                                                                            ? unref(
                                                                                                t,
                                                                                              )(
                                                                                                "Light theme. Switch to light theme",
                                                                                                "Tema claro. Cambiar al tema claro",
                                                                                              )
                                                                                            : unref(
                                                                                                t,
                                                                                              )(
                                                                                                "Dark theme. Switch to dark theme",
                                                                                                "Tema oscuro. Cambiar al tema oscuro",
                                                                                              ),
                                                                                        onSelect:
                                                                                          unref(
                                                                                            toggleTheme,
                                                                                          ),
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            () => [
                                                                                              unref(
                                                                                                dark,
                                                                                              )
                                                                                                ? (openBlock(),
                                                                                                  createBlock(
                                                                                                    unref(
                                                                                                      Sun,
                                                                                                    ),
                                                                                                    {
                                                                                                      key: 0,
                                                                                                      "aria-hidden":
                                                                                                        "true",
                                                                                                    },
                                                                                                  ))
                                                                                                : (openBlock(),
                                                                                                  createBlock(
                                                                                                    unref(
                                                                                                      Moon,
                                                                                                    ),
                                                                                                    {
                                                                                                      key: 1,
                                                                                                      "aria-hidden":
                                                                                                        "true",
                                                                                                    },
                                                                                                  )),
                                                                                              createTextVNode(
                                                                                                " " +
                                                                                                  toDisplayString(
                                                                                                    unref(
                                                                                                      dark,
                                                                                                    )
                                                                                                      ? unref(
                                                                                                          t,
                                                                                                        )(
                                                                                                          "Light theme",
                                                                                                          "Tema claro",
                                                                                                        )
                                                                                                      : unref(
                                                                                                          t,
                                                                                                        )(
                                                                                                          "Dark theme",
                                                                                                          "Tema oscuro",
                                                                                                        ),
                                                                                                  ),
                                                                                                1,
                                                                                              ),
                                                                                            ],
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                      8,
                                                                                      [
                                                                                        "aria-label",
                                                                                        "onSelect",
                                                                                      ],
                                                                                    ),
                                                                                    createVNode(
                                                                                      unref(
                                                                                        DropdownMenuItem_default,
                                                                                      ),
                                                                                      {
                                                                                        onSelect: (
                                                                                          $event,
                                                                                        ) =>
                                                                                          unref(
                                                                                            router,
                                                                                          ).post(
                                                                                            "/logout",
                                                                                          ),
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            () => [
                                                                                              createVNode(
                                                                                                unref(
                                                                                                  LogOut,
                                                                                                ),
                                                                                              ),
                                                                                              createTextVNode(
                                                                                                toDisplayString(
                                                                                                  unref(
                                                                                                    t,
                                                                                                  )(
                                                                                                    "Sign out",
                                                                                                    "Cerrar sesión",
                                                                                                  ),
                                                                                                ),
                                                                                                1,
                                                                                              ),
                                                                                            ],
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                      8,
                                                                                      ["onSelect"],
                                                                                    ),
                                                                                  ];
                                                                              },
                                                                            ),
                                                                            _: 1,
                                                                          },
                                                                          _parent,
                                                                          _scopeId,
                                                                        ),
                                                                      );
                                                                    else
                                                                      return [
                                                                        createVNode(
                                                                          unref(
                                                                            DropdownMenuGroup_default,
                                                                          ),
                                                                          null,
                                                                          {
                                                                            default: withCtx(() => [
                                                                              unref(page).props
                                                                                .activeWorkspace
                                                                                ? (openBlock(),
                                                                                  createBlock(
                                                                                    unref(
                                                                                      DropdownMenuItem_default,
                                                                                    ),
                                                                                    {
                                                                                      key: 0,
                                                                                      "as-child":
                                                                                        "",
                                                                                    },
                                                                                    {
                                                                                      default:
                                                                                        withCtx(
                                                                                          () => [
                                                                                            createVNode(
                                                                                              unref(
                                                                                                Link,
                                                                                              ),
                                                                                              {
                                                                                                href:
                                                                                                  "/workspaces/" +
                                                                                                  unref(
                                                                                                    page,
                                                                                                  )
                                                                                                    .props
                                                                                                    .activeWorkspace
                                                                                                    .id,
                                                                                                "on-success":
                                                                                                  () =>
                                                                                                    unref(
                                                                                                      setOpenMobile,
                                                                                                    )(
                                                                                                      false,
                                                                                                    ),
                                                                                              },
                                                                                              {
                                                                                                default:
                                                                                                  withCtx(
                                                                                                    () => [
                                                                                                      createVNode(
                                                                                                        unref(
                                                                                                          Settings2,
                                                                                                        ),
                                                                                                      ),
                                                                                                      createTextVNode(
                                                                                                        toDisplayString(
                                                                                                          unref(
                                                                                                            t,
                                                                                                          )(
                                                                                                            "Workspace settings",
                                                                                                            "Configuración del espacio",
                                                                                                          ),
                                                                                                        ),
                                                                                                        1,
                                                                                                      ),
                                                                                                    ],
                                                                                                  ),
                                                                                                _: 1,
                                                                                              },
                                                                                              8,
                                                                                              [
                                                                                                "href",
                                                                                                "on-success",
                                                                                              ],
                                                                                            ),
                                                                                          ],
                                                                                        ),
                                                                                      _: 1,
                                                                                    },
                                                                                  ))
                                                                                : createCommentVNode(
                                                                                    "",
                                                                                    true,
                                                                                  ),
                                                                              createVNode(
                                                                                unref(
                                                                                  DropdownMenuItem_default,
                                                                                ),
                                                                                {
                                                                                  "aria-label":
                                                                                    unref(t)(
                                                                                      "Español. Switch language to Spanish",
                                                                                      "English. Cambiar idioma a inglés",
                                                                                    ),
                                                                                  onSelect:
                                                                                    unref(
                                                                                      changeLanguage,
                                                                                    ),
                                                                                },
                                                                                {
                                                                                  default: withCtx(
                                                                                    () => [
                                                                                      createVNode(
                                                                                        unref(
                                                                                          Languages,
                                                                                        ),
                                                                                        {
                                                                                          "aria-hidden":
                                                                                            "true",
                                                                                        },
                                                                                      ),
                                                                                      createTextVNode(
                                                                                        toDisplayString(
                                                                                          unref(t)(
                                                                                            "Español",
                                                                                            "English",
                                                                                          ),
                                                                                        ),
                                                                                        1,
                                                                                      ),
                                                                                    ],
                                                                                  ),
                                                                                  _: 1,
                                                                                },
                                                                                8,
                                                                                [
                                                                                  "aria-label",
                                                                                  "onSelect",
                                                                                ],
                                                                              ),
                                                                              createVNode(
                                                                                unref(
                                                                                  DropdownMenuItem_default,
                                                                                ),
                                                                                {
                                                                                  "aria-label":
                                                                                    unref(dark)
                                                                                      ? unref(t)(
                                                                                          "Light theme. Switch to light theme",
                                                                                          "Tema claro. Cambiar al tema claro",
                                                                                        )
                                                                                      : unref(t)(
                                                                                          "Dark theme. Switch to dark theme",
                                                                                          "Tema oscuro. Cambiar al tema oscuro",
                                                                                        ),
                                                                                  onSelect:
                                                                                    unref(
                                                                                      toggleTheme,
                                                                                    ),
                                                                                },
                                                                                {
                                                                                  default: withCtx(
                                                                                    () => [
                                                                                      unref(dark)
                                                                                        ? (openBlock(),
                                                                                          createBlock(
                                                                                            unref(
                                                                                              Sun,
                                                                                            ),
                                                                                            {
                                                                                              key: 0,
                                                                                              "aria-hidden":
                                                                                                "true",
                                                                                            },
                                                                                          ))
                                                                                        : (openBlock(),
                                                                                          createBlock(
                                                                                            unref(
                                                                                              Moon,
                                                                                            ),
                                                                                            {
                                                                                              key: 1,
                                                                                              "aria-hidden":
                                                                                                "true",
                                                                                            },
                                                                                          )),
                                                                                      createTextVNode(
                                                                                        " " +
                                                                                          toDisplayString(
                                                                                            unref(
                                                                                              dark,
                                                                                            )
                                                                                              ? unref(
                                                                                                  t,
                                                                                                )(
                                                                                                  "Light theme",
                                                                                                  "Tema claro",
                                                                                                )
                                                                                              : unref(
                                                                                                  t,
                                                                                                )(
                                                                                                  "Dark theme",
                                                                                                  "Tema oscuro",
                                                                                                ),
                                                                                          ),
                                                                                        1,
                                                                                      ),
                                                                                    ],
                                                                                  ),
                                                                                  _: 1,
                                                                                },
                                                                                8,
                                                                                [
                                                                                  "aria-label",
                                                                                  "onSelect",
                                                                                ],
                                                                              ),
                                                                              createVNode(
                                                                                unref(
                                                                                  DropdownMenuItem_default,
                                                                                ),
                                                                                {
                                                                                  onSelect: (
                                                                                    $event,
                                                                                  ) =>
                                                                                    unref(
                                                                                      router,
                                                                                    ).post(
                                                                                      "/logout",
                                                                                    ),
                                                                                },
                                                                                {
                                                                                  default: withCtx(
                                                                                    () => [
                                                                                      createVNode(
                                                                                        unref(
                                                                                          LogOut,
                                                                                        ),
                                                                                      ),
                                                                                      createTextVNode(
                                                                                        toDisplayString(
                                                                                          unref(t)(
                                                                                            "Sign out",
                                                                                            "Cerrar sesión",
                                                                                          ),
                                                                                        ),
                                                                                        1,
                                                                                      ),
                                                                                    ],
                                                                                  ),
                                                                                  _: 1,
                                                                                },
                                                                                8,
                                                                                ["onSelect"],
                                                                              ),
                                                                            ]),
                                                                            _: 1,
                                                                          },
                                                                        ),
                                                                      ];
                                                                  },
                                                                ),
                                                                _: 1,
                                                              },
                                                              _parent,
                                                              _scopeId,
                                                            ),
                                                          );
                                                        } else
                                                          return [
                                                            createVNode(
                                                              unref(DropdownMenuTrigger_default),
                                                              { "as-child": "" },
                                                              {
                                                                default: withCtx(() => [
                                                                  createVNode(
                                                                    unref(
                                                                      SidebarMenuButton_default,
                                                                    ),
                                                                    {
                                                                      size: "lg",
                                                                      class:
                                                                        "data-[state=open]:bg-sidebar-accent",
                                                                    },
                                                                    {
                                                                      default: withCtx(() => [
                                                                        createVNode(
                                                                          "span",
                                                                          { class: "sr-only" },
                                                                          toDisplayString(
                                                                            unref(t)(
                                                                              "Open account menu",
                                                                              "Abrir menú de cuenta",
                                                                            ),
                                                                          ),
                                                                          1,
                                                                        ),
                                                                        createVNode(
                                                                          unref(Avatar_default),
                                                                          {
                                                                            class:
                                                                              "size-8 rounded-lg",
                                                                          },
                                                                          {
                                                                            default: withCtx(() => [
                                                                              createVNode(
                                                                                unref(
                                                                                  AvatarFallback_default,
                                                                                ),
                                                                                null,
                                                                                {
                                                                                  default: withCtx(
                                                                                    () => [
                                                                                      createTextVNode(
                                                                                        toDisplayString(
                                                                                          initials.value,
                                                                                        ),
                                                                                        1,
                                                                                      ),
                                                                                    ],
                                                                                  ),
                                                                                  _: 1,
                                                                                },
                                                                              ),
                                                                            ]),
                                                                            _: 1,
                                                                          },
                                                                        ),
                                                                        createVNode(
                                                                          "span",
                                                                          {
                                                                            class:
                                                                              "min-w-0 flex-1 truncate text-sm font-medium",
                                                                          },
                                                                          toDisplayString(
                                                                            unref(page).props
                                                                              .accountName,
                                                                          ),
                                                                          1,
                                                                        ),
                                                                        createVNode(
                                                                          unref(ChevronsUpDown),
                                                                          {
                                                                            class: "ml-auto",
                                                                            "aria-hidden": "true",
                                                                          },
                                                                        ),
                                                                      ]),
                                                                      _: 1,
                                                                    },
                                                                  ),
                                                                ]),
                                                                _: 1,
                                                              },
                                                            ),
                                                            createVNode(
                                                              unref(DropdownMenuContent_default),
                                                              {
                                                                align: "end",
                                                                side: unref(isMobile)
                                                                  ? "bottom"
                                                                  : "right",
                                                                class: "min-w-48",
                                                              },
                                                              {
                                                                default: withCtx(() => [
                                                                  createVNode(
                                                                    unref(
                                                                      DropdownMenuGroup_default,
                                                                    ),
                                                                    null,
                                                                    {
                                                                      default: withCtx(() => [
                                                                        unref(page).props
                                                                          .activeWorkspace
                                                                          ? (openBlock(),
                                                                            createBlock(
                                                                              unref(
                                                                                DropdownMenuItem_default,
                                                                              ),
                                                                              {
                                                                                key: 0,
                                                                                "as-child": "",
                                                                              },
                                                                              {
                                                                                default: withCtx(
                                                                                  () => [
                                                                                    createVNode(
                                                                                      unref(Link),
                                                                                      {
                                                                                        href:
                                                                                          "/workspaces/" +
                                                                                          unref(
                                                                                            page,
                                                                                          ).props
                                                                                            .activeWorkspace
                                                                                            .id,
                                                                                        "on-success":
                                                                                          () =>
                                                                                            unref(
                                                                                              setOpenMobile,
                                                                                            )(
                                                                                              false,
                                                                                            ),
                                                                                      },
                                                                                      {
                                                                                        default:
                                                                                          withCtx(
                                                                                            () => [
                                                                                              createVNode(
                                                                                                unref(
                                                                                                  Settings2,
                                                                                                ),
                                                                                              ),
                                                                                              createTextVNode(
                                                                                                toDisplayString(
                                                                                                  unref(
                                                                                                    t,
                                                                                                  )(
                                                                                                    "Workspace settings",
                                                                                                    "Configuración del espacio",
                                                                                                  ),
                                                                                                ),
                                                                                                1,
                                                                                              ),
                                                                                            ],
                                                                                          ),
                                                                                        _: 1,
                                                                                      },
                                                                                      8,
                                                                                      [
                                                                                        "href",
                                                                                        "on-success",
                                                                                      ],
                                                                                    ),
                                                                                  ],
                                                                                ),
                                                                                _: 1,
                                                                              },
                                                                            ))
                                                                          : createCommentVNode(
                                                                              "",
                                                                              true,
                                                                            ),
                                                                        createVNode(
                                                                          unref(
                                                                            DropdownMenuItem_default,
                                                                          ),
                                                                          {
                                                                            "aria-label": unref(t)(
                                                                              "Español. Switch language to Spanish",
                                                                              "English. Cambiar idioma a inglés",
                                                                            ),
                                                                            onSelect:
                                                                              unref(changeLanguage),
                                                                          },
                                                                          {
                                                                            default: withCtx(() => [
                                                                              createVNode(
                                                                                unref(Languages),
                                                                                {
                                                                                  "aria-hidden":
                                                                                    "true",
                                                                                },
                                                                              ),
                                                                              createTextVNode(
                                                                                toDisplayString(
                                                                                  unref(t)(
                                                                                    "Español",
                                                                                    "English",
                                                                                  ),
                                                                                ),
                                                                                1,
                                                                              ),
                                                                            ]),
                                                                            _: 1,
                                                                          },
                                                                          8,
                                                                          [
                                                                            "aria-label",
                                                                            "onSelect",
                                                                          ],
                                                                        ),
                                                                        createVNode(
                                                                          unref(
                                                                            DropdownMenuItem_default,
                                                                          ),
                                                                          {
                                                                            "aria-label": unref(
                                                                              dark,
                                                                            )
                                                                              ? unref(t)(
                                                                                  "Light theme. Switch to light theme",
                                                                                  "Tema claro. Cambiar al tema claro",
                                                                                )
                                                                              : unref(t)(
                                                                                  "Dark theme. Switch to dark theme",
                                                                                  "Tema oscuro. Cambiar al tema oscuro",
                                                                                ),
                                                                            onSelect:
                                                                              unref(toggleTheme),
                                                                          },
                                                                          {
                                                                            default: withCtx(() => [
                                                                              unref(dark)
                                                                                ? (openBlock(),
                                                                                  createBlock(
                                                                                    unref(Sun),
                                                                                    {
                                                                                      key: 0,
                                                                                      "aria-hidden":
                                                                                        "true",
                                                                                    },
                                                                                  ))
                                                                                : (openBlock(),
                                                                                  createBlock(
                                                                                    unref(Moon),
                                                                                    {
                                                                                      key: 1,
                                                                                      "aria-hidden":
                                                                                        "true",
                                                                                    },
                                                                                  )),
                                                                              createTextVNode(
                                                                                " " +
                                                                                  toDisplayString(
                                                                                    unref(dark)
                                                                                      ? unref(t)(
                                                                                          "Light theme",
                                                                                          "Tema claro",
                                                                                        )
                                                                                      : unref(t)(
                                                                                          "Dark theme",
                                                                                          "Tema oscuro",
                                                                                        ),
                                                                                  ),
                                                                                1,
                                                                              ),
                                                                            ]),
                                                                            _: 1,
                                                                          },
                                                                          8,
                                                                          [
                                                                            "aria-label",
                                                                            "onSelect",
                                                                          ],
                                                                        ),
                                                                        createVNode(
                                                                          unref(
                                                                            DropdownMenuItem_default,
                                                                          ),
                                                                          {
                                                                            onSelect: ($event) =>
                                                                              unref(router).post(
                                                                                "/logout",
                                                                              ),
                                                                          },
                                                                          {
                                                                            default: withCtx(() => [
                                                                              createVNode(
                                                                                unref(LogOut),
                                                                              ),
                                                                              createTextVNode(
                                                                                toDisplayString(
                                                                                  unref(t)(
                                                                                    "Sign out",
                                                                                    "Cerrar sesión",
                                                                                  ),
                                                                                ),
                                                                                1,
                                                                              ),
                                                                            ]),
                                                                            _: 1,
                                                                          },
                                                                          8,
                                                                          ["onSelect"],
                                                                        ),
                                                                      ]),
                                                                      _: 1,
                                                                    },
                                                                  ),
                                                                ]),
                                                                _: 1,
                                                              },
                                                              8,
                                                              ["side"],
                                                            ),
                                                          ];
                                                      },
                                                    ),
                                                    _: 1,
                                                  },
                                                  _parent,
                                                  _scopeId,
                                                ),
                                              );
                                            else
                                              return [
                                                createVNode(unref(DropdownMenu_default), null, {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(DropdownMenuTrigger_default),
                                                      { "as-child": "" },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(SidebarMenuButton_default),
                                                            {
                                                              size: "lg",
                                                              class:
                                                                "data-[state=open]:bg-sidebar-accent",
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(
                                                                  "span",
                                                                  { class: "sr-only" },
                                                                  toDisplayString(
                                                                    unref(t)(
                                                                      "Open account menu",
                                                                      "Abrir menú de cuenta",
                                                                    ),
                                                                  ),
                                                                  1,
                                                                ),
                                                                createVNode(
                                                                  unref(Avatar_default),
                                                                  { class: "size-8 rounded-lg" },
                                                                  {
                                                                    default: withCtx(() => [
                                                                      createVNode(
                                                                        unref(
                                                                          AvatarFallback_default,
                                                                        ),
                                                                        null,
                                                                        {
                                                                          default: withCtx(() => [
                                                                            createTextVNode(
                                                                              toDisplayString(
                                                                                initials.value,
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
                                                                createVNode(
                                                                  "span",
                                                                  {
                                                                    class:
                                                                      "min-w-0 flex-1 truncate text-sm font-medium",
                                                                  },
                                                                  toDisplayString(
                                                                    unref(page).props.accountName,
                                                                  ),
                                                                  1,
                                                                ),
                                                                createVNode(unref(ChevronsUpDown), {
                                                                  class: "ml-auto",
                                                                  "aria-hidden": "true",
                                                                }),
                                                              ]),
                                                              _: 1,
                                                            },
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                    ),
                                                    createVNode(
                                                      unref(DropdownMenuContent_default),
                                                      {
                                                        align: "end",
                                                        side: unref(isMobile) ? "bottom" : "right",
                                                        class: "min-w-48",
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(DropdownMenuGroup_default),
                                                            null,
                                                            {
                                                              default: withCtx(() => [
                                                                unref(page).props.activeWorkspace
                                                                  ? (openBlock(),
                                                                    createBlock(
                                                                      unref(
                                                                        DropdownMenuItem_default,
                                                                      ),
                                                                      {
                                                                        key: 0,
                                                                        "as-child": "",
                                                                      },
                                                                      {
                                                                        default: withCtx(() => [
                                                                          createVNode(
                                                                            unref(Link),
                                                                            {
                                                                              href:
                                                                                "/workspaces/" +
                                                                                unref(page).props
                                                                                  .activeWorkspace
                                                                                  .id,
                                                                              "on-success": () =>
                                                                                unref(
                                                                                  setOpenMobile,
                                                                                )(false),
                                                                            },
                                                                            {
                                                                              default: withCtx(
                                                                                () => [
                                                                                  createVNode(
                                                                                    unref(
                                                                                      Settings2,
                                                                                    ),
                                                                                  ),
                                                                                  createTextVNode(
                                                                                    toDisplayString(
                                                                                      unref(t)(
                                                                                        "Workspace settings",
                                                                                        "Configuración del espacio",
                                                                                      ),
                                                                                    ),
                                                                                    1,
                                                                                  ),
                                                                                ],
                                                                              ),
                                                                              _: 1,
                                                                            },
                                                                            8,
                                                                            ["href", "on-success"],
                                                                          ),
                                                                        ]),
                                                                        _: 1,
                                                                      },
                                                                    ))
                                                                  : createCommentVNode("", true),
                                                                createVNode(
                                                                  unref(DropdownMenuItem_default),
                                                                  {
                                                                    "aria-label": unref(t)(
                                                                      "Español. Switch language to Spanish",
                                                                      "English. Cambiar idioma a inglés",
                                                                    ),
                                                                    onSelect: unref(changeLanguage),
                                                                  },
                                                                  {
                                                                    default: withCtx(() => [
                                                                      createVNode(
                                                                        unref(Languages),
                                                                        { "aria-hidden": "true" },
                                                                      ),
                                                                      createTextVNode(
                                                                        toDisplayString(
                                                                          unref(t)(
                                                                            "Español",
                                                                            "English",
                                                                          ),
                                                                        ),
                                                                        1,
                                                                      ),
                                                                    ]),
                                                                    _: 1,
                                                                  },
                                                                  8,
                                                                  ["aria-label", "onSelect"],
                                                                ),
                                                                createVNode(
                                                                  unref(DropdownMenuItem_default),
                                                                  {
                                                                    "aria-label": unref(dark)
                                                                      ? unref(t)(
                                                                          "Light theme. Switch to light theme",
                                                                          "Tema claro. Cambiar al tema claro",
                                                                        )
                                                                      : unref(t)(
                                                                          "Dark theme. Switch to dark theme",
                                                                          "Tema oscuro. Cambiar al tema oscuro",
                                                                        ),
                                                                    onSelect: unref(toggleTheme),
                                                                  },
                                                                  {
                                                                    default: withCtx(() => [
                                                                      unref(dark)
                                                                        ? (openBlock(),
                                                                          createBlock(unref(Sun), {
                                                                            key: 0,
                                                                            "aria-hidden": "true",
                                                                          }))
                                                                        : (openBlock(),
                                                                          createBlock(unref(Moon), {
                                                                            key: 1,
                                                                            "aria-hidden": "true",
                                                                          })),
                                                                      createTextVNode(
                                                                        " " +
                                                                          toDisplayString(
                                                                            unref(dark)
                                                                              ? unref(t)(
                                                                                  "Light theme",
                                                                                  "Tema claro",
                                                                                )
                                                                              : unref(t)(
                                                                                  "Dark theme",
                                                                                  "Tema oscuro",
                                                                                ),
                                                                          ),
                                                                        1,
                                                                      ),
                                                                    ]),
                                                                    _: 1,
                                                                  },
                                                                  8,
                                                                  ["aria-label", "onSelect"],
                                                                ),
                                                                createVNode(
                                                                  unref(DropdownMenuItem_default),
                                                                  {
                                                                    onSelect: ($event) =>
                                                                      unref(router).post("/logout"),
                                                                  },
                                                                  {
                                                                    default: withCtx(() => [
                                                                      createVNode(unref(LogOut)),
                                                                      createTextVNode(
                                                                        toDisplayString(
                                                                          unref(t)(
                                                                            "Sign out",
                                                                            "Cerrar sesión",
                                                                          ),
                                                                        ),
                                                                        1,
                                                                      ),
                                                                    ]),
                                                                    _: 1,
                                                                  },
                                                                  8,
                                                                  ["onSelect"],
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                      8,
                                                      ["side"],
                                                    ),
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
                                  else
                                    return [
                                      createVNode(unref(SidebarMenuItem_default), null, {
                                        default: withCtx(() => [
                                          createVNode(unref(DropdownMenu_default), null, {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(DropdownMenuTrigger_default),
                                                { "as-child": "" },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(SidebarMenuButton_default),
                                                      {
                                                        size: "lg",
                                                        class:
                                                          "data-[state=open]:bg-sidebar-accent",
                                                      },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            "span",
                                                            { class: "sr-only" },
                                                            toDisplayString(
                                                              unref(t)(
                                                                "Open account menu",
                                                                "Abrir menú de cuenta",
                                                              ),
                                                            ),
                                                            1,
                                                          ),
                                                          createVNode(
                                                            unref(Avatar_default),
                                                            { class: "size-8 rounded-lg" },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(
                                                                  unref(AvatarFallback_default),
                                                                  null,
                                                                  {
                                                                    default: withCtx(() => [
                                                                      createTextVNode(
                                                                        toDisplayString(
                                                                          initials.value,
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
                                                          createVNode(
                                                            "span",
                                                            {
                                                              class:
                                                                "min-w-0 flex-1 truncate text-sm font-medium",
                                                            },
                                                            toDisplayString(
                                                              unref(page).props.accountName,
                                                            ),
                                                            1,
                                                          ),
                                                          createVNode(unref(ChevronsUpDown), {
                                                            class: "ml-auto",
                                                            "aria-hidden": "true",
                                                          }),
                                                        ]),
                                                        _: 1,
                                                      },
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                              ),
                                              createVNode(
                                                unref(DropdownMenuContent_default),
                                                {
                                                  align: "end",
                                                  side: unref(isMobile) ? "bottom" : "right",
                                                  class: "min-w-48",
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(DropdownMenuGroup_default),
                                                      null,
                                                      {
                                                        default: withCtx(() => [
                                                          unref(page).props.activeWorkspace
                                                            ? (openBlock(),
                                                              createBlock(
                                                                unref(DropdownMenuItem_default),
                                                                {
                                                                  key: 0,
                                                                  "as-child": "",
                                                                },
                                                                {
                                                                  default: withCtx(() => [
                                                                    createVNode(
                                                                      unref(Link),
                                                                      {
                                                                        href:
                                                                          "/workspaces/" +
                                                                          unref(page).props
                                                                            .activeWorkspace.id,
                                                                        "on-success": () =>
                                                                          unref(setOpenMobile)(
                                                                            false,
                                                                          ),
                                                                      },
                                                                      {
                                                                        default: withCtx(() => [
                                                                          createVNode(
                                                                            unref(Settings2),
                                                                          ),
                                                                          createTextVNode(
                                                                            toDisplayString(
                                                                              unref(t)(
                                                                                "Workspace settings",
                                                                                "Configuración del espacio",
                                                                              ),
                                                                            ),
                                                                            1,
                                                                          ),
                                                                        ]),
                                                                        _: 1,
                                                                      },
                                                                      8,
                                                                      ["href", "on-success"],
                                                                    ),
                                                                  ]),
                                                                  _: 1,
                                                                },
                                                              ))
                                                            : createCommentVNode("", true),
                                                          createVNode(
                                                            unref(DropdownMenuItem_default),
                                                            {
                                                              "aria-label": unref(t)(
                                                                "Español. Switch language to Spanish",
                                                                "English. Cambiar idioma a inglés",
                                                              ),
                                                              onSelect: unref(changeLanguage),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(unref(Languages), {
                                                                  "aria-hidden": "true",
                                                                }),
                                                                createTextVNode(
                                                                  toDisplayString(
                                                                    unref(t)("Español", "English"),
                                                                  ),
                                                                  1,
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["aria-label", "onSelect"],
                                                          ),
                                                          createVNode(
                                                            unref(DropdownMenuItem_default),
                                                            {
                                                              "aria-label": unref(dark)
                                                                ? unref(t)(
                                                                    "Light theme. Switch to light theme",
                                                                    "Tema claro. Cambiar al tema claro",
                                                                  )
                                                                : unref(t)(
                                                                    "Dark theme. Switch to dark theme",
                                                                    "Tema oscuro. Cambiar al tema oscuro",
                                                                  ),
                                                              onSelect: unref(toggleTheme),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                unref(dark)
                                                                  ? (openBlock(),
                                                                    createBlock(unref(Sun), {
                                                                      key: 0,
                                                                      "aria-hidden": "true",
                                                                    }))
                                                                  : (openBlock(),
                                                                    createBlock(unref(Moon), {
                                                                      key: 1,
                                                                      "aria-hidden": "true",
                                                                    })),
                                                                createTextVNode(
                                                                  " " +
                                                                    toDisplayString(
                                                                      unref(dark)
                                                                        ? unref(t)(
                                                                            "Light theme",
                                                                            "Tema claro",
                                                                          )
                                                                        : unref(t)(
                                                                            "Dark theme",
                                                                            "Tema oscuro",
                                                                          ),
                                                                    ),
                                                                  1,
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["aria-label", "onSelect"],
                                                          ),
                                                          createVNode(
                                                            unref(DropdownMenuItem_default),
                                                            {
                                                              onSelect: ($event) =>
                                                                unref(router).post("/logout"),
                                                            },
                                                            {
                                                              default: withCtx(() => [
                                                                createVNode(unref(LogOut)),
                                                                createTextVNode(
                                                                  toDisplayString(
                                                                    unref(t)(
                                                                      "Sign out",
                                                                      "Cerrar sesión",
                                                                    ),
                                                                  ),
                                                                  1,
                                                                ),
                                                              ]),
                                                              _: 1,
                                                            },
                                                            8,
                                                            ["onSelect"],
                                                          ),
                                                        ]),
                                                        _: 1,
                                                      },
                                                    ),
                                                  ]),
                                                  _: 1,
                                                },
                                                8,
                                                ["side"],
                                              ),
                                            ]),
                                            _: 1,
                                          }),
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
                        else
                          return [
                            createVNode(unref(SidebarMenu_default), null, {
                              default: withCtx(() => [
                                createVNode(unref(SidebarMenuItem_default), null, {
                                  default: withCtx(() => [
                                    createVNode(unref(DropdownMenu_default), null, {
                                      default: withCtx(() => [
                                        createVNode(
                                          unref(DropdownMenuTrigger_default),
                                          { "as-child": "" },
                                          {
                                            default: withCtx(() => [
                                              createVNode(
                                                unref(SidebarMenuButton_default),
                                                {
                                                  size: "lg",
                                                  class: "data-[state=open]:bg-sidebar-accent",
                                                },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      "span",
                                                      { class: "sr-only" },
                                                      toDisplayString(
                                                        unref(t)(
                                                          "Open account menu",
                                                          "Abrir menú de cuenta",
                                                        ),
                                                      ),
                                                      1,
                                                    ),
                                                    createVNode(
                                                      unref(Avatar_default),
                                                      { class: "size-8 rounded-lg" },
                                                      {
                                                        default: withCtx(() => [
                                                          createVNode(
                                                            unref(AvatarFallback_default),
                                                            null,
                                                            {
                                                              default: withCtx(() => [
                                                                createTextVNode(
                                                                  toDisplayString(initials.value),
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
                                                    createVNode(
                                                      "span",
                                                      {
                                                        class:
                                                          "min-w-0 flex-1 truncate text-sm font-medium",
                                                      },
                                                      toDisplayString(
                                                        unref(page).props.accountName,
                                                      ),
                                                      1,
                                                    ),
                                                    createVNode(unref(ChevronsUpDown), {
                                                      class: "ml-auto",
                                                      "aria-hidden": "true",
                                                    }),
                                                  ]),
                                                  _: 1,
                                                },
                                              ),
                                            ]),
                                            _: 1,
                                          },
                                        ),
                                        createVNode(
                                          unref(DropdownMenuContent_default),
                                          {
                                            align: "end",
                                            side: unref(isMobile) ? "bottom" : "right",
                                            class: "min-w-48",
                                          },
                                          {
                                            default: withCtx(() => [
                                              createVNode(unref(DropdownMenuGroup_default), null, {
                                                default: withCtx(() => [
                                                  unref(page).props.activeWorkspace
                                                    ? (openBlock(),
                                                      createBlock(
                                                        unref(DropdownMenuItem_default),
                                                        {
                                                          key: 0,
                                                          "as-child": "",
                                                        },
                                                        {
                                                          default: withCtx(() => [
                                                            createVNode(
                                                              unref(Link),
                                                              {
                                                                href:
                                                                  "/workspaces/" +
                                                                  unref(page).props.activeWorkspace
                                                                    .id,
                                                                "on-success": () =>
                                                                  unref(setOpenMobile)(false),
                                                              },
                                                              {
                                                                default: withCtx(() => [
                                                                  createVNode(unref(Settings2)),
                                                                  createTextVNode(
                                                                    toDisplayString(
                                                                      unref(t)(
                                                                        "Workspace settings",
                                                                        "Configuración del espacio",
                                                                      ),
                                                                    ),
                                                                    1,
                                                                  ),
                                                                ]),
                                                                _: 1,
                                                              },
                                                              8,
                                                              ["href", "on-success"],
                                                            ),
                                                          ]),
                                                          _: 1,
                                                        },
                                                      ))
                                                    : createCommentVNode("", true),
                                                  createVNode(
                                                    unref(DropdownMenuItem_default),
                                                    {
                                                      "aria-label": unref(t)(
                                                        "Español. Switch language to Spanish",
                                                        "English. Cambiar idioma a inglés",
                                                      ),
                                                      onSelect: unref(changeLanguage),
                                                    },
                                                    {
                                                      default: withCtx(() => [
                                                        createVNode(unref(Languages), {
                                                          "aria-hidden": "true",
                                                        }),
                                                        createTextVNode(
                                                          toDisplayString(
                                                            unref(t)("Español", "English"),
                                                          ),
                                                          1,
                                                        ),
                                                      ]),
                                                      _: 1,
                                                    },
                                                    8,
                                                    ["aria-label", "onSelect"],
                                                  ),
                                                  createVNode(
                                                    unref(DropdownMenuItem_default),
                                                    {
                                                      "aria-label": unref(dark)
                                                        ? unref(t)(
                                                            "Light theme. Switch to light theme",
                                                            "Tema claro. Cambiar al tema claro",
                                                          )
                                                        : unref(t)(
                                                            "Dark theme. Switch to dark theme",
                                                            "Tema oscuro. Cambiar al tema oscuro",
                                                          ),
                                                      onSelect: unref(toggleTheme),
                                                    },
                                                    {
                                                      default: withCtx(() => [
                                                        unref(dark)
                                                          ? (openBlock(),
                                                            createBlock(unref(Sun), {
                                                              key: 0,
                                                              "aria-hidden": "true",
                                                            }))
                                                          : (openBlock(),
                                                            createBlock(unref(Moon), {
                                                              key: 1,
                                                              "aria-hidden": "true",
                                                            })),
                                                        createTextVNode(
                                                          " " +
                                                            toDisplayString(
                                                              unref(dark)
                                                                ? unref(t)(
                                                                    "Light theme",
                                                                    "Tema claro",
                                                                  )
                                                                : unref(t)(
                                                                    "Dark theme",
                                                                    "Tema oscuro",
                                                                  ),
                                                            ),
                                                          1,
                                                        ),
                                                      ]),
                                                      _: 1,
                                                    },
                                                    8,
                                                    ["aria-label", "onSelect"],
                                                  ),
                                                  createVNode(
                                                    unref(DropdownMenuItem_default),
                                                    {
                                                      onSelect: ($event) =>
                                                        unref(router).post("/logout"),
                                                    },
                                                    {
                                                      default: withCtx(() => [
                                                        createVNode(unref(LogOut)),
                                                        createTextVNode(
                                                          toDisplayString(
                                                            unref(t)("Sign out", "Cerrar sesión"),
                                                          ),
                                                          1,
                                                        ),
                                                      ]),
                                                      _: 1,
                                                    },
                                                    8,
                                                    ["onSelect"],
                                                  ),
                                                ]),
                                                _: 1,
                                              }),
                                            ]),
                                            _: 1,
                                          },
                                          8,
                                          ["side"],
                                        ),
                                      ]),
                                      _: 1,
                                    }),
                                  ]),
                                  _: 1,
                                }),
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
                  ssrRenderComponent(unref(SidebarRail_default), null, null, _parent, _scopeId),
                );
              } else
                return [
                  createVNode(unref(SidebarHeader_default), null, {
                    default: withCtx(() => [
                      createVNode(
                        WorkspaceSwitcher_default,
                        {
                          active: unref(page).props.activeWorkspace,
                          workspaces: unref(page).props.workspaces ?? [],
                          busy: busy.value,
                          onSelect: selectWorkspace,
                          onCreate: createWorkspace,
                        },
                        null,
                        8,
                        ["active", "workspaces", "busy"],
                      ),
                      error.value
                        ? (openBlock(),
                          createBlock(
                            unref(Alert_default),
                            {
                              key: 0,
                              variant: "destructive",
                            },
                            {
                              default: withCtx(() => [
                                createVNode(unref(AlertDescription_default), null, {
                                  default: withCtx(() => [
                                    createTextVNode(toDisplayString(error.value), 1),
                                  ]),
                                  _: 1,
                                }),
                              ]),
                              _: 1,
                            },
                          ))
                        : createCommentVNode("", true),
                    ]),
                    _: 1,
                  }),
                  createVNode(
                    unref(SidebarContent_default),
                    {
                      role: "navigation",
                      "aria-label": unref(t)("Workspace navigation", "Navegación del espacio"),
                    },
                    {
                      default: withCtx(() => [
                        createVNode(unref(SidebarGroup_default), null, {
                          default: withCtx(() => [
                            createVNode(unref(SidebarGroupLabel_default), null, {
                              default: withCtx(() => [
                                createTextVNode(
                                  toDisplayString(unref(t)("Platform", "Plataforma")),
                                  1,
                                ),
                              ]),
                              _: 1,
                            }),
                            createVNode(unref(SidebarMenu_default), null, {
                              default: withCtx(() => [
                                createVNode(unref(SidebarMenuItem_default), null, {
                                  default: withCtx(() => [
                                    createVNode(
                                      unref(SidebarMenuButton_default),
                                      {
                                        "as-child": "",
                                        tooltip: unref(t)("Overview", "Resumen"),
                                        "is-active": current.value === "/",
                                      },
                                      {
                                        default: withCtx(() => [
                                          createVNode(
                                            unref(Link),
                                            {
                                              href: "/",
                                              "on-success": () => unref(setOpenMobile)(false),
                                            },
                                            {
                                              default: withCtx(() => [
                                                createVNode(unref(LayoutDashboard)),
                                                createVNode(
                                                  "span",
                                                  null,
                                                  toDisplayString(unref(t)("Overview", "Resumen")),
                                                  1,
                                                ),
                                              ]),
                                              _: 1,
                                            },
                                            8,
                                            ["on-success"],
                                          ),
                                        ]),
                                        _: 1,
                                      },
                                      8,
                                      ["tooltip", "is-active"],
                                    ),
                                  ]),
                                  _: 1,
                                }),
                                unref(page).props.activeWorkspace
                                  ? (openBlock(),
                                    createBlock(
                                      unref(SidebarMenuItem_default),
                                      { key: 0 },
                                      {
                                        default: withCtx(() => [
                                          createVNode(
                                            unref(SidebarMenuButton_default),
                                            {
                                              "as-child": "",
                                              tooltip: unref(t)("Publishing", "Publicaciones"),
                                              "is-active": current.value.startsWith(
                                                "/w/" +
                                                  unref(page).props.activeWorkspace.id +
                                                  "/publishing",
                                              ),
                                            },
                                            {
                                              default: withCtx(() => [
                                                createVNode(
                                                  unref(Link),
                                                  {
                                                    href:
                                                      "/w/" +
                                                      unref(page).props.activeWorkspace.id +
                                                      "/publishing",
                                                    "on-success": () => unref(setOpenMobile)(false),
                                                  },
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(unref(Send)),
                                                      createVNode(
                                                        "span",
                                                        null,
                                                        toDisplayString(
                                                          unref(t)("Publishing", "Publicaciones"),
                                                        ),
                                                        1,
                                                      ),
                                                    ]),
                                                    _: 1,
                                                  },
                                                  8,
                                                  ["href", "on-success"],
                                                ),
                                              ]),
                                              _: 1,
                                            },
                                            8,
                                            ["tooltip", "is-active"],
                                          ),
                                        ]),
                                        _: 1,
                                      },
                                    ))
                                  : createCommentVNode("", true),
                                unref(page).props.activeWorkspace
                                  ? (openBlock(),
                                    createBlock(
                                      unref(SidebarMenuItem_default),
                                      { key: 1 },
                                      {
                                        default: withCtx(() => [
                                          createVNode(
                                            unref(SidebarMenuButton_default),
                                            {
                                              "as-child": "",
                                              tooltip: unref(t)("Newsletters", "Boletines"),
                                              "is-active": current.value.endsWith("/newsletters"),
                                            },
                                            {
                                              default: withCtx(() => [
                                                createVNode(
                                                  unref(Link),
                                                  {
                                                    href:
                                                      "/w/" +
                                                      unref(page).props.activeWorkspace.id +
                                                      "/newsletters",
                                                    "on-success": () => unref(setOpenMobile)(false),
                                                  },
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(unref(Mail)),
                                                      createVNode(
                                                        "span",
                                                        null,
                                                        toDisplayString(
                                                          unref(t)("Newsletters", "Boletines"),
                                                        ),
                                                        1,
                                                      ),
                                                    ]),
                                                    _: 1,
                                                  },
                                                  8,
                                                  ["href", "on-success"],
                                                ),
                                              ]),
                                              _: 1,
                                            },
                                            8,
                                            ["tooltip", "is-active"],
                                          ),
                                        ]),
                                        _: 1,
                                      },
                                    ))
                                  : createCommentVNode("", true),
                                unref(page).props.activeWorkspace
                                  ? (openBlock(),
                                    createBlock(
                                      unref(SidebarMenuItem_default),
                                      { key: 2 },
                                      {
                                        default: withCtx(() => [
                                          createVNode(
                                            unref(SidebarMenuButton_default),
                                            {
                                              "as-child": "",
                                              tooltip: "Margindrop",
                                              "is-active": current.value.endsWith("/feedback"),
                                            },
                                            {
                                              default: withCtx(() => [
                                                createVNode(
                                                  unref(Link),
                                                  {
                                                    href:
                                                      "/w/" +
                                                      unref(page).props.activeWorkspace.id +
                                                      "/feedback",
                                                    "on-success": () => unref(setOpenMobile)(false),
                                                  },
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(unref(MessageCircle)),
                                                      createVNode("span", null, "Margindrop"),
                                                    ]),
                                                    _: 1,
                                                  },
                                                  8,
                                                  ["href", "on-success"],
                                                ),
                                              ]),
                                              _: 1,
                                            },
                                            8,
                                            ["is-active"],
                                          ),
                                        ]),
                                        _: 1,
                                      },
                                    ))
                                  : createCommentVNode("", true),
                                unref(page).props.activeWorkspace
                                  ? (openBlock(),
                                    createBlock(
                                      unref(SidebarMenuItem_default),
                                      { key: 3 },
                                      {
                                        default: withCtx(() => [
                                          createVNode(
                                            unref(SidebarMenuButton_default),
                                            {
                                              "as-child": "",
                                              tooltip: unref(t)("Links", "Enlaces"),
                                              "is-active": current.value.endsWith("/links"),
                                            },
                                            {
                                              default: withCtx(() => [
                                                createVNode(
                                                  unref(Link),
                                                  {
                                                    href:
                                                      "/w/" +
                                                      unref(page).props.activeWorkspace.id +
                                                      "/links",
                                                    "on-success": () => unref(setOpenMobile)(false),
                                                  },
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(unref(Link2)),
                                                      createVNode(
                                                        "span",
                                                        null,
                                                        toDisplayString(
                                                          unref(t)("Links", "Enlaces"),
                                                        ),
                                                        1,
                                                      ),
                                                    ]),
                                                    _: 1,
                                                  },
                                                  8,
                                                  ["href", "on-success"],
                                                ),
                                              ]),
                                              _: 1,
                                            },
                                            8,
                                            ["tooltip", "is-active"],
                                          ),
                                        ]),
                                        _: 1,
                                      },
                                    ))
                                  : createCommentVNode("", true),
                                createVNode(unref(SidebarMenuItem_default), null, {
                                  default: withCtx(() => [
                                    createVNode(
                                      unref(SidebarMenuButton_default),
                                      {
                                        "as-child": "",
                                        tooltip: unref(t)("Workspaces", "Espacios de trabajo"),
                                        "is-active": current.value.startsWith("/workspaces"),
                                      },
                                      {
                                        default: withCtx(() => [
                                          createVNode(
                                            unref(Link),
                                            {
                                              href: "/workspaces",
                                              "on-success": () => unref(setOpenMobile)(false),
                                            },
                                            {
                                              default: withCtx(() => [
                                                createVNode(unref(UsersRound)),
                                                createVNode(
                                                  "span",
                                                  null,
                                                  toDisplayString(
                                                    unref(t)("Workspaces", "Espacios de trabajo"),
                                                  ),
                                                  1,
                                                ),
                                              ]),
                                              _: 1,
                                            },
                                            8,
                                            ["on-success"],
                                          ),
                                        ]),
                                        _: 1,
                                      },
                                      8,
                                      ["tooltip", "is-active"],
                                    ),
                                  ]),
                                  _: 1,
                                }),
                              ]),
                              _: 1,
                            }),
                          ]),
                          _: 1,
                        }),
                      ]),
                      _: 1,
                    },
                    8,
                    ["aria-label"],
                  ),
                  createVNode(unref(SidebarFooter_default), null, {
                    default: withCtx(() => [
                      createVNode(unref(SidebarMenu_default), null, {
                        default: withCtx(() => [
                          createVNode(unref(SidebarMenuItem_default), null, {
                            default: withCtx(() => [
                              createVNode(unref(DropdownMenu_default), null, {
                                default: withCtx(() => [
                                  createVNode(
                                    unref(DropdownMenuTrigger_default),
                                    { "as-child": "" },
                                    {
                                      default: withCtx(() => [
                                        createVNode(
                                          unref(SidebarMenuButton_default),
                                          {
                                            size: "lg",
                                            class: "data-[state=open]:bg-sidebar-accent",
                                          },
                                          {
                                            default: withCtx(() => [
                                              createVNode(
                                                "span",
                                                { class: "sr-only" },
                                                toDisplayString(
                                                  unref(t)(
                                                    "Open account menu",
                                                    "Abrir menú de cuenta",
                                                  ),
                                                ),
                                                1,
                                              ),
                                              createVNode(
                                                unref(Avatar_default),
                                                { class: "size-8 rounded-lg" },
                                                {
                                                  default: withCtx(() => [
                                                    createVNode(
                                                      unref(AvatarFallback_default),
                                                      null,
                                                      {
                                                        default: withCtx(() => [
                                                          createTextVNode(
                                                            toDisplayString(initials.value),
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
                                              createVNode(
                                                "span",
                                                {
                                                  class:
                                                    "min-w-0 flex-1 truncate text-sm font-medium",
                                                },
                                                toDisplayString(unref(page).props.accountName),
                                                1,
                                              ),
                                              createVNode(unref(ChevronsUpDown), {
                                                class: "ml-auto",
                                                "aria-hidden": "true",
                                              }),
                                            ]),
                                            _: 1,
                                          },
                                        ),
                                      ]),
                                      _: 1,
                                    },
                                  ),
                                  createVNode(
                                    unref(DropdownMenuContent_default),
                                    {
                                      align: "end",
                                      side: unref(isMobile) ? "bottom" : "right",
                                      class: "min-w-48",
                                    },
                                    {
                                      default: withCtx(() => [
                                        createVNode(unref(DropdownMenuGroup_default), null, {
                                          default: withCtx(() => [
                                            unref(page).props.activeWorkspace
                                              ? (openBlock(),
                                                createBlock(
                                                  unref(DropdownMenuItem_default),
                                                  {
                                                    key: 0,
                                                    "as-child": "",
                                                  },
                                                  {
                                                    default: withCtx(() => [
                                                      createVNode(
                                                        unref(Link),
                                                        {
                                                          href:
                                                            "/workspaces/" +
                                                            unref(page).props.activeWorkspace.id,
                                                          "on-success": () =>
                                                            unref(setOpenMobile)(false),
                                                        },
                                                        {
                                                          default: withCtx(() => [
                                                            createVNode(unref(Settings2)),
                                                            createTextVNode(
                                                              toDisplayString(
                                                                unref(t)(
                                                                  "Workspace settings",
                                                                  "Configuración del espacio",
                                                                ),
                                                              ),
                                                              1,
                                                            ),
                                                          ]),
                                                          _: 1,
                                                        },
                                                        8,
                                                        ["href", "on-success"],
                                                      ),
                                                    ]),
                                                    _: 1,
                                                  },
                                                ))
                                              : createCommentVNode("", true),
                                            createVNode(
                                              unref(DropdownMenuItem_default),
                                              {
                                                "aria-label": unref(t)(
                                                  "Español. Switch language to Spanish",
                                                  "English. Cambiar idioma a inglés",
                                                ),
                                                onSelect: unref(changeLanguage),
                                              },
                                              {
                                                default: withCtx(() => [
                                                  createVNode(unref(Languages), {
                                                    "aria-hidden": "true",
                                                  }),
                                                  createTextVNode(
                                                    toDisplayString(unref(t)("Español", "English")),
                                                    1,
                                                  ),
                                                ]),
                                                _: 1,
                                              },
                                              8,
                                              ["aria-label", "onSelect"],
                                            ),
                                            createVNode(
                                              unref(DropdownMenuItem_default),
                                              {
                                                "aria-label": unref(dark)
                                                  ? unref(t)(
                                                      "Light theme. Switch to light theme",
                                                      "Tema claro. Cambiar al tema claro",
                                                    )
                                                  : unref(t)(
                                                      "Dark theme. Switch to dark theme",
                                                      "Tema oscuro. Cambiar al tema oscuro",
                                                    ),
                                                onSelect: unref(toggleTheme),
                                              },
                                              {
                                                default: withCtx(() => [
                                                  unref(dark)
                                                    ? (openBlock(),
                                                      createBlock(unref(Sun), {
                                                        key: 0,
                                                        "aria-hidden": "true",
                                                      }))
                                                    : (openBlock(),
                                                      createBlock(unref(Moon), {
                                                        key: 1,
                                                        "aria-hidden": "true",
                                                      })),
                                                  createTextVNode(
                                                    " " +
                                                      toDisplayString(
                                                        unref(dark)
                                                          ? unref(t)("Light theme", "Tema claro")
                                                          : unref(t)("Dark theme", "Tema oscuro"),
                                                      ),
                                                    1,
                                                  ),
                                                ]),
                                                _: 1,
                                              },
                                              8,
                                              ["aria-label", "onSelect"],
                                            ),
                                            createVNode(
                                              unref(DropdownMenuItem_default),
                                              {
                                                onSelect: ($event) => unref(router).post("/logout"),
                                              },
                                              {
                                                default: withCtx(() => [
                                                  createVNode(unref(LogOut)),
                                                  createTextVNode(
                                                    toDisplayString(
                                                      unref(t)("Sign out", "Cerrar sesión"),
                                                    ),
                                                    1,
                                                  ),
                                                ]),
                                                _: 1,
                                              },
                                              8,
                                              ["onSelect"],
                                            ),
                                          ]),
                                          _: 1,
                                        }),
                                      ]),
                                      _: 1,
                                    },
                                    8,
                                    ["side"],
                                  ),
                                ]),
                                _: 1,
                              }),
                            ]),
                            _: 1,
                          }),
                        ]),
                        _: 1,
                      }),
                    ]),
                    _: 1,
                  }),
                  createVNode(unref(SidebarRail_default)),
                ];
            }),
            _: 1,
          },
          _parent,
        ),
      );
      _push(
        ssrRenderComponent(
          CreateWorkspaceDialog_default,
          {
            open: createOpen.value,
            "onUpdate:open": ($event) => (createOpen.value = $event),
            "csrf-token": unref(page).props.csrfToken,
            "input-id": "sidebar-workspace-name",
          },
          null,
          _parent,
        ),
      );
      _push(`<!--]-->`);
    };
  },
});
// resources/js/components/dashboard/DashboardSidebar.vue
var _sfc_setup$1 = DashboardSidebar_vue_vue_type_script_setup_true_lang_default.setup;
DashboardSidebar_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/components/dashboard/DashboardSidebar.vue",
  );
  return _sfc_setup$1 ? _sfc_setup$1(props, ctx) : void 0;
};
var DashboardSidebar_default = DashboardSidebar_vue_vue_type_script_setup_true_lang_default;
// resources/js/pages/Workspaces/WorkspaceShell.vue?vue&type=script&setup=true&lang.ts
var WorkspaceShell_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
  __name: "WorkspaceShell",
  __ssrInlineRender: true,
  props: {
    title: {},
    section: {},
  },
  setup(__props) {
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
      _push(
        ssrRenderComponent(
          unref(SidebarProvider_default),
          null,
          {
            default: withCtx((_, _push, _parent, _scopeId) => {
              if (_push) {
                _push(ssrRenderComponent(DashboardSidebar_default, null, null, _parent, _scopeId));
                _push(
                  ssrRenderComponent(
                    unref(SidebarInset_default),
                    { class: "min-w-0" },
                    {
                      default: withCtx((_, _push, _parent, _scopeId) => {
                        if (_push) {
                          _push(
                            `<header class="flex h-14 shrink-0 items-center gap-3 border-b px-4 sm:px-6"${_scopeId}>`,
                          );
                          _push(
                            ssrRenderComponent(
                              unref(SidebarTrigger_default),
                              {
                                "aria-label": unref(t)("Toggle navigation", "Alternar navegación"),
                              },
                              null,
                              _parent,
                              _scopeId,
                            ),
                          );
                          _push(
                            ssrRenderComponent(
                              unref(Separator_default),
                              {
                                orientation: "vertical",
                                class: "data-[orientation=vertical]:h-4",
                              },
                              null,
                              _parent,
                              _scopeId,
                            ),
                          );
                          _push(
                            `<span class="truncate text-sm font-medium"${_scopeId}>${ssrInterpolate(__props.section ?? __props.title)}</span>`,
                          );
                          if (_ctx.$slots.toolbar) {
                            _push(`<div class="ml-auto"${_scopeId}>`);
                            ssrRenderSlot(
                              _ctx.$slots,
                              "toolbar",
                              {},
                              null,
                              _push,
                              _parent,
                              _scopeId,
                            );
                            _push(`</div>`);
                          } else _push(`<!---->`);
                          _push(
                            `</header><div class="@container/main flex min-w-0 flex-col gap-6 p-4 sm:p-6"${_scopeId}>`,
                          );
                          ssrRenderSlot(_ctx.$slots, "default", {}, null, _push, _parent, _scopeId);
                          _push(`</div>`);
                        } else
                          return [
                            createVNode(
                              "header",
                              {
                                class:
                                  "flex h-14 shrink-0 items-center gap-3 border-b px-4 sm:px-6",
                              },
                              [
                                createVNode(
                                  unref(SidebarTrigger_default),
                                  {
                                    "aria-label": unref(t)(
                                      "Toggle navigation",
                                      "Alternar navegación",
                                    ),
                                  },
                                  null,
                                  8,
                                  ["aria-label"],
                                ),
                                createVNode(unref(Separator_default), {
                                  orientation: "vertical",
                                  class: "data-[orientation=vertical]:h-4",
                                }),
                                createVNode(
                                  "span",
                                  { class: "truncate text-sm font-medium" },
                                  toDisplayString(__props.section ?? __props.title),
                                  1,
                                ),
                                _ctx.$slots.toolbar
                                  ? (openBlock(),
                                    createBlock(
                                      "div",
                                      {
                                        key: 0,
                                        class: "ml-auto",
                                      },
                                      [renderSlot(_ctx.$slots, "toolbar")],
                                    ))
                                  : createCommentVNode("", true),
                              ],
                            ),
                            createVNode(
                              "div",
                              { class: "@container/main flex min-w-0 flex-col gap-6 p-4 sm:p-6" },
                              [renderSlot(_ctx.$slots, "default")],
                            ),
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
                  createVNode(DashboardSidebar_default),
                  createVNode(
                    unref(SidebarInset_default),
                    { class: "min-w-0" },
                    {
                      default: withCtx(() => [
                        createVNode(
                          "header",
                          { class: "flex h-14 shrink-0 items-center gap-3 border-b px-4 sm:px-6" },
                          [
                            createVNode(
                              unref(SidebarTrigger_default),
                              {
                                "aria-label": unref(t)("Toggle navigation", "Alternar navegación"),
                              },
                              null,
                              8,
                              ["aria-label"],
                            ),
                            createVNode(unref(Separator_default), {
                              orientation: "vertical",
                              class: "data-[orientation=vertical]:h-4",
                            }),
                            createVNode(
                              "span",
                              { class: "truncate text-sm font-medium" },
                              toDisplayString(__props.section ?? __props.title),
                              1,
                            ),
                            _ctx.$slots.toolbar
                              ? (openBlock(),
                                createBlock(
                                  "div",
                                  {
                                    key: 0,
                                    class: "ml-auto",
                                  },
                                  [renderSlot(_ctx.$slots, "toolbar")],
                                ))
                              : createCommentVNode("", true),
                          ],
                        ),
                        createVNode(
                          "div",
                          { class: "@container/main flex min-w-0 flex-col gap-6 p-4 sm:p-6" },
                          [renderSlot(_ctx.$slots, "default")],
                        ),
                      ]),
                      _: 3,
                    },
                  ),
                ];
            }),
            _: 3,
          },
          _parent,
        ),
      );
      _push(`<!--]-->`);
    };
  },
});
// resources/js/pages/Workspaces/WorkspaceShell.vue
var WorkspaceShell_exports = /* @__PURE__ */ __exportAll({ default: () => WorkspaceShell_default });
var _sfc_setup = WorkspaceShell_vue_vue_type_script_setup_true_lang_default.setup;
WorkspaceShell_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
  const ssrContext = useSSRContext();
  (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
    "resources/js/pages/Workspaces/WorkspaceShell.vue",
  );
  return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var WorkspaceShell_default = WorkspaceShell_vue_vue_type_script_setup_true_lang_default;
export {
  DropdownMenuGroup_default as _,
  FieldLabel_default as a,
  DialogTitle_default as c,
  DialogContent_default as d,
  Dialog_default as f,
  DropdownMenuItem_default as g,
  DropdownMenuTrigger_default as h,
  Input_default as i,
  DialogHeader_default as l,
  Alert_default as m,
  WorkspaceShell_exports as n,
  Field_default as o,
  AlertDescription_default as p,
  CreateWorkspaceDialog_default as r,
  DialogTrigger_default as s,
  WorkspaceShell_default as t,
  DialogDescription_default as u,
  DropdownMenuContent_default as v,
  DropdownMenu_default as y,
};

//# sourceMappingURL=WorkspaceShell-QCwadQ_a.js.map
