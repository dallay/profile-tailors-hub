<script lang="ts" setup>
import { CalendarClock, CircleCheck } from '@lucide/vue';
import { computed, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog';
import CalendarPostActions, {
    type CalendarPostAction,
} from '@/modules/social/presentation/components/CalendarPostActions.vue';
import CalendarPostBody from '@/modules/social/presentation/components/CalendarPostBody.vue';
import CalendarPostReschedule from '@/modules/social/presentation/components/CalendarPostReschedule.vue';
import { useCalendarPost } from '@/modules/social/application/useCalendarPost';
import type { ChannelAccount } from '@/modules/social/domain/account-shares';
import type { PublishingPost } from '@/modules/social/domain/posts';
import { wallTime } from '@/modules/social/domain/time';

/** A post from the calendar shown whole, with the same actions as beside its entry. */
const props = defineProps<{
    post: PublishingPost | null;
    accounts: ChannelAccount[];
    mediaBase: string;
    zone: string;
    busy?: boolean;
}>();
const emit = defineEmits<{
    close: [];
    action: [post: PublishingPost, action: CalendarPostAction];
    reschedule: [post: PublishingPost, local: string];
}>();
const { t } = useI18n();
const { author, when, published, state, actions, liveUrl, createdBy } = useCalendarPost(
    () => props.post,
    () => props.accounts,
    () => props.zone,
);

const rescheduling = shallowRef<PublishingPost>();
watch([() => props.post?.id, () => actions.value?.reschedule], () => (rescheduling.value = undefined));
const title = computed(() => {
    if (!when.value) return t('social.post.details.noTime');
    if (published.value) return t('social.post.details.publishedOn', { when: when.value });
    if (props.post?.state === 'scheduled') return t('social.post.details.scheduledFor', { when: when.value });
    return when.value;
});
</script>

<template>
    <Dialog :open="Boolean(post)" @update:open="(open) => !open && emit('close')">
        <DialogContent v-if="post" class="flex max-h-[90vh] flex-col gap-0 p-0 sm:max-w-2xl">
            <header class="flex items-center gap-1 border-b py-3 pr-12 pl-6">
                <div class="min-w-0 flex-1">
                    <DialogTitle class="truncate text-sm font-semibold tabular-nums">{{ title }}</DialogTitle>
                    <DialogDescription class="inline-flex items-center gap-1 text-xs">
                        <CircleCheck v-if="published" aria-hidden="true" class="size-3.5" />
                        {{ state }}
                    </DialogDescription>
                </div>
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
            </header>
            <CalendarPostReschedule
                v-if="rescheduling && actions?.reschedule"
                :busy="busy"
                :initial="rescheduling.due_at ? wallTime(rescheduling.due_at, zone) : ''"
                :zone="zone"
                class="mx-auto w-80"
                @back="rescheduling = undefined"
                @pick="(local) => rescheduling && emit('reschedule', rescheduling, local)"
            />
            <CalendarPostBody
                v-else
                :author="author"
                :media-base="mediaBase"
                :post="post"
                class="min-h-64 overflow-y-auto px-6 py-5"
                full
            />
            <footer class="flex flex-wrap items-center justify-between gap-3 border-t px-6 py-3">
                <p class="text-sm text-muted-foreground">{{ createdBy }}</p>
                <CalendarPostActions
                    v-if="!rescheduling"
                    :actions="actions"
                    :busy="busy"
                    :live-url="liveUrl"
                    @action="(action) => emit('action', post!, action)"
                />
            </footer>
        </DialogContent>
    </Dialog>
</template>
