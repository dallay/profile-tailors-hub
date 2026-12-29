import {computed, ref} from "vue";

// resources/js/lib/locale.ts
function savedLanguage() {
    try {
        return typeof window !== "undefined" && window.localStorage.getItem("language") === "es";
    } catch {
        return false;
    }
}

var spanish = ref(savedLanguage());
var language = computed(() => (spanish.value ? "es" : "en"));

function t(en, es) {
    return spanish.value ? es : en;
}

function setLanguage(value) {
    spanish.value = value === "es";
    if (typeof document !== "undefined") document.documentElement.lang = value;
    try {
        window.localStorage.setItem("language", value);
    } catch {
        return;
    }
}

function changeLanguage() {
    setLanguage(spanish.value ? "en" : "es");
}

if (typeof document !== "undefined") document.documentElement.lang = t("en", "es");
export {language as n, t as r, changeLanguage as t};

//# sourceMappingURL=locale-BA1VkC-f.js.map
