import { computed, type MaybeRefOrGetter, toValue } from 'vue';
import { useI18n } from 'vue-i18n';
import { ownAccount, type ChannelAccount } from '@/features/social/domain/account-shares';
import { isPublished, livePostUrl, postActions, type PublishingPost } from '@/features/social/domain/posts';

/** What a post opened from the calendar shows: who posts it, when, and what the reader may do to it. */
export function useCalendarPost(
    post: MaybeRefOrGetter<PublishingPost | null | undefined>,
    accounts: MaybeRefOrGetter<ChannelAccount[]>,
    zone: MaybeRefOrGetter<string>,
) {
    const { t, locale } = useI18n();

    const author = computed(() => {
        const entry = toValue(post);
        if (!entry) return { name: '', avatarUrl: null };
        const account = entry.mine ? ownAccount(toValue(accounts), entry.network) : undefined;
        return { name: account?.displayName || entry.author, avatarUrl: account?.avatarUrl ?? null };
    });
    const when = computed(() => {
        const due = toValue(post)?.due_at;
        if (!due) return '';
        return new Intl.DateTimeFormat(locale.value, {
            month: 'short',
            day: 'numeric',
            hour: 'numeric',
            minute: '2-digit',
            timeZone: toValue(zone),
        }).format(due * 1000);
    });
    const published = computed(() => Boolean(toValue(post) && isPublished(toValue(post)!)));
    const state = computed(() => {
        const entry = toValue(post);
        return entry ? t(`social.states.${entry.state}`) : '';
    });
    const actions = computed(() => {
        const entry = toValue(post);
        return entry && !published.value ? postActions(entry) : null;
    });
    const liveUrl = computed(() => {
        const entry = toValue(post);
        return entry ? livePostUrl(entry) : null;
    });
    const createdBy = computed(() => {
        const entry = toValue(post);
        if (!entry) return '';
        return entry.mine
            ? t('social.post.card.createdByYou')
            : t('social.post.card.createdBy', { author: entry.author });
    });

    return { author, when, published, state, actions, liveUrl, createdBy };
}
