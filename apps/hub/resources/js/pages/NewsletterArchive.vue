<script lang="ts" setup>
import { Head } from '@inertiajs/vue3';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { t } from '@/lib/locale';

defineProps<{
    publication: { id: string; name: string; description: string; accentColor: string };
    issues: { id: string; subject: string; body: string; sentCount: number }[];
    recommendations: { id: string; name: string; url: string; description: string }[];
}>();
</script>

<template>
    <Head><title>{{ publication.name }}</title></Head>
    <main class="mx-auto grid min-h-svh w-full max-w-3xl content-start gap-8 px-4 py-10 sm:px-8">
        <header class="grid gap-3 border-b pb-6">
            <p class="text-sm font-medium uppercase tracking-wide text-muted-foreground">
                {{ t('Newsletter archive', 'Archivo de boletines') }}
            </p>
            <span
                :style="{ backgroundColor: publication.accentColor }"
                aria-hidden="true"
                class="h-1 w-16 rounded-full"
            />
            <h1 class="text-3xl font-semibold tracking-tight">{{ publication.name }}</h1>
            <p v-if="publication.description" class="max-w-prose text-muted-foreground">
                {{ publication.description }}
            </p>
        </header>
        <div v-if="issues.length" class="grid gap-5">
            <article v-for="issue in issues" :key="issue.id">
                <Card>
                    <CardHeader>
                        <CardTitle as="h2">{{ issue.subject }}</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <p class="whitespace-pre-wrap break-words">{{ issue.body }}</p>
                    </CardContent>
                </Card>
            </article>
        </div>
        <Empty v-else>
            <EmptyHeader>
                <EmptyTitle as="h2"
                    >{{ t('No issues published yet', 'Todavía no hay ediciones publicadas') }}
                </EmptyTitle>
                <EmptyDescription
                    >{{ t('Published issues will appear here.', 'Las ediciones publicadas aparecerán aquí.') }}
                </EmptyDescription>
            </EmptyHeader>
        </Empty>
        <section v-if="recommendations.length" aria-labelledby="newsletter-recommendations-title" class="grid gap-3">
            <h2 id="newsletter-recommendations-title" class="text-xl font-semibold">
                {{ t('Recommended newsletters', 'Boletines recomendados') }}
            </h2>
            <ul class="grid gap-3 sm:grid-cols-2">
                <li v-for="recommendation in recommendations" :key="recommendation.id">
                    <Card>
                        <CardHeader>
                            <CardTitle as="h3">
                                <a
                                    :href="recommendation.url"
                                    class="underline underline-offset-4"
                                    rel="noopener noreferrer"
                                    target="_blank"
                                >
                                    {{ recommendation.name }}
                                </a>
                            </CardTitle>
                            <CardDescription>{{ recommendation.description }}</CardDescription>
                        </CardHeader>
                    </Card>
                </li>
            </ul>
        </section>
    </main>
</template>
