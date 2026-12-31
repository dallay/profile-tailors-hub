<script lang="ts" setup>
import { nextTick, ref, useId } from 'vue';
import { ArrowDown, ArrowUp, Trash2 } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect } from '@/components/ui/native-select';
import { Textarea } from '@/components/ui/textarea';
import {
    type Block,
    type BlockProblem,
    blockProblems,
    type BlockType,
    blockTypes,
    emptyBlock,
    maxBlocks,
    type NewsletterDocument,
} from '@/lib/newsletter-document';
import { cn } from 'cn';

/**
 * Edits a block document with plain form fields: one group per block, in order. Text fields only
 * take plain text, so pasted content arrives without markup; the server checks everything again.
 */
const document = defineModel<NewsletterDocument>({ required: true });
const props = defineProps<{ disabled: boolean; showProblems: boolean }>();

const id = useId();
const { t } = useI18n();
const nextType = ref<BlockType>('paragraph');
const status = ref('');

const typeLabels: Record<BlockType, string> = {
    paragraph: 'newsletters.blockEditor.types.paragraph',
    heading: 'newsletters.blockEditor.types.heading',
    list: 'newsletters.blockEditor.types.list',
    quote: 'newsletters.blockEditor.types.quote',
    code: 'newsletters.blockEditor.types.code',
    divider: 'newsletters.blockEditor.types.divider',
    image: 'newsletters.blockEditor.types.image',
    link: 'newsletters.blockEditor.types.link',
    button: 'newsletters.blockEditor.types.button',
};
const problemLabels: Record<BlockProblem, string> = {
    text: 'newsletters.blockEditor.problems.text',
    items: 'newsletters.blockEditor.problems.items',
    alt: 'newsletters.blockEditor.problems.alt',
    caption: 'newsletters.blockEditor.problems.caption',
    'url-length': 'newsletters.blockEditor.problems.urlLength',
    'image-url': 'newsletters.blockEditor.problems.imageUrl',
    label: 'newsletters.blockEditor.problems.label',
    'link-url': 'newsletters.blockEditor.problems.linkUrl',
};

const typeLabel = (type: BlockType) => t(typeLabels[type]);
const field = (index: number, name: string) => `${id}-block-${index}-${name}`;
const problemsOf = (block: Block) => (props.showProblems ? blockProblems(block) : []);

async function focus(target: string) {
    await nextTick();
    window.document.getElementById(target)?.focus();
}

function add() {
    if (props.disabled || document.value.blocks.length >= maxBlocks) return;
    document.value.blocks.push(emptyBlock(nextType.value));
    const index = document.value.blocks.length - 1;
    status.value = t('newsletters.blockEditor.status.added', { type: typeLabel(nextType.value).toLowerCase() });
    void focus(nextType.value === 'divider' ? field(index, 'block') : field(index, 'first'));
}

function move(index: number, offset: -1 | 1) {
    const target = index + offset;
    if (props.disabled || target < 0 || target >= document.value.blocks.length) return;
    const blocks = document.value.blocks;
    [blocks[index], blocks[target]] = [blocks[target], blocks[index]];
    status.value = t('newsletters.blockEditor.status.moved', { position: target + 1 });
    // Keep focus on the same button unless the block reached the end it moved towards.
    const forward = offset === -1 ? 'up' : 'down';
    const backward = offset === -1 ? 'down' : 'up';
    const atEdge = offset === -1 ? target === 0 : target === blocks.length - 1;
    void focus(field(target, atEdge ? backward : forward));
}

function remove(index: number) {
    if (props.disabled || document.value.blocks.length <= 1) return;
    document.value.blocks.splice(index, 1);
    status.value = t('newsletters.blockEditor.status.removed');
    // The block itself takes focus: a divider has no field, and its buttons can all be disabled.
    void focus(field(Math.min(index, document.value.blocks.length - 1), 'block'));
}

function setItems(block: Extract<Block, { type: 'list' }>, value: string | number) {
    block.items = String(value).replace(/\r\n?/g, '\n').split('\n');
}

function setLevel(block: Extract<Block, { type: 'heading' }>, value: unknown) {
    block.level = String(value) === '3' ? 3 : 2;
}

function setCaption(block: Extract<Block, { type: 'image' }>, value: string | number) {
    const caption = String(value);
    if (caption.trim() === '') delete block.caption;
    else block.caption = caption;
}
</script>

<template>
    <fieldset :aria-describedby="`${id}-help`" class="grid gap-3">
        <legend class="text-sm font-medium">{{ t('newsletters.blockEditor.contentBlocks') }}</legend>
        <p :id="`${id}-help`" class="text-sm text-muted-foreground">
            {{ t('newsletters.blockEditor.description') }}
        </p>
        <ol class="grid gap-3">
            <li
                v-for="(block, index) in document.blocks"
                :id="field(index, 'block')"
                :key="index"
                :aria-labelledby="field(index, 'title')"
                class="grid gap-3 rounded-md border bg-background p-3 outline-none focus-visible:ring-2 focus-visible:ring-ring"
                data-testid="newsletter-block"
                tabindex="-1"
            >
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <h3 :id="field(index, 'title')" class="text-sm font-medium">
                        {{ index + 1 }}. {{ typeLabel(block.type) }}
                    </h3>
                    <div class="flex gap-1">
                        <Button
                            :id="field(index, 'up')"
                            :aria-label="t('newsletters.blockEditor.moveUp', { index: index + 1 })"
                            :disabled="disabled || index === 0"
                            size="icon"
                            type="button"
                            variant="ghost"
                            @click="move(index, -1)"
                        >
                            <ArrowUp aria-hidden="true" />
                        </Button>
                        <Button
                            :id="field(index, 'down')"
                            :aria-label="t('newsletters.blockEditor.moveDown', { index: index + 1 })"
                            :disabled="disabled || index === document.blocks.length - 1"
                            size="icon"
                            type="button"
                            variant="ghost"
                            @click="move(index, 1)"
                        >
                            <ArrowDown aria-hidden="true" />
                        </Button>
                        <Button
                            :id="field(index, 'remove')"
                            :aria-label="t('newsletters.blockEditor.remove', { index: index + 1 })"
                            :disabled="disabled || document.blocks.length <= 1"
                            size="icon"
                            type="button"
                            variant="ghost"
                            @click="remove(index)"
                        >
                            <Trash2 aria-hidden="true" />
                        </Button>
                    </div>
                </div>

                <template v-if="block.type === 'heading'">
                    <div class="grid gap-3 sm:grid-cols-[10rem_1fr]">
                        <Field>
                            <FieldLabel :for="field(index, 'level')" :text="t('newsletters.blockEditor.size')" />
                            <NativeSelect
                                :id="field(index, 'level')"
                                :disabled="disabled"
                                :model-value="String(block.level)"
                                @update:model-value="setLevel(block, $event)"
                            >
                                <option value="2">{{ t('newsletters.blockEditor.types.heading') }}</option>
                                <option value="3">{{ t('newsletters.blockEditor.subheading') }}</option>
                            </NativeSelect>
                        </Field>
                        <Field :data-invalid="problemsOf(block).length ? 'true' : undefined">
                            <FieldLabel :for="field(index, 'first')" :text="t('newsletters.blockEditor.headingText')" />
                            <Input
                                :id="field(index, 'first')"
                                v-model="block.text"
                                :aria-invalid="problemsOf(block).length > 0"
                                :disabled="disabled"
                                maxlength="200"
                            />
                        </Field>
                    </div>
                </template>

                <Field
                    v-else-if="block.type === 'paragraph' || block.type === 'quote' || block.type === 'code'"
                    :data-invalid="problemsOf(block).length ? 'true' : undefined"
                >
                    <FieldLabel
                        :for="field(index, 'first')"
                        :text="
                            block.type === 'code'
                                ? t('newsletters.blockEditor.types.code')
                                : block.type === 'quote'
                                  ? t('newsletters.blockEditor.quotedText')
                                  : t('newsletters.blockEditor.text')
                        "
                    />
                    <Textarea
                        :id="field(index, 'first')"
                        v-model="block.text"
                        :aria-invalid="problemsOf(block).length > 0"
                        :class="cn(block.type === 'code' && 'font-mono')"
                        :disabled="disabled"
                        :rows="block.type === 'paragraph' ? 4 : 3"
                    />
                </Field>

                <template v-else-if="block.type === 'list'">
                    <Field :data-invalid="problemsOf(block).length ? 'true' : undefined">
                        <FieldLabel :for="field(index, 'first')" :text="t('newsletters.blockEditor.items')" />
                        <Textarea
                            :id="field(index, 'first')"
                            :aria-describedby="field(index, 'items-help')"
                            :aria-invalid="problemsOf(block).length > 0"
                            :disabled="disabled"
                            :model-value="block.items.join('\n')"
                            rows="4"
                            @update:model-value="setItems(block, $event)"
                        />
                        <FieldDescription :id="field(index, 'items-help')"
                            >{{ t('newsletters.blockEditor.oneItemPerLine') }}
                        </FieldDescription>
                    </Field>
                    <div class="flex items-center gap-2 text-sm">
                        <Checkbox :id="field(index, 'ordered')" v-model="block.ordered" :disabled="disabled" />
                        <label :for="field(index, 'ordered')">{{ t('newsletters.blockEditor.numberedList') }}</label>
                    </div>
                </template>

                <p v-else-if="block.type === 'divider'" class="text-sm text-muted-foreground">
                    {{ t('newsletters.blockEditor.dividerDescription') }}
                </p>

                <div v-else-if="block.type === 'image'" class="grid gap-3">
                    <Field
                        :data-invalid="
                            problemsOf(block).some((problem) => problem === 'image-url' || problem === 'url-length')
                                ? 'true'
                                : undefined
                        "
                    >
                        <FieldLabel :for="field(index, 'first')" :text="t('newsletters.blockEditor.imageAddress')" />
                        <Input
                            :id="field(index, 'first')"
                            v-model="block.src"
                            :aria-invalid="
                                problemsOf(block).some((problem) => problem === 'image-url' || problem === 'url-length')
                            "
                            :disabled="disabled"
                            inputmode="url"
                            maxlength="2048"
                            type="url"
                        />
                    </Field>
                    <Field :data-invalid="problemsOf(block).includes('alt') ? 'true' : undefined">
                        <FieldLabel :for="field(index, 'alt')" :text="t('newsletters.blockEditor.imageAlt')" />
                        <Input
                            :id="field(index, 'alt')"
                            v-model="block.alt"
                            :aria-invalid="problemsOf(block).includes('alt')"
                            :disabled="disabled"
                            maxlength="200"
                        />
                    </Field>
                    <Field :data-invalid="problemsOf(block).includes('caption') ? 'true' : undefined">
                        <FieldLabel :for="field(index, 'caption')" :text="t('newsletters.blockEditor.caption')" />
                        <Input
                            :id="field(index, 'caption')"
                            :aria-invalid="problemsOf(block).includes('caption')"
                            :disabled="disabled"
                            :model-value="block.caption ?? ''"
                            maxlength="200"
                            @update:model-value="setCaption(block, $event)"
                        />
                    </Field>
                </div>

                <div v-else class="grid gap-3 sm:grid-cols-2">
                    <Field :data-invalid="problemsOf(block).includes('label') ? 'true' : undefined">
                        <FieldLabel
                            :for="field(index, 'first')"
                            :text="
                                block.type === 'button'
                                    ? t('newsletters.blockEditor.buttonText')
                                    : t('newsletters.blockEditor.linkText')
                            "
                        />
                        <Input
                            :id="field(index, 'first')"
                            v-model="block.label"
                            :aria-invalid="problemsOf(block).includes('label')"
                            :disabled="disabled"
                            maxlength="200"
                        />
                    </Field>
                    <Field
                        :data-invalid="
                            problemsOf(block).some((problem) => problem === 'link-url' || problem === 'url-length')
                                ? 'true'
                                : undefined
                        "
                    >
                        <FieldLabel :for="field(index, 'href')" :text="t('newsletters.blockEditor.address')" />
                        <Input
                            :id="field(index, 'href')"
                            v-model="block.href"
                            :aria-invalid="
                                problemsOf(block).some((problem) => problem === 'link-url' || problem === 'url-length')
                            "
                            :disabled="disabled"
                            inputmode="url"
                            maxlength="2048"
                            type="url"
                        />
                    </Field>
                </div>

                <FieldError
                    v-if="problemsOf(block).length"
                    :errors="problemsOf(block).map((problem) => t(problemLabels[problem]))"
                />
            </li>
        </ol>
        <div class="flex flex-wrap items-end gap-2">
            <Field class="w-48">
                <FieldLabel :for="`${id}-next-type`" :text="t('newsletters.blockEditor.newBlock')" />
                <NativeSelect :id="`${id}-next-type`" v-model="nextType" :disabled="disabled">
                    <option v-for="type in blockTypes" :key="type" :value="type">{{ typeLabel(type) }}</option>
                </NativeSelect>
            </Field>
            <Button
                :disabled="disabled || document.blocks.length >= maxBlocks"
                type="button"
                variant="outline"
                @click="add"
            >
                {{ t('newsletters.blockEditor.addBlock') }}
            </Button>
        </div>
        <output aria-live="polite" class="sr-only">{{ status }}</output>
    </fieldset>
</template>
