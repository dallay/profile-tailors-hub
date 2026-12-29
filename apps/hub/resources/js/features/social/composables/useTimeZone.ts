import { ref } from 'vue';

/** The time zone the page reads and writes wall-clock times in, starting from the browser's own. */
export function useTimeZone() {
    const zone = ref(Intl.DateTimeFormat().resolvedOptions().timeZone);
    const zones = [...new Set([zone.value, 'UTC', ...Intl.supportedValuesOf('timeZone')])];
    return { zone, zones };
}
