<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import {
    CalendarDays,
    CircleCheck,
    Clock3,
    ChevronsUpDown,
    FileText,
    Image,
    Link2,
    Lightbulb,
    Mail,
    MessageCircle,
    LayoutDashboard,
    LogOut,
    Send,
    Settings2,
    ShieldCheck,
    UsersRound,
} from '@lucide/vue';
import { computed, ref, type Component } from 'vue';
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
import {
    contextNavigation,
    isContextItemActive,
    platformAdminNavigationItem,
    productForUrl,
    publishingNetworkFromUrl,
    type NavigationIcon,
} from '@/lib/application-navigation';
import { t } from '@/lib/locale';

type Workspace = { id: string; name: string; role: string };
type Publication = { id: string; name: string };
const page = usePage<{
    activeWorkspace?: Workspace | null;
    activePublication?: Publication | null;
    workspaces?: Workspace[];
    accountName?: string;
    platformAdmin?: boolean;
    csrfToken: string;
}>();
const { isMobile, setOpenMobile } = useSidebar();
const createOpen = ref(false);
const busy = ref(false);
const error = ref('');
const groups = computed(() =>
    contextNavigation(
        productForUrl(page.url),
        page.props.activeWorkspace?.id,
        page.props.activePublication?.id,
        publishingNetworkFromUrl(page.url),
    ),
);
const platformAdminItem = computed(() => platformAdminNavigationItem(page.props.platformAdmin === true));
const icons: Record<NavigationIcon, Component> = {
    calendar: CalendarDays,
    check: CircleCheck,
    clock: Clock3,
    dashboard: LayoutDashboard,
    file: FileText,
    image: Image,
    lightbulb: Lightbulb,
    links: Link2,
    mail: Mail,
    message: MessageCircle,
    send: Send,
    users: UsersRound,
    settings: Settings2,
    shield: ShieldCheck,
};
const initials = computed(() =>
    (page.props.accountName ?? '')
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0])
        .join('')
        .toUpperCase(),
);
function createWorkspace() {
    setOpenMobile(false);
    createOpen.value = true;
}

async function selectWorkspace(id: string) {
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
    <Sidebar collapsible="icon" variant="sidebar" class="md:left-16">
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
        <SidebarContent role="navigation" :aria-label="t('Product navigation', 'Navegación del producto')">
            <SidebarGroup v-for="group in groups" :key="group.id">
                <SidebarGroupLabel>{{ t(...group.label) }}</SidebarGroupLabel>
                <SidebarMenu>
                    <SidebarMenuItem v-for="item in group.items" :key="item.id">
                        <SidebarMenuButton
                            as-child
                            :tooltip="t(...item.label)"
                            :is-active="isContextItemActive(page.url, item)"
                        >
                            <Link
                                :href="item.href"
                                :aria-label="t(...item.label)"
                                :aria-current="isContextItemActive(page.url, item) ? 'page' : undefined"
                                :on-success="() => setOpenMobile(false)"
                            >
                                <component :is="icons[item.icon]" aria-hidden="true" />
                                <span>{{ t(...item.label) }}</span>
                            </Link>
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
                                <DropdownMenuItem v-if="platformAdminItem" as-child>
                                    <Link :href="platformAdminItem.href" :on-success="() => setOpenMobile(false)">
                                        <ShieldCheck aria-hidden="true" />{{ t(...platformAdminItem.label) }}
                                    </Link>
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
