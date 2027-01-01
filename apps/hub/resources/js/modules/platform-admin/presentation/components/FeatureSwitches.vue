<script lang="ts" setup>
import { Form } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import type {
    FeatureAdministration,
    SwitchChange,
    WorkspaceSearch,
} from '@/modules/platform-admin/domain/feature-switches';
import WorkspaceSwitchList from '@/modules/platform-admin/presentation/components/WorkspaceSwitchList.vue';

defineProps<{ administration: FeatureAdministration; found: WorkspaceSearch | null; busy: boolean }>();
const emit = defineEmits<{ change: [change: SwitchChange] }>();
const { t } = useI18n();
</script>

<template>
    <div :aria-busy="busy" class="grid gap-8">
        <section aria-labelledby="features-everyone" class="grid gap-3">
            <div>
                <h2 id="features-everyone" class="font-semibold">{{ t('platform-admin.features.everyone') }}</h2>
                <p class="text-sm text-muted-foreground">{{ t('platform-admin.features.everyoneHelp') }}</p>
            </div>
            <ul class="divide-y rounded-lg border">
                <li
                    v-for="feature in administration.features"
                    :key="feature.name"
                    class="flex items-center justify-between gap-4 p-4"
                >
                    <div class="min-w-0">
                        <Label :for="`feature-${feature.name}`">{{
                            t(`common.navigation.products.${feature.name}`)
                        }}</Label>
                        <p
                            v-if="feature.enabledWorkspaces || feature.disabledWorkspaces"
                            class="text-sm text-muted-foreground"
                        >
                            {{
                                t('platform-admin.features.exceptionCounts', {
                                    on: feature.enabledWorkspaces,
                                    off: feature.disabledWorkspaces,
                                })
                            }}
                        </p>
                    </div>
                    <Switch
                        :id="`feature-${feature.name}`"
                        :disabled="busy"
                        :model-value="feature.enabled"
                        @update:model-value="
                            emit('change', { feature: feature.name, state: $event ? 'enabled' : 'disabled' })
                        "
                    />
                </li>
            </ul>
        </section>

        <section aria-labelledby="features-workspace" class="grid gap-3">
            <div>
                <h2 id="features-workspace" class="font-semibold">{{ t('platform-admin.features.workspace') }}</h2>
                <p class="text-sm text-muted-foreground">{{ t('platform-admin.features.workspaceHelp') }}</p>
            </div>
            <Form
                v-slot="{ processing }"
                :options="{ only: ['workspaceSearch'], preserveScroll: true, preserveState: true }"
                action="/platform"
                class="grid gap-2"
                method="get"
                role="search"
            >
                <Label for="feature-workspace-search">{{ t('platform-admin.features.searchLabel') }}</Label>
                <div class="flex gap-2">
                    <Input id="feature-workspace-search" class="max-w-md" maxlength="200" name="search" required />
                    <Button :disabled="busy || processing" type="submit" variant="outline"
                        >{{ t('platform-admin.features.search') }}
                    </Button>
                </div>
            </Form>
            <template v-if="found">
                <p role="status" class="text-sm text-muted-foreground">
                    {{
                        found.workspaces.length
                            ? t('platform-admin.features.results', { count: found.workspaces.length })
                            : t('platform-admin.features.noResults', { search: found.text })
                    }}
                </p>
                <WorkspaceSwitchList
                    v-if="found.workspaces.length"
                    :busy="busy"
                    :features="administration.features"
                    :label="t('platform-admin.features.searchLabel')"
                    :workspaces="found.workspaces"
                    id-prefix="found"
                    @change="emit('change', $event)"
                />
            </template>
        </section>

        <section aria-labelledby="features-exceptions" class="grid gap-3">
            <h2 id="features-exceptions" class="font-semibold">{{ t('platform-admin.features.exceptions') }}</h2>
            <p v-if="!administration.exceptions.length" class="text-sm text-muted-foreground">
                {{ t('platform-admin.features.noExceptions') }}
            </p>
            <template v-else>
                <p
                    v-if="administration.exceptionCount > administration.exceptions.length"
                    class="text-sm text-muted-foreground"
                >
                    {{
                        t('platform-admin.features.limitNotice', {
                            shown: administration.exceptions.length,
                            total: administration.exceptionCount,
                        })
                    }}
                </p>
                <WorkspaceSwitchList
                    :busy="busy"
                    :features="administration.features"
                    :label="t('platform-admin.features.exceptions')"
                    :workspaces="administration.exceptions"
                    id-prefix="exception"
                    @change="emit('change', $event)"
                />
            </template>
        </section>
    </div>
</template>
