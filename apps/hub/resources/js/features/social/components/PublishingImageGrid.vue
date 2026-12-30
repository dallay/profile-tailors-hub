<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { cn } from '@/lib/utils';

const props = defineProps<{
    images: string[];
    /** Threads shows a post's images as a row you swipe through. */
    carousel?: boolean;
    /** Edge to edge, without rounded corners, as LinkedIn shows images under the text. */
    flush?: boolean;
}>();

const { t } = useI18n();

// A feed shows at most four tiles; the last one counts what does not fit.
const shown = computed(() => props.images.slice(0, 4));
const hidden = computed(() => props.images.length - shown.value.length);
</script>

<template>
    <ul
        v-if="carousel"
        :aria-label="t('social.media.grid.images', images.length)"
        class="-mx-1 flex snap-x gap-2 overflow-x-auto px-1 pb-1 [scrollbar-width:thin]"
    >
        <li
            v-for="(src, index) in images"
            :key="src + index"
            :class="cn('shrink-0 snap-start', images.length === 1 && 'w-full')"
        >
            <img
                :class="
                    cn(
                        'rounded-lg border object-cover',
                        images.length === 1 && 'max-h-72 w-full',
                        images.length > 1 && 'h-48 w-40',
                    )
                "
                :src="src"
                alt=""
                loading="lazy"
            />
        </li>
    </ul>
    <div
        v-else
        :class="
            cn(
                'grid gap-0.5 overflow-hidden',
                !flush && 'rounded-lg border',
                shown.length > 1 && 'grid-cols-2',
                shown.length === 3 && 'grid-rows-2',
            )
        "
    >
        <div
            v-for="(src, index) in shown"
            :key="src + index"
            :class="
                cn(
                    'relative bg-muted',
                    shown.length === 1 && 'max-h-72',
                    shown.length > 1 && 'aspect-square',
                    shown.length === 3 && index === 0 && 'row-span-2 aspect-auto',
                )
            "
        >
            <img :src="src" alt="" class="size-full object-cover" loading="lazy" />
            <span
                v-if="hidden && index === shown.length - 1"
                class="absolute inset-0 grid place-items-center bg-black/55 text-xl font-semibold text-white"
                >+{{ hidden }}</span
            >
        </div>
    </div>
</template>
