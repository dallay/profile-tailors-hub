<script lang="ts" setup>
import { Plus, Search } from '@lucide/vue';
import { computed, ref, toRef, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import ActionAlert from '@/components/ActionAlert.vue';
import ActionEmptyState from '@/components/ActionEmptyState.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import TemplateCard from '@/modules/ideas/presentation/components/TemplateCard.vue';
import TemplateEditorDialog from '@/modules/ideas/presentation/components/TemplateEditorDialog.vue';
import { useTemplates, type TemplateInput } from '@/modules/ideas/application/useTemplates';
import { searchTemplates, type TemplateLibrary } from '@/modules/ideas/domain/templates';
import WorkspaceShell from '@/pages/Workspaces/WorkspaceShell.vue';

const props = defineProps<{
    activeWorkspace: { id: string; name: string; role: string };
    library: TemplateLibrary;
    csrfToken: string;
}>();

const { t } = useI18n();
const searchId = useId();
const { busy, error, save, remove, useAsIdea } = useTemplates(
    computed(() => props.activeWorkspace.id),
    toRef(props, 'csrfToken'),
);

const query = ref('');
const found = computed(() => searchTemplates(props.library.templates, query.value));

// The editor: a new template, or one from the list. Each opening is a session; a request closes
// the editor only if that session is still open.
const editorOpen = ref(false);
const editingId = ref<string | null>(null);
const editing = computed(() => props.library.templates.find((template) => template.id === editingId.value) ?? null);
let session = 0;

function write() {
    session += 1;
    editingId.value = null;
    error.value = null;
    editorOpen.value = true;
}

function open(id: string) {
    session += 1;
    editingId.value = id;
    error.value = null;
    editorOpen.value = true;
}

async function submit(input: TemplateInput) {
    const asked = session;
    if ((await save(editingId.value, input)) && asked === session) editorOpen.value = false;
}

async function removeTemplate() {
    const asked = session;
    if (editingId.value && (await remove(editingId.value)) && asked === session) editorOpen.value = false;
}
</script>

<template>
    <WorkspaceShell :title="t('ideas.templates.title')">
        <template #toolbar>
            <Button size="sm" @click="write()">
                <Plus />
                {{ t('ideas.templates.new') }}
            </Button>
        </template>
        <div class="flex flex-wrap items-end justify-between gap-3">
            <div class="grid gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">{{ t('ideas.templates.title') }}</h1>
                <p class="text-sm text-muted-foreground">{{ t('ideas.templates.description') }}</p>
            </div>
            <div v-if="library.templates.length" class="relative w-full sm:w-72">
                <label :for="searchId" class="sr-only">{{ t('ideas.templates.search') }}</label>
                <Search
                    aria-hidden="true"
                    class="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground"
                />
                <Input
                    :id="searchId"
                    v-model="query"
                    :placeholder="t('ideas.templates.search')"
                    autocomplete="off"
                    class="pl-8"
                    type="search"
                />
            </div>
        </div>
        <ActionAlert v-if="error && !editorOpen" :message="error" />
        <p v-if="library.truncated" class="text-sm text-muted-foreground">{{ t('ideas.templates.truncated') }}</p>

        <ActionEmptyState
            v-if="!library.templates.length"
            :actions="[{ label: t('ideas.templates.empty.action'), onClick: () => write() }]"
            :description="t('ideas.templates.empty.description')"
            :title="t('ideas.templates.empty.title')"
            class="border border-dashed"
        />
        <template v-else>
            <p aria-live="polite" class="sr-only">{{ t('ideas.templates.results', found.length) }}</p>
            <p v-if="!found.length" class="text-sm text-muted-foreground">
                {{ t('ideas.templates.noMatch', { query }) }}
            </p>
            <ul class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
                <li v-for="template in found" :key="template.id">
                    <TemplateCard
                        :busy="busy"
                        :template="template"
                        @open="open(template.id)"
                        @use="useAsIdea(template)"
                    />
                </li>
            </ul>
        </template>

        <TemplateEditorDialog
            v-model:open="editorOpen"
            :busy="busy"
            :error="error"
            :template="editing"
            @delete="removeTemplate"
            @save="submit"
        />
    </WorkspaceShell>
</template>
