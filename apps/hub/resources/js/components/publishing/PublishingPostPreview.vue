<script lang="ts" setup>
import { computed } from 'vue';
import { t } from '@/lib/locale';

const props = defineProps<{
    network: 'linkedin' | 'threads';
    body: string;
    imageSrc?: string;
    when?: string;
}>();

const networkName = computed(() => (props.network === 'threads' ? 'Threads' : 'LinkedIn'));
// LinkedIn folds long posts in the feed; Threads shows the whole post.
const fold = 210;
const text = computed(() => props.body.trim());
const folded = computed(() => props.network === 'linkedin' && Array.from(text.value).length > fold);
const visible = computed(() => (folded.value ? Array.from(text.value).slice(0, fold).join('').trimEnd() : text.value));
</script>

<template>
    <section
        :aria-label="t(`Preview on ${networkName}`, `Vista previa en ${networkName}`)"
        class="grid content-start gap-3"
    >
        <p class="text-xs font-medium tracking-wide text-muted-foreground uppercase">
            {{ t(`Preview on ${networkName}`, `Vista previa en ${networkName}`) }}
        </p>
        <article class="mx-auto grid w-full max-w-[30rem] gap-3 rounded-xl border bg-background p-4 shadow-xs">
            <header class="flex items-center gap-3">
                <span
                    aria-hidden="true"
                    class="grid size-10 shrink-0 place-items-center rounded-full bg-muted text-sm font-semibold text-muted-foreground"
                    >{{ network === 'threads' ? '@' : 'in' }}</span
                >
                <div class="min-w-0">
                    <p class="truncate text-sm font-semibold">
                        {{ t(`Your ${networkName} profile`, `Tu perfil de ${networkName}`) }}
                    </p>
                    <p class="truncate text-xs text-muted-foreground">{{ when ?? t('Now', 'Ahora') }}</p>
                </div>
            </header>
            <p v-if="text" class="text-sm break-words whitespace-pre-wrap">
                {{ visible }}<span v-if="folded" class="text-muted-foreground">… {{ t('more', 'ver más') }}</span>
            </p>
            <p v-else class="text-sm text-muted-foreground">
                {{ t('Your post preview appears here.', 'Aquí verás la vista previa de tu publicación.') }}
            </p>
            <img v-if="imageSrc" :src="imageSrc" alt="" class="max-h-80 w-full rounded-lg border object-cover" />
        </article>
        <p class="text-center text-xs text-muted-foreground">
            {{
                t(
                    `Approximate layout. ${networkName} decides how the post finally looks.`,
                    `Diseño aproximado. ${networkName} decide el aspecto final.`,
                )
            }}
        </p>
    </section>
</template>
