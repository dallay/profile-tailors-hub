<script lang="ts" setup>
import { Ellipsis, Plus } from '@lucide/vue';
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import IdeaCard from '@/modules/ideas/presentation/components/IdeaCard.vue';
import { dropIndex, placementBefore, stepBefore, type Column, type IdeaTag } from '@/modules/ideas/domain/board';
import { cn } from '@/lib/utils';

const props = defineProps<{
    column: Column;
    label: string;
    tags: ReadonlyMap<string, IdeaTag>;
    workspaceId: string;
    truncated: boolean;
    destinations: { id: string | null; label: string }[];
    /** Dragging is off while tags filter the board: a hidden idea would make the order ambiguous. */
    draggable: boolean;
}>();

const emit = defineEmits<{
    open: [id: string];
    create: [];
    move: [id: string, groupId: string | null, before: string | null];
    rename: [];
    delete: [];
}>();
const { t } = useI18n();

/** Where a drop would land, counted over the column as shown; null when nothing is dragged over it. */
const dropAt = ref<number | null>(null);
const list = ref<HTMLOListElement>();

function over(event: DragEvent) {
    if (!props.draggable || !event.dataTransfer?.types.includes('application/x-idea')) return;
    event.preventDefault();
    const cards = list.value?.querySelectorAll<HTMLElement>(':scope > li[data-idea]') ?? [];
    const middles = Array.from(cards, (card) => {
        const { top, height } = card.getBoundingClientRect();
        return top + height / 2;
    });
    dropAt.value = dropIndex(middles, event.clientY);
}

function stepTarget(index: number, direction: -1 | 1) {
    return stepBefore(props.column.ideas, index, direction, props.truncated);
}

function step(index: number, direction: -1 | 1) {
    const target = stepTarget(index, direction);
    if (target) emit('move', props.column.ideas[index].id, props.column.group?.id ?? null, target.before);
}

function drop(event: DragEvent) {
    const id = event.dataTransfer?.getData('application/x-idea');
    const at = dropAt.value ?? props.column.ideas.length;
    dropAt.value = null;
    if (!id) return;
    event.preventDefault();
    // The server counts places without the dragged idea, wherever it came from.
    const index = props.column.ideas.slice(0, at).filter((idea) => idea.id !== id).length;
    const before = placementBefore(props.column.ideas, id, index);
    emit('move', id, props.column.group?.id ?? null, before);
}

function leave(event: DragEvent) {
    if (!(event.currentTarget as HTMLElement).contains(event.relatedTarget as Node | null)) dropAt.value = null;
}
</script>

<template>
    <section
        :aria-label="label"
        class="flex max-h-full w-72 shrink-0 flex-col rounded-xl border bg-muted/40"
        @dragover="over"
        @dragleave="leave"
        @drop="drop"
    >
        <header class="flex items-center gap-2 px-3 pt-3 pb-2">
            <h2 class="min-w-0 truncate text-sm font-medium">{{ label }}</h2>
            <Badge class="tabular-nums" variant="secondary">{{ column.ideas.length }}</Badge>
            <div class="ml-auto flex items-center">
                <Button
                    :aria-label="t('ideas.groups.addIdea', { group: label })"
                    class="size-7"
                    size="icon"
                    variant="ghost"
                    @click="emit('create')"
                >
                    <Plus />
                </Button>
                <DropdownMenu v-if="column.group">
                    <DropdownMenuTrigger as-child>
                        <Button
                            :aria-label="t('ideas.groups.actions', { group: label })"
                            class="size-7"
                            size="icon"
                            variant="ghost"
                        >
                            <Ellipsis />
                        </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                        <DropdownMenuItem @select="emit('rename')">{{ t('ideas.groups.rename') }}</DropdownMenuItem>
                        <DropdownMenuItem v-if="column.group.canDelete" variant="destructive" @select="emit('delete')">
                            {{ t('ideas.groups.delete') }}
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
        </header>
        <ol ref="list" class="grid min-h-16 content-start gap-2 overflow-y-auto px-2 pb-2">
            <li
                v-for="(idea, index) in column.ideas"
                :key="idea.id"
                :class="
                    cn(
                        'relative',
                        dropAt === index &&
                            'before:absolute before:inset-x-1 before:-top-1.5 before:h-0.5 before:rounded before:bg-primary',
                        dropAt === index + 1 &&
                            index === column.ideas.length - 1 &&
                            'after:absolute after:inset-x-1 after:-bottom-1.5 after:h-0.5 after:rounded after:bg-primary',
                    )
                "
                data-idea
            >
                <IdeaCard
                    :destinations="destinations"
                    :draggable="draggable"
                    :idea="idea"
                    :steps="{ up: index > 0, down: stepTarget(index, 1) !== null }"
                    :tags="tags"
                    :workspace-id="workspaceId"
                    @move="(groupId) => emit('move', idea.id, groupId, null)"
                    @step="(direction) => step(index, direction)"
                    @open="emit('open', idea.id)"
                />
            </li>
            <li
                v-if="!column.ideas.length"
                :class="
                    cn(
                        'grid h-16 place-items-center rounded-lg border border-dashed text-xs text-muted-foreground',
                        dropAt !== null && 'border-primary text-foreground',
                    )
                "
            >
                {{ t('ideas.groups.empty') }}
            </li>
        </ol>
    </section>
</template>
