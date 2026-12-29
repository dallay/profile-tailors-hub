import { useI18n } from 'vue-i18n';
import { deliveryError } from '@/features/social/domain/errors';

/** Reader-facing names for a post's state and for the delivery errors a channel reports. */
export function usePostLabels() {
    const i18n = useI18n();
    const { t } = i18n;

    function stateLabel(state: string) {
        const key = `social.states.${state}`;
        return i18n.te(key) ? t(key) : state.charAt(0).toUpperCase() + state.slice(1);
    }

    function errorText(value: string) {
        const key = deliveryError(value);
        return key ? t(key) : value;
    }

    return { stateLabel, errorText };
}
