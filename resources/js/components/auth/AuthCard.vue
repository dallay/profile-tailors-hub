<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import LanguageSwitcher from '@/components/LanguageSwitcher.vue';
import ThemeSwitcher from '@/components/ThemeSwitcher.vue';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

import { escapeHeadText } from '@/lib/head-text';

const props = defineProps<{ title: string; description: string; status?: string }>();
const page = usePage();
const notice = computed(() => (typeof page.flash?.status === 'string' ? page.flash.status : props.status));
</script>

<template>
    <Head>
        <title>{{ escapeHeadText(title) }}</title>
    </Head>
    <main class="grid min-h-svh grid-rows-[auto_1fr] gap-4 bg-muted/40 p-4 sm:p-8">
        <div class="flex justify-end gap-2">
            <LanguageSwitcher />
            <ThemeSwitcher />
        </div>
        <Card class="w-full max-w-sm place-self-center">
            <CardHeader>
                <CardTitle>
                    <h1 class="text-xl">{{ title }}</h1>
                </CardTitle>
                <CardDescription>{{ description }}</CardDescription>
            </CardHeader>
            <CardContent>
                <output v-if="notice" class="mb-4 block text-sm text-muted-foreground">{{ notice }}</output>
                <slot />
            </CardContent>
        </Card>
    </main>
</template>
