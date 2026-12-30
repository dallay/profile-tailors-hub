<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { usePostComposerContext } from '@/features/social/composables/usePostComposer';

const { t } = useI18n();
const { confirmPublish, composerChannelNames, submit } = usePostComposerContext();
</script>

<template>
    <AlertDialog v-model:open="confirmPublish">
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle
                    >{{ t('social.composer.confirm.title', { channels: composerChannelNames }) }}
                </AlertDialogTitle>
                <AlertDialogDescription>{{ t('social.composer.confirm.description') }} </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>{{ t('social.composer.confirm.keep') }}</AlertDialogCancel>
                <AlertDialogAction @click="submit('publish')"
                    >{{ t('social.composer.confirm.publish') }}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
