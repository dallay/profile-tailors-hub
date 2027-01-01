<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Field, FieldLabel } from '@/components/ui/field';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import {
    type FeatureSummary,
    type SwitchChange,
    type SwitchState,
    workspaceState,
    type WorkspaceSwitches,
} from '@/modules/platform-admin/domain/feature-switches';

const props = defineProps<{
    /** Tells apart the controls of a workspace that is in two lists. */
    idPrefix: string;
    label: string;
    workspaces: WorkspaceSwitches[];
    features: FeatureSummary[];
    busy: boolean;
}>();
const emit = defineEmits<{ change: [change: SwitchChange] }>();
const { t } = useI18n();

const controlId = (workspace: WorkspaceSwitches, feature: FeatureSummary) =>
    `${props.idPrefix}-${workspace.id}-${feature.name}`;
</script>

<template>
    <ul :aria-label="label" class="divide-y rounded-lg border">
        <li v-for="workspace in workspaces" :key="workspace.id" class="grid gap-3 p-4">
            <div class="min-w-0">
                <p class="font-medium wrap-anywhere">{{ workspace.name }}</p>
                <p class="text-xs break-all text-muted-foreground">{{ workspace.id }}</p>
            </div>
            <div :aria-label="workspace.name" class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3" role="group">
                <Field v-for="feature in features" :key="feature.name">
                    <FieldLabel
                        :for="controlId(workspace, feature)"
                        :text="t(`common.navigation.products.${feature.name}`)"
                    />
                    <NativeSelect
                        :id="controlId(workspace, feature)"
                        :disabled="busy"
                        :model-value="workspaceState(workspace, feature.name)"
                        class="w-full"
                        @update:model-value="
                            emit('change', {
                                feature: feature.name,
                                state: $event as SwitchState,
                                workspaceId: workspace.id,
                            })
                        "
                    >
                        <NativeSelectOption value="inherit">{{
                            feature.enabled
                                ? t('platform-admin.features.inheritOn')
                                : t('platform-admin.features.inheritOff')
                        }}</NativeSelectOption>
                        <NativeSelectOption value="enabled">{{ t('platform-admin.features.on') }}</NativeSelectOption>
                        <NativeSelectOption value="disabled">{{ t('platform-admin.features.off') }}</NativeSelectOption>
                    </NativeSelect>
                </Field>
            </div>
        </li>
    </ul>
</template>
