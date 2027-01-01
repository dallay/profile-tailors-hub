<script lang="ts" setup>
import { Smile } from '@lucide/vue';
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import EmojiGrid from '@/modules/ideas/presentation/components/EmojiGrid.vue';

const icon = defineModel<string | null>({ required: true });
const { t } = useI18n();
const open = ref(false);

function pick(choice: string | null) {
    icon.value = choice;
    open.value = false;
}
</script>

<template>
    <Popover v-model:open="open">
        <PopoverTrigger as-child>
            <Button
                :aria-label="icon ? t('ideas.templates.icons.change', { icon }) : t('ideas.templates.icons.choose')"
                size="icon"
                type="button"
                variant="outline"
            >
                <span v-if="icon" aria-hidden="true" class="text-lg leading-none">{{ icon }}</span>
                <Smile v-else />
            </Button>
        </PopoverTrigger>
        <PopoverContent align="start" class="w-auto">
            <EmojiGrid :selected="icon" @pick="pick" />
            <Button v-if="icon" size="sm" type="button" variant="ghost" @click="pick(null)">
                {{ t('ideas.templates.icons.none') }}
            </Button>
        </PopoverContent>
    </Popover>
</template>
