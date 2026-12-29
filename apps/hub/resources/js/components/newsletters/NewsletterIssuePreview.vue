<script lang="ts" setup>
import { computed } from 'vue';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { language, t } from '@/lib/locale';

/** What a reader gets: the server's email HTML for a block issue, and the plain text that is sent. */
const props = defineProps<{
    campaign: {
        subject: string;
        format: 'text' | 'blocks';
        preview: { text: string; html: string | null; bytes: number };
    };
}>();

const isBlocks = computed(() => props.campaign.format === 'blocks' && props.campaign.preview.html !== null);
const byteLimit = 100_000;
const formatKilobytes = (bytes: number) =>
    new Intl.NumberFormat(language.value, { maximumFractionDigits: 1 }).format(bytes / 1000);
const sizeLabel = computed(() =>
    t(
        `${formatKilobytes(props.campaign.preview.bytes)} KB of ${formatKilobytes(byteLimit)} KB`,
        `${formatKilobytes(props.campaign.preview.bytes)} KB de ${formatKilobytes(byteLimit)} KB`,
    ),
);
</script>

<template>
    <Card v-if="isBlocks">
        <CardHeader>
            <CardTitle as="h2">{{ t('Email preview', 'Vista previa del correo') }}</CardTitle>
            <CardDescription
                >{{
                    t(
                        'The layout of the HTML version, rendered by the server from the saved blocks. Emails are still sent as the plain text below; the HTML version is not sent yet. Images from other sites are not loaded here.',
                        'El diseño de la versión HTML, generado por el servidor a partir de los bloques guardados. Los correos se siguen enviando como el texto plano de abajo; la versión HTML aún no se envía. Aquí no se cargan imágenes de otros sitios.',
                    )
                }}
            </CardDescription>
        </CardHeader>
        <CardContent class="grid gap-3">
            <iframe
                :srcdoc="campaign.preview.html ?? ''"
                :title="t(`Email preview: ${campaign.subject}`, `Vista previa del correo: ${campaign.subject}`)"
                class="h-[32rem] w-full rounded-md border bg-white"
                loading="lazy"
                referrerpolicy="no-referrer"
                sandbox=""
            />
            <p class="text-sm text-muted-foreground" data-testid="newsletter-email-size">
                {{ t('Email size', 'Tamaño del correo') }}: {{ sizeLabel }}
            </p>
        </CardContent>
    </Card>

    <Card>
        <CardHeader>
            <CardTitle as="h2">{{ isBlocks ? t('Plain text', 'Texto plano') : t('Content', 'Contenido') }}</CardTitle>
            <CardDescription v-if="isBlocks"
                >{{
                    t(
                        'The text the server derived from the blocks. This is what emails carry today, with the unsubscribe footer.',
                        'El texto que el servidor obtuvo de los bloques. Es lo que llevan hoy los correos, con el pie para darse de baja.',
                    )
                }}
            </CardDescription>
            <CardDescription v-else
                >{{
                    t(
                        'The plain-text body saved for this issue. Emails also include the unsubscribe footer.',
                        'El cuerpo en texto plano guardado para esta edición. Los correos incluyen además el pie para darse de baja.',
                    )
                }}
            </CardDescription>
        </CardHeader>
        <CardContent>
            <p class="rounded-md border bg-muted/40 p-4 text-sm break-words whitespace-pre-wrap">
                {{ campaign.preview.text }}
            </p>
        </CardContent>
    </Card>
</template>
