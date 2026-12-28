<script lang="ts" setup>
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ margindropUrl: string | null }>();
</script>
<template>
    <WorkspaceShell title="Margindrop">
        <section class="max-w-2xl space-y-4">
            <h1 class="text-2xl font-semibold">Margindrop</h1>
            <p class="text-muted-foreground">
                {{
                    t(
                        'Collect and review feedback in your existing Margindrop workspace.',
                        'Recoge y revisa comentarios en tu espacio actual de Margindrop.',
                    )
                }}
            </p>
            <p class="text-sm">
                {{
                    t(
                        'Margindrop manages its own accounts and workspaces. You may need to sign in separately and choose the correct workspace.',
                        'Margindrop gestiona sus propias cuentas y espacios. Puede que tengas que iniciar sesión por separado y elegir el espacio correcto.',
                    )
                }}
            </p>
            <Button v-if="margindropUrl" as-child
                ><a :href="margindropUrl" rel="noopener noreferrer" target="_blank">{{
                    t('Open Margindrop', 'Abrir Margindrop')
                }}</a></Button
            >
            <p v-else class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{
                    t(
                        'The Margindrop connection has not been configured.',
                        'La conexión con Margindrop no está configurada.',
                    )
                }}
            </p>
        </section>
    </WorkspaceShell>
</template>
