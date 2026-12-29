import {
    computed,
    createBlock,
    createCommentVNode,
    createTextVNode,
    createVNode,
    defineComponent,
    Fragment,
    mergeProps,
    nextTick,
    openBlock,
    ref,
    renderList,
    toDisplayString,
    unref,
    useSSRContext,
    vModelSelect,
    watch,
    withCtx,
    withDirectives,
} from "vue";
import {
    ssrIncludeBooleanAttr,
    ssrInterpolate,
    ssrLooseContain,
    ssrLooseEqual,
    ssrRenderAttr,
    ssrRenderAttrs,
    ssrRenderClass,
    ssrRenderComponent,
    ssrRenderList,
} from "vue/server-renderer";
import {
    ChevronDownIcon,
    ChevronFirstIcon,
    ChevronLastIcon,
    ChevronLeftIcon,
    ChevronRightIcon,
    EllipsisIcon,
    GripVerticalIcon,
    PlusIcon,
    SlidersHorizontalIcon,
    TrendingDownIcon,
    TrendingUpIcon,
} from "@lucide/vue";
import {VisArea, VisAxis, VisLine, VisXYContainer} from "@unovis/vue";
import {
    a as CardContent_default,
    i as CardDescription_default,
    n as CardHeader_default,
    o as CardAction_default,
    r as CardFooter_default,
    s as Card_default,
    t as CardTitle_default,
} from "./card-B8FGPQNu.js";
import {n as language, r as t} from "./locale-BA1VkC-f.js";
import {n as Button_default} from "./button-DRvOIy9J.js";
import {t as Badge_default} from "./badge-7rz90_qd.js";
// resources/js/lib/dashboard-chart.ts
var rangeDays = {
    "90d": 90,
    "30d": 30,
    "7d": 7,
};

function filterVisitorsByRange(points, range, referenceDate) {
    const startDate = new Date(referenceDate);
    startDate.setUTCDate(startDate.getUTCDate() - rangeDays[range]);
    return points.filter((point) => point.date >= startDate && point.date <= referenceDate);
}

// resources/js/components/dashboard/DashboardChart.vue?vue&type=script&setup=true&lang.ts
var DashboardChart_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "DashboardChart",
    __ssrInlineRender: true,
    setup(__props) {
        const visitorHistory = [
            [222, 150],
            [97, 180],
            [167, 120],
            [242, 260],
            [373, 290],
            [301, 340],
            [245, 180],
            [409, 320],
            [59, 110],
            [261, 190],
            [327, 350],
            [292, 210],
            [342, 380],
            [137, 220],
            [120, 170],
            [138, 190],
            [446, 360],
            [364, 410],
            [243, 180],
            [89, 150],
            [137, 200],
            [224, 170],
            [138, 230],
            [387, 290],
            [215, 250],
            [75, 130],
            [383, 420],
            [122, 180],
            [315, 240],
            [454, 380],
            [165, 220],
            [293, 310],
            [247, 190],
            [385, 420],
            [481, 390],
            [498, 520],
            [388, 300],
            [149, 210],
            [227, 180],
            [293, 330],
            [335, 270],
            [197, 240],
            [197, 160],
            [448, 490],
            [473, 380],
            [338, 400],
            [499, 420],
            [315, 350],
            [235, 180],
            [177, 230],
            [82, 140],
            [81, 120],
            [252, 290],
            [294, 220],
            [201, 250],
            [213, 170],
            [420, 460],
            [233, 190],
            [78, 130],
            [340, 280],
            [178, 230],
            [178, 200],
            [470, 410],
            [103, 160],
            [439, 380],
            [88, 140],
            [294, 250],
            [323, 370],
            [385, 320],
            [438, 480],
            [155, 200],
            [92, 150],
            [492, 420],
            [81, 130],
            [426, 380],
            [307, 350],
            [371, 310],
            [475, 520],
            [107, 170],
            [341, 290],
            [408, 450],
            [169, 210],
            [317, 270],
            [480, 530],
            [132, 180],
            [141, 190],
            [434, 380],
            [448, 490],
            [149, 200],
            [103, 160],
            [446, 400],
        ].map(([desktop, mobile], index) => ({
            date: new Date(Date.UTC(2024, 3, 1 + index)),
            desktop,
            mobile,
        }));
        const ranges = [
            {
                value: "90d",
                label: ["Last 3 months", "Últimos 3 meses"],
            },
            {
                value: "30d",
                label: ["Last 30 days", "Últimos 30 días"],
            },
            {
                value: "7d",
                label: ["Last 7 days", "Últimos 7 días"],
            },
        ];
        const rangeDescriptions = {
            "90d": ["3 months", "3 meses"],
            "30d": ["30 days", "30 días"],
            "7d": ["7 days", "7 días"],
        };
        const period = ref("90d");
        const referenceDate = new Date(Date.UTC(2024, 5, 30));
        const chartData = computed(() =>
            filterVisitorsByRange(visitorHistory, period.value, referenceDate),
        );
        const periodDescription = computed(() => {
            const [en, es] = rangeDescriptions[period.value];
            return t(
                `Showing total visitors for the last ${en}`,
                `Total de visitantes de los últimos ${es}`,
            );
        });
        const xTicks = computed(() => {
            if (period.value === "90d") return [0, 12, 24, 35, 47, 58, 70, 81];
            const lastIndex = chartData.value.length - 1;
            const tickCount = Math.min(7, lastIndex);
            return Array.from({length: tickCount + 1}, (_value, index) =>
                tickCount === 0 ? 0 : Math.round((index * lastIndex) / tickCount),
            );
        });
        const seriesAccessors = [getMobile, getDesktop];
        const seriesColors = ["var(--dashboard-chart-mobile)", "var(--dashboard-chart-desktop)"];
        const yTicks = [0, 150, 300, 450, 600];

        function getX(_point, index) {
            return index;
        }

        function getMobile(point) {
            return point.mobile;
        }

        function getDesktop(point) {
            return point.desktop;
        }

        function formatDate(value) {
            if (typeof value !== "number") return "";
            return (
                chartData.value[Math.round(value)]?.date?.toLocaleDateString(language.value, {
                    month: "short",
                    day: "numeric",
                    timeZone: "UTC",
                }) ?? ""
            );
        }

        function hideVisitorCount() {
            return "";
        }

        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    unref(Card_default),
                    mergeProps({class: "dashboard-chart min-w-0 min-h-[26.5rem] pt-0"}, _attrs),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    ssrRenderComponent(
                                        unref(CardHeader_default),
                                        {
                                            class:
                                                "flex items-center gap-2 border-b border-border/70 px-5 py-5 sm:flex-row sm:px-6",
                                        },
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    _push(`<div class="grid flex-1 gap-1"${_scopeId}>`);
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(CardTitle_default),
                                                            {id: "visitor-chart-title"},
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            `${ssrInterpolate(unref(t)("Area Chart - Interactive", "Gráfico de área interactivo"))}`,
                                                                        );
                                                                    else
                                                                        return [
                                                                            createTextVNode(
                                                                                toDisplayString(
                                                                                    unref(t)(
                                                                                        "Area Chart - Interactive",
                                                                                        "Gráfico de área interactivo",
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
                                                            unref(CardDescription_default),
                                                            null,
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push) _push(`${ssrInterpolate(periodDescription.value)}`);
                                                                    else
                                                                        return [
                                                                            createTextVNode(toDisplayString(periodDescription.value), 1),
                                                                        ];
                                                                }),
                                                                _: 1,
                                                            },
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
                                                    _push(
                                                        `</div><label class="sr-only" for="visitor-period"${_scopeId}>${ssrInterpolate(unref(t)("Chart range", "Rango del gráfico"))}</label><select id="visitor-period" class="h-9 w-40 rounded-lg border border-input bg-background px-3 text-sm shadow-xs outline-none focus-visible:ring-2 focus-visible:ring-ring"${_scopeId}><!--[-->`,
                                                    );
                                                    ssrRenderList(ranges, (range) => {
                                                        _push(
                                                            `<option${ssrRenderAttr("value", range.value)}${ssrIncludeBooleanAttr(Array.isArray(period.value) ? ssrLooseContain(period.value, range.value) : ssrLooseEqual(period.value, range.value)) ? " selected" : ""}${_scopeId}>${ssrInterpolate(unref(t)(...range.label))}</option>`,
                                                        );
                                                    });
                                                    _push(`<!--]--></select>`);
                                                } else
                                                    return [
                                                        createVNode("div", {class: "grid flex-1 gap-1"}, [
                                                            createVNode(
                                                                unref(CardTitle_default),
                                                                {id: "visitor-chart-title"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)(
                                                                                    "Area Chart - Interactive",
                                                                                    "Gráfico de área interactivo",
                                                                                ),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                            createVNode(unref(CardDescription_default), null, {
                                                                default: withCtx(() => [
                                                                    createTextVNode(toDisplayString(periodDescription.value), 1),
                                                                ]),
                                                                _: 1,
                                                            }),
                                                        ]),
                                                        createVNode(
                                                            "label",
                                                            {
                                                                class: "sr-only",
                                                                for: "visitor-period",
                                                            },
                                                            toDisplayString(unref(t)("Chart range", "Rango del gráfico")),
                                                            1,
                                                        ),
                                                        withDirectives(
                                                            createVNode(
                                                                "select",
                                                                {
                                                                    id: "visitor-period",
                                                                    "onUpdate:modelValue": ($event) => (period.value = $event),
                                                                    class:
                                                                        "h-9 w-40 rounded-lg border border-input bg-background px-3 text-sm shadow-xs outline-none focus-visible:ring-2 focus-visible:ring-ring",
                                                                },
                                                                [
                                                                    (openBlock(),
                                                                        createBlock(
                                                                            Fragment,
                                                                            null,
                                                                            renderList(ranges, (range) => {
                                                                                return createVNode(
                                                                                    "option",
                                                                                    {
                                                                                        key: range.value,
                                                                                        value: range.value,
                                                                                    },
                                                                                    toDisplayString(unref(t)(...range.label)),
                                                                                    9,
                                                                                    ["value"],
                                                                                );
                                                                            }),
                                                                            64,
                                                                        )),
                                                                ],
                                                                8,
                                                                ["onUpdate:modelValue"],
                                                            ),
                                                            [[vModelSelect, period.value]],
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
                                        unref(CardContent_default),
                                        {class: "relative min-w-0 px-3 pt-5 pb-4"},
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    _push(
                                                        `<figure aria-labelledby="visitor-chart-title" aria-describedby="visitor-chart-description" class="min-w-0"${_scopeId}>`,
                                                    );
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(VisXYContainer),
                                                            {
                                                                data: chartData.value,
                                                                height: 280,
                                                                margin: {
                                                                    top: 12,
                                                                    right: 8,
                                                                    bottom: 28,
                                                                    left: 10,
                                                                },
                                                                "y-domain": [0, 600],
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push) {
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(VisArea),
                                                                                {
                                                                                    x: getX,
                                                                                    y: getMobile,
                                                                                    color: seriesColors[0],
                                                                                    opacity: 0.16,
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(VisArea),
                                                                                {
                                                                                    x: getX,
                                                                                    y: getDesktop,
                                                                                    color: seriesColors[1],
                                                                                    opacity: 0.12,
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(VisLine),
                                                                                {
                                                                                    x: getX,
                                                                                    y: seriesAccessors,
                                                                                    color: seriesColors,
                                                                                    "line-width": 2,
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(VisAxis),
                                                                                {
                                                                                    type: "x",
                                                                                    "tick-values": xTicks.value,
                                                                                    "tick-format": formatDate,
                                                                                    "tick-text-color": "var(--muted-foreground)",
                                                                                    "tick-text-font-size": "11px",
                                                                                    "domain-line": false,
                                                                                    "tick-line": false,
                                                                                    "grid-line": false,
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(VisAxis),
                                                                                {
                                                                                    type: "y",
                                                                                    "tick-values": yTicks,
                                                                                    "tick-format": hideVisitorCount,
                                                                                    "tick-text-color": "transparent",
                                                                                    "domain-line": false,
                                                                                    "tick-line": false,
                                                                                    "grid-line": true,
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                    } else
                                                                        return [
                                                                            createVNode(
                                                                                unref(VisArea),
                                                                                {
                                                                                    x: getX,
                                                                                    y: getMobile,
                                                                                    color: seriesColors[0],
                                                                                    opacity: 0.16,
                                                                                },
                                                                                null,
                                                                                8,
                                                                                ["color"],
                                                                            ),
                                                                            createVNode(
                                                                                unref(VisArea),
                                                                                {
                                                                                    x: getX,
                                                                                    y: getDesktop,
                                                                                    color: seriesColors[1],
                                                                                    opacity: 0.12,
                                                                                },
                                                                                null,
                                                                                8,
                                                                                ["color"],
                                                                            ),
                                                                            createVNode(unref(VisLine), {
                                                                                x: getX,
                                                                                y: seriesAccessors,
                                                                                color: seriesColors,
                                                                                "line-width": 2,
                                                                            }),
                                                                            createVNode(
                                                                                unref(VisAxis),
                                                                                {
                                                                                    type: "x",
                                                                                    "tick-values": xTicks.value,
                                                                                    "tick-format": formatDate,
                                                                                    "tick-text-color": "var(--muted-foreground)",
                                                                                    "tick-text-font-size": "11px",
                                                                                    "domain-line": false,
                                                                                    "tick-line": false,
                                                                                    "grid-line": false,
                                                                                },
                                                                                null,
                                                                                8,
                                                                                ["tick-values"],
                                                                            ),
                                                                            createVNode(unref(VisAxis), {
                                                                                type: "y",
                                                                                "tick-values": yTicks,
                                                                                "tick-format": hideVisitorCount,
                                                                                "tick-text-color": "transparent",
                                                                                "domain-line": false,
                                                                                "tick-line": false,
                                                                                "grid-line": true,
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
                                                        `<figcaption id="visitor-chart-description" class="sr-only"${_scopeId}>${ssrInterpolate(unref(t)(`${periodDescription.value} by mobile and desktop devices. Use the range selector to change the chart.`, `${periodDescription.value} por dispositivo móvil y computadora. Usa el selector de rango para cambiar el gráfico.`))}</figcaption></figure><div class="absolute inset-x-0 bottom-6 flex items-center justify-center gap-5 text-xs" aria-hidden="true"${_scopeId}><span class="inline-flex items-center gap-2"${_scopeId}><span class="size-2 rounded-sm bg-[var(--dashboard-chart-mobile)]"${_scopeId}></span> ${ssrInterpolate(unref(t)("Mobile", "Móvil"))}</span><span class="inline-flex items-center gap-2"${_scopeId}><span class="size-2 rounded-sm bg-[var(--dashboard-chart-desktop)]"${_scopeId}></span> ${ssrInterpolate(unref(t)("Desktop", "Computadora"))}</span></div>`,
                                                    );
                                                } else
                                                    return [
                                                        createVNode(
                                                            "figure",
                                                            {
                                                                "aria-labelledby": "visitor-chart-title",
                                                                "aria-describedby": "visitor-chart-description",
                                                                class: "min-w-0",
                                                            },
                                                            [
                                                                createVNode(
                                                                    unref(VisXYContainer),
                                                                    {
                                                                        data: chartData.value,
                                                                        height: 280,
                                                                        margin: {
                                                                            top: 12,
                                                                            right: 8,
                                                                            bottom: 28,
                                                                            left: 10,
                                                                        },
                                                                        "y-domain": [0, 600],
                                                                    },
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createVNode(
                                                                                unref(VisArea),
                                                                                {
                                                                                    x: getX,
                                                                                    y: getMobile,
                                                                                    color: seriesColors[0],
                                                                                    opacity: 0.16,
                                                                                },
                                                                                null,
                                                                                8,
                                                                                ["color"],
                                                                            ),
                                                                            createVNode(
                                                                                unref(VisArea),
                                                                                {
                                                                                    x: getX,
                                                                                    y: getDesktop,
                                                                                    color: seriesColors[1],
                                                                                    opacity: 0.12,
                                                                                },
                                                                                null,
                                                                                8,
                                                                                ["color"],
                                                                            ),
                                                                            createVNode(unref(VisLine), {
                                                                                x: getX,
                                                                                y: seriesAccessors,
                                                                                color: seriesColors,
                                                                                "line-width": 2,
                                                                            }),
                                                                            createVNode(
                                                                                unref(VisAxis),
                                                                                {
                                                                                    type: "x",
                                                                                    "tick-values": xTicks.value,
                                                                                    "tick-format": formatDate,
                                                                                    "tick-text-color": "var(--muted-foreground)",
                                                                                    "tick-text-font-size": "11px",
                                                                                    "domain-line": false,
                                                                                    "tick-line": false,
                                                                                    "grid-line": false,
                                                                                },
                                                                                null,
                                                                                8,
                                                                                ["tick-values"],
                                                                            ),
                                                                            createVNode(unref(VisAxis), {
                                                                                type: "y",
                                                                                "tick-values": yTicks,
                                                                                "tick-format": hideVisitorCount,
                                                                                "tick-text-color": "transparent",
                                                                                "domain-line": false,
                                                                                "tick-line": false,
                                                                                "grid-line": true,
                                                                            }),
                                                                        ]),
                                                                        _: 1,
                                                                    },
                                                                    8,
                                                                    ["data"],
                                                                ),
                                                                createVNode(
                                                                    "figcaption",
                                                                    {
                                                                        id: "visitor-chart-description",
                                                                        class: "sr-only",
                                                                    },
                                                                    toDisplayString(
                                                                        unref(t)(
                                                                            `${periodDescription.value} by mobile and desktop devices. Use the range selector to change the chart.`,
                                                                            `${periodDescription.value} por dispositivo móvil y computadora. Usa el selector de rango para cambiar el gráfico.`,
                                                                        ),
                                                                    ),
                                                                    1,
                                                                ),
                                                            ],
                                                        ),
                                                        createVNode(
                                                            "div",
                                                            {
                                                                class:
                                                                    "absolute inset-x-0 bottom-6 flex items-center justify-center gap-5 text-xs",
                                                                "aria-hidden": "true",
                                                            },
                                                            [
                                                                createVNode("span", {class: "inline-flex items-center gap-2"}, [
                                                                    createVNode("span", {
                                                                        class: "size-2 rounded-sm bg-[var(--dashboard-chart-mobile)]",
                                                                    }),
                                                                    createTextVNode(
                                                                        " " + toDisplayString(unref(t)("Mobile", "Móvil")),
                                                                        1,
                                                                    ),
                                                                ]),
                                                                createVNode("span", {class: "inline-flex items-center gap-2"}, [
                                                                    createVNode("span", {
                                                                        class: "size-2 rounded-sm bg-[var(--dashboard-chart-desktop)]",
                                                                    }),
                                                                    createTextVNode(
                                                                        " " + toDisplayString(unref(t)("Desktop", "Computadora")),
                                                                        1,
                                                                    ),
                                                                ]),
                                                            ],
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
                                        unref(CardHeader_default),
                                        {
                                            class:
                                                "flex items-center gap-2 border-b border-border/70 px-5 py-5 sm:flex-row sm:px-6",
                                        },
                                        {
                                            default: withCtx(() => [
                                                createVNode("div", {class: "grid flex-1 gap-1"}, [
                                                    createVNode(
                                                        unref(CardTitle_default),
                                                        {id: "visitor-chart-title"},
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(
                                                                    toDisplayString(
                                                                        unref(t)(
                                                                            "Area Chart - Interactive",
                                                                            "Gráfico de área interactivo",
                                                                        ),
                                                                    ),
                                                                    1,
                                                                ),
                                                            ]),
                                                            _: 1,
                                                        },
                                                    ),
                                                    createVNode(unref(CardDescription_default), null, {
                                                        default: withCtx(() => [
                                                            createTextVNode(toDisplayString(periodDescription.value), 1),
                                                        ]),
                                                        _: 1,
                                                    }),
                                                ]),
                                                createVNode(
                                                    "label",
                                                    {
                                                        class: "sr-only",
                                                        for: "visitor-period",
                                                    },
                                                    toDisplayString(unref(t)("Chart range", "Rango del gráfico")),
                                                    1,
                                                ),
                                                withDirectives(
                                                    createVNode(
                                                        "select",
                                                        {
                                                            id: "visitor-period",
                                                            "onUpdate:modelValue": ($event) => (period.value = $event),
                                                            class:
                                                                "h-9 w-40 rounded-lg border border-input bg-background px-3 text-sm shadow-xs outline-none focus-visible:ring-2 focus-visible:ring-ring",
                                                        },
                                                        [
                                                            (openBlock(),
                                                                createBlock(
                                                                    Fragment,
                                                                    null,
                                                                    renderList(ranges, (range) => {
                                                                        return createVNode(
                                                                            "option",
                                                                            {
                                                                                key: range.value,
                                                                                value: range.value,
                                                                            },
                                                                            toDisplayString(unref(t)(...range.label)),
                                                                            9,
                                                                            ["value"],
                                                                        );
                                                                    }),
                                                                    64,
                                                                )),
                                                        ],
                                                        8,
                                                        ["onUpdate:modelValue"],
                                                    ),
                                                    [[vModelSelect, period.value]],
                                                ),
                                            ]),
                                            _: 1,
                                        },
                                    ),
                                    createVNode(
                                        unref(CardContent_default),
                                        {class: "relative min-w-0 px-3 pt-5 pb-4"},
                                        {
                                            default: withCtx(() => [
                                                createVNode(
                                                    "figure",
                                                    {
                                                        "aria-labelledby": "visitor-chart-title",
                                                        "aria-describedby": "visitor-chart-description",
                                                        class: "min-w-0",
                                                    },
                                                    [
                                                        createVNode(
                                                            unref(VisXYContainer),
                                                            {
                                                                data: chartData.value,
                                                                height: 280,
                                                                margin: {
                                                                    top: 12,
                                                                    right: 8,
                                                                    bottom: 28,
                                                                    left: 10,
                                                                },
                                                                "y-domain": [0, 600],
                                                            },
                                                            {
                                                                default: withCtx(() => [
                                                                    createVNode(
                                                                        unref(VisArea),
                                                                        {
                                                                            x: getX,
                                                                            y: getMobile,
                                                                            color: seriesColors[0],
                                                                            opacity: 0.16,
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["color"],
                                                                    ),
                                                                    createVNode(
                                                                        unref(VisArea),
                                                                        {
                                                                            x: getX,
                                                                            y: getDesktop,
                                                                            color: seriesColors[1],
                                                                            opacity: 0.12,
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["color"],
                                                                    ),
                                                                    createVNode(unref(VisLine), {
                                                                        x: getX,
                                                                        y: seriesAccessors,
                                                                        color: seriesColors,
                                                                        "line-width": 2,
                                                                    }),
                                                                    createVNode(
                                                                        unref(VisAxis),
                                                                        {
                                                                            type: "x",
                                                                            "tick-values": xTicks.value,
                                                                            "tick-format": formatDate,
                                                                            "tick-text-color": "var(--muted-foreground)",
                                                                            "tick-text-font-size": "11px",
                                                                            "domain-line": false,
                                                                            "tick-line": false,
                                                                            "grid-line": false,
                                                                        },
                                                                        null,
                                                                        8,
                                                                        ["tick-values"],
                                                                    ),
                                                                    createVNode(unref(VisAxis), {
                                                                        type: "y",
                                                                        "tick-values": yTicks,
                                                                        "tick-format": hideVisitorCount,
                                                                        "tick-text-color": "transparent",
                                                                        "domain-line": false,
                                                                        "tick-line": false,
                                                                        "grid-line": true,
                                                                    }),
                                                                ]),
                                                                _: 1,
                                                            },
                                                            8,
                                                            ["data"],
                                                        ),
                                                        createVNode(
                                                            "figcaption",
                                                            {
                                                                id: "visitor-chart-description",
                                                                class: "sr-only",
                                                            },
                                                            toDisplayString(
                                                                unref(t)(
                                                                    `${periodDescription.value} by mobile and desktop devices. Use the range selector to change the chart.`,
                                                                    `${periodDescription.value} por dispositivo móvil y computadora. Usa el selector de rango para cambiar el gráfico.`,
                                                                ),
                                                            ),
                                                            1,
                                                        ),
                                                    ],
                                                ),
                                                createVNode(
                                                    "div",
                                                    {
                                                        class:
                                                            "absolute inset-x-0 bottom-6 flex items-center justify-center gap-5 text-xs",
                                                        "aria-hidden": "true",
                                                    },
                                                    [
                                                        createVNode("span", {class: "inline-flex items-center gap-2"}, [
                                                            createVNode("span", {
                                                                class: "size-2 rounded-sm bg-[var(--dashboard-chart-mobile)]",
                                                            }),
                                                            createTextVNode(
                                                                " " + toDisplayString(unref(t)("Mobile", "Móvil")),
                                                                1,
                                                            ),
                                                        ]),
                                                        createVNode("span", {class: "inline-flex items-center gap-2"}, [
                                                            createVNode("span", {
                                                                class: "size-2 rounded-sm bg-[var(--dashboard-chart-desktop)]",
                                                            }),
                                                            createTextVNode(
                                                                " " + toDisplayString(unref(t)("Desktop", "Computadora")),
                                                                1,
                                                            ),
                                                        ]),
                                                    ],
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
// resources/js/components/dashboard/DashboardChart.vue
var _sfc_setup$2 = DashboardChart_vue_vue_type_script_setup_true_lang_default.setup;
DashboardChart_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/dashboard/DashboardChart.vue",
    );
    return _sfc_setup$2 ? _sfc_setup$2(props, ctx) : void 0;
};
var DashboardChart_default = DashboardChart_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/dashboard/DashboardTable.vue?vue&type=script&setup=true&lang.ts
var DashboardTable_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "DashboardTable",
    __ssrInlineRender: true,
    setup(__props, {expose: __expose}) {
        const tableViews = [
            {label: "Outline"},
            {label: "Past Performance"},
            {
                label: "Key Personnel",
                count: 3,
            },
            {
                label: "Focus Documents",
                count: 2,
            },
        ];
        const textLabels = {
            Accessibility: ["Accessibility", "Accesibilidad"],
            "Advanced Algorithms and Machine Learning": [
                "Advanced Algorithms and Machine Learning",
                "Algoritmos avanzados y aprendizaje automático",
            ],
            Appendix: ["Appendix", "Apéndice"],
            "Appendix A": ["Appendix A", "Apéndice A"],
            "Appendix B": ["Appendix B", "Apéndice B"],
            "Assign reviewer": ["Assign reviewer", "Asignar revisor"],
            "Add Section": ["Add Section", "Añadir sección"],
            "Cover page": ["Cover page", "Portada"],
            "Cost Proposal": ["Cost Proposal", "Propuesta de costos"],
            Capabilities: ["Capabilities", "Capacidades"],
            Conclusion: ["Conclusion", "Conclusión"],
            "Data Migration": ["Data Migration", "Migración de datos"],
            "Deployment Plan": ["Deployment Plan", "Plan de despliegue"],
            Design: ["Design", "Diseño"],
            Done: ["Done", "Completado"],
            "Document sections table. Scroll horizontally to view all columns.": [
                "Document sections table. Scroll horizontally to view all columns.",
                "Tabla de secciones del documento. Desplázate horizontalmente para ver todas las columnas.",
            ],
            "Document sections, their status, targets, limits, and reviewers": [
                "Document sections, their status, targets, limits, and reviewers",
                "Secciones del documento, estado, objetivos, límites y revisores",
            ],
            "Duplicate section": ["Duplicate section", "Duplicar sección"],
            "Executive summary": ["Executive summary", "Resumen ejecutivo"],
            "Focus Documents": ["Focus Documents", "Documentos prioritarios"],
            Glossary: ["Glossary", "Glosario"],
            Header: ["Header", "Encabezado"],
            "In Process": ["In Process", "En proceso"],
            "Innovation and Advantages": ["Innovation and Advantages", "Innovación y ventajas"],
            "Integration with existing systems": [
                "Integration with existing systems",
                "Integración con sistemas existentes",
            ],
            "Key Personnel": ["Key Personnel", "Personal clave"],
            Limit: ["Limit", "Límite"],
            "New section": ["New section", "Nueva sección"],
            Narrative: ["Narrative", "Narrativa"],
            "No document sections found.": [
                "No document sections found.",
                "No se encontraron secciones del documento.",
            ],
            Outline: ["Outline", "Esquema"],
            "Past Performance": ["Past Performance", "Experiencia previa"],
            "Product Roadmap": ["Product Roadmap", "Hoja de ruta del producto"],
            "Quality Assurance Plan": ["Quality Assurance Plan", "Plan de garantía de calidad"],
            References: ["References", "Referencias"],
            Reviewer: ["Reviewer", "Revisor"],
            "Risk Management": ["Risk Management", "Gestión de riesgos"],
            "Section Type": ["Section Type", "Tipo de sección"],
            "Security and Compliance": ["Security and Compliance", "Seguridad y cumplimiento"],
            "Service Level Agreement": ["Service Level Agreement", "Acuerdo de nivel de servicio"],
            Status: ["Status", "Estado"],
            "Table of contents": ["Table of contents", "Tabla de contenido"],
            Target: ["Target", "Objetivo"],
            "Technical approach": ["Technical approach", "Enfoque técnico"],
            "Technical content": ["Technical content", "Contenido técnico"],
            "Testing Strategy": ["Testing Strategy", "Estrategia de pruebas"],
            "Training and Support": ["Training and Support", "Capacitación y soporte"],
            "Evaluation Criteria": ["Evaluation Criteria", "Criterios de evaluación"],
            "Implementation Schedule": ["Implementation Schedule", "Cronograma de implementación"],
            "Overview of EMR's Innovative Solutions": [
                "Overview of EMR's Innovative Solutions",
                "Resumen de las soluciones innovadoras de EMR",
            ],
        };

        function localizedText(value) {
            const copy = value.endsWith(" copy");
            const base = copy ? value.slice(0, -5) : value;
            const translation = textLabels[base];
            if (!translation) return value;
            return copy ? t(`${translation[0]} copy`, `${translation[1]} copia`) : t(...translation);
        }

        const columns = [
            {
                key: "header",
                label: "Header",
            },
            {
                key: "sectionType",
                label: "Section Type",
            },
            {
                key: "status",
                label: "Status",
            },
            {
                key: "target",
                label: "Target",
            },
            {
                key: "limit",
                label: "Limit",
            },
            {
                key: "reviewer",
                label: "Reviewer",
            },
        ];
        const reviewers = ["Eddie Lake", "Jamik Tashpulatov", "Nadia Patel", "Assign reviewer"];
        const rows = ref([
            {
                id: 1,
                header: "Cover page",
                sectionType: "Cover page",
                status: "In Process",
                target: 18,
                limit: 5,
                reviewer: "Eddie Lake",
            },
            {
                id: 2,
                header: "Table of contents",
                sectionType: "Table of contents",
                status: "Done",
                target: 29,
                limit: 24,
                reviewer: "Eddie Lake",
            },
            {
                id: 3,
                header: "Executive summary",
                sectionType: "Narrative",
                status: "Done",
                target: 10,
                limit: 13,
                reviewer: "Eddie Lake",
            },
            {
                id: 4,
                header: "Technical approach",
                sectionType: "Narrative",
                status: "Done",
                target: 27,
                limit: 23,
                reviewer: "Jamik Tashpulatov",
            },
            {
                id: 5,
                header: "Design",
                sectionType: "Narrative",
                status: "In Process",
                target: 2,
                limit: 16,
                reviewer: "Jamik Tashpulatov",
            },
            {
                id: 6,
                header: "Capabilities",
                sectionType: "Narrative",
                status: "In Process",
                target: 20,
                limit: 8,
                reviewer: "Jamik Tashpulatov",
            },
            {
                id: 7,
                header: "Integration with existing systems",
                sectionType: "Narrative",
                status: "In Process",
                target: 19,
                limit: 21,
                reviewer: "Jamik Tashpulatov",
            },
            {
                id: 8,
                header: "Innovation and Advantages",
                sectionType: "Narrative",
                status: "Done",
                target: 25,
                limit: 26,
                reviewer: "Assign reviewer",
            },
            {
                id: 9,
                header: "Overview of EMR's Innovative Solutions",
                sectionType: "Technical content",
                status: "Done",
                target: 7,
                limit: 23,
                reviewer: "Assign reviewer",
            },
            {
                id: 10,
                header: "Advanced Algorithms and Machine Learning",
                sectionType: "Narrative",
                status: "Done",
                target: 30,
                limit: 28,
                reviewer: "Assign reviewer",
            },
            {
                id: 11,
                header: "Past Performance",
                sectionType: "Narrative",
                status: "In Process",
                target: 22,
                limit: 25,
                reviewer: "Nadia Patel",
            },
            {
                id: 12,
                header: "Key Personnel",
                sectionType: "Technical content",
                status: "Done",
                target: 12,
                limit: 18,
                reviewer: "Nadia Patel",
            },
            {
                id: 13,
                header: "Quality Assurance Plan",
                sectionType: "Narrative",
                status: "In Process",
                target: 16,
                limit: 20,
                reviewer: "Assign reviewer",
            },
            {
                id: 14,
                header: "Security and Compliance",
                sectionType: "Technical content",
                status: "Done",
                target: 24,
                limit: 26,
                reviewer: "Eddie Lake",
            },
            {
                id: 15,
                header: "Implementation Schedule",
                sectionType: "Narrative",
                status: "In Process",
                target: 14,
                limit: 19,
                reviewer: "Jamik Tashpulatov",
            },
            {
                id: 16,
                header: "Risk Management",
                sectionType: "Narrative",
                status: "Done",
                target: 11,
                limit: 15,
                reviewer: "Assign reviewer",
            },
            {
                id: 17,
                header: "Training and Support",
                sectionType: "Narrative",
                status: "In Process",
                target: 9,
                limit: 12,
                reviewer: "Nadia Patel",
            },
            {
                id: 18,
                header: "Data Migration",
                sectionType: "Technical content",
                status: "Done",
                target: 21,
                limit: 24,
                reviewer: "Eddie Lake",
            },
            {
                id: 19,
                header: "Service Level Agreement",
                sectionType: "Narrative",
                status: "Done",
                target: 8,
                limit: 10,
                reviewer: "Assign reviewer",
            },
            {
                id: 20,
                header: "Accessibility",
                sectionType: "Technical content",
                status: "In Process",
                target: 17,
                limit: 22,
                reviewer: "Jamik Tashpulatov",
            },
            {
                id: 21,
                header: "Evaluation Criteria",
                sectionType: "Narrative",
                status: "Done",
                target: 13,
                limit: 16,
                reviewer: "Nadia Patel",
            },
            {
                id: 22,
                header: "Cost Proposal",
                sectionType: "Narrative",
                status: "In Process",
                target: 23,
                limit: 28,
                reviewer: "Assign reviewer",
            },
            {
                id: 23,
                header: "Appendix A",
                sectionType: "Appendix",
                status: "Done",
                target: 5,
                limit: 8,
                reviewer: "Eddie Lake",
            },
            {
                id: 24,
                header: "Appendix B",
                sectionType: "Appendix",
                status: "In Process",
                target: 6,
                limit: 9,
                reviewer: "Assign reviewer",
            },
            {
                id: 25,
                header: "Glossary",
                sectionType: "Appendix",
                status: "Done",
                target: 4,
                limit: 6,
                reviewer: "Nadia Patel",
            },
            {
                id: 26,
                header: "References",
                sectionType: "Appendix",
                status: "Done",
                target: 7,
                limit: 11,
                reviewer: "Eddie Lake",
            },
            {
                id: 27,
                header: "Product Roadmap",
                sectionType: "Technical content",
                status: "In Process",
                target: 18,
                limit: 20,
                reviewer: "Jamik Tashpulatov",
            },
            {
                id: 28,
                header: "Testing Strategy",
                sectionType: "Narrative",
                status: "Done",
                target: 15,
                limit: 19,
                reviewer: "Nadia Patel",
            },
            {
                id: 29,
                header: "Deployment Plan",
                sectionType: "Technical content",
                status: "In Process",
                target: 12,
                limit: 16,
                reviewer: "Assign reviewer",
            },
            {
                id: 30,
                header: "Conclusion",
                sectionType: "Narrative",
                status: "Done",
                target: 6,
                limit: 8,
                reviewer: "Eddie Lake",
            },
        ]);
        const activeView = ref("Outline");
        const customizeOpen = ref(false);
        const page = ref(1);
        const pageSize = ref(10);
        const selectedIds = ref([]);
        const openRowActions = ref(null);
        const visibleColumns = ref(columns.map((column) => column.key));
        const filteredRows = computed(() => {
            return rows.value.filter((row) => {
                return (
                    activeView.value === "Outline" ||
                    (activeView.value === "Past Performance" &&
                        row.header.toLowerCase().includes("performance")) ||
                    (activeView.value === "Key Personnel" && row.reviewer !== "Assign reviewer") ||
                    (activeView.value === "Focus Documents" &&
                        ["Innovation and Advantages", "Overview of EMR's Innovative Solutions"].includes(
                            row.header,
                        ))
                );
            });
        });
        const pageCount = computed(() =>
            Math.max(1, Math.ceil(filteredRows.value.length / pageSize.value)),
        );
        const pageRows = computed(() =>
            filteredRows.value.slice((page.value - 1) * pageSize.value, page.value * pageSize.value),
        );
        const pageSelectedCount = computed(
            () => pageRows.value.filter((row) => selectedIds.value.includes(row.id)).length,
        );
        const allPageRowsSelected = computed(
            () => pageRows.value.length > 0 && pageSelectedCount.value === pageRows.value.length,
        );
        const somePageRowsSelected = computed(
            () => pageSelectedCount.value > 0 && !allPageRowsSelected.value,
        );
        const selectionSummary = computed(() =>
            t(
                `${selectedIds.value.length} of ${rows.value.length} row(s) selected.`,
                `${selectedIds.value.length} de ${rows.value.length} filas seleccionadas.`,
            ),
        );
        const columnSpan = computed(() => visibleColumns.value.length + 3);
        watch([activeView, pageSize], () => {
            page.value = 1;
        });
        watch(pageCount, (count) => {
            if (page.value > count) page.value = count;
        });

        function toggleRow(rowId) {
            selectedIds.value = selectedIds.value.includes(rowId)
                ? selectedIds.value.filter((selectedId) => selectedId !== rowId)
                : [...selectedIds.value, rowId];
        }

        function togglePageRows() {
            const pageIds = pageRows.value.map((row) => row.id);
            selectedIds.value = allPageRowsSelected.value
                ? selectedIds.value.filter((selectedId) => !pageIds.includes(selectedId))
                : [.../* @__PURE__ */ new Set([...selectedIds.value, ...pageIds])];
        }

        function toggleColumn(column) {
            visibleColumns.value = visibleColumns.value.includes(column)
                ? visibleColumns.value.filter((visibleColumn) => visibleColumn !== column)
                : [...visibleColumns.value, column];
        }

        async function addSection() {
            const nextId = Math.max(0, ...rows.value.map((row) => row.id)) + 1;
            rows.value = [
                ...rows.value,
                {
                    id: nextId,
                    header: "New section",
                    sectionType: "Narrative",
                    status: "In Process",
                    target: 0,
                    limit: 0,
                    reviewer: "Assign reviewer",
                },
            ];
            activeView.value = "Outline";
            await nextTick();
            page.value = pageCount.value;
        }

        async function duplicateSection(row) {
            const copy = {
                ...row,
                id: Math.max(...rows.value.map((currentRow) => currentRow.id)) + 1,
                header: `${row.header} copy`,
            };
            rows.value = [...rows.value, copy];
            activeView.value = "Outline";
            openRowActions.value = null;
            await nextTick();
            page.value = pageCount.value;
        }

        function removeSection(rowId) {
            rows.value = rows.value.filter((row) => row.id !== rowId);
            selectedIds.value = selectedIds.value.filter((selectedId) => selectedId !== rowId);
            openRowActions.value = null;
        }

        function closeActionsWhenFocusLeaves(event) {
            if (!event.currentTarget.contains(event.relatedTarget)) openRowActions.value = null;
        }

        __expose({addSection});
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                ssrRenderComponent(
                    unref(Card_default),
                    mergeProps(
                        {
                            id: "document-table",
                            class: "min-w-0 gap-0 pt-0",
                        },
                        _attrs,
                    ),
                    {
                        default: withCtx((_, _push, _parent, _scopeId) => {
                            if (_push) {
                                _push(
                                    ssrRenderComponent(
                                        unref(CardHeader_default),
                                        {class: "gap-4 px-0 pt-0 pb-5"},
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    _push(
                                                        `<div class="flex flex-wrap items-center justify-between gap-3"${_scopeId}><div class="inline-flex min-w-0 flex-wrap items-center gap-1 rounded-lg bg-muted p-1"${_scopeId}><!--[-->`,
                                                    );
                                                    ssrRenderList(tableViews, (view) => {
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(Button_default),
                                                                {
                                                                    key: view.label,
                                                                    variant: activeView.value === view.label ? "outline" : "ghost",
                                                                    size: "sm",
                                                                    class: "h-8 px-3 text-xs",
                                                                    "aria-pressed": activeView.value === view.label,
                                                                    onClick: ($event) => (activeView.value = view.label),
                                                                },
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) {
                                                                            _push(`${ssrInterpolate(localizedText(view.label))} `);
                                                                            if (view.count)
                                                                                _push(
                                                                                    `<span class="ml-1 rounded-md bg-muted px-1.5 py-0.5 text-xs text-muted-foreground"${_scopeId}>${ssrInterpolate(view.count)}</span>`,
                                                                                );
                                                                            else _push(`<!---->`);
                                                                        } else
                                                                            return [
                                                                                createTextVNode(
                                                                                    toDisplayString(localizedText(view.label)) + " ",
                                                                                    1,
                                                                                ),
                                                                                view.count
                                                                                    ? (openBlock(),
                                                                                        createBlock(
                                                                                            "span",
                                                                                            {
                                                                                                key: 0,
                                                                                                class:
                                                                                                    "ml-1 rounded-md bg-muted px-1.5 py-0.5 text-xs text-muted-foreground",
                                                                                            },
                                                                                            toDisplayString(view.count),
                                                                                            1,
                                                                                        ))
                                                                                    : createCommentVNode("", true),
                                                                            ];
                                                                    }),
                                                                    _: 2,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                    });
                                                    _push(
                                                        `<!--]--></div><div class="flex flex-wrap items-center gap-2"${_scopeId}><div class="relative"${_scopeId}>`,
                                                    );
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(Button_default),
                                                            {
                                                                variant: "outline",
                                                                size: "sm",
                                                                "aria-expanded": customizeOpen.value,
                                                                "aria-controls": "column-visibility",
                                                                onClick: ($event) => (customizeOpen.value = !customizeOpen.value),
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push) {
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(SlidersHorizontalIcon),
                                                                                {
                                                                                    "data-icon": "inline-start",
                                                                                    "aria-hidden": "true",
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                        _push(
                                                                            ` ${ssrInterpolate(unref(t)("Customize Columns", "Personalizar columnas"))} `,
                                                                        );
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(ChevronDownIcon),
                                                                                {
                                                                                    "data-icon": "inline-end",
                                                                                    "aria-hidden": "true",
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                    } else
                                                                        return [
                                                                            createVNode(unref(SlidersHorizontalIcon), {
                                                                                "data-icon": "inline-start",
                                                                                "aria-hidden": "true",
                                                                            }),
                                                                            createTextVNode(
                                                                                " " +
                                                                                toDisplayString(
                                                                                    unref(t)("Customize Columns", "Personalizar columnas"),
                                                                                ) +
                                                                                " ",
                                                                                1,
                                                                            ),
                                                                            createVNode(unref(ChevronDownIcon), {
                                                                                "data-icon": "inline-end",
                                                                                "aria-hidden": "true",
                                                                            }),
                                                                        ];
                                                                }),
                                                                _: 1,
                                                            },
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
                                                    if (customizeOpen.value) {
                                                        _push(
                                                            `<fieldset id="column-visibility" class="absolute right-0 z-20 mt-2 grid w-56 gap-2 rounded-lg border border-border bg-popover p-3 text-popover-foreground shadow-lg"${_scopeId}><legend class="px-1 text-sm font-medium"${_scopeId}>${ssrInterpolate(unref(t)("Visible columns", "Columnas visibles"))}</legend><!--[-->`,
                                                        );
                                                        ssrRenderList(columns, (column) => {
                                                            _push(
                                                                `<label class="flex min-h-9 items-center gap-2 text-sm"${_scopeId}><input type="checkbox"${ssrIncludeBooleanAttr(visibleColumns.value.includes(column.key)) ? " checked" : ""}${ssrRenderAttr("aria-label", unref(t)("Show ", "Mostrar ") + localizedText(column.label) + unref(t)(" column", " columna"))} class="size-4 accent-primary"${_scopeId}> ${ssrInterpolate(localizedText(column.label))}</label>`,
                                                            );
                                                        });
                                                        _push(`<!--]--></fieldset>`);
                                                    } else _push(`<!---->`);
                                                    _push(`</div>`);
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(Button_default),
                                                            {
                                                                variant: "outline",
                                                                size: "sm",
                                                                onClick: addSection,
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push) {
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(PlusIcon),
                                                                                {
                                                                                    "data-icon": "inline-start",
                                                                                    "aria-hidden": "true",
                                                                                },
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                        _push(
                                                                            ` ${ssrInterpolate(unref(t)("Add Section", "Añadir sección"))}`,
                                                                        );
                                                                    } else
                                                                        return [
                                                                            createVNode(unref(PlusIcon), {
                                                                                "data-icon": "inline-start",
                                                                                "aria-hidden": "true",
                                                                            }),
                                                                            createTextVNode(
                                                                                " " +
                                                                                toDisplayString(
                                                                                    unref(t)("Add Section", "Añadir sección"),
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
                                                    _push(`</div></div>`);
                                                } else
                                                    return [
                                                        createVNode(
                                                            "div",
                                                            {class: "flex flex-wrap items-center justify-between gap-3"},
                                                            [
                                                                createVNode(
                                                                    "div",
                                                                    {
                                                                        class:
                                                                            "inline-flex min-w-0 flex-wrap items-center gap-1 rounded-lg bg-muted p-1",
                                                                    },
                                                                    [
                                                                        (openBlock(),
                                                                            createBlock(
                                                                                Fragment,
                                                                                null,
                                                                                renderList(tableViews, (view) => {
                                                                                    return createVNode(
                                                                                        unref(Button_default),
                                                                                        {
                                                                                            key: view.label,
                                                                                            variant:
                                                                                                activeView.value === view.label ? "outline" : "ghost",
                                                                                            size: "sm",
                                                                                            class: "h-8 px-3 text-xs",
                                                                                            "aria-pressed": activeView.value === view.label,
                                                                                            onClick: ($event) => (activeView.value = view.label),
                                                                                        },
                                                                                        {
                                                                                            default: withCtx(() => [
                                                                                                createTextVNode(
                                                                                                    toDisplayString(localizedText(view.label)) + " ",
                                                                                                    1,
                                                                                                ),
                                                                                                view.count
                                                                                                    ? (openBlock(),
                                                                                                        createBlock(
                                                                                                            "span",
                                                                                                            {
                                                                                                                key: 0,
                                                                                                                class:
                                                                                                                    "ml-1 rounded-md bg-muted px-1.5 py-0.5 text-xs text-muted-foreground",
                                                                                                            },
                                                                                                            toDisplayString(view.count),
                                                                                                            1,
                                                                                                        ))
                                                                                                    : createCommentVNode("", true),
                                                                                            ]),
                                                                                            _: 2,
                                                                                        },
                                                                                        1032,
                                                                                        ["variant", "aria-pressed", "onClick"],
                                                                                    );
                                                                                }),
                                                                                64,
                                                                            )),
                                                                    ],
                                                                ),
                                                                createVNode("div", {class: "flex flex-wrap items-center gap-2"}, [
                                                                    createVNode("div", {class: "relative"}, [
                                                                        createVNode(
                                                                            unref(Button_default),
                                                                            {
                                                                                variant: "outline",
                                                                                size: "sm",
                                                                                "aria-expanded": customizeOpen.value,
                                                                                "aria-controls": "column-visibility",
                                                                                onClick: ($event) =>
                                                                                    (customizeOpen.value = !customizeOpen.value),
                                                                            },
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    createVNode(unref(SlidersHorizontalIcon), {
                                                                                        "data-icon": "inline-start",
                                                                                        "aria-hidden": "true",
                                                                                    }),
                                                                                    createTextVNode(
                                                                                        " " +
                                                                                        toDisplayString(
                                                                                            unref(t)(
                                                                                                "Customize Columns",
                                                                                                "Personalizar columnas",
                                                                                            ),
                                                                                        ) +
                                                                                        " ",
                                                                                        1,
                                                                                    ),
                                                                                    createVNode(unref(ChevronDownIcon), {
                                                                                        "data-icon": "inline-end",
                                                                                        "aria-hidden": "true",
                                                                                    }),
                                                                                ]),
                                                                                _: 1,
                                                                            },
                                                                            8,
                                                                            ["aria-expanded", "onClick"],
                                                                        ),
                                                                        customizeOpen.value
                                                                            ? (openBlock(),
                                                                                createBlock(
                                                                                    "fieldset",
                                                                                    {
                                                                                        key: 0,
                                                                                        id: "column-visibility",
                                                                                        class:
                                                                                            "absolute right-0 z-20 mt-2 grid w-56 gap-2 rounded-lg border border-border bg-popover p-3 text-popover-foreground shadow-lg",
                                                                                    },
                                                                                    [
                                                                                        createVNode(
                                                                                            "legend",
                                                                                            {class: "px-1 text-sm font-medium"},
                                                                                            toDisplayString(
                                                                                                unref(t)("Visible columns", "Columnas visibles"),
                                                                                            ),
                                                                                            1,
                                                                                        ),
                                                                                        (openBlock(),
                                                                                            createBlock(
                                                                                                Fragment,
                                                                                                null,
                                                                                                renderList(columns, (column) => {
                                                                                                    return createVNode(
                                                                                                        "label",
                                                                                                        {
                                                                                                            key: column.key,
                                                                                                            class:
                                                                                                                "flex min-h-9 items-center gap-2 text-sm",
                                                                                                        },
                                                                                                        [
                                                                                                            createVNode(
                                                                                                                "input",
                                                                                                                {
                                                                                                                    type: "checkbox",
                                                                                                                    checked: visibleColumns.value.includes(
                                                                                                                        column.key,
                                                                                                                    ),
                                                                                                                    "aria-label":
                                                                                                                        unref(t)("Show ", "Mostrar ") +
                                                                                                                        localizedText(column.label) +
                                                                                                                        unref(t)(" column", " columna"),
                                                                                                                    class: "size-4 accent-primary",
                                                                                                                    onChange: ($event) =>
                                                                                                                        toggleColumn(column.key),
                                                                                                                },
                                                                                                                null,
                                                                                                                40,
                                                                                                                ["checked", "aria-label", "onChange"],
                                                                                                            ),
                                                                                                            createTextVNode(
                                                                                                                " " +
                                                                                                                toDisplayString(
                                                                                                                    localizedText(column.label),
                                                                                                                ),
                                                                                                                1,
                                                                                                            ),
                                                                                                        ],
                                                                                                    );
                                                                                                }),
                                                                                                64,
                                                                                            )),
                                                                                    ],
                                                                                ))
                                                                            : createCommentVNode("", true),
                                                                    ]),
                                                                    createVNode(
                                                                        unref(Button_default),
                                                                        {
                                                                            variant: "outline",
                                                                            size: "sm",
                                                                            onClick: addSection,
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(PlusIcon), {
                                                                                    "data-icon": "inline-start",
                                                                                    "aria-hidden": "true",
                                                                                }),
                                                                                createTextVNode(
                                                                                    " " +
                                                                                    toDisplayString(
                                                                                        unref(t)("Add Section", "Añadir sección"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                    ),
                                                                ]),
                                                            ],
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
                                        unref(CardContent_default),
                                        {class: "min-w-0 gap-0 px-0 pb-0"},
                                        {
                                            default: withCtx((_, _push, _parent, _scopeId) => {
                                                if (_push) {
                                                    _push(
                                                        `<div tabindex="0" role="region"${ssrRenderAttr("aria-label", localizedText("Document sections table. Scroll horizontally to view all columns."))} class="max-w-full overflow-x-auto outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"${_scopeId}><table class="w-full min-w-[820px] border-collapse text-sm"${_scopeId}><caption class="sr-only"${_scopeId}>${ssrInterpolate(localizedText("Document sections, their status, targets, limits, and reviewers"))}</caption><thead class="bg-muted/40 text-left text-xs text-muted-foreground"${_scopeId}><tr class="border-y border-border"${_scopeId}><th scope="col" class="w-10 px-4 py-2.5"${_scopeId}><input type="checkbox"${ssrRenderAttr("aria-label", unref(t)("Select all rows on this page", "Seleccionar todas las filas de esta página"))}${ssrIncludeBooleanAttr(allPageRowsSelected.value) ? " checked" : ""}${ssrRenderAttr("indeterminate", somePageRowsSelected.value)} class="size-4 accent-primary"${_scopeId}></th><th scope="col" class="w-8 px-1 py-2.5"${_scopeId}><span class="sr-only"${_scopeId}>${ssrInterpolate(unref(t)("Reorder", "Reordenar"))}</span></th>`,
                                                    );
                                                    if (visibleColumns.value.includes("header"))
                                                        _push(
                                                            `<th scope="col" class="min-w-64 px-3 py-2.5 font-medium"${_scopeId}>${ssrInterpolate(localizedText("Header"))}</th>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    if (visibleColumns.value.includes("sectionType"))
                                                        _push(
                                                            `<th scope="col" class="min-w-40 px-3 py-2.5 font-medium"${_scopeId}>${ssrInterpolate(localizedText("Section Type"))}</th>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    if (visibleColumns.value.includes("status"))
                                                        _push(
                                                            `<th scope="col" class="min-w-32 px-3 py-2.5 font-medium"${_scopeId}>${ssrInterpolate(localizedText("Status"))}</th>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    if (visibleColumns.value.includes("target"))
                                                        _push(
                                                            `<th scope="col" class="w-24 px-3 py-2.5 text-right font-medium"${_scopeId}>${ssrInterpolate(localizedText("Target"))}</th>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    if (visibleColumns.value.includes("limit"))
                                                        _push(
                                                            `<th scope="col" class="w-24 px-3 py-2.5 text-right font-medium"${_scopeId}>${ssrInterpolate(localizedText("Limit"))}</th>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    if (visibleColumns.value.includes("reviewer"))
                                                        _push(
                                                            `<th scope="col" class="min-w-48 px-3 py-2.5 font-medium"${_scopeId}>${ssrInterpolate(localizedText("Reviewer"))}</th>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    _push(
                                                        `<th scope="col" class="w-12 px-3 py-2.5"${_scopeId}><span class="sr-only"${_scopeId}>${ssrInterpolate(unref(t)("Actions", "Acciones"))}</span></th></tr></thead><tbody${_scopeId}><!--[-->`,
                                                    );
                                                    ssrRenderList(pageRows.value, (row) => {
                                                        _push(
                                                            `<tr class="border-b border-border/70 last:border-0 hover:bg-muted/30"${_scopeId}><td class="px-4 py-2.5"${_scopeId}><input type="checkbox"${ssrIncludeBooleanAttr(selectedIds.value.includes(row.id)) ? " checked" : ""}${ssrRenderAttr("aria-label", unref(t)("Select ", "Seleccionar ") + localizedText(row.header))} class="size-4 accent-primary"${_scopeId}></td><td class="px-1 py-2.5 text-muted-foreground"${_scopeId}>`,
                                                        );
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(GripVerticalIcon),
                                                                {
                                                                    class: "size-4",
                                                                    "aria-hidden": "true",
                                                                },
                                                                null,
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                        _push(`</td>`);
                                                        if (visibleColumns.value.includes("header"))
                                                            _push(
                                                                `<th scope="row" class="max-w-72 px-3 py-2.5 text-left font-medium"${_scopeId}><span class="block truncate"${_scopeId}>${ssrInterpolate(localizedText(row.header))}</span></th>`,
                                                            );
                                                        else _push(`<!---->`);
                                                        if (visibleColumns.value.includes("sectionType"))
                                                            _push(
                                                                `<td class="px-3 py-2.5 text-muted-foreground"${_scopeId}>${ssrInterpolate(localizedText(row.sectionType))}</td>`,
                                                            );
                                                        else _push(`<!---->`);
                                                        if (visibleColumns.value.includes("status"))
                                                            _push(
                                                                `<td class="px-3 py-2.5"${_scopeId}><span class="${ssrRenderClass([row.status === "Done" ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300" : "border-border bg-muted/50 text-muted-foreground", "inline-flex min-h-6 items-center gap-1.5 rounded-md border px-2 text-xs"])}"${_scopeId}><span class="${ssrRenderClass([row.status === "Done" ? "bg-emerald-600 dark:bg-emerald-400" : "bg-muted-foreground", "size-1.5 rounded-full"])}"${_scopeId}></span> ${ssrInterpolate(localizedText(row.status))}</span></td>`,
                                                            );
                                                        else _push(`<!---->`);
                                                        if (visibleColumns.value.includes("target"))
                                                            _push(
                                                                `<td class="px-3 py-2.5 text-right tabular-nums"${_scopeId}>${ssrInterpolate(row.target)}</td>`,
                                                            );
                                                        else _push(`<!---->`);
                                                        if (visibleColumns.value.includes("limit"))
                                                            _push(
                                                                `<td class="px-3 py-2.5 text-right tabular-nums"${_scopeId}>${ssrInterpolate(row.limit)}</td>`,
                                                            );
                                                        else _push(`<!---->`);
                                                        if (visibleColumns.value.includes("reviewer")) {
                                                            _push(
                                                                `<td class="px-3 py-2.5"${_scopeId}><select${ssrRenderAttr("aria-label", unref(t)("Reviewer for ", "Revisor de ") + localizedText(row.header))} class="h-8 max-w-44 rounded-md border border-transparent bg-transparent px-2 text-sm outline-none hover:border-input focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring"${_scopeId}><!--[-->`,
                                                            );
                                                            ssrRenderList(reviewers, (reviewer) => {
                                                                _push(
                                                                    `<option${ssrRenderAttr("value", reviewer)}${ssrIncludeBooleanAttr(Array.isArray(row.reviewer) ? ssrLooseContain(row.reviewer, reviewer) : ssrLooseEqual(row.reviewer, reviewer)) ? " selected" : ""}${_scopeId}>${ssrInterpolate(localizedText(reviewer))}</option>`,
                                                                );
                                                            });
                                                            _push(`<!--]--></select></td>`);
                                                        } else _push(`<!---->`);
                                                        _push(`<td class="relative px-3 py-2.5"${_scopeId}>`);
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(Button_default),
                                                                {
                                                                    variant: "ghost",
                                                                    size: "icon-sm",
                                                                    "aria-label":
                                                                        unref(t)("Open actions for ", "Abrir acciones para ") +
                                                                        localizedText(row.header),
                                                                    "aria-expanded": openRowActions.value === row.id,
                                                                    onClick: ($event) =>
                                                                        (openRowActions.value =
                                                                            openRowActions.value === row.id ? null : row.id),
                                                                },
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push)
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(EllipsisIcon),
                                                                                    {"aria-hidden": "true"},
                                                                                    null,
                                                                                    _parent,
                                                                                    _scopeId,
                                                                                ),
                                                                            );
                                                                        else
                                                                            return [
                                                                                createVNode(unref(EllipsisIcon), {"aria-hidden": "true"}),
                                                                            ];
                                                                    }),
                                                                    _: 2,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                        if (openRowActions.value === row.id) {
                                                            _push(
                                                                `<div role="group"${ssrRenderAttr("aria-label", unref(t)("Actions for ", "Acciones para ") + localizedText(row.header))} class="absolute right-8 top-1 z-10 grid w-40 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-lg"${_scopeId}>`,
                                                            );
                                                            _push(
                                                                ssrRenderComponent(
                                                                    unref(Button_default),
                                                                    {
                                                                        variant: "ghost",
                                                                        size: "sm",
                                                                        class: "justify-start",
                                                                        onClick: ($event) => duplicateSection(row),
                                                                    },
                                                                    {
                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                            if (_push)
                                                                                _push(
                                                                                    `${ssrInterpolate(unref(t)("Duplicate section", "Duplicar sección"))}`,
                                                                                );
                                                                            else
                                                                                return [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("Duplicate section", "Duplicar sección"),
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
                                                                    unref(Button_default),
                                                                    {
                                                                        variant: "ghost",
                                                                        size: "sm",
                                                                        class: "justify-start text-destructive",
                                                                        onClick: ($event) => removeSection(row.id),
                                                                    },
                                                                    {
                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                            if (_push)
                                                                                _push(
                                                                                    `${ssrInterpolate(unref(t)("Remove section", "Eliminar sección"))}`,
                                                                                );
                                                                            else
                                                                                return [
                                                                                    createTextVNode(
                                                                                        toDisplayString(
                                                                                            unref(t)("Remove section", "Eliminar sección"),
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
                                                            _push(`</div>`);
                                                        } else _push(`<!---->`);
                                                        _push(`</td></tr>`);
                                                    });
                                                    _push(`<!--]-->`);
                                                    if (pageRows.value.length === 0)
                                                        _push(
                                                            `<tr${_scopeId}><td${ssrRenderAttr("colspan", columnSpan.value)} class="px-4 py-12 text-center text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("No document sections found.", "No se encontraron secciones del documento."))}</td></tr>`,
                                                        );
                                                    else _push(`<!---->`);
                                                    _push(
                                                        `</tbody></table></div><div class="flex flex-col gap-3 px-4 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-6"${_scopeId}><p class="text-sm text-muted-foreground" aria-live="polite"${_scopeId}>${ssrInterpolate(selectionSummary.value)}</p><div class="flex flex-wrap items-center justify-between gap-4 sm:justify-end"${_scopeId}><label class="flex items-center gap-2 text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Rows per page", "Filas por página"))} <select class="h-8 rounded-md border border-input bg-background px-2 text-foreground"${_scopeId}><option${ssrRenderAttr("value", 10)}${ssrIncludeBooleanAttr(Array.isArray(pageSize.value) ? ssrLooseContain(pageSize.value, 10) : ssrLooseEqual(pageSize.value, 10)) ? " selected" : ""}${_scopeId}>10</option><option${ssrRenderAttr("value", 20)}${ssrIncludeBooleanAttr(Array.isArray(pageSize.value) ? ssrLooseContain(pageSize.value, 20) : ssrLooseEqual(pageSize.value, 20)) ? " selected" : ""}${_scopeId}>20</option><option${ssrRenderAttr("value", 30)}${ssrIncludeBooleanAttr(Array.isArray(pageSize.value) ? ssrLooseContain(pageSize.value, 30) : ssrLooseEqual(pageSize.value, 30)) ? " selected" : ""}${_scopeId}>30</option></select></label><span class="text-sm text-muted-foreground"${_scopeId}>${ssrInterpolate(unref(t)("Page ", "Página "))}${ssrInterpolate(page.value)}${ssrInterpolate(unref(t)(" of ", " de "))}${ssrInterpolate(pageCount.value)}</span><div class="flex items-center gap-1"${_scopeId}>`,
                                                    );
                                                    _push(
                                                        ssrRenderComponent(
                                                            unref(Button_default),
                                                            {
                                                                variant: "outline",
                                                                size: "icon",
                                                                "aria-label": unref(t)(
                                                                    "Go to first page",
                                                                    "Ir a la primera página",
                                                                ),
                                                                disabled: page.value === 1,
                                                                onClick: ($event) => (page.value = 1),
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(ChevronFirstIcon),
                                                                                {"aria-hidden": "true"},
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                    else
                                                                        return [
                                                                            createVNode(unref(ChevronFirstIcon), {
                                                                                "aria-hidden": "true",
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
                                                            unref(Button_default),
                                                            {
                                                                variant: "outline",
                                                                size: "icon",
                                                                "aria-label": unref(t)(
                                                                    "Go to previous page",
                                                                    "Ir a la página anterior",
                                                                ),
                                                                disabled: page.value === 1,
                                                                onClick: ($event) => page.value--,
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(ChevronLeftIcon),
                                                                                {"aria-hidden": "true"},
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                    else
                                                                        return [
                                                                            createVNode(unref(ChevronLeftIcon), {
                                                                                "aria-hidden": "true",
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
                                                            unref(Button_default),
                                                            {
                                                                variant: "outline",
                                                                size: "icon",
                                                                "aria-label": unref(t)(
                                                                    "Go to next page",
                                                                    "Ir a la página siguiente",
                                                                ),
                                                                disabled: page.value === pageCount.value,
                                                                onClick: ($event) => page.value++,
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(ChevronRightIcon),
                                                                                {"aria-hidden": "true"},
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                    else
                                                                        return [
                                                                            createVNode(unref(ChevronRightIcon), {
                                                                                "aria-hidden": "true",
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
                                                            unref(Button_default),
                                                            {
                                                                variant: "outline",
                                                                size: "icon",
                                                                "aria-label": unref(t)("Go to last page", "Ir a la última página"),
                                                                disabled: page.value === pageCount.value,
                                                                onClick: ($event) => (page.value = pageCount.value),
                                                            },
                                                            {
                                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                                    if (_push)
                                                                        _push(
                                                                            ssrRenderComponent(
                                                                                unref(ChevronLastIcon),
                                                                                {"aria-hidden": "true"},
                                                                                null,
                                                                                _parent,
                                                                                _scopeId,
                                                                            ),
                                                                        );
                                                                    else
                                                                        return [
                                                                            createVNode(unref(ChevronLastIcon), {
                                                                                "aria-hidden": "true",
                                                                            }),
                                                                        ];
                                                                }),
                                                                _: 1,
                                                            },
                                                            _parent,
                                                            _scopeId,
                                                        ),
                                                    );
                                                    _push(`</div></div></div>`);
                                                } else
                                                    return [
                                                        createVNode(
                                                            "div",
                                                            {
                                                                tabindex: "0",
                                                                role: "region",
                                                                "aria-label": localizedText(
                                                                    "Document sections table. Scroll horizontally to view all columns.",
                                                                ),
                                                                class:
                                                                    "max-w-full overflow-x-auto outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
                                                            },
                                                            [
                                                                createVNode(
                                                                    "table",
                                                                    {class: "w-full min-w-[820px] border-collapse text-sm"},
                                                                    [
                                                                        createVNode(
                                                                            "caption",
                                                                            {class: "sr-only"},
                                                                            toDisplayString(
                                                                                localizedText(
                                                                                    "Document sections, their status, targets, limits, and reviewers",
                                                                                ),
                                                                            ),
                                                                            1,
                                                                        ),
                                                                        createVNode(
                                                                            "thead",
                                                                            {
                                                                                class:
                                                                                    "bg-muted/40 text-left text-xs text-muted-foreground",
                                                                            },
                                                                            [
                                                                                createVNode("tr", {class: "border-y border-border"}, [
                                                                                    createVNode(
                                                                                        "th",
                                                                                        {
                                                                                            scope: "col",
                                                                                            class: "w-10 px-4 py-2.5",
                                                                                        },
                                                                                        [
                                                                                            createVNode(
                                                                                                "input",
                                                                                                {
                                                                                                    type: "checkbox",
                                                                                                    "aria-label": unref(t)(
                                                                                                        "Select all rows on this page",
                                                                                                        "Seleccionar todas las filas de esta página",
                                                                                                    ),
                                                                                                    checked: allPageRowsSelected.value,
                                                                                                    indeterminate: somePageRowsSelected.value,
                                                                                                    class: "size-4 accent-primary",
                                                                                                    onChange: togglePageRows,
                                                                                                },
                                                                                                null,
                                                                                                40,
                                                                                                ["aria-label", "checked", "indeterminate"],
                                                                                            ),
                                                                                        ],
                                                                                    ),
                                                                                    createVNode(
                                                                                        "th",
                                                                                        {
                                                                                            scope: "col",
                                                                                            class: "w-8 px-1 py-2.5",
                                                                                        },
                                                                                        [
                                                                                            createVNode(
                                                                                                "span",
                                                                                                {class: "sr-only"},
                                                                                                toDisplayString(unref(t)("Reorder", "Reordenar")),
                                                                                                1,
                                                                                            ),
                                                                                        ],
                                                                                    ),
                                                                                    visibleColumns.value.includes("header")
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "th",
                                                                                                {
                                                                                                    key: 0,
                                                                                                    scope: "col",
                                                                                                    class: "min-w-64 px-3 py-2.5 font-medium",
                                                                                                },
                                                                                                toDisplayString(localizedText("Header")),
                                                                                                1,
                                                                                            ))
                                                                                        : createCommentVNode("", true),
                                                                                    visibleColumns.value.includes("sectionType")
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "th",
                                                                                                {
                                                                                                    key: 1,
                                                                                                    scope: "col",
                                                                                                    class: "min-w-40 px-3 py-2.5 font-medium",
                                                                                                },
                                                                                                toDisplayString(localizedText("Section Type")),
                                                                                                1,
                                                                                            ))
                                                                                        : createCommentVNode("", true),
                                                                                    visibleColumns.value.includes("status")
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "th",
                                                                                                {
                                                                                                    key: 2,
                                                                                                    scope: "col",
                                                                                                    class: "min-w-32 px-3 py-2.5 font-medium",
                                                                                                },
                                                                                                toDisplayString(localizedText("Status")),
                                                                                                1,
                                                                                            ))
                                                                                        : createCommentVNode("", true),
                                                                                    visibleColumns.value.includes("target")
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "th",
                                                                                                {
                                                                                                    key: 3,
                                                                                                    scope: "col",
                                                                                                    class: "w-24 px-3 py-2.5 text-right font-medium",
                                                                                                },
                                                                                                toDisplayString(localizedText("Target")),
                                                                                                1,
                                                                                            ))
                                                                                        : createCommentVNode("", true),
                                                                                    visibleColumns.value.includes("limit")
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "th",
                                                                                                {
                                                                                                    key: 4,
                                                                                                    scope: "col",
                                                                                                    class: "w-24 px-3 py-2.5 text-right font-medium",
                                                                                                },
                                                                                                toDisplayString(localizedText("Limit")),
                                                                                                1,
                                                                                            ))
                                                                                        : createCommentVNode("", true),
                                                                                    visibleColumns.value.includes("reviewer")
                                                                                        ? (openBlock(),
                                                                                            createBlock(
                                                                                                "th",
                                                                                                {
                                                                                                    key: 5,
                                                                                                    scope: "col",
                                                                                                    class: "min-w-48 px-3 py-2.5 font-medium",
                                                                                                },
                                                                                                toDisplayString(localizedText("Reviewer")),
                                                                                                1,
                                                                                            ))
                                                                                        : createCommentVNode("", true),
                                                                                    createVNode(
                                                                                        "th",
                                                                                        {
                                                                                            scope: "col",
                                                                                            class: "w-12 px-3 py-2.5",
                                                                                        },
                                                                                        [
                                                                                            createVNode(
                                                                                                "span",
                                                                                                {class: "sr-only"},
                                                                                                toDisplayString(unref(t)("Actions", "Acciones")),
                                                                                                1,
                                                                                            ),
                                                                                        ],
                                                                                    ),
                                                                                ]),
                                                                            ],
                                                                        ),
                                                                        createVNode("tbody", null, [
                                                                            (openBlock(true),
                                                                                createBlock(
                                                                                    Fragment,
                                                                                    null,
                                                                                    renderList(pageRows.value, (row) => {
                                                                                        return (
                                                                                            openBlock(),
                                                                                                createBlock(
                                                                                                    "tr",
                                                                                                    {
                                                                                                        key: row.id,
                                                                                                        class:
                                                                                                            "border-b border-border/70 last:border-0 hover:bg-muted/30",
                                                                                                    },
                                                                                                    [
                                                                                                        createVNode("td", {class: "px-4 py-2.5"}, [
                                                                                                            createVNode(
                                                                                                                "input",
                                                                                                                {
                                                                                                                    type: "checkbox",
                                                                                                                    checked: selectedIds.value.includes(row.id),
                                                                                                                    "aria-label":
                                                                                                                        unref(t)("Select ", "Seleccionar ") +
                                                                                                                        localizedText(row.header),
                                                                                                                    class: "size-4 accent-primary",
                                                                                                                    onChange: ($event) => toggleRow(row.id),
                                                                                                                },
                                                                                                                null,
                                                                                                                40,
                                                                                                                ["checked", "aria-label", "onChange"],
                                                                                                            ),
                                                                                                        ]),
                                                                                                        createVNode(
                                                                                                            "td",
                                                                                                            {class: "px-1 py-2.5 text-muted-foreground"},
                                                                                                            [
                                                                                                                createVNode(unref(GripVerticalIcon), {
                                                                                                                    class: "size-4",
                                                                                                                    "aria-hidden": "true",
                                                                                                                }),
                                                                                                            ],
                                                                                                        ),
                                                                                                        visibleColumns.value.includes("header")
                                                                                                            ? (openBlock(),
                                                                                                                createBlock(
                                                                                                                    "th",
                                                                                                                    {
                                                                                                                        key: 0,
                                                                                                                        scope: "row",
                                                                                                                        class:
                                                                                                                            "max-w-72 px-3 py-2.5 text-left font-medium",
                                                                                                                    },
                                                                                                                    [
                                                                                                                        createVNode(
                                                                                                                            "span",
                                                                                                                            {class: "block truncate"},
                                                                                                                            toDisplayString(
                                                                                                                                localizedText(row.header),
                                                                                                                            ),
                                                                                                                            1,
                                                                                                                        ),
                                                                                                                    ],
                                                                                                                ))
                                                                                                            : createCommentVNode("", true),
                                                                                                        visibleColumns.value.includes("sectionType")
                                                                                                            ? (openBlock(),
                                                                                                                createBlock(
                                                                                                                    "td",
                                                                                                                    {
                                                                                                                        key: 1,
                                                                                                                        class: "px-3 py-2.5 text-muted-foreground",
                                                                                                                    },
                                                                                                                    toDisplayString(
                                                                                                                        localizedText(row.sectionType),
                                                                                                                    ),
                                                                                                                    1,
                                                                                                                ))
                                                                                                            : createCommentVNode("", true),
                                                                                                        visibleColumns.value.includes("status")
                                                                                                            ? (openBlock(),
                                                                                                                createBlock(
                                                                                                                    "td",
                                                                                                                    {
                                                                                                                        key: 2,
                                                                                                                        class: "px-3 py-2.5",
                                                                                                                    },
                                                                                                                    [
                                                                                                                        createVNode(
                                                                                                                            "span",
                                                                                                                            {
                                                                                                                                class: [
                                                                                                                                    "inline-flex min-h-6 items-center gap-1.5 rounded-md border px-2 text-xs",
                                                                                                                                    row.status === "Done"
                                                                                                                                        ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
                                                                                                                                        : "border-border bg-muted/50 text-muted-foreground",
                                                                                                                                ],
                                                                                                                            },
                                                                                                                            [
                                                                                                                                createVNode(
                                                                                                                                    "span",
                                                                                                                                    {
                                                                                                                                        class: [
                                                                                                                                            "size-1.5 rounded-full",
                                                                                                                                            row.status === "Done"
                                                                                                                                                ? "bg-emerald-600 dark:bg-emerald-400"
                                                                                                                                                : "bg-muted-foreground",
                                                                                                                                        ],
                                                                                                                                    },
                                                                                                                                    null,
                                                                                                                                    2,
                                                                                                                                ),
                                                                                                                                createTextVNode(
                                                                                                                                    " " +
                                                                                                                                    toDisplayString(
                                                                                                                                        localizedText(row.status),
                                                                                                                                    ),
                                                                                                                                    1,
                                                                                                                                ),
                                                                                                                            ],
                                                                                                                            2,
                                                                                                                        ),
                                                                                                                    ],
                                                                                                                ))
                                                                                                            : createCommentVNode("", true),
                                                                                                        visibleColumns.value.includes("target")
                                                                                                            ? (openBlock(),
                                                                                                                createBlock(
                                                                                                                    "td",
                                                                                                                    {
                                                                                                                        key: 3,
                                                                                                                        class:
                                                                                                                            "px-3 py-2.5 text-right tabular-nums",
                                                                                                                    },
                                                                                                                    toDisplayString(row.target),
                                                                                                                    1,
                                                                                                                ))
                                                                                                            : createCommentVNode("", true),
                                                                                                        visibleColumns.value.includes("limit")
                                                                                                            ? (openBlock(),
                                                                                                                createBlock(
                                                                                                                    "td",
                                                                                                                    {
                                                                                                                        key: 4,
                                                                                                                        class:
                                                                                                                            "px-3 py-2.5 text-right tabular-nums",
                                                                                                                    },
                                                                                                                    toDisplayString(row.limit),
                                                                                                                    1,
                                                                                                                ))
                                                                                                            : createCommentVNode("", true),
                                                                                                        visibleColumns.value.includes("reviewer")
                                                                                                            ? (openBlock(),
                                                                                                                createBlock(
                                                                                                                    "td",
                                                                                                                    {
                                                                                                                        key: 5,
                                                                                                                        class: "px-3 py-2.5",
                                                                                                                    },
                                                                                                                    [
                                                                                                                        withDirectives(
                                                                                                                            createVNode(
                                                                                                                                "select",
                                                                                                                                {
                                                                                                                                    "onUpdate:modelValue": ($event) =>
                                                                                                                                        (row.reviewer = $event),
                                                                                                                                    "aria-label":
                                                                                                                                        unref(t)(
                                                                                                                                            "Reviewer for ",
                                                                                                                                            "Revisor de ",
                                                                                                                                        ) + localizedText(row.header),
                                                                                                                                    class:
                                                                                                                                        "h-8 max-w-44 rounded-md border border-transparent bg-transparent px-2 text-sm outline-none hover:border-input focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring",
                                                                                                                                },
                                                                                                                                [
                                                                                                                                    (openBlock(),
                                                                                                                                        createBlock(
                                                                                                                                            Fragment,
                                                                                                                                            null,
                                                                                                                                            renderList(
                                                                                                                                                reviewers,
                                                                                                                                                (reviewer) => {
                                                                                                                                                    return createVNode(
                                                                                                                                                        "option",
                                                                                                                                                        {
                                                                                                                                                            key: reviewer,
                                                                                                                                                            value: reviewer,
                                                                                                                                                        },
                                                                                                                                                        toDisplayString(
                                                                                                                                                            localizedText(reviewer),
                                                                                                                                                        ),
                                                                                                                                                        9,
                                                                                                                                                        ["value"],
                                                                                                                                                    );
                                                                                                                                                },
                                                                                                                                            ),
                                                                                                                                            64,
                                                                                                                                        )),
                                                                                                                                ],
                                                                                                                                8,
                                                                                                                                ["onUpdate:modelValue", "aria-label"],
                                                                                                                            ),
                                                                                                                            [[vModelSelect, row.reviewer]],
                                                                                                                        ),
                                                                                                                    ],
                                                                                                                ))
                                                                                                            : createCommentVNode("", true),
                                                                                                        createVNode(
                                                                                                            "td",
                                                                                                            {
                                                                                                                class: "relative px-3 py-2.5",
                                                                                                                onFocusout: closeActionsWhenFocusLeaves,
                                                                                                            },
                                                                                                            [
                                                                                                                createVNode(
                                                                                                                    unref(Button_default),
                                                                                                                    {
                                                                                                                        variant: "ghost",
                                                                                                                        size: "icon-sm",
                                                                                                                        "aria-label":
                                                                                                                            unref(t)(
                                                                                                                                "Open actions for ",
                                                                                                                                "Abrir acciones para ",
                                                                                                                            ) + localizedText(row.header),
                                                                                                                        "aria-expanded":
                                                                                                                            openRowActions.value === row.id,
                                                                                                                        onClick: ($event) =>
                                                                                                                            (openRowActions.value =
                                                                                                                                openRowActions.value === row.id
                                                                                                                                    ? null
                                                                                                                                    : row.id),
                                                                                                                    },
                                                                                                                    {
                                                                                                                        default: withCtx(() => [
                                                                                                                            createVNode(unref(EllipsisIcon), {
                                                                                                                                "aria-hidden": "true",
                                                                                                                            }),
                                                                                                                        ]),
                                                                                                                        _: 1,
                                                                                                                    },
                                                                                                                    8,
                                                                                                                    ["aria-label", "aria-expanded", "onClick"],
                                                                                                                ),
                                                                                                                openRowActions.value === row.id
                                                                                                                    ? (openBlock(),
                                                                                                                        createBlock(
                                                                                                                            "div",
                                                                                                                            {
                                                                                                                                key: 0,
                                                                                                                                role: "group",
                                                                                                                                "aria-label":
                                                                                                                                    unref(t)(
                                                                                                                                        "Actions for ",
                                                                                                                                        "Acciones para ",
                                                                                                                                    ) + localizedText(row.header),
                                                                                                                                class:
                                                                                                                                    "absolute right-8 top-1 z-10 grid w-40 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-lg",
                                                                                                                            },
                                                                                                                            [
                                                                                                                                createVNode(
                                                                                                                                    unref(Button_default),
                                                                                                                                    {
                                                                                                                                        variant: "ghost",
                                                                                                                                        size: "sm",
                                                                                                                                        class: "justify-start",
                                                                                                                                        onClick: ($event) =>
                                                                                                                                            duplicateSection(row),
                                                                                                                                    },
                                                                                                                                    {
                                                                                                                                        default: withCtx(() => [
                                                                                                                                            createTextVNode(
                                                                                                                                                toDisplayString(
                                                                                                                                                    unref(t)(
                                                                                                                                                        "Duplicate section",
                                                                                                                                                        "Duplicar sección",
                                                                                                                                                    ),
                                                                                                                                                ),
                                                                                                                                                1,
                                                                                                                                            ),
                                                                                                                                        ]),
                                                                                                                                        _: 1,
                                                                                                                                    },
                                                                                                                                    8,
                                                                                                                                    ["onClick"],
                                                                                                                                ),
                                                                                                                                createVNode(
                                                                                                                                    unref(Button_default),
                                                                                                                                    {
                                                                                                                                        variant: "ghost",
                                                                                                                                        size: "sm",
                                                                                                                                        class:
                                                                                                                                            "justify-start text-destructive",
                                                                                                                                        onClick: ($event) =>
                                                                                                                                            removeSection(row.id),
                                                                                                                                    },
                                                                                                                                    {
                                                                                                                                        default: withCtx(() => [
                                                                                                                                            createTextVNode(
                                                                                                                                                toDisplayString(
                                                                                                                                                    unref(t)(
                                                                                                                                                        "Remove section",
                                                                                                                                                        "Eliminar sección",
                                                                                                                                                    ),
                                                                                                                                                ),
                                                                                                                                                1,
                                                                                                                                            ),
                                                                                                                                        ]),
                                                                                                                                        _: 1,
                                                                                                                                    },
                                                                                                                                    8,
                                                                                                                                    ["onClick"],
                                                                                                                                ),
                                                                                                                            ],
                                                                                                                            8,
                                                                                                                            ["aria-label"],
                                                                                                                        ))
                                                                                                                    : createCommentVNode("", true),
                                                                                                            ],
                                                                                                            32,
                                                                                                        ),
                                                                                                    ],
                                                                                                )
                                                                                        );
                                                                                    }),
                                                                                    128,
                                                                                )),
                                                                            pageRows.value.length === 0
                                                                                ? (openBlock(),
                                                                                    createBlock("tr", {key: 0}, [
                                                                                        createVNode(
                                                                                            "td",
                                                                                            {
                                                                                                colspan: columnSpan.value,
                                                                                                class:
                                                                                                    "px-4 py-12 text-center text-sm text-muted-foreground",
                                                                                            },
                                                                                            toDisplayString(
                                                                                                unref(t)(
                                                                                                    "No document sections found.",
                                                                                                    "No se encontraron secciones del documento.",
                                                                                                ),
                                                                                            ),
                                                                                            9,
                                                                                            ["colspan"],
                                                                                        ),
                                                                                    ]))
                                                                                : createCommentVNode("", true),
                                                                        ]),
                                                                    ],
                                                                ),
                                                            ],
                                                            8,
                                                            ["aria-label"],
                                                        ),
                                                        createVNode(
                                                            "div",
                                                            {
                                                                class:
                                                                    "flex flex-col gap-3 px-4 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-6",
                                                            },
                                                            [
                                                                createVNode(
                                                                    "p",
                                                                    {
                                                                        class: "text-sm text-muted-foreground",
                                                                        "aria-live": "polite",
                                                                    },
                                                                    toDisplayString(selectionSummary.value),
                                                                    1,
                                                                ),
                                                                createVNode(
                                                                    "div",
                                                                    {
                                                                        class:
                                                                            "flex flex-wrap items-center justify-between gap-4 sm:justify-end",
                                                                    },
                                                                    [
                                                                        createVNode(
                                                                            "label",
                                                                            {
                                                                                class:
                                                                                    "flex items-center gap-2 text-sm text-muted-foreground",
                                                                            },
                                                                            [
                                                                                createTextVNode(
                                                                                    toDisplayString(
                                                                                        unref(t)("Rows per page", "Filas por página"),
                                                                                    ) + " ",
                                                                                    1,
                                                                                ),
                                                                                withDirectives(
                                                                                    createVNode(
                                                                                        "select",
                                                                                        {
                                                                                            "onUpdate:modelValue": ($event) =>
                                                                                                (pageSize.value = $event),
                                                                                            class:
                                                                                                "h-8 rounded-md border border-input bg-background px-2 text-foreground",
                                                                                        },
                                                                                        [
                                                                                            createVNode("option", {value: 10}, "10"),
                                                                                            createVNode("option", {value: 20}, "20"),
                                                                                            createVNode("option", {value: 30}, "30"),
                                                                                        ],
                                                                                        8,
                                                                                        ["onUpdate:modelValue"],
                                                                                    ),
                                                                                    [
                                                                                        [
                                                                                            vModelSelect,
                                                                                            pageSize.value,
                                                                                            void 0,
                                                                                            {number: true},
                                                                                        ],
                                                                                    ],
                                                                                ),
                                                                            ],
                                                                        ),
                                                                        createVNode(
                                                                            "span",
                                                                            {class: "text-sm text-muted-foreground"},
                                                                            toDisplayString(unref(t)("Page ", "Página ")) +
                                                                            toDisplayString(page.value) +
                                                                            toDisplayString(unref(t)(" of ", " de ")) +
                                                                            toDisplayString(pageCount.value),
                                                                            1,
                                                                        ),
                                                                        createVNode("div", {class: "flex items-center gap-1"}, [
                                                                            createVNode(
                                                                                unref(Button_default),
                                                                                {
                                                                                    variant: "outline",
                                                                                    size: "icon",
                                                                                    "aria-label": unref(t)(
                                                                                        "Go to first page",
                                                                                        "Ir a la primera página",
                                                                                    ),
                                                                                    disabled: page.value === 1,
                                                                                    onClick: ($event) => (page.value = 1),
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createVNode(unref(ChevronFirstIcon), {
                                                                                            "aria-hidden": "true",
                                                                                        }),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["aria-label", "disabled", "onClick"],
                                                                            ),
                                                                            createVNode(
                                                                                unref(Button_default),
                                                                                {
                                                                                    variant: "outline",
                                                                                    size: "icon",
                                                                                    "aria-label": unref(t)(
                                                                                        "Go to previous page",
                                                                                        "Ir a la página anterior",
                                                                                    ),
                                                                                    disabled: page.value === 1,
                                                                                    onClick: ($event) => page.value--,
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createVNode(unref(ChevronLeftIcon), {
                                                                                            "aria-hidden": "true",
                                                                                        }),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["aria-label", "disabled", "onClick"],
                                                                            ),
                                                                            createVNode(
                                                                                unref(Button_default),
                                                                                {
                                                                                    variant: "outline",
                                                                                    size: "icon",
                                                                                    "aria-label": unref(t)(
                                                                                        "Go to next page",
                                                                                        "Ir a la página siguiente",
                                                                                    ),
                                                                                    disabled: page.value === pageCount.value,
                                                                                    onClick: ($event) => page.value++,
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createVNode(unref(ChevronRightIcon), {
                                                                                            "aria-hidden": "true",
                                                                                        }),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["aria-label", "disabled", "onClick"],
                                                                            ),
                                                                            createVNode(
                                                                                unref(Button_default),
                                                                                {
                                                                                    variant: "outline",
                                                                                    size: "icon",
                                                                                    "aria-label": unref(t)(
                                                                                        "Go to last page",
                                                                                        "Ir a la última página",
                                                                                    ),
                                                                                    disabled: page.value === pageCount.value,
                                                                                    onClick: ($event) => (page.value = pageCount.value),
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createVNode(unref(ChevronLastIcon), {
                                                                                            "aria-hidden": "true",
                                                                                        }),
                                                                                    ]),
                                                                                    _: 1,
                                                                                },
                                                                                8,
                                                                                ["aria-label", "disabled", "onClick"],
                                                                            ),
                                                                        ]),
                                                                    ],
                                                                ),
                                                            ],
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
                                        unref(CardHeader_default),
                                        {class: "gap-4 px-0 pt-0 pb-5"},
                                        {
                                            default: withCtx(() => [
                                                createVNode(
                                                    "div",
                                                    {class: "flex flex-wrap items-center justify-between gap-3"},
                                                    [
                                                        createVNode(
                                                            "div",
                                                            {
                                                                class:
                                                                    "inline-flex min-w-0 flex-wrap items-center gap-1 rounded-lg bg-muted p-1",
                                                            },
                                                            [
                                                                (openBlock(),
                                                                    createBlock(
                                                                        Fragment,
                                                                        null,
                                                                        renderList(tableViews, (view) => {
                                                                            return createVNode(
                                                                                unref(Button_default),
                                                                                {
                                                                                    key: view.label,
                                                                                    variant:
                                                                                        activeView.value === view.label ? "outline" : "ghost",
                                                                                    size: "sm",
                                                                                    class: "h-8 px-3 text-xs",
                                                                                    "aria-pressed": activeView.value === view.label,
                                                                                    onClick: ($event) => (activeView.value = view.label),
                                                                                },
                                                                                {
                                                                                    default: withCtx(() => [
                                                                                        createTextVNode(
                                                                                            toDisplayString(localizedText(view.label)) + " ",
                                                                                            1,
                                                                                        ),
                                                                                        view.count
                                                                                            ? (openBlock(),
                                                                                                createBlock(
                                                                                                    "span",
                                                                                                    {
                                                                                                        key: 0,
                                                                                                        class:
                                                                                                            "ml-1 rounded-md bg-muted px-1.5 py-0.5 text-xs text-muted-foreground",
                                                                                                    },
                                                                                                    toDisplayString(view.count),
                                                                                                    1,
                                                                                                ))
                                                                                            : createCommentVNode("", true),
                                                                                    ]),
                                                                                    _: 2,
                                                                                },
                                                                                1032,
                                                                                ["variant", "aria-pressed", "onClick"],
                                                                            );
                                                                        }),
                                                                        64,
                                                                    )),
                                                            ],
                                                        ),
                                                        createVNode("div", {class: "flex flex-wrap items-center gap-2"}, [
                                                            createVNode("div", {class: "relative"}, [
                                                                createVNode(
                                                                    unref(Button_default),
                                                                    {
                                                                        variant: "outline",
                                                                        size: "sm",
                                                                        "aria-expanded": customizeOpen.value,
                                                                        "aria-controls": "column-visibility",
                                                                        onClick: ($event) =>
                                                                            (customizeOpen.value = !customizeOpen.value),
                                                                    },
                                                                    {
                                                                        default: withCtx(() => [
                                                                            createVNode(unref(SlidersHorizontalIcon), {
                                                                                "data-icon": "inline-start",
                                                                                "aria-hidden": "true",
                                                                            }),
                                                                            createTextVNode(
                                                                                " " +
                                                                                toDisplayString(
                                                                                    unref(t)("Customize Columns", "Personalizar columnas"),
                                                                                ) +
                                                                                " ",
                                                                                1,
                                                                            ),
                                                                            createVNode(unref(ChevronDownIcon), {
                                                                                "data-icon": "inline-end",
                                                                                "aria-hidden": "true",
                                                                            }),
                                                                        ]),
                                                                        _: 1,
                                                                    },
                                                                    8,
                                                                    ["aria-expanded", "onClick"],
                                                                ),
                                                                customizeOpen.value
                                                                    ? (openBlock(),
                                                                        createBlock(
                                                                            "fieldset",
                                                                            {
                                                                                key: 0,
                                                                                id: "column-visibility",
                                                                                class:
                                                                                    "absolute right-0 z-20 mt-2 grid w-56 gap-2 rounded-lg border border-border bg-popover p-3 text-popover-foreground shadow-lg",
                                                                            },
                                                                            [
                                                                                createVNode(
                                                                                    "legend",
                                                                                    {class: "px-1 text-sm font-medium"},
                                                                                    toDisplayString(
                                                                                        unref(t)("Visible columns", "Columnas visibles"),
                                                                                    ),
                                                                                    1,
                                                                                ),
                                                                                (openBlock(),
                                                                                    createBlock(
                                                                                        Fragment,
                                                                                        null,
                                                                                        renderList(columns, (column) => {
                                                                                            return createVNode(
                                                                                                "label",
                                                                                                {
                                                                                                    key: column.key,
                                                                                                    class: "flex min-h-9 items-center gap-2 text-sm",
                                                                                                },
                                                                                                [
                                                                                                    createVNode(
                                                                                                        "input",
                                                                                                        {
                                                                                                            type: "checkbox",
                                                                                                            checked: visibleColumns.value.includes(
                                                                                                                column.key,
                                                                                                            ),
                                                                                                            "aria-label":
                                                                                                                unref(t)("Show ", "Mostrar ") +
                                                                                                                localizedText(column.label) +
                                                                                                                unref(t)(" column", " columna"),
                                                                                                            class: "size-4 accent-primary",
                                                                                                            onChange: ($event) => toggleColumn(column.key),
                                                                                                        },
                                                                                                        null,
                                                                                                        40,
                                                                                                        ["checked", "aria-label", "onChange"],
                                                                                                    ),
                                                                                                    createTextVNode(
                                                                                                        " " +
                                                                                                        toDisplayString(localizedText(column.label)),
                                                                                                        1,
                                                                                                    ),
                                                                                                ],
                                                                                            );
                                                                                        }),
                                                                                        64,
                                                                                    )),
                                                                            ],
                                                                        ))
                                                                    : createCommentVNode("", true),
                                                            ]),
                                                            createVNode(
                                                                unref(Button_default),
                                                                {
                                                                    variant: "outline",
                                                                    size: "sm",
                                                                    onClick: addSection,
                                                                },
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(unref(PlusIcon), {
                                                                            "data-icon": "inline-start",
                                                                            "aria-hidden": "true",
                                                                        }),
                                                                        createTextVNode(
                                                                            " " +
                                                                            toDisplayString(unref(t)("Add Section", "Añadir sección")),
                                                                            1,
                                                                        ),
                                                                    ]),
                                                                    _: 1,
                                                                },
                                                            ),
                                                        ]),
                                                    ],
                                                ),
                                            ]),
                                            _: 1,
                                        },
                                    ),
                                    createVNode(
                                        unref(CardContent_default),
                                        {class: "min-w-0 gap-0 px-0 pb-0"},
                                        {
                                            default: withCtx(() => [
                                                createVNode(
                                                    "div",
                                                    {
                                                        tabindex: "0",
                                                        role: "region",
                                                        "aria-label": localizedText(
                                                            "Document sections table. Scroll horizontally to view all columns.",
                                                        ),
                                                        class:
                                                            "max-w-full overflow-x-auto outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
                                                    },
                                                    [
                                                        createVNode(
                                                            "table",
                                                            {class: "w-full min-w-[820px] border-collapse text-sm"},
                                                            [
                                                                createVNode(
                                                                    "caption",
                                                                    {class: "sr-only"},
                                                                    toDisplayString(
                                                                        localizedText(
                                                                            "Document sections, their status, targets, limits, and reviewers",
                                                                        ),
                                                                    ),
                                                                    1,
                                                                ),
                                                                createVNode(
                                                                    "thead",
                                                                    {class: "bg-muted/40 text-left text-xs text-muted-foreground"},
                                                                    [
                                                                        createVNode("tr", {class: "border-y border-border"}, [
                                                                            createVNode(
                                                                                "th",
                                                                                {
                                                                                    scope: "col",
                                                                                    class: "w-10 px-4 py-2.5",
                                                                                },
                                                                                [
                                                                                    createVNode(
                                                                                        "input",
                                                                                        {
                                                                                            type: "checkbox",
                                                                                            "aria-label": unref(t)(
                                                                                                "Select all rows on this page",
                                                                                                "Seleccionar todas las filas de esta página",
                                                                                            ),
                                                                                            checked: allPageRowsSelected.value,
                                                                                            indeterminate: somePageRowsSelected.value,
                                                                                            class: "size-4 accent-primary",
                                                                                            onChange: togglePageRows,
                                                                                        },
                                                                                        null,
                                                                                        40,
                                                                                        ["aria-label", "checked", "indeterminate"],
                                                                                    ),
                                                                                ],
                                                                            ),
                                                                            createVNode(
                                                                                "th",
                                                                                {
                                                                                    scope: "col",
                                                                                    class: "w-8 px-1 py-2.5",
                                                                                },
                                                                                [
                                                                                    createVNode(
                                                                                        "span",
                                                                                        {class: "sr-only"},
                                                                                        toDisplayString(unref(t)("Reorder", "Reordenar")),
                                                                                        1,
                                                                                    ),
                                                                                ],
                                                                            ),
                                                                            visibleColumns.value.includes("header")
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "th",
                                                                                        {
                                                                                            key: 0,
                                                                                            scope: "col",
                                                                                            class: "min-w-64 px-3 py-2.5 font-medium",
                                                                                        },
                                                                                        toDisplayString(localizedText("Header")),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            visibleColumns.value.includes("sectionType")
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "th",
                                                                                        {
                                                                                            key: 1,
                                                                                            scope: "col",
                                                                                            class: "min-w-40 px-3 py-2.5 font-medium",
                                                                                        },
                                                                                        toDisplayString(localizedText("Section Type")),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            visibleColumns.value.includes("status")
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "th",
                                                                                        {
                                                                                            key: 2,
                                                                                            scope: "col",
                                                                                            class: "min-w-32 px-3 py-2.5 font-medium",
                                                                                        },
                                                                                        toDisplayString(localizedText("Status")),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            visibleColumns.value.includes("target")
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "th",
                                                                                        {
                                                                                            key: 3,
                                                                                            scope: "col",
                                                                                            class: "w-24 px-3 py-2.5 text-right font-medium",
                                                                                        },
                                                                                        toDisplayString(localizedText("Target")),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            visibleColumns.value.includes("limit")
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "th",
                                                                                        {
                                                                                            key: 4,
                                                                                            scope: "col",
                                                                                            class: "w-24 px-3 py-2.5 text-right font-medium",
                                                                                        },
                                                                                        toDisplayString(localizedText("Limit")),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            visibleColumns.value.includes("reviewer")
                                                                                ? (openBlock(),
                                                                                    createBlock(
                                                                                        "th",
                                                                                        {
                                                                                            key: 5,
                                                                                            scope: "col",
                                                                                            class: "min-w-48 px-3 py-2.5 font-medium",
                                                                                        },
                                                                                        toDisplayString(localizedText("Reviewer")),
                                                                                        1,
                                                                                    ))
                                                                                : createCommentVNode("", true),
                                                                            createVNode(
                                                                                "th",
                                                                                {
                                                                                    scope: "col",
                                                                                    class: "w-12 px-3 py-2.5",
                                                                                },
                                                                                [
                                                                                    createVNode(
                                                                                        "span",
                                                                                        {class: "sr-only"},
                                                                                        toDisplayString(unref(t)("Actions", "Acciones")),
                                                                                        1,
                                                                                    ),
                                                                                ],
                                                                            ),
                                                                        ]),
                                                                    ],
                                                                ),
                                                                createVNode("tbody", null, [
                                                                    (openBlock(true),
                                                                        createBlock(
                                                                            Fragment,
                                                                            null,
                                                                            renderList(pageRows.value, (row) => {
                                                                                return (
                                                                                    openBlock(),
                                                                                        createBlock(
                                                                                            "tr",
                                                                                            {
                                                                                                key: row.id,
                                                                                                class:
                                                                                                    "border-b border-border/70 last:border-0 hover:bg-muted/30",
                                                                                            },
                                                                                            [
                                                                                                createVNode("td", {class: "px-4 py-2.5"}, [
                                                                                                    createVNode(
                                                                                                        "input",
                                                                                                        {
                                                                                                            type: "checkbox",
                                                                                                            checked: selectedIds.value.includes(row.id),
                                                                                                            "aria-label":
                                                                                                                unref(t)("Select ", "Seleccionar ") +
                                                                                                                localizedText(row.header),
                                                                                                            class: "size-4 accent-primary",
                                                                                                            onChange: ($event) => toggleRow(row.id),
                                                                                                        },
                                                                                                        null,
                                                                                                        40,
                                                                                                        ["checked", "aria-label", "onChange"],
                                                                                                    ),
                                                                                                ]),
                                                                                                createVNode(
                                                                                                    "td",
                                                                                                    {class: "px-1 py-2.5 text-muted-foreground"},
                                                                                                    [
                                                                                                        createVNode(unref(GripVerticalIcon), {
                                                                                                            class: "size-4",
                                                                                                            "aria-hidden": "true",
                                                                                                        }),
                                                                                                    ],
                                                                                                ),
                                                                                                visibleColumns.value.includes("header")
                                                                                                    ? (openBlock(),
                                                                                                        createBlock(
                                                                                                            "th",
                                                                                                            {
                                                                                                                key: 0,
                                                                                                                scope: "row",
                                                                                                                class:
                                                                                                                    "max-w-72 px-3 py-2.5 text-left font-medium",
                                                                                                            },
                                                                                                            [
                                                                                                                createVNode(
                                                                                                                    "span",
                                                                                                                    {class: "block truncate"},
                                                                                                                    toDisplayString(localizedText(row.header)),
                                                                                                                    1,
                                                                                                                ),
                                                                                                            ],
                                                                                                        ))
                                                                                                    : createCommentVNode("", true),
                                                                                                visibleColumns.value.includes("sectionType")
                                                                                                    ? (openBlock(),
                                                                                                        createBlock(
                                                                                                            "td",
                                                                                                            {
                                                                                                                key: 1,
                                                                                                                class: "px-3 py-2.5 text-muted-foreground",
                                                                                                            },
                                                                                                            toDisplayString(localizedText(row.sectionType)),
                                                                                                            1,
                                                                                                        ))
                                                                                                    : createCommentVNode("", true),
                                                                                                visibleColumns.value.includes("status")
                                                                                                    ? (openBlock(),
                                                                                                        createBlock(
                                                                                                            "td",
                                                                                                            {
                                                                                                                key: 2,
                                                                                                                class: "px-3 py-2.5",
                                                                                                            },
                                                                                                            [
                                                                                                                createVNode(
                                                                                                                    "span",
                                                                                                                    {
                                                                                                                        class: [
                                                                                                                            "inline-flex min-h-6 items-center gap-1.5 rounded-md border px-2 text-xs",
                                                                                                                            row.status === "Done"
                                                                                                                                ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
                                                                                                                                : "border-border bg-muted/50 text-muted-foreground",
                                                                                                                        ],
                                                                                                                    },
                                                                                                                    [
                                                                                                                        createVNode(
                                                                                                                            "span",
                                                                                                                            {
                                                                                                                                class: [
                                                                                                                                    "size-1.5 rounded-full",
                                                                                                                                    row.status === "Done"
                                                                                                                                        ? "bg-emerald-600 dark:bg-emerald-400"
                                                                                                                                        : "bg-muted-foreground",
                                                                                                                                ],
                                                                                                                            },
                                                                                                                            null,
                                                                                                                            2,
                                                                                                                        ),
                                                                                                                        createTextVNode(
                                                                                                                            " " +
                                                                                                                            toDisplayString(
                                                                                                                                localizedText(row.status),
                                                                                                                            ),
                                                                                                                            1,
                                                                                                                        ),
                                                                                                                    ],
                                                                                                                    2,
                                                                                                                ),
                                                                                                            ],
                                                                                                        ))
                                                                                                    : createCommentVNode("", true),
                                                                                                visibleColumns.value.includes("target")
                                                                                                    ? (openBlock(),
                                                                                                        createBlock(
                                                                                                            "td",
                                                                                                            {
                                                                                                                key: 3,
                                                                                                                class: "px-3 py-2.5 text-right tabular-nums",
                                                                                                            },
                                                                                                            toDisplayString(row.target),
                                                                                                            1,
                                                                                                        ))
                                                                                                    : createCommentVNode("", true),
                                                                                                visibleColumns.value.includes("limit")
                                                                                                    ? (openBlock(),
                                                                                                        createBlock(
                                                                                                            "td",
                                                                                                            {
                                                                                                                key: 4,
                                                                                                                class: "px-3 py-2.5 text-right tabular-nums",
                                                                                                            },
                                                                                                            toDisplayString(row.limit),
                                                                                                            1,
                                                                                                        ))
                                                                                                    : createCommentVNode("", true),
                                                                                                visibleColumns.value.includes("reviewer")
                                                                                                    ? (openBlock(),
                                                                                                        createBlock(
                                                                                                            "td",
                                                                                                            {
                                                                                                                key: 5,
                                                                                                                class: "px-3 py-2.5",
                                                                                                            },
                                                                                                            [
                                                                                                                withDirectives(
                                                                                                                    createVNode(
                                                                                                                        "select",
                                                                                                                        {
                                                                                                                            "onUpdate:modelValue": ($event) =>
                                                                                                                                (row.reviewer = $event),
                                                                                                                            "aria-label":
                                                                                                                                unref(t)(
                                                                                                                                    "Reviewer for ",
                                                                                                                                    "Revisor de ",
                                                                                                                                ) + localizedText(row.header),
                                                                                                                            class:
                                                                                                                                "h-8 max-w-44 rounded-md border border-transparent bg-transparent px-2 text-sm outline-none hover:border-input focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring",
                                                                                                                        },
                                                                                                                        [
                                                                                                                            (openBlock(),
                                                                                                                                createBlock(
                                                                                                                                    Fragment,
                                                                                                                                    null,
                                                                                                                                    renderList(reviewers, (reviewer) => {
                                                                                                                                        return createVNode(
                                                                                                                                            "option",
                                                                                                                                            {
                                                                                                                                                key: reviewer,
                                                                                                                                                value: reviewer,
                                                                                                                                            },
                                                                                                                                            toDisplayString(
                                                                                                                                                localizedText(reviewer),
                                                                                                                                            ),
                                                                                                                                            9,
                                                                                                                                            ["value"],
                                                                                                                                        );
                                                                                                                                    }),
                                                                                                                                    64,
                                                                                                                                )),
                                                                                                                        ],
                                                                                                                        8,
                                                                                                                        ["onUpdate:modelValue", "aria-label"],
                                                                                                                    ),
                                                                                                                    [[vModelSelect, row.reviewer]],
                                                                                                                ),
                                                                                                            ],
                                                                                                        ))
                                                                                                    : createCommentVNode("", true),
                                                                                                createVNode(
                                                                                                    "td",
                                                                                                    {
                                                                                                        class: "relative px-3 py-2.5",
                                                                                                        onFocusout: closeActionsWhenFocusLeaves,
                                                                                                    },
                                                                                                    [
                                                                                                        createVNode(
                                                                                                            unref(Button_default),
                                                                                                            {
                                                                                                                variant: "ghost",
                                                                                                                size: "icon-sm",
                                                                                                                "aria-label":
                                                                                                                    unref(t)(
                                                                                                                        "Open actions for ",
                                                                                                                        "Abrir acciones para ",
                                                                                                                    ) + localizedText(row.header),
                                                                                                                "aria-expanded":
                                                                                                                    openRowActions.value === row.id,
                                                                                                                onClick: ($event) =>
                                                                                                                    (openRowActions.value =
                                                                                                                        openRowActions.value === row.id
                                                                                                                            ? null
                                                                                                                            : row.id),
                                                                                                            },
                                                                                                            {
                                                                                                                default: withCtx(() => [
                                                                                                                    createVNode(unref(EllipsisIcon), {
                                                                                                                        "aria-hidden": "true",
                                                                                                                    }),
                                                                                                                ]),
                                                                                                                _: 1,
                                                                                                            },
                                                                                                            8,
                                                                                                            ["aria-label", "aria-expanded", "onClick"],
                                                                                                        ),
                                                                                                        openRowActions.value === row.id
                                                                                                            ? (openBlock(),
                                                                                                                createBlock(
                                                                                                                    "div",
                                                                                                                    {
                                                                                                                        key: 0,
                                                                                                                        role: "group",
                                                                                                                        "aria-label":
                                                                                                                            unref(t)(
                                                                                                                                "Actions for ",
                                                                                                                                "Acciones para ",
                                                                                                                            ) + localizedText(row.header),
                                                                                                                        class:
                                                                                                                            "absolute right-8 top-1 z-10 grid w-40 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-lg",
                                                                                                                    },
                                                                                                                    [
                                                                                                                        createVNode(
                                                                                                                            unref(Button_default),
                                                                                                                            {
                                                                                                                                variant: "ghost",
                                                                                                                                size: "sm",
                                                                                                                                class: "justify-start",
                                                                                                                                onClick: ($event) =>
                                                                                                                                    duplicateSection(row),
                                                                                                                            },
                                                                                                                            {
                                                                                                                                default: withCtx(() => [
                                                                                                                                    createTextVNode(
                                                                                                                                        toDisplayString(
                                                                                                                                            unref(t)(
                                                                                                                                                "Duplicate section",
                                                                                                                                                "Duplicar sección",
                                                                                                                                            ),
                                                                                                                                        ),
                                                                                                                                        1,
                                                                                                                                    ),
                                                                                                                                ]),
                                                                                                                                _: 1,
                                                                                                                            },
                                                                                                                            8,
                                                                                                                            ["onClick"],
                                                                                                                        ),
                                                                                                                        createVNode(
                                                                                                                            unref(Button_default),
                                                                                                                            {
                                                                                                                                variant: "ghost",
                                                                                                                                size: "sm",
                                                                                                                                class: "justify-start text-destructive",
                                                                                                                                onClick: ($event) =>
                                                                                                                                    removeSection(row.id),
                                                                                                                            },
                                                                                                                            {
                                                                                                                                default: withCtx(() => [
                                                                                                                                    createTextVNode(
                                                                                                                                        toDisplayString(
                                                                                                                                            unref(t)(
                                                                                                                                                "Remove section",
                                                                                                                                                "Eliminar sección",
                                                                                                                                            ),
                                                                                                                                        ),
                                                                                                                                        1,
                                                                                                                                    ),
                                                                                                                                ]),
                                                                                                                                _: 1,
                                                                                                                            },
                                                                                                                            8,
                                                                                                                            ["onClick"],
                                                                                                                        ),
                                                                                                                    ],
                                                                                                                    8,
                                                                                                                    ["aria-label"],
                                                                                                                ))
                                                                                                            : createCommentVNode("", true),
                                                                                                    ],
                                                                                                    32,
                                                                                                ),
                                                                                            ],
                                                                                        )
                                                                                );
                                                                            }),
                                                                            128,
                                                                        )),
                                                                    pageRows.value.length === 0
                                                                        ? (openBlock(),
                                                                            createBlock("tr", {key: 0}, [
                                                                                createVNode(
                                                                                    "td",
                                                                                    {
                                                                                        colspan: columnSpan.value,
                                                                                        class:
                                                                                            "px-4 py-12 text-center text-sm text-muted-foreground",
                                                                                    },
                                                                                    toDisplayString(
                                                                                        unref(t)(
                                                                                            "No document sections found.",
                                                                                            "No se encontraron secciones del documento.",
                                                                                        ),
                                                                                    ),
                                                                                    9,
                                                                                    ["colspan"],
                                                                                ),
                                                                            ]))
                                                                        : createCommentVNode("", true),
                                                                ]),
                                                            ],
                                                        ),
                                                    ],
                                                    8,
                                                    ["aria-label"],
                                                ),
                                                createVNode(
                                                    "div",
                                                    {
                                                        class:
                                                            "flex flex-col gap-3 px-4 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-6",
                                                    },
                                                    [
                                                        createVNode(
                                                            "p",
                                                            {
                                                                class: "text-sm text-muted-foreground",
                                                                "aria-live": "polite",
                                                            },
                                                            toDisplayString(selectionSummary.value),
                                                            1,
                                                        ),
                                                        createVNode(
                                                            "div",
                                                            {
                                                                class:
                                                                    "flex flex-wrap items-center justify-between gap-4 sm:justify-end",
                                                            },
                                                            [
                                                                createVNode(
                                                                    "label",
                                                                    {
                                                                        class: "flex items-center gap-2 text-sm text-muted-foreground",
                                                                    },
                                                                    [
                                                                        createTextVNode(
                                                                            toDisplayString(
                                                                                unref(t)("Rows per page", "Filas por página"),
                                                                            ) + " ",
                                                                            1,
                                                                        ),
                                                                        withDirectives(
                                                                            createVNode(
                                                                                "select",
                                                                                {
                                                                                    "onUpdate:modelValue": ($event) =>
                                                                                        (pageSize.value = $event),
                                                                                    class:
                                                                                        "h-8 rounded-md border border-input bg-background px-2 text-foreground",
                                                                                },
                                                                                [
                                                                                    createVNode("option", {value: 10}, "10"),
                                                                                    createVNode("option", {value: 20}, "20"),
                                                                                    createVNode("option", {value: 30}, "30"),
                                                                                ],
                                                                                8,
                                                                                ["onUpdate:modelValue"],
                                                                            ),
                                                                            [[vModelSelect, pageSize.value, void 0, {number: true}]],
                                                                        ),
                                                                    ],
                                                                ),
                                                                createVNode(
                                                                    "span",
                                                                    {class: "text-sm text-muted-foreground"},
                                                                    toDisplayString(unref(t)("Page ", "Página ")) +
                                                                    toDisplayString(page.value) +
                                                                    toDisplayString(unref(t)(" of ", " de ")) +
                                                                    toDisplayString(pageCount.value),
                                                                    1,
                                                                ),
                                                                createVNode("div", {class: "flex items-center gap-1"}, [
                                                                    createVNode(
                                                                        unref(Button_default),
                                                                        {
                                                                            variant: "outline",
                                                                            size: "icon",
                                                                            "aria-label": unref(t)(
                                                                                "Go to first page",
                                                                                "Ir a la primera página",
                                                                            ),
                                                                            disabled: page.value === 1,
                                                                            onClick: ($event) => (page.value = 1),
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(ChevronFirstIcon), {
                                                                                    "aria-hidden": "true",
                                                                                }),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                        8,
                                                                        ["aria-label", "disabled", "onClick"],
                                                                    ),
                                                                    createVNode(
                                                                        unref(Button_default),
                                                                        {
                                                                            variant: "outline",
                                                                            size: "icon",
                                                                            "aria-label": unref(t)(
                                                                                "Go to previous page",
                                                                                "Ir a la página anterior",
                                                                            ),
                                                                            disabled: page.value === 1,
                                                                            onClick: ($event) => page.value--,
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(ChevronLeftIcon), {
                                                                                    "aria-hidden": "true",
                                                                                }),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                        8,
                                                                        ["aria-label", "disabled", "onClick"],
                                                                    ),
                                                                    createVNode(
                                                                        unref(Button_default),
                                                                        {
                                                                            variant: "outline",
                                                                            size: "icon",
                                                                            "aria-label": unref(t)(
                                                                                "Go to next page",
                                                                                "Ir a la página siguiente",
                                                                            ),
                                                                            disabled: page.value === pageCount.value,
                                                                            onClick: ($event) => page.value++,
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(ChevronRightIcon), {
                                                                                    "aria-hidden": "true",
                                                                                }),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                        8,
                                                                        ["aria-label", "disabled", "onClick"],
                                                                    ),
                                                                    createVNode(
                                                                        unref(Button_default),
                                                                        {
                                                                            variant: "outline",
                                                                            size: "icon",
                                                                            "aria-label": unref(t)(
                                                                                "Go to last page",
                                                                                "Ir a la última página",
                                                                            ),
                                                                            disabled: page.value === pageCount.value,
                                                                            onClick: ($event) => (page.value = pageCount.value),
                                                                        },
                                                                        {
                                                                            default: withCtx(() => [
                                                                                createVNode(unref(ChevronLastIcon), {
                                                                                    "aria-hidden": "true",
                                                                                }),
                                                                            ]),
                                                                            _: 1,
                                                                        },
                                                                        8,
                                                                        ["aria-label", "disabled", "onClick"],
                                                                    ),
                                                                ]),
                                                            ],
                                                        ),
                                                    ],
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
// resources/js/components/dashboard/DashboardTable.vue
var _sfc_setup$1 = DashboardTable_vue_vue_type_script_setup_true_lang_default.setup;
DashboardTable_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/dashboard/DashboardTable.vue",
    );
    return _sfc_setup$1 ? _sfc_setup$1(props, ctx) : void 0;
};
var DashboardTable_default = DashboardTable_vue_vue_type_script_setup_true_lang_default;
// resources/js/components/dashboard/DashboardExample.vue?vue&type=script&setup=true&lang.ts
var DashboardExample_vue_vue_type_script_setup_true_lang_default = /*@__PURE__*/ defineComponent({
    __name: "DashboardExample",
    __ssrInlineRender: true,
    setup(__props) {
        const labels = {
            "Active Accounts": ["Active Accounts", "Cuentas activas"],
            "Acquisition needs attention": [
                "Acquisition needs attention",
                "La adquisición requiere atención",
            ],
            "Down 20% this period": ["Down 20% this period", "Bajó un 20 % en este período"],
            "Engagement exceeds targets": [
                "Engagement exceeds targets",
                "La interacción supera los objetivos",
            ],
            "Growth Rate": ["Growth Rate", "Tasa de crecimiento"],
            "New Customers": ["New Customers", "Nuevos clientes"],
            "Steady performance increase": [
                "Steady performance increase",
                "Crecimiento estable del rendimiento",
            ],
            "Strong user retention": ["Strong user retention", "Buena retención de usuarios"],
            "Total Revenue": ["Total Revenue", "Ingresos totales"],
            "Trending up this month": ["Trending up this month", "Tendencia al alza este mes"],
            "Visitors for the last 6 months": [
                "Visitors for the last 6 months",
                "Visitantes de los últimos 6 meses",
            ],
            "Meets growth projections": [
                "Meets growth projections",
                "Cumple las proyecciones de crecimiento",
            ],
        };

        function label(value) {
            const translation = labels[value];
            return translation ? t(...translation) : value;
        }

        const metrics = [
            {
                title: "Total Revenue",
                value: "$1,250.00",
                change: "+12.5%",
                detail: "Trending up this month",
                note: "Visitors for the last 6 months",
                direction: "up",
            },
            {
                title: "New Customers",
                value: "1,234",
                change: "-20%",
                detail: "Down 20% this period",
                note: "Acquisition needs attention",
                direction: "down",
            },
            {
                title: "Active Accounts",
                value: "45,678",
                change: "+12.5%",
                detail: "Strong user retention",
                note: "Engagement exceeds targets",
                direction: "up",
            },
            {
                title: "Growth Rate",
                value: "4.5%",
                change: "+4.5%",
                detail: "Steady performance increase",
                note: "Meets growth projections",
                direction: "up",
            },
        ];
        return (_ctx, _push, _parent, _attrs) => {
            _push(
                `<div${ssrRenderAttrs(mergeProps({class: "flex min-w-0 flex-col gap-6"}, _attrs))}><section${ssrRenderAttr("aria-label", unref(t)("Analytics overview", "Resumen de analítica"))} class="grid min-w-0 grid-cols-1 gap-4 @xl/main:grid-cols-2 @4xl/main:grid-cols-4"><!--[-->`,
            );
            ssrRenderList(metrics, (metric) => {
                _push(
                    ssrRenderComponent(
                        unref(Card_default),
                        {
                            key: metric.title,
                            class:
                                "h-[12.5rem] min-w-0 justify-between gap-0 bg-gradient-to-t from-primary/5 to-card pt-1.5",
                        },
                        {
                            default: withCtx((_, _push, _parent, _scopeId) => {
                                if (_push) {
                                    _push(
                                        ssrRenderComponent(
                                            unref(CardHeader_default),
                                            {class: "px-4 pt-4 pb-0"},
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push) {
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardDescription_default),
                                                                null,
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) _push(`${ssrInterpolate(label(metric.title))}`);
                                                                        else
                                                                            return [
                                                                                createTextVNode(toDisplayString(label(metric.title)), 1),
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
                                                                unref(CardTitle_default),
                                                                {class: "mt-1 text-3xl font-semibold tabular-nums"},
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push) _push(`${ssrInterpolate(metric.value)}`);
                                                                        else return [createTextVNode(toDisplayString(metric.value), 1)];
                                                                    }),
                                                                    _: 2,
                                                                },
                                                                _parent,
                                                                _scopeId,
                                                            ),
                                                        );
                                                        _push(
                                                            ssrRenderComponent(
                                                                unref(CardAction_default),
                                                                null,
                                                                {
                                                                    default: withCtx((_, _push, _parent, _scopeId) => {
                                                                        if (_push)
                                                                            _push(
                                                                                ssrRenderComponent(
                                                                                    unref(Badge_default),
                                                                                    {variant: "outline"},
                                                                                    {
                                                                                        default: withCtx((_, _push, _parent, _scopeId) => {
                                                                                            if (_push) {
                                                                                                if (metric.direction === "down")
                                                                                                    _push(
                                                                                                        ssrRenderComponent(
                                                                                                            unref(TrendingDownIcon),
                                                                                                            {
                                                                                                                class: "size-3",
                                                                                                                "aria-hidden": "true",
                                                                                                            },
                                                                                                            null,
                                                                                                            _parent,
                                                                                                            _scopeId,
                                                                                                        ),
                                                                                                    );
                                                                                                else
                                                                                                    _push(
                                                                                                        ssrRenderComponent(
                                                                                                            unref(TrendingUpIcon),
                                                                                                            {
                                                                                                                class: "size-3",
                                                                                                                "aria-hidden": "true",
                                                                                                            },
                                                                                                            null,
                                                                                                            _parent,
                                                                                                            _scopeId,
                                                                                                        ),
                                                                                                    );
                                                                                                _push(` ${ssrInterpolate(metric.change)}`);
                                                                                            } else
                                                                                                return [
                                                                                                    metric.direction === "down"
                                                                                                        ? (openBlock(),
                                                                                                            createBlock(unref(TrendingDownIcon), {
                                                                                                                key: 0,
                                                                                                                class: "size-3",
                                                                                                                "aria-hidden": "true",
                                                                                                            }))
                                                                                                        : (openBlock(),
                                                                                                            createBlock(unref(TrendingUpIcon), {
                                                                                                                key: 1,
                                                                                                                class: "size-3",
                                                                                                                "aria-hidden": "true",
                                                                                                            })),
                                                                                                    createTextVNode(
                                                                                                        " " + toDisplayString(metric.change),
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
                                                                        else
                                                                            return [
                                                                                createVNode(
                                                                                    unref(Badge_default),
                                                                                    {variant: "outline"},
                                                                                    {
                                                                                        default: withCtx(() => [
                                                                                            metric.direction === "down"
                                                                                                ? (openBlock(),
                                                                                                    createBlock(unref(TrendingDownIcon), {
                                                                                                        key: 0,
                                                                                                        class: "size-3",
                                                                                                        "aria-hidden": "true",
                                                                                                    }))
                                                                                                : (openBlock(),
                                                                                                    createBlock(unref(TrendingUpIcon), {
                                                                                                        key: 1,
                                                                                                        class: "size-3",
                                                                                                        "aria-hidden": "true",
                                                                                                    })),
                                                                                            createTextVNode(
                                                                                                " " + toDisplayString(metric.change),
                                                                                                1,
                                                                                            ),
                                                                                        ]),
                                                                                        _: 2,
                                                                                    },
                                                                                    1024,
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
                                                                unref(CardDescription_default),
                                                                null,
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(toDisplayString(label(metric.title)), 1),
                                                                    ]),
                                                                    _: 2,
                                                                },
                                                                1024,
                                                            ),
                                                            createVNode(
                                                                unref(CardTitle_default),
                                                                {class: "mt-1 text-3xl font-semibold tabular-nums"},
                                                                {
                                                                    default: withCtx(() => [
                                                                        createTextVNode(toDisplayString(metric.value), 1),
                                                                    ]),
                                                                    _: 2,
                                                                },
                                                                1024,
                                                            ),
                                                            createVNode(
                                                                unref(CardAction_default),
                                                                null,
                                                                {
                                                                    default: withCtx(() => [
                                                                        createVNode(
                                                                            unref(Badge_default),
                                                                            {variant: "outline"},
                                                                            {
                                                                                default: withCtx(() => [
                                                                                    metric.direction === "down"
                                                                                        ? (openBlock(),
                                                                                            createBlock(unref(TrendingDownIcon), {
                                                                                                key: 0,
                                                                                                class: "size-3",
                                                                                                "aria-hidden": "true",
                                                                                            }))
                                                                                        : (openBlock(),
                                                                                            createBlock(unref(TrendingUpIcon), {
                                                                                                key: 1,
                                                                                                class: "size-3",
                                                                                                "aria-hidden": "true",
                                                                                            })),
                                                                                    createTextVNode(" " + toDisplayString(metric.change), 1),
                                                                                ]),
                                                                                _: 2,
                                                                            },
                                                                            1024,
                                                                        ),
                                                                    ]),
                                                                    _: 2,
                                                                },
                                                                1024,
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
                                            unref(CardFooter_default),
                                            {
                                                class:
                                                    "mt-auto flex-col items-start gap-1.5 border-0 bg-transparent pt-3 pb-11 text-sm",
                                            },
                                            {
                                                default: withCtx((_, _push, _parent, _scopeId) => {
                                                    if (_push) {
                                                        _push(
                                                            `<div class="flex w-full items-start justify-between gap-2 font-medium"${_scopeId}><span class="min-w-0 flex-1"${_scopeId}>${ssrInterpolate(label(metric.detail))}</span>`,
                                                        );
                                                        if (metric.direction === "down")
                                                            _push(
                                                                ssrRenderComponent(
                                                                    unref(TrendingDownIcon),
                                                                    {
                                                                        class: "mt-0.5 size-4 shrink-0",
                                                                        "aria-hidden": "true",
                                                                    },
                                                                    null,
                                                                    _parent,
                                                                    _scopeId,
                                                                ),
                                                            );
                                                        else
                                                            _push(
                                                                ssrRenderComponent(
                                                                    unref(TrendingUpIcon),
                                                                    {
                                                                        class: "mt-0.5 size-4 shrink-0",
                                                                        "aria-hidden": "true",
                                                                    },
                                                                    null,
                                                                    _parent,
                                                                    _scopeId,
                                                                ),
                                                            );
                                                        _push(
                                                            `</div><div class="text-muted-foreground"${_scopeId}>${ssrInterpolate(label(metric.note))}</div>`,
                                                        );
                                                    } else
                                                        return [
                                                            createVNode(
                                                                "div",
                                                                {
                                                                    class:
                                                                        "flex w-full items-start justify-between gap-2 font-medium",
                                                                },
                                                                [
                                                                    createVNode(
                                                                        "span",
                                                                        {class: "min-w-0 flex-1"},
                                                                        toDisplayString(label(metric.detail)),
                                                                        1,
                                                                    ),
                                                                    metric.direction === "down"
                                                                        ? (openBlock(),
                                                                            createBlock(unref(TrendingDownIcon), {
                                                                                key: 0,
                                                                                class: "mt-0.5 size-4 shrink-0",
                                                                                "aria-hidden": "true",
                                                                            }))
                                                                        : (openBlock(),
                                                                            createBlock(unref(TrendingUpIcon), {
                                                                                key: 1,
                                                                                class: "mt-0.5 size-4 shrink-0",
                                                                                "aria-hidden": "true",
                                                                            })),
                                                                ],
                                                            ),
                                                            createVNode(
                                                                "div",
                                                                {class: "text-muted-foreground"},
                                                                toDisplayString(label(metric.note)),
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
                                            unref(CardHeader_default),
                                            {class: "px-4 pt-4 pb-0"},
                                            {
                                                default: withCtx(() => [
                                                    createVNode(
                                                        unref(CardDescription_default),
                                                        null,
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(toDisplayString(label(metric.title)), 1),
                                                            ]),
                                                            _: 2,
                                                        },
                                                        1024,
                                                    ),
                                                    createVNode(
                                                        unref(CardTitle_default),
                                                        {class: "mt-1 text-3xl font-semibold tabular-nums"},
                                                        {
                                                            default: withCtx(() => [
                                                                createTextVNode(toDisplayString(metric.value), 1),
                                                            ]),
                                                            _: 2,
                                                        },
                                                        1024,
                                                    ),
                                                    createVNode(
                                                        unref(CardAction_default),
                                                        null,
                                                        {
                                                            default: withCtx(() => [
                                                                createVNode(
                                                                    unref(Badge_default),
                                                                    {variant: "outline"},
                                                                    {
                                                                        default: withCtx(() => [
                                                                            metric.direction === "down"
                                                                                ? (openBlock(),
                                                                                    createBlock(unref(TrendingDownIcon), {
                                                                                        key: 0,
                                                                                        class: "size-3",
                                                                                        "aria-hidden": "true",
                                                                                    }))
                                                                                : (openBlock(),
                                                                                    createBlock(unref(TrendingUpIcon), {
                                                                                        key: 1,
                                                                                        class: "size-3",
                                                                                        "aria-hidden": "true",
                                                                                    })),
                                                                            createTextVNode(" " + toDisplayString(metric.change), 1),
                                                                        ]),
                                                                        _: 2,
                                                                    },
                                                                    1024,
                                                                ),
                                                            ]),
                                                            _: 2,
                                                        },
                                                        1024,
                                                    ),
                                                ]),
                                                _: 2,
                                            },
                                            1024,
                                        ),
                                        createVNode(
                                            unref(CardFooter_default),
                                            {
                                                class:
                                                    "mt-auto flex-col items-start gap-1.5 border-0 bg-transparent pt-3 pb-11 text-sm",
                                            },
                                            {
                                                default: withCtx(() => [
                                                    createVNode(
                                                        "div",
                                                        {class: "flex w-full items-start justify-between gap-2 font-medium"},
                                                        [
                                                            createVNode(
                                                                "span",
                                                                {class: "min-w-0 flex-1"},
                                                                toDisplayString(label(metric.detail)),
                                                                1,
                                                            ),
                                                            metric.direction === "down"
                                                                ? (openBlock(),
                                                                    createBlock(unref(TrendingDownIcon), {
                                                                        key: 0,
                                                                        class: "mt-0.5 size-4 shrink-0",
                                                                        "aria-hidden": "true",
                                                                    }))
                                                                : (openBlock(),
                                                                    createBlock(unref(TrendingUpIcon), {
                                                                        key: 1,
                                                                        class: "mt-0.5 size-4 shrink-0",
                                                                        "aria-hidden": "true",
                                                                    })),
                                                        ],
                                                    ),
                                                    createVNode(
                                                        "div",
                                                        {class: "text-muted-foreground"},
                                                        toDisplayString(label(metric.note)),
                                                        1,
                                                    ),
                                                ]),
                                                _: 2,
                                            },
                                            1024,
                                        ),
                                    ];
                            }),
                            _: 2,
                        },
                        _parent,
                    ),
                );
            });
            _push(`<!--]--></section>`);
            _push(ssrRenderComponent(DashboardChart_default, null, null, _parent));
            _push(ssrRenderComponent(DashboardTable_default, null, null, _parent));
            _push(`</div>`);
        };
    },
});
// resources/js/components/dashboard/DashboardExample.vue
var _sfc_setup = DashboardExample_vue_vue_type_script_setup_true_lang_default.setup;
DashboardExample_vue_vue_type_script_setup_true_lang_default.setup = (props, ctx) => {
    const ssrContext = useSSRContext();
    (ssrContext.modules || (ssrContext.modules = /* @__PURE__ */ new Set())).add(
        "resources/js/components/dashboard/DashboardExample.vue",
    );
    return _sfc_setup ? _sfc_setup(props, ctx) : void 0;
};
var DashboardExample_default = DashboardExample_vue_vue_type_script_setup_true_lang_default;
export {DashboardExample_default as default};

//# sourceMappingURL=DashboardExample-DFWhFPhj.js.map
