<script lang="ts" setup>
import { Tags, X } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import TagBadge from '@/modules/ideas/presentation/components/TagBadge.vue';
import type { IdeaTag } from '@/modules/ideas/domain/board';

defineProps<{ tags: IdeaTag[] }>();
const chosen = defineModel<string[]>({ required: true });
const emit = defineEmits<{ delete: [tag: IdeaTag] }>();
const { t } = useI18n();

function toggle(id: string, on: boolean | 'indeterminate') {
    chosen.value = on === true ? [...chosen.value, id] : chosen.value.filter((tag) => tag !== id);
}
</script>

<template>
    <Popover>
        <PopoverTrigger as-child>
            <Button size="sm" variant="outline">
                <Tags data-icon="inline-start" />{{ t('ideas.tags.filter') }}
                <Badge v-if="chosen.length" class="tabular-nums" variant="secondary">{{ chosen.length }}</Badge>
            </Button>
        </PopoverTrigger>
        <PopoverContent align="end" class="grid w-64 gap-2 p-2">
            <p class="px-1 text-xs font-medium text-muted-foreground">{{ t('ideas.tags.filterLabel') }}</p>
            <p v-if="!tags.length" class="px-1 text-sm text-muted-foreground">{{ t('ideas.tags.none') }}</p>
            <ul v-else class="grid gap-0.5">
                <li
                    v-for="tag in tags"
                    :key="tag.id"
                    class="flex items-center gap-2 rounded-md px-1 py-1 hover:bg-muted"
                >
                    <Checkbox
                        :id="`tag-filter-${tag.id}`"
                        :model-value="chosen.includes(tag.id)"
                        @update:model-value="toggle(tag.id, $event)"
                    />
                    <label :for="`tag-filter-${tag.id}`" class="min-w-0 flex-1 cursor-pointer">
                        <span class="sr-only">{{ tag.name }}</span>
                        <TagBadge :color="tag.color" :name="tag.name" aria-hidden="true" />
                    </label>
                    <Button
                        v-if="tag.canDelete"
                        :aria-label="t('ideas.tags.delete', { tag: tag.name })"
                        class="size-6"
                        size="icon"
                        variant="ghost"
                        @click="emit('delete', tag)"
                    >
                        <X />
                    </Button>
                </li>
            </ul>
            <Button v-if="chosen.length" size="sm" variant="ghost" @click="chosen = []">{{
                t('ideas.tags.clear')
            }}</Button>
        </PopoverContent>
    </Popover>
</template>
