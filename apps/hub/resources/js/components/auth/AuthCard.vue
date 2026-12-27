<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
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
    <main class="flex min-h-svh items-center justify-center bg-muted/40 p-4 sm:p-8">
        <Card class="w-full max-w-sm">
            <CardHeader>
                <div class="mb-2 flex items-center gap-2 font-semibold">
                    <img :src="'/brand/isotype.svg'" alt="" width="28" height="28" />
                    <span>Profile Tailors</span>
                </div>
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
