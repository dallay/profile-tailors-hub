<script lang="ts" setup>
import { nextTick, ref, useId } from 'vue';
import { ArrowDown, ArrowUp, Trash2 } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect } from '@/components/ui/native-select';
import { Textarea } from '@/components/ui/textarea';
import { t } from '@/lib/locale';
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
const nextType = ref<BlockType>('paragraph');
const status = ref('');

const typeLabels: Record<BlockType, [string, string]> = {
    paragraph: ['Paragraph', 'Párrafo'],
    heading: ['Heading', 'Encabezado'],
    list: ['List', 'Lista'],
    quote: ['Quote', 'Cita'],
    code: ['Code', 'Código'],
    divider: ['Divider', 'Separador'],
    image: ['Image', 'Imagen'],
    link: ['Link', 'Enlace'],
    button: ['Button', 'Botón'],
};
const problemLabels: Record<BlockProblem, [string, string]> = {
    text: [
        'Write some text. Control characters are not allowed.',
        'Escribe un texto. No se permiten caracteres de control.',
    ],
    items: [
        'Write each list item on its own line, with no empty lines (up to 50).',
        'Escribe cada elemento en su propia línea, sin líneas vacías (hasta 50).',
    ],
    alt: [
        'Describe the image in one line for people who cannot see it.',
        'Describe la imagen en una línea para quien no pueda verla.',
    ],
    caption: [
        'Write the caption in one line of up to 200 characters, or leave it empty.',
        'Escribe el pie de foto en una línea de hasta 200 caracteres, o déjalo vacío.',
    ],
    'url-length': [
        'This address is too long. Use one of up to 2,048 bytes.',
        'Esta dirección es demasiado larga. Usa una de hasta 2.048 bytes.',
    ],
    'image-url': [
        'Use an image address that starts with https://.',
        'Usa una dirección de imagen que empiece por https://.',
    ],
    label: ['Write the link text in one line.', 'Escribe el texto del enlace en una línea.'],
    'link-url': [
        'Use an address that starts with https:// or mailto:.',
        'Usa una dirección que empiece por https:// o mailto:.',
    ],
};

const typeLabel = (type: BlockType) => t(...typeLabels[type]);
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
    status.value = t(
        `${typeLabel(nextType.value)} block added.`,
        `Bloque de ${typeLabel(nextType.value).toLowerCase()} añadido.`,
    );
    void focus(nextType.value === 'divider' ? field(index, 'block') : field(index, 'first'));
}

function move(index: number, offset: -1 | 1) {
    const target = index + offset;
    if (props.disabled || target < 0 || target >= document.value.blocks.length) return;
    const blocks = document.value.blocks;
    [blocks[index], blocks[target]] = [blocks[target], blocks[index]];
    status.value = t(`Block moved to position ${target + 1}.`, `Bloque movido a la posición ${target + 1}.`);
    // Keep focus on the same button unless the block reached the end it moved towards.
    const forward = offset === -1 ? 'up' : 'down';
    const backward = offset === -1 ? 'down' : 'up';
    const atEdge = offset === -1 ? target === 0 : target === blocks.length - 1;
    void focus(field(target, atEdge ? backward : forward));
}

function remove(index: number) {
    if (props.disabled || document.value.blocks.length <= 1) return;
    document.value.blocks.splice(index, 1);
    status.value = t('Block removed.', 'Bloque eliminado.');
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
        <legend class="text-sm font-medium">{{ t('Content blocks', 'Bloques de contenido') }}</legend>
        <p :id="`${id}-help`" class="text-sm text-muted-foreground">
            {{
                t(
                    'Each block is plain text. Pasted formatting is dropped; links and images get their own blocks.',
                    'Cada bloque es texto sin formato. El formato pegado se descarta; los enlaces y las imágenes tienen sus propios bloques.',
                )
            }}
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
                            :aria-label="t(`Move block ${index + 1} up`, `Subir el bloque ${index + 1}`)"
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
                            :aria-label="t(`Move block ${index + 1} down`, `Bajar el bloque ${index + 1}`)"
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
                            :aria-label="t(`Remove block ${index + 1}`, `Eliminar el bloque ${index + 1}`)"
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
                            <FieldLabel :for="field(index, 'level')" :text="t('Size', 'Tamaño')" />
                            <NativeSelect
                                :id="field(index, 'level')"
                                :disabled="disabled"
                                :model-value="String(block.level)"
                                @update:model-value="setLevel(block, $event)"
                            >
                                <option value="2">{{ t('Heading', 'Encabezado') }}</option>
                                <option value="3">{{ t('Subheading', 'Subencabezado') }}</option>
                            </NativeSelect>
                        </Field>
                        <Field :data-invalid="problemsOf(block).length ? 'true' : undefined">
                            <FieldLabel
                                :for="field(index, 'first')"
                                :text="t('Heading text', 'Texto del encabezado')"
                            />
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
                                ? t('Code', 'Código')
                                : block.type === 'quote'
                                  ? t('Quoted text', 'Texto citado')
                                  : t('Text', 'Texto')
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
                        <FieldLabel :for="field(index, 'first')" :text="t('Items', 'Elementos')" />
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
                            >{{ t('One item per line.', 'Un elemento por línea.') }}
                        </FieldDescription>
                    </Field>
                    <div class="flex items-center gap-2 text-sm">
                        <Checkbox :id="field(index, 'ordered')" v-model="block.ordered" :disabled="disabled" />
                        <label :for="field(index, 'ordered')">{{ t('Numbered list', 'Lista numerada') }}</label>
                    </div>
                </template>

                <p v-else-if="block.type === 'divider'" class="text-sm text-muted-foreground">
                    {{ t('A horizontal line between sections.', 'Una línea horizontal entre secciones.') }}
                </p>

                <div v-else-if="block.type === 'image'" class="grid gap-3">
                    <Field
                        :data-invalid="
                            problemsOf(block).some((problem) => problem === 'image-url' || problem === 'url-length')
                                ? 'true'
                                : undefined
                        "
                    >
                        <FieldLabel
                            :for="field(index, 'first')"
                            :text="t('Image address (https)', 'Dirección de la imagen (https)')"
                        />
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
                        <FieldLabel
                            :for="field(index, 'alt')"
                            :text="t('Image description (alt text)', 'Descripción de la imagen (texto alternativo)')"
                        />
                        <Input
                            :id="field(index, 'alt')"
                            v-model="block.alt"
                            :aria-invalid="problemsOf(block).includes('alt')"
                            :disabled="disabled"
                            maxlength="200"
                        />
                    </Field>
                    <Field :data-invalid="problemsOf(block).includes('caption') ? 'true' : undefined">
                        <FieldLabel
                            :for="field(index, 'caption')"
                            :text="t('Caption (optional)', 'Pie de foto (opcional)')"
                        />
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
                                    ? t('Button text', 'Texto del botón')
                                    : t('Link text', 'Texto del enlace')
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
                        <FieldLabel :for="field(index, 'href')" :text="t('Address', 'Dirección')" />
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
                    :errors="problemsOf(block).map((problem) => t(...problemLabels[problem]))"
                />
            </li>
        </ol>
        <div class="flex flex-wrap items-end gap-2">
            <Field class="w-48">
                <FieldLabel :for="`${id}-next-type`" :text="t('New block', 'Nuevo bloque')" />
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
                {{ t('Add block', 'Añadir bloque') }}
            </Button>
        </div>
        <output aria-live="polite" class="sr-only">{{ status }}</output>
    </fieldset>
</template>
