<script lang="ts" setup>
/**
 * One settings topic: what it is on the left, its controls on the right. Sections sit on one
 * surface, divided by a rule, so the page needs no nested cards to show what belongs together.
 */
defineProps<{
    titleId: string;
    title: string;
    description?: string;
}>();
</script>

<template>
    <section
        :aria-labelledby="titleId"
        class="grid gap-4 border-t py-8 first:border-t-0 first:pt-0 lg:grid-cols-[minmax(0,16rem)_minmax(0,1fr)] lg:gap-12"
    >
        <header class="grid content-start gap-1">
            <h2 :id="titleId" class="text-base font-semibold">{{ title }}</h2>
            <p v-if="description" class="text-sm leading-6 text-muted-foreground">{{ description }}</p>
        </header>
        <div class="min-w-0 max-w-2xl">
            <slot />
        </div>
    </section>
</template>
