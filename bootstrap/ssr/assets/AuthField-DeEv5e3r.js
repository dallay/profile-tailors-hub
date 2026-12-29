import {defineComponent, mergeProps, useSSRContext} from "vue";
import {ssrIncludeBooleanAttr, ssrInterpolate, ssrRenderAttr, ssrRenderAttrs,} from "vue/server-renderer";
// resources/js/components/auth/AuthField.vue?vue&type=script&setup=true&lang.ts
var AuthField_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "AuthField",
    __ssrInlineRender: true,
    props: {
        name: {},
        label: {},
        type: {},
        autofill: {},
        error: {},
        value: {},
        readonly: {type: Boolean},
    },
    setup(__props) {
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<div${ssrRenderAttrs(mergeProps({class: "grid gap-2"}, _attrs))}><label${ssrRenderAttr("for", __props.name)} class="text-sm font-medium">${ssrInterpolate(__props.label)}</label><input${ssrRenderAttr("id", __props.name)}${ssrRenderAttr("name", __props.name)}${ssrRenderAttr("type", __props.type)}${ssrRenderAttr("autocomplete", __props.autofill)}${ssrRenderAttr("defaultValue", __props.value ?? "")}${ssrIncludeBooleanAttr(__props.readonly) ? " readonly" : ""}${ssrRenderAttr("aria-invalid", __props.error ? true : void 0)}${ssrRenderAttr("aria-describedby", __props.error ? `${__props.name}-error` : void 0)} required class="h-10 w-full rounded-md border border-input bg-background px-3 text-base shadow-xs focus-visible:outline-2 focus-visible:outline-ring aria-invalid:border-destructive">`,
            );
            if (__props.error)
                _push(
                    `<p${ssrRenderAttr("id", `${__props.name}-error`)} role="alert" class="text-sm text-destructive">${ssrInterpolate(__props.error)}</p>`,
                );
            else _push(`<!---->`);
            _push(`</div>`);
        };
    },
});
// resources/js/components/auth/AuthField.vue
var _sfc_setup = AuthField_vue_vue_type_script_setup_true_lang_default.setup;
AuthField_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/auth/AuthField.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var AuthField_default = AuthField_vue_vue_type_script_setup_true_lang_default;
export {AuthField_default as t};

//# sourceMappingURL=AuthField-DeEv5e3r.js.map
