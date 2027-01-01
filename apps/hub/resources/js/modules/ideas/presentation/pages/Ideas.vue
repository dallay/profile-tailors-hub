<script lang="ts" setup>
import { Columns3, LayoutGrid, Plus } from '@lucide/vue';
import { computed, ref, toRef } from 'vue';
import { useI18n } from 'vue-i18n';
import ActionAlert from '@/components/ActionAlert.vue';
import ActionEmptyState from '@/components/ActionEmptyState.vue';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import GroupColumn from '@/modules/ideas/presentation/components/GroupColumn.vue';
import GroupNameDialog from '@/modules/ideas/presentation/components/GroupNameDialog.vue';
import IdeaCard from '@/modules/ideas/presentation/components/IdeaCard.vue';
import IdeaEditorDialog from '@/modules/ideas/presentation/components/IdeaEditorDialog.vue';
import TagFilter from '@/modules/ideas/presentation/components/TagFilter.vue';
import { useIdeaBoard, type IdeaInput } from '@/modules/ideas/application/useIdeaBoard';
import { columns, type IdeaBoard, type IdeaGroup, type IdeaTag } from '@/modules/ideas/domain/board';
import WorkspaceShell from '@/pages/Workspaces/WorkspaceShell.vue';
import SegmentedControl from '@/shared/components/SegmentedControl.vue';

const props = defineProps<{
    activeWorkspace: { id: string; name: string; role: string };
    board: IdeaBoard;
    csrfToken: string;
    unsplash?: boolean;
}>();

const { t } = useI18n();
const workspaceId = computed(() => props.activeWorkspace.id);
const ideaBoard = useIdeaBoard(workspaceId, toRef(props, 'board'), toRef(props, 'csrfToken'));
const { board: shown, busy, error } = ideaBoard;

type Layout = 'board' | 'gallery';
const layout = ref<Layout>('board');
const layouts = computed(() => [
    { value: 'board' as const, label: t('ideas.page.board'), icon: Columns3 },
    { value: 'gallery' as const, label: t('ideas.page.gallery'), icon: LayoutGrid },
]);
const chosenTags = ref<string[]>([]);

const tagsById = computed(() => new Map(shown.value.tags.map((tag) => [tag.id, tag])));
const shownColumns = computed(() => columns(shown.value, chosenTags.value));
const shownIdeas = computed(() => shownColumns.value.flatMap((column) => column.ideas));

function groupLabel(group: IdeaGroup | null): string {
    if (!group) return t('ideas.groups.unassigned');
    return group.name ?? (group.preset ? t(`ideas.groups.${group.preset}`) : '');
}
const destinations = computed(() =>
    [null, ...shown.value.groups].map((group) => ({ id: group?.id ?? null, label: groupLabel(group) })),
);

// The editor: a new idea in a column, or one that exists.
const editorOpen = ref(false);
const editing = ref<string | null>(null);
const newIn = ref<string | null>(null);
const editingCard = computed(() => shown.value.ideas.find((idea) => idea.id === editing.value));
// Each opening is a session; a request closes the editor only if that session is still open.
let session = 0;

function write(groupId: string | null = null) {
    session += 1;
    editing.value = null;
    newIn.value = groupId;
    error.value = null;
    editorOpen.value = true;
}

function open(id: string) {
    session += 1;
    editing.value = id;
    error.value = null;
    editorOpen.value = true;
}

async function save(input: IdeaInput) {
    const asked = session;
    if ((await ideaBoard.save(editing.value, input, asked)) && asked === session) editorOpen.value = false;
}

async function removeIdea() {
    const asked = session;
    if (editing.value && (await ideaBoard.remove(editing.value)) && asked === session) editorOpen.value = false;
}

// Groups: a name for a new one or a renamed one, and the one waiting to be deleted.
const naming = ref<{ group: IdeaGroup | null } | null>(null);
const deletingGroup = ref<IdeaGroup | null>(null);
const deletingTag = ref<IdeaTag | null>(null);

function nameGroup(group: IdeaGroup | null) {
    error.value = null;
    naming.value = { group };
}

// Each request closes only the dialog that asked for it, should another have opened meanwhile.
async function saveName(name: string) {
    const asked = naming.value;
    const target = asked?.group;
    const done = target ? await ideaBoard.renameGroup(target, name) : await ideaBoard.createGroup(name);
    if (done && naming.value === asked) naming.value = null;
}

async function confirmDeleteGroup() {
    const group = deletingGroup.value;
    if (group && (await ideaBoard.deleteGroup(group)) && deletingGroup.value === group) deletingGroup.value = null;
}

async function confirmDeleteTag() {
    const tag = deletingTag.value;
    if (!tag || !(await ideaBoard.deleteTag(tag.id))) return;
    chosenTags.value = chosenTags.value.filter((id) => id !== tag.id);
    if (deletingTag.value === tag) deletingTag.value = null;
}
</script>

<template>
    <WorkspaceShell :title="t('ideas.page.title')">
        <template #toolbar>
            <Button size="sm" @click="write()">
                <Plus />
                {{ t('ideas.page.newIdea') }}
            </Button>
        </template>
        <div class="flex flex-wrap items-end justify-between gap-3">
            <div class="grid gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">{{ t('ideas.page.title') }}</h1>
                <p class="text-sm text-muted-foreground">{{ t('ideas.page.description') }}</p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <TagFilter v-model="chosenTags" :tags="shown.tags" @delete="deletingTag = $event" />
                <SegmentedControl v-model="layout" :label="t('ideas.page.layout')" :options="layouts" />
            </div>
        </div>
        <ActionAlert v-if="error && !editorOpen && !naming" :message="error" />
        <p v-if="shown.truncated" class="text-sm text-muted-foreground">{{ t('ideas.page.truncated') }}</p>

        <ActionEmptyState
            v-if="!shown.ideas.length && layout === 'gallery'"
            :actions="[{ label: t('ideas.empty.action'), onClick: () => write() }]"
            :description="t('ideas.empty.description')"
            :title="t('ideas.empty.title')"
            class="border border-dashed"
        />
        <div
            v-else-if="layout === 'board'"
            class="-mx-4 flex items-start gap-3 overflow-x-auto px-4 pb-4 sm:-mx-6 sm:px-6"
        >
            <GroupColumn
                v-for="column in shownColumns"
                :key="column.group?.id ?? 'unassigned'"
                :column="column"
                :destinations="destinations"
                :draggable="!chosenTags.length && !busy"
                :label="groupLabel(column.group)"
                :tags="tagsById"
                :truncated="shown.truncated"
                :workspace-id="workspaceId"
                @create="write(column.group?.id ?? null)"
                @delete="deletingGroup = column.group"
                @move="ideaBoard.move"
                @open="open"
                @rename="nameGroup(column.group)"
            />
            <Button class="shrink-0" variant="ghost" @click="nameGroup(null)">
                <Plus data-icon="inline-start" />{{ t('ideas.page.newGroup') }}
            </Button>
        </div>
        <ul v-else class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
            <li v-for="idea in shownIdeas" :key="idea.id">
                <IdeaCard
                    :destinations="destinations"
                    :idea="idea"
                    :tags="tagsById"
                    :workspace-id="workspaceId"
                    @move="(groupId) => ideaBoard.move(idea.id, groupId, null)"
                    @open="open(idea.id)"
                />
            </li>
        </ul>

        <IdeaEditorDialog
            v-model:open="editorOpen"
            :busy="busy"
            :csrf-token="csrfToken"
            :can-delete="editingCard?.canDelete ?? false"
            :create-tag="ideaBoard.createTag"
            :destinations="destinations"
            :error="error"
            :group-id="newIn"
            :idea-id="editing"
            :load="ideaBoard.load"
            :tags="shown.tags"
            :unsplash="unsplash ? `/w/${workspaceId}/unsplash-photos` : undefined"
            @delete="removeIdea"
            @save="save"
            :workspace-id="workspaceId"
        />
        <GroupNameDialog
            :busy="busy"
            :error="error"
            :initial="naming?.group ? groupLabel(naming.group) : ''"
            :open="naming !== null"
            :title="naming?.group ? t('ideas.groups.renameTitle') : t('ideas.groups.createTitle')"
            @save="saveName"
            @update:open="!$event && (naming = null)"
        />
        <ConfirmActionDialog
            :busy="busy"
            :confirm-label="t('ideas.groups.delete')"
            :description="t('ideas.groups.deleteDescription')"
            :open="deletingGroup !== null"
            :title="t('ideas.groups.deleteTitle', { group: groupLabel(deletingGroup) })"
            confirm-variant="destructive"
            @confirm="confirmDeleteGroup"
            @update:open="!$event && (deletingGroup = null)"
        />
        <ConfirmActionDialog
            :busy="busy"
            :confirm-label="t('ideas.tags.delete', { tag: deletingTag?.name ?? '' })"
            :open="deletingTag !== null"
            :title="t('ideas.tags.delete', { tag: deletingTag?.name ?? '' })"
            confirm-variant="destructive"
            @confirm="confirmDeleteTag"
            @update:open="!$event && (deletingTag = null)"
        />
    </WorkspaceShell>
</template>
