<script lang="ts" setup>
import { Copy, Ellipsis, ExternalLink, FileText, Pencil, Send, Trash2, XCircle } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import type { PostActions } from '@/features/social/domain/posts';

export type CalendarPostAction = 'publish' | 'edit' | 'moveToDrafts' | 'duplicate' | 'cancel' | 'delete';

defineProps<{
    /** What the post's state allows, or null once it went out. */
    actions: PostActions | null;
    liveUrl: string | null;
    busy?: boolean;
}>();
const emit = defineEmits<{ action: [action: CalendarPostAction] }>();
const { t } = useI18n();
</script>

<template>
    <div class="flex items-center justify-end gap-2">
        <Button v-if="!actions && liveUrl" as-child size="sm" variant="outline">
            <a :href="liveUrl" rel="noopener noreferrer" target="_blank">
                <ExternalLink data-icon="inline-start" />
                {{ t('social.post.published.live') }}
            </a>
        </Button>
        <template v-if="actions">
            <Button
                v-if="actions.publish"
                :disabled="busy"
                size="sm"
                variant="outline"
                @click="emit('action', 'publish')"
            >
                <Send data-icon="inline-start" />
                {{ t('social.post.details.publishNow') }}
            </Button>
            <Button
                v-if="actions.edit"
                :aria-label="t('social.post.details.edit')"
                :disabled="busy"
                size="icon-sm"
                variant="outline"
                @click="emit('action', 'edit')"
            >
                <Pencil />
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger as-child>
                    <Button
                        :aria-label="t('social.post.details.more')"
                        :disabled="busy"
                        size="icon-sm"
                        variant="outline"
                    >
                        <Ellipsis />
                    </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" class="w-48">
                    <DropdownMenuItem v-if="actions.moveToDrafts" @select="emit('action', 'moveToDrafts')">
                        <FileText />
                        {{ t('social.post.details.moveToDrafts') }}
                    </DropdownMenuItem>
                    <DropdownMenuItem @select="emit('action', 'duplicate')">
                        <Copy />
                        {{ t('social.post.details.duplicate') }}
                    </DropdownMenuItem>
                    <template v-if="actions.cancel || actions.delete">
                        <DropdownMenuSeparator />
                        <DropdownMenuItem
                            v-if="actions.cancel"
                            variant="destructive"
                            @select="emit('action', 'cancel')"
                        >
                            <XCircle />
                            {{ t('social.post.details.cancel') }}
                        </DropdownMenuItem>
                        <DropdownMenuItem
                            v-if="actions.delete"
                            variant="destructive"
                            @select="emit('action', 'delete')"
                        >
                            <Trash2 />
                            {{ t('social.post.details.delete') }}
                        </DropdownMenuItem>
                    </template>
                </DropdownMenuContent>
            </DropdownMenu>
        </template>
    </div>
</template>
