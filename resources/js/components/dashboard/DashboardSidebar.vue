<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import {
    ChevronsUpDown,
    Languages,
    Link2,
    Mail,
    MessageCircle,
    LayoutDashboard,
    LogOut,
    Moon,
    Send,
    Settings2,
    Sun,
    UsersRound,
} from '@lucide/vue';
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
import { changeLanguage, t } from '@/lib/locale';
import { dark, toggleTheme } from '@/lib/theme';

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
        <SidebarContent role="navigation" :aria-label="t('Workspace navigation', 'Navegación del espacio')">
            <SidebarGroup>
                <SidebarGroupLabel>{{ t('Platform', 'Plataforma') }}</SidebarGroupLabel>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton as-child :tooltip="t('Overview', 'Resumen')" :is-active="current === '/'">
                            <Link href="/" :on-success="() => setOpenMobile(false)"
                                ><LayoutDashboard /><span>{{ t('Overview', 'Resumen') }}</span></Link
                            >
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                    <SidebarMenuItem v-if="page.props.activeWorkspace">
                        <SidebarMenuButton
                            as-child
                            :tooltip="t('Publishing', 'Publicaciones')"
                            :is-active="current.startsWith('/w/' + page.props.activeWorkspace.id + '/publishing')"
                        >
                            <Link
                                :href="'/w/' + page.props.activeWorkspace.id + '/publishing'"
                                :on-success="() => setOpenMobile(false)"
                                ><Send /><span>{{ t('Publishing', 'Publicaciones') }}</span></Link
                            >
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                    <SidebarMenuItem v-if="page.props.activeWorkspace">
                        <SidebarMenuButton
                            as-child
                            :tooltip="t('Newsletters', 'Boletines')"
                            :is-active="current.endsWith('/newsletters')"
                        >
                            <Link
                                :href="'/w/' + page.props.activeWorkspace.id + '/newsletters'"
                                :on-success="() => setOpenMobile(false)"
                                ><Mail /><span>{{ t('Newsletters', 'Boletines') }}</span></Link
                            >
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                    <SidebarMenuItem v-if="page.props.activeWorkspace">
                        <SidebarMenuButton as-child :tooltip="'Margindrop'" :is-active="current.endsWith('/feedback')">
                            <Link
                                :href="'/w/' + page.props.activeWorkspace.id + '/feedback'"
                                :on-success="() => setOpenMobile(false)"
                                ><MessageCircle /><span>Margindrop</span></Link
                            >
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                    <SidebarMenuItem v-if="page.props.activeWorkspace">
                        <SidebarMenuButton
                            as-child
                            :tooltip="t('Links', 'Enlaces')"
                            :is-active="current.endsWith('/links')"
                        >
                            <Link
                                :href="'/w/' + page.props.activeWorkspace.id + '/links'"
                                :on-success="() => setOpenMobile(false)"
                                ><Link2 /><span>{{ t('Links', 'Enlaces') }}</span></Link
                            >
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                    <SidebarMenuItem>
                        <SidebarMenuButton
                            as-child
                            :tooltip="t('Workspaces', 'Espacios de trabajo')"
                            :is-active="current.startsWith('/workspaces')"
                        >
                            <Link href="/workspaces" :on-success="() => setOpenMobile(false)"
                                ><UsersRound /><span>{{ t('Workspaces', 'Espacios de trabajo') }}</span></Link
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
                            <SidebarMenuButton size="lg" class="data-[state=open]:bg-sidebar-accent">
                                <span class="sr-only">{{ t('Open account menu', 'Abrir menú de cuenta') }}</span>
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
                                        <Settings2 />{{ t('Workspace settings', 'Configuración del espacio') }}
                                    </Link>
                                </DropdownMenuItem>
                                <DropdownMenuItem
                                    :aria-label="
                                        t('Español. Switch language to Spanish', 'English. Cambiar idioma a inglés')
                                    "
                                    @select="changeLanguage"
                                >
                                    <Languages aria-hidden="true" />{{ t('Español', 'English') }}
                                </DropdownMenuItem>
                                <DropdownMenuItem
                                    :aria-label="
                                        dark
                                            ? t(
                                                  'Light theme. Switch to light theme',
                                                  'Tema claro. Cambiar al tema claro',
                                              )
                                            : t(
                                                  'Dark theme. Switch to dark theme',
                                                  'Tema oscuro. Cambiar al tema oscuro',
                                              )
                                    "
                                    @select="toggleTheme"
                                >
                                    <Sun v-if="dark" aria-hidden="true" />
                                    <Moon v-else aria-hidden="true" />
                                    {{ dark ? t('Light theme', 'Tema claro') : t('Dark theme', 'Tema oscuro') }}
                                </DropdownMenuItem>
                                <DropdownMenuItem @select="router.post('/logout')">
                                    <LogOut />{{ t('Sign out', 'Cerrar sesión') }}
                                </DropdownMenuItem>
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
