<script lang="ts" setup>
import { toRefs } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { t } from '@/lib/locale';
import { type Sequence, sequenceStatusLabel, useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, updateSequenceStatus } = workspace;
const { sequences, sequenceRuns, activePublication } = toRefs(workspace.props);

function sequenceUrl(sequence: Sequence) {
    return `${path}?publicationId=${activePublication.value.id}&tab=sequences&sequenceId=${sequence.id}`;
}
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">
            {{ t('Subscriber-confirmed workflows', 'Flujos al confirmar suscripción') }}
        </h2>
        <p class="text-sm text-muted-foreground">
            {{
                t(
                    'Only active workflows start for newly confirmed subscribers.',
                    'Solo los flujos activos comienzan para nuevos suscriptores confirmados.',
                )
            }}
        </p>
    </header>
    <Empty v-if="!sequences.length">
        <EmptyHeader>
            <EmptyTitle>{{ t('No workflows yet', 'Todavía no hay flujos') }}</EmptyTitle>
            <EmptyDescription
                >{{ t('Create a Sequence and activate it to begin.', 'Crea una secuencia y actívala para comenzar.') }}
            </EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
            <Button as-child variant="outline">
                <Link :href="`${path}?publicationId=${activePublication.id}&tab=sequences`"
                    >{{ t('Open sequences', 'Abrir secuencias') }}
                </Link>
            </Button>
        </EmptyContent>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
        <article v-for="sequence in sequences" :key="sequence.id">
            <Card class="h-full">
                <CardHeader>
                    <CardTitle>{{ sequence.name }}</CardTitle>
                    <CardDescription
                        >{{ t('Trigger: subscriber confirmed', 'Activador: suscriptor confirmado') }}
                    </CardDescription>
                </CardHeader>
                <CardContent class="flex flex-wrap items-center gap-2">
                    <Badge :variant="sequence.status === 'active' ? 'secondary' : 'outline'"
                        >{{ sequenceStatusLabel(sequence.status) }}
                    </Badge>
                    <span class="text-sm text-muted-foreground">
                        {{ sequence.stepCount }} {{ t('steps', 'pasos') }} · {{ sequence.runCount }}
                        {{ t('runs', 'ejecuciones') }}
                    </span>
                </CardContent>
                <CardFooter class="flex flex-wrap gap-2">
                    <Button
                        v-if="isOwner"
                        :disabled="busy"
                        size="sm"
                        type="button"
                        @click="updateSequenceStatus(sequence, sequence.status === 'active' ? 'paused' : 'active')"
                    >
                        {{
                            sequence.status === 'active'
                                ? t('Pause workflow', 'Pausar flujo')
                                : t('Activate workflow', 'Activar flujo')
                        }}
                    </Button>
                    <Button as-child size="sm" type="button" variant="outline">
                        <Link :href="sequenceUrl(sequence)">{{ t('View sequence', 'Ver secuencia') }}</Link>
                    </Button>
                </CardFooter>
            </Card>
        </article>
    </div>
    <div class="grid gap-3">
        <h2 class="text-lg font-semibold">
            {{ t('Recent sequence runs', 'Ejecuciones recientes') }}
        </h2>
        <Empty v-if="!sequenceRuns.length">
            <EmptyHeader>
                <EmptyTitle>{{ t('No sequence runs yet', 'Todavía no hay ejecuciones') }}</EmptyTitle>
                <EmptyDescription
                    >{{
                        t(
                            'A run starts after a subscriber confirms while a workflow is active.',
                            'Una ejecución comienza cuando alguien confirma mientras un flujo está activo.',
                        )
                    }}
                </EmptyDescription>
            </EmptyHeader>
        </Empty>
        <ul v-else class="grid gap-2">
            <li
                v-for="run in sequenceRuns"
                :key="run.id"
                class="flex flex-wrap items-center justify-between gap-2 rounded-lg border p-3"
            >
                <span class="font-medium">{{ run.sequenceName }} · {{ run.subscriberEmail }}</span>
                <Badge variant="outline">{{ t(run.status, run.status) }}</Badge>
            </li>
        </ul>
    </div>
</template>
