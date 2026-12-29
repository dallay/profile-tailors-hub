import type { Locale } from '../shared/i18n/locales';

type Preference = 'language' | 'theme';

export function storePreference(key: 'language', value: Locale): void;
export function storePreference(key: 'theme', value: 'light' | 'dark' | 'system'): void;
export function storePreference(key: Preference, value: string) {
    if (typeof window === 'undefined') return;
    const { hostname, protocol } = window.location;
    const secure = protocol === 'https:';
    const shared = secure && (hostname === 'profiletailors.com' || hostname.endsWith('.profiletailors.com'));
    try {
        document.cookie =
            'pt_' +
            key +
            '=' +
            value +
            '; Path=/; Max-Age=31536000; SameSite=Lax' +
            (secure ? '; Secure' : '') +
            (shared ? '; Domain=profiletailors.com' : '');
    } catch {
        // This origin can still remember the preference without cookies.
    }
    try {
        window.localStorage.setItem(key, value);
    } catch {
        // The current page still uses the selected preference.
    }
}
