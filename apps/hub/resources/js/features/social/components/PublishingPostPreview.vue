<script lang="ts" setup>
import { Globe, Heart, MessageCircle, Repeat2, Send, ThumbsUp } from '@lucide/vue';
import { computed } from 'vue';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { t } from '@/lib/locale';
import PublishingImageGrid from './PublishingImageGrid.vue';

const props = defineProps<{
    network: 'linkedin' | 'threads';
    body: string;
    author?: string;
    images?: string[];
    when?: string;
}>();

const networkName = computed(() => (props.network === 'threads' ? 'Threads' : 'LinkedIn'));
// LinkedIn folds long posts in the feed; Threads shows the whole post.
const fold = 210;
const text = computed(() => props.body.trim());
const folded = computed(() => props.network === 'linkedin' && Array.from(text.value).length > fold);
const visible = computed(() => (folded.value ? Array.from(text.value).slice(0, fold).join('').trimEnd() : text.value));
const name = computed(
    () => props.author?.trim() || t(`Your ${networkName.value} profile`, `Tu perfil de ${networkName.value}`),
);
const handle = computed(() => name.value.toLowerCase().replace(/\s+/g, ''));
const initials = computed(() =>
    name.value
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join(''),
);
const linkedinActions = computed(() => [
    { icon: ThumbsUp, label: t('Like', 'Recomendar') },
    { icon: MessageCircle, label: t('Comment', 'Comentar') },
    { icon: Repeat2, label: t('Repost', 'Compartir') },
    { icon: Send, label: t('Send', 'Enviar') },
]);
</script>

<template>
    <section :aria-label="t(`Preview on ${networkName}`, `Vista previa en ${networkName}`)" class="flex flex-col gap-3">
        <p class="text-sm font-medium">{{ t(`${networkName} preview`, `Vista previa de ${networkName}`) }}</p>

        <article
            v-if="network === 'linkedin'"
            class="mx-auto w-full max-w-[22.5rem] overflow-hidden rounded-xl border bg-card text-card-foreground shadow-xs"
        >
            <header class="flex gap-3 p-3.5">
                <Avatar class="size-10 shrink-0">
                    <AvatarFallback class="text-xs font-semibold">{{ initials }}</AvatarFallback>
                </Avatar>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[0.8125rem] font-semibold">{{ name }}</p>
                    <p class="flex items-center gap-1 text-[0.6875rem] text-muted-foreground">
                        <span>{{ when ?? t('Now', 'Ahora') }}</span>
                        <span aria-hidden="true">·</span>
                        <Globe aria-hidden="true" class="size-3" />
                    </p>
                </div>
            </header>
            <div class="px-3.5 pb-3 text-[0.8125rem] leading-relaxed break-words whitespace-pre-wrap">
                <template v-if="text"
                    >{{ visible
                    }}<span v-if="folded" class="font-semibold text-muted-foreground"
                        >… {{ t('more', 'más') }}</span
                    ></template
                >
                <span v-else class="text-muted-foreground italic">{{
                    t('Your post preview appears here.', 'Aquí verás la vista previa de tu publicación.')
                }}</span>
            </div>
            <PublishingImageGrid v-if="images?.length" :images="images" class="border-t" flush />
            <footer
                aria-hidden="true"
                class="flex justify-around border-t px-1 py-1 text-[0.6875rem] font-semibold text-muted-foreground"
            >
                <span
                    v-for="action in linkedinActions"
                    :key="action.label"
                    class="inline-flex items-center gap-1 px-2 py-2"
                >
                    <component :is="action.icon" class="size-3.5" />
                    {{ action.label }}
                </span>
            </footer>
        </article>

        <article
            v-else
            class="mx-auto flex w-full max-w-[22.5rem] gap-3 rounded-xl border bg-card p-3.5 text-card-foreground shadow-xs"
        >
            <Avatar class="size-9 shrink-0">
                <AvatarFallback class="text-xs font-semibold">{{ initials }}</AvatarFallback>
            </Avatar>
            <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                <p class="flex items-center gap-2 text-[0.8125rem]">
                    <span class="truncate font-semibold">{{ handle }}</span>
                    <span class="text-muted-foreground">{{ when ?? t('now', 'ahora') }}</span>
                </p>
                <p v-if="text" class="text-[0.8125rem] leading-relaxed break-words whitespace-pre-wrap">{{ text }}</p>
                <p v-else class="text-[0.8125rem] text-muted-foreground italic">
                    {{ t('Your post preview appears here.', 'Aquí verás la vista previa de tu publicación.') }}
                </p>
                <PublishingImageGrid v-if="images?.length" :images="images" carousel />
                <div aria-hidden="true" class="flex gap-4 pt-1 text-muted-foreground">
                    <Heart class="size-4" />
                    <MessageCircle class="size-4" />
                    <Repeat2 class="size-4" />
                    <Send class="size-4" />
                </div>
            </div>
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
