import { i18n } from './i18n';
import { LOCALES } from './locales';
import { collectMessages, type MessageTree } from './messages';

// Root-relative globs give keys like /resources/js/modules/auth/presentation/i18n/en.json, which name the module.
const messages = collectMessages(
    import.meta.glob<{ default: MessageTree }>(
        ['/resources/js/modules/*/presentation/i18n/*.json', '/resources/js/shared/i18n/messages/*.json'],
        {
            eager: true,
        },
    ),
    LOCALES,
);
for (const locale of LOCALES) i18n.global.setLocaleMessage(locale, messages[locale]);

export { i18n };
