import { i18n } from './i18n';
import { LOCALES } from './locales';
import { collectMessages, type MessageTree } from './messages';

const messages = collectMessages(
    import.meta.glob<{ default: MessageTree }>(['../../features/*/i18n/*.json', './messages/*.json'], {
        eager: true,
    }),
    LOCALES,
);
for (const locale of LOCALES) i18n.global.setLocaleMessage(locale, messages[locale]);

export { i18n };
