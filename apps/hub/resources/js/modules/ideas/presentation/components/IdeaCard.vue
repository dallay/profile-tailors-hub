<script lang="ts" setup>
import { ArrowDown, ArrowRightLeft, ArrowUp, Lock } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import TagBadge from '@/modules/ideas/presentation/components/TagBadge.vue';
import type { IdeaCard, IdeaTag } from '@/modules/ideas/domain/board';

const props = defineProps<{
    idea: IdeaCard;
    tags: ReadonlyMap<string, IdeaTag>;
    workspaceId: string;
    /** Every column it could move to, as id and label; null is Unassigned. */
    destinations: { id: string | null; label: string }[];
    draggable?: boolean;
    /** Whether it can move one place up or down in its column; absent outside the board. */
    steps?: { up: boolean; down: boolean };
}>();

const emit = defineEmits<{ open: []; move: [groupId: string | null]; step: [direction: -1 | 1] }>();
const { t } = useI18n();

const title = computed(() => props.idea.title || props.idea.excerpt.split('\n')[0] || t('ideas.card.untitled'));
// The excerpt repeats the title when the idea has none; skip that first line then.
const excerpt = computed(() =>
    props.idea.title ? props.idea.excerpt : props.idea.excerpt.split('\n').slice(1).join('\n'),
);
const tagList = computed(() => props.idea.tagIds.flatMap((id) => props.tags.get(id) ?? []));
const cover = computed(() =>
    props.idea.mediaIds[0] ? `/w/${props.workspaceId}/media/${props.idea.mediaIds[0]}` : null,
);
const elsewhere = computed(() => props.destinations.filter((place) => place.id !== props.idea.groupId));

function drag(event: DragEvent) {
    event.dataTransfer?.setData('application/x-idea', props.idea.id);
    if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move';
}
</script>

<template>
    <article
        :draggable="draggable"
        class="group/idea relative grid gap-2 rounded-lg border bg-card p-3 text-left shadow-xs transition-colors hover:border-foreground/20 focus-within:ring-2 focus-within:ring-ring"
        @dragstart="drag"
    >
        <img v-if="cover" :src="cover" alt="" class="aspect-video w-full rounded-md object-cover" loading="lazy" />
        <h3 class="pr-7 text-sm leading-snug font-medium break-words">
            <button
                class="text-left after:absolute after:inset-0 focus-visible:outline-none"
                type="button"
                @click.stop="emit('open')"
            >
                {{ title }}
            </button>
        </h3>
        <p v-if="excerpt" class="line-clamp-3 text-sm break-words whitespace-pre-line text-muted-foreground">
            {{ excerpt }}
        </p>
        <ul v-if="tagList.length" class="relative flex flex-wrap gap-1">
            <li v-for="tag in tagList" :key="tag.id"><TagBadge :color="tag.color" :name="tag.name" /></li>
        </ul>
        <footer class="flex items-center gap-2 text-xs text-muted-foreground">
            <span v-if="idea.visibility === 'private'" class="inline-flex items-center gap-1">
                <Lock aria-hidden="true" class="size-3" />{{ t('ideas.card.private') }}
            </span>
            <span v-else-if="!idea.mine" class="truncate">{{ t('ideas.card.by', { author: idea.author }) }}</span>
        </footer>
        <DropdownMenu v-if="elsewhere.length || steps?.up || steps?.down">
            <DropdownMenuTrigger as-child>
                <Button
                    :aria-label="t('ideas.card.move', { idea: title })"
                    class="absolute top-1.5 right-1.5 z-10 size-7 opacity-0 group-hover/idea:opacity-100 focus-visible:opacity-100 data-[state=open]:opacity-100"
                    size="icon"
                    variant="ghost"
                    @click.stop
                >
                    <ArrowRightLeft />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" @click.stop>
                <template v-if="steps?.up || steps?.down">
                    <DropdownMenuItem v-if="steps.up" @select="emit('step', -1)">
                        <ArrowUp />{{ t('ideas.card.moveUp') }}
                    </DropdownMenuItem>
                    <DropdownMenuItem v-if="steps.down" @select="emit('step', 1)">
                        <ArrowDown />{{ t('ideas.card.moveDown') }}
                    </DropdownMenuItem>
                    <DropdownMenuSeparator v-if="elsewhere.length" />
                </template>
                <DropdownMenuLabel v-if="elsewhere.length">{{ t('ideas.card.moveTo') }}</DropdownMenuLabel>
                <DropdownMenuItem
                    v-for="place in elsewhere"
                    :key="place.id ?? 'unassigned'"
                    @select="emit('move', place.id)"
                >
                    {{ place.label }}
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    </article>
</template>
