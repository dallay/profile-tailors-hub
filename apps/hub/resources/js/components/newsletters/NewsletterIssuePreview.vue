<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

/** What a reader gets: the server's email HTML for a block issue, and the plain text that is sent. */
const props = defineProps<{
    campaign: {
        subject: string;
        format: 'text' | 'blocks';
        preview: { text: string; html: string | null; bytes: number };
    };
}>();

const isBlocks = computed(() => props.campaign.format === 'blocks' && props.campaign.preview.html !== null);
const { t, locale } = useI18n();
const byteLimit = 100_000;
const formatKilobytes = (bytes: number) =>
    new Intl.NumberFormat(locale.value, { maximumFractionDigits: 1 }).format(bytes / 1000);
const sizeLabel = computed(() =>
    t('newsletters.preview.size', {
        size: formatKilobytes(props.campaign.preview.bytes),
        limit: formatKilobytes(byteLimit),
    }),
);
</script>

<template>
    <Card v-if="isBlocks">
        <CardHeader>
            <CardTitle as="h2">{{ t('newsletters.preview.title') }}</CardTitle>
            <CardDescription>{{ t('newsletters.preview.description') }} </CardDescription>
        </CardHeader>
        <CardContent class="grid gap-3">
            <iframe
                :srcdoc="campaign.preview.html ?? ''"
                :title="t('newsletters.preview.iframeTitle', { subject: campaign.subject })"
                class="h-[32rem] w-full rounded-md border bg-white"
                loading="lazy"
                referrerpolicy="no-referrer"
                sandbox=""
            />
            <p class="text-sm text-muted-foreground" data-testid="newsletter-email-size">
                {{ t('newsletters.preview.emailSize') }}: {{ sizeLabel }}
            </p>
        </CardContent>
    </Card>

    <Card>
        <CardHeader>
            <CardTitle as="h2">{{
                isBlocks ? t('newsletters.preview.plainText') : t('newsletters.preview.content')
            }}</CardTitle>
            <CardDescription v-if="isBlocks">{{ t('newsletters.preview.derivedDescription') }} </CardDescription>
            <CardDescription v-else>{{ t('newsletters.preview.savedDescription') }} </CardDescription>
        </CardHeader>
        <CardContent>
            <p class="rounded-md border bg-muted/40 p-4 text-sm break-words whitespace-pre-wrap">
                {{ campaign.preview.text }}
            </p>
        </CardContent>
    </Card>
</template>
