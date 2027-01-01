<script lang="ts" setup>
import { CalendarClock, CircleCheck, Maximize2 } from '@lucide/vue';
import { computed, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Popover, PopoverAnchor, PopoverContent } from '@/components/ui/popover';
import CalendarPostActions, {
    type CalendarPostAction,
} from '@/modules/social/presentation/components/CalendarPostActions.vue';
import CalendarPostBody from '@/modules/social/presentation/components/CalendarPostBody.vue';
import CalendarPostReschedule from '@/modules/social/presentation/components/CalendarPostReschedule.vue';
import { useCalendarPost } from '@/modules/social/application/useCalendarPost';
import type { ChannelAccount } from '@/modules/social/domain/account-shares';
import type { PublishingPost } from '@/modules/social/domain/posts';
import { wallTime } from '@/modules/social/domain/time';

/**
 * A post opened beside its calendar entry. One that went out is read-only; one that has not can be
 * sent now, moved, edited or put away from here.
 */
const props = defineProps<{
    post: PublishingPost | null;
    anchor: HTMLElement | null;
    accounts: ChannelAccount[];
    mediaBase: string;
    zone: string;
    busy?: boolean;
}>();
const emit = defineEmits<{
    close: [];
    details: [post: PublishingPost];
    action: [post: PublishingPost, action: CalendarPostAction];
    reschedule: [post: PublishingPost, local: string];
}>();
const { t } = useI18n();
const { author, when, published, state, actions, liveUrl } = useCalendarPost(
    () => props.post,
    () => props.accounts,
    () => props.zone,
);

const rescheduling = shallowRef<PublishingPost>();
watch([() => props.post?.id, () => actions.value?.reschedule], () => (rescheduling.value = undefined));
const label = computed(() =>
    published.value
        ? t('social.post.published.label', { author: author.value.name, when: when.value })
        : t('social.post.details.label', {
              author: author.value.name,
              when: when.value || t('social.post.details.noTime'),
          }),
);
</script>

<template>
    <Popover :open="Boolean(post && anchor)" @update:open="(open) => !open && emit('close')">
        <PopoverAnchor :reference="anchor ?? undefined" />
        <PopoverContent
            v-if="post"
            :aria-label="label"
            align="start"
            class="w-[min(26rem,calc(100vw-2rem))] gap-0 p-0"
            side="right"
        >
            <header class="flex items-center gap-1 border-b py-2 pr-2 pl-4">
                <p class="min-w-0 flex-1 truncate text-sm font-semibold tabular-nums">
                    {{ when || t('social.post.details.noTime') }}
                    <span class="ml-1 inline-flex items-center gap-1 text-xs font-normal text-muted-foreground">
                        <CircleCheck v-if="published" aria-hidden="true" class="size-3.5" />
                        <span v-else aria-hidden="true">·</span>
                        {{ state }}
                    </span>
                </p>
                <Button
                    v-if="actions?.reschedule"
                    :aria-label="t('social.post.details.reschedule')"
                    :aria-pressed="Boolean(rescheduling)"
                    :disabled="busy"
                    size="icon-sm"
                    variant="ghost"
                    @click="rescheduling = rescheduling ? undefined : post"
                >
                    <CalendarClock />
                </Button>
                <Button
                    :aria-label="t('social.post.published.details')"
                    size="icon-sm"
                    variant="ghost"
                    @click="emit('details', post)"
                >
                    <Maximize2 />
                </Button>
            </header>
            <CalendarPostReschedule
                v-if="rescheduling && actions?.reschedule"
                :busy="busy"
                :initial="rescheduling.due_at ? wallTime(rescheduling.due_at, zone) : ''"
                :zone="zone"
                @back="rescheduling = undefined"
                @pick="(local) => rescheduling && emit('reschedule', rescheduling, local)"
            />
            <template v-else>
                <CalendarPostBody :author="author" :media-base="mediaBase" :post="post" class="px-4 py-3" />
                <footer v-if="actions || liveUrl" class="border-t px-4 py-3">
                    <CalendarPostActions
                        :actions="actions"
                        :busy="busy"
                        :live-url="liveUrl"
                        @action="(action) => emit('action', post!, action)"
                    />
                </footer>
            </template>
        </PopoverContent>
    </Popover>
</template>
