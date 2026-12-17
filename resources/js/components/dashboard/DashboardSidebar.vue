<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { ChevronsUpDown, LayoutDashboard, LogOut, Settings2, UsersRound } from '@lucide/vue';
import { computed, ref } from 'vue';
import WorkspaceSwitcher from '@/components/dashboard/WorkspaceSwitcher.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import CreateWorkspaceDialog from '@/components/dashboard/CreateWorkspaceDialog.vue';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarRail,
    useSidebar,
} from '@/components/ui/sidebar';
import { message, post } from '@/lib/workspace-requests';

type Workspace = { id: number; name: string; role: string };
const page = usePage<{
    activeWorkspace?: Workspace | null;
    workspaces?: Workspace[];
    accountName?: string;
    csrfToken: string;
}>();
const { isMobile, setOpenMobile } = useSidebar();
const createOpen = ref(false);
const busy = ref(false);
const error = ref('');
const initials = computed(() =>
    (page.props.accountName ?? '')
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0])
        .join('')
        .toUpperCase(),
);
const current = computed(() => page.url.split(/[?#]/)[0]);

function createWorkspace() {
    setOpenMobile(false);
    createOpen.value = true;
}

async function selectWorkspace(id: number) {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    try {
        await post('/workspaces/' + id + '/select', {}, page.props.csrfToken);
        setOpenMobile(false);
        router.visit('/');
    } catch (reason) {
        error.value = message(reason);
    } finally {
        busy.value = false;
    }
}
</script>

<template>
    <Sidebar collapsible="icon" variant="inset">
        <SidebarHeader>
            <WorkspaceSwitcher
                :active="page.props.activeWorkspace"
                :workspaces="page.props.workspaces ?? []"
                :busy="busy"
                @select="selectWorkspace"
                @create="createWorkspace"
            />
            <Alert v-if="error" variant="destructive"><AlertDescription>{{ error }}</AlertDescription></Alert>
        </SidebarHeader>
        <SidebarContent>
            <SidebarGroup>
                <SidebarGroupLabel>Platform</SidebarGroupLabel>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton as-child tooltip="Overview" :is-active="current === '/'">
                            <Link href="/" :on-success="() => setOpenMobile(false)"
                                ><LayoutDashboard /><span>Overview</span></Link
                            >
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                    <SidebarMenuItem>
                        <SidebarMenuButton as-child tooltip="Workspaces" :is-active="current !== '/'">
                            <Link href="/workspaces" :on-success="() => setOpenMobile(false)"
                                ><UsersRound /><span>Workspaces</span></Link
                            >
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
            <SidebarMenu>
                <SidebarMenuItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger as-child>
                            <SidebarMenuButton
                                size="lg"
                                aria-label="Open account menu"
                                class="data-[state=open]:bg-sidebar-accent"
                            >
                                <Avatar class="size-8 rounded-lg"
                                    ><AvatarFallback>{{ initials }}</AvatarFallback></Avatar
                                >
                                <span class="min-w-0 flex-1 truncate text-sm font-medium">{{
                                    page.props.accountName
                                }}</span>
                                <ChevronsUpDown class="ml-auto" aria-hidden="true" />
                            </SidebarMenuButton>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align="end" :side="isMobile ? 'bottom' : 'right'" class="min-w-48">
                            <DropdownMenuGroup>
                                <DropdownMenuItem v-if="page.props.activeWorkspace" as-child>
                                    <Link
                                        :href="'/workspaces/' + page.props.activeWorkspace.id"
                                        :on-success="() => setOpenMobile(false)"
                                    >
                                        <Settings2 />Workspace settings
                                    </Link>
                                </DropdownMenuItem>
                                <DropdownMenuItem @select="router.post('/logout')"><LogOut />Sign out</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarFooter>
        <SidebarRail />
    </Sidebar>
    <CreateWorkspaceDialog
        v-model:open="createOpen"
        :csrf-token="page.props.csrfToken"
        input-id="sidebar-workspace-name"
    />
</template>
