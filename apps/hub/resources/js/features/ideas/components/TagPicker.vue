<script lang="ts" setup>
import { Plus, Tag } from '@lucide/vue';
import { ref, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Separator } from '@/components/ui/separator';
import { tagColors, tagTones, type IdeaTag, type TagColor } from '@/features/ideas/domain/board';
import { cn } from '@/lib/utils';

const props = defineProps<{
    tags: IdeaTag[];
    /** Adds a tag and returns its id, or null when the server refused it. */
    createTag: (name: string, color: TagColor) => Promise<string | null>;
}>();
const chosen = defineModel<string[]>({ required: true });

const { t } = useI18n();
const id = useId();
const name = ref('');
const color = ref<TagColor>('blue');
const adding = ref(false);
const nameField = ref<{ $el: HTMLInputElement } | null>(null);

function toggle(tag: string, on: boolean) {
    chosen.value = on ? [...chosen.value, tag] : chosen.value.filter((other) => other !== tag);
}

async function add() {
    const trimmed = name.value.trim();
    if (!trimmed || adding.value) return;
    // The button disables itself while the tag is saved; focus stays in the popover, or the
    // popover closes and the next Escape would close the whole editor.
    nameField.value?.$el.focus();
    adding.value = true;
    try {
        const created = await props.createTag(trimmed, color.value);
        if (!created) return;
        chosen.value = [...chosen.value, created];
        name.value = '';
    } finally {
        adding.value = false;
    }
}
</script>

<template>
    <Popover>
        <PopoverTrigger as-child>
            <Button size="sm" type="button" variant="outline">
                <Tag data-icon="inline-start" />
                {{ t('ideas.editor.tags') }}
                <Badge v-if="chosen.length" variant="secondary">{{ chosen.length }}</Badge>
            </Button>
        </PopoverTrigger>
        <PopoverContent align="end" class="w-72">
            <fieldset v-if="tags.length" class="flex max-h-56 flex-col gap-1 overflow-y-auto">
                <legend class="sr-only">{{ t('ideas.editor.tags') }}</legend>
                <Field v-for="tag in tags" :key="tag.id" class="gap-2 rounded-md px-1 py-1" orientation="horizontal">
                    <Checkbox
                        :id="`${id}-${tag.id}`"
                        :model-value="chosen.includes(tag.id)"
                        @update:model-value="toggle(tag.id, $event === true)"
                    />
                    <Label
                        :class="
                            cn(
                                'cursor-pointer truncate rounded-md px-1.5 py-0.5 text-xs font-medium',
                                tagTones[tag.color],
                            )
                        "
                        :for="`${id}-${tag.id}`"
                    >
                        {{ tag.name }}
                    </Label>
                </Field>
            </fieldset>
            <p v-else class="text-sm text-muted-foreground">{{ t('ideas.editor.noTags') }}</p>
            <Separator />
            <div class="flex flex-col gap-2">
                <Field>
                    <FieldLabel :for="`${id}-name`" :text="t('ideas.editor.newTag')" />
                    <Input
                        :id="`${id}-name`"
                        ref="nameField"
                        v-model="name"
                        :placeholder="t('ideas.editor.newTagPlaceholder')"
                        maxlength="40"
                        @keydown.enter.prevent="add"
                    />
                </Field>
                <div class="flex gap-2">
                    <Field class="flex-1">
                        <FieldLabel :for="`${id}-color`" :text="t('ideas.editor.tagColor')" class="sr-only" />
                        <NativeSelect :id="`${id}-color`" v-model="color">
                            <NativeSelectOption v-for="option in tagColors" :key="option" :value="option">
                                {{ t(`ideas.colors.${option}`) }}
                            </NativeSelectOption>
                        </NativeSelect>
                    </Field>
                    <Button :disabled="!name.trim() || adding" type="button" variant="outline" @click="add">
                        <Plus data-icon="inline-start" />{{ t('ideas.editor.addTag') }}
                    </Button>
                </div>
            </div>
        </PopoverContent>
    </Popover>
</template>
