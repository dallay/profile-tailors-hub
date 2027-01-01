<script lang="ts" setup>
import { ArrowLeft, ArrowRight, CalendarClock, ExternalLink, RefreshCw, Trash2 } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import ActionAlert from '@/components/ActionAlert.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import ComposerWhenPicker from '@/modules/social/presentation/components/ComposerWhenPicker.vue';
import { usePostComposerContext } from '@/modules/social/application/usePostComposer';
import { channelDisplayName } from '@/modules/social/domain/composer';
import { livePostUrl } from '@/modules/social/domain/posts';
import { cn } from '@/lib/utils';

const { t } = useI18n();
const {
    selected,
    channelDrafts,
    busy,
    error,
    errorActionLabel,
    recoverFromError,
    editable,
    nothingToPostTo,
    canSend,
    canDeliver,
    unsendable,
    needsThreadsReconnect,
    disconnectedSelected,
    scheduleMode,
    local,
    primaryLabel,
    primaryDisabled,
    scheduleHelp,
    runPrimary,
    connect,
    submit,
    step,
    multiChannel,
    customize,
    backToCompose,
    zone,
    uploads,
} = usePostComposerContext();

/** Several channels are each given their own look before the post goes out. */
const customizeNext = computed(() => multiChannel.value && step.value === 'compose');
const showDelivery = computed(() => canDeliver.value && !customizeNext.value);
const quietSave = computed(() => showDelivery.value || customizeNext.value);
const canDelete = computed(() =>
    Boolean(selected.value?.can_delete && ['draft', 'cancelled'].includes(selected.value.state)),
);
const canCancel = computed(() =>
    Boolean(selected.value?.can_cancel && ['scheduled', 'queued'].includes(selected.value.state)),
);
const canAuthor = computed(() => editable.value && !nothingToPostTo.value);
const liveUrl = computed(() => (!editable.value && selected.value ? livePostUrl(selected.value) : null));
const hasActions = computed(() => canDelete.value || canCancel.value || canAuthor.value || Boolean(liveUrl.value));
const showFooter = computed(() => Boolean(error.value) || hasActions.value);
</script>

<template>
    <footer v-if="showFooter" class="flex flex-col gap-3 border-t px-5 py-3">
        <template v-if="canAuthor">
            <p v-if="!canSend" class="text-sm text-muted-foreground">
                {{ t('social.composer.onlyAuthor', { author: selected?.author }) }}
            </p>
            <p v-else-if="disconnectedSelected.length" class="text-sm text-muted-foreground">
                {{
                    t('social.composer.connectToSend', {
                        channels: disconnectedSelected
                            .map(channelDisplayName)
                            .join(t('social.composer.channelSeparator')),
                    })
                }}
            </p>
            <Alert v-else-if="needsThreadsReconnect" class="flex flex-wrap items-center justify-between gap-3">
                <div class="min-w-0 flex-1">
                    <AlertTitle>{{ t('social.composer.thread.reconnectTitle') }}</AlertTitle>
                    <AlertDescription>{{ t('social.composer.thread.reconnectDescription') }}</AlertDescription>
                </div>
                <Button :disabled="busy" size="sm" type="button" variant="outline" @click="connect('threads')">
                    <RefreshCw data-icon="inline-start" />
                    {{ t('social.composer.thread.reconnectAction') }}
                </Button>
            </Alert>
        </template>
        <ActionAlert
            v-if="error"
            :action-disabled="busy"
            :action-label="errorActionLabel"
            :message="error.message"
            @action="recoverFromError"
        />
        <div v-if="hasActions" class="flex flex-wrap items-center gap-2">
            <Button
                v-if="canDelete"
                :aria-label="t('social.composer.deleteDraft')"
                :disabled="busy"
                size="icon"
                variant="ghost"
                class="text-destructive hover:text-destructive"
                @click="submit('delete')"
            >
                <Trash2 />
            </Button>
            <Button v-if="canCancel" :disabled="busy" variant="outline" @click="submit('cancel')"
                >{{ t('social.composer.cancelDelivery') }}
            </Button>
            <Button v-if="liveUrl" as-child class="sm:ml-auto" size="sm" variant="outline">
                <a :href="liveUrl" rel="noopener noreferrer" target="_blank">
                    <ExternalLink data-icon="inline-start" />
                    {{ t('social.post.published.live') }}
                </a>
            </Button>
            <template v-if="canAuthor">
                <Button
                    v-if="step === 'customize'"
                    :disabled="busy || uploads > 0"
                    variant="ghost"
                    @click="backToCompose"
                >
                    <ArrowLeft data-icon="inline-start" />
                    {{ t('social.composer.back') }}
                </Button>
                <!-- An idea holds one text: it is offered only while no channel has text of its own. -->
                <Button
                    v-if="!selected && step === 'compose' && !Object.keys(channelDrafts).length"
                    :disabled="busy || unsendable"
                    class="text-muted-foreground"
                    variant="ghost"
                    @click="submit('idea')"
                    >{{ t('social.composer.saveIdea') }}
                </Button>
                <Button
                    :disabled="busy || unsendable"
                    :class="cn(quietSave && 'text-muted-foreground', !quietSave && 'max-sm:flex-1 sm:ml-auto')"
                    :variant="quietSave ? 'ghost' : 'default'"
                    @click="submit('save')"
                    >{{ t('social.composer.saveDraft') }}
                </Button>
                <Button
                    v-if="customizeNext"
                    :disabled="busy || uploads > 0"
                    class="max-sm:w-full sm:ml-auto"
                    @click="customize"
                >
                    {{ t('social.composer.customize') }}
                    <ArrowRight data-icon="inline-end" />
                </Button>
                <div v-if="showDelivery" class="flex flex-wrap items-center gap-2 max-sm:w-full sm:ml-auto">
                    <div class="flex gap-2 max-sm:w-full" role="group">
                        <ComposerWhenPicker v-model:local="local" v-model:mode="scheduleMode" :zone="zone" />
                        <Button :disabled="primaryDisabled" class="min-w-32 max-sm:flex-1" @click="runPrimary">
                            <Spinner v-if="busy" data-icon="inline-start" />
                            <CalendarClock v-else-if="scheduleMode === 'custom'" data-icon="inline-start" />
                            {{ primaryLabel }}
                        </Button>
                    </div>
                </div>
            </template>
        </div>
        <output
            v-if="editable && showDelivery && scheduleMode !== 'custom'"
            class="block text-right text-xs text-muted-foreground"
        >
            {{ scheduleHelp }}
        </output>
    </footer>
</template>
