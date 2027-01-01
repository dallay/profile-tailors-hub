<script lang="ts" setup>
import { Link, router, usePage } from '@inertiajs/vue3';
import {
    CalendarDays,
    ChevronsUpDown,
    CircleCheck,
    Clock3,
    FileText,
    Image,
    LayoutDashboard,
    Lightbulb,
    Link2,
    LogOut,
    Mail,
    MessageCircle,
    Rss,
    Send,
    Settings2,
    ShieldCheck,
    UsersRound,
} from '@lucide/vue';
import { type Component, computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import SidebarChannels from '@/modules/social/presentation/components/SidebarChannels.vue';
import SidebarChangelog from '@/shared/components/SidebarChangelog.vue';
import WorkspaceSwitcher from '@/components/dashboard/WorkspaceSwitcher.vue';
import type { ChannelAccount } from '@/modules/social/domain/account-shares';
import { channelNetworks, type ChannelMap } from '@/modules/social/domain/composer';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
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
    type NavigationIcon,
    platformAdminNavigationItem,
    productForUrl,
    publishingNetworkFromUrl,
} from '@/lib/application-navigation';

type Workspace = { id: string; name: string; role: string };
type Publication = { id: string; name: string };
const page = usePage<{
    activeWorkspace?: Workspace | null;
    activePublication?: Publication | null;
    workspaces?: Workspace[];
    appVersion: string;
    accountName?: string;
    accountAvatarUrl?: string | null;
    platformAdmin?: boolean;
    /** The Publishing page's social accounts, shown as its channels. */
    accounts?: ChannelAccount[];
    /** The networks the Publishing page offers. */
    channels?: ChannelMap;
    csrfToken: string;
}>();
const { isMobile, setOpenMobile } = useSidebar();
const { t } = useI18n();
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
    rss: Rss,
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
    <Sidebar class="md:left-16" collapsible="icon" variant="sidebar">
        <SidebarHeader>
            <WorkspaceSwitcher
                :active="page.props.activeWorkspace"
                :busy="busy"
                :workspaces="page.props.workspaces ?? []"
                @create="createWorkspace"
                @select="selectWorkspace"
            />
            <Alert v-if="error" variant="destructive">
                <AlertDescription>{{ error }}</AlertDescription>
            </Alert>
        </SidebarHeader>
        <SidebarContent :aria-label="t('common.navigation.productNavigation')" role="navigation">
            <template v-for="group in groups" :key="group.id">
                <SidebarChannels
                    v-if="group.id === 'channels' && page.props.accounts && page.props.activeWorkspace"
                    :accounts="page.props.accounts"
                    :channels="page.props.channels ?? {}"
                    :csrf="page.props.csrfToken"
                    :networks="channelNetworks(page.props.channels ?? {})"
                    :url="page.url"
                    :workspace-id="page.props.activeWorkspace.id"
                    @navigate="setOpenMobile(false)"
                />
                <SidebarGroup v-else>
                    <SidebarGroupLabel>{{ t(group.label) }}</SidebarGroupLabel>
                    <SidebarMenu>
                        <SidebarMenuItem v-for="item in group.items" :key="item.id">
                            <SidebarMenuButton
                                :is-active="isContextItemActive(page.url, item)"
                                :tooltip="t(item.label)"
                                as-child
                            >
                                <Link
                                    :aria-current="isContextItemActive(page.url, item) ? 'page' : undefined"
                                    :aria-label="t(item.label)"
                                    :href="item.href"
                                    :on-success="() => setOpenMobile(false)"
                                >
                                    <component :is="icons[item.icon]" aria-hidden="true" />
                                    <span>{{ t(item.label) }}</span>
                                </Link>
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    </SidebarMenu>
                </SidebarGroup>
            </template>
        </SidebarContent>
        <SidebarFooter>
            <SidebarMenu>
                <SidebarMenuItem>
                    <SidebarChangelog :version="page.props.appVersion" />
                </SidebarMenuItem>
                <SidebarMenuItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger as-child>
                            <SidebarMenuButton class="data-[state=open]:bg-sidebar-accent" size="lg">
                                <span class="sr-only">{{ t('common.navigation.openAccountMenu') }}</span>
                                <Avatar class="size-8 rounded-lg">
                                    <AvatarImage
                                        v-if="page.props.accountAvatarUrl"
                                        :alt="page.props.accountName ?? ''"
                                        :src="page.props.accountAvatarUrl"
                                    />
                                    <AvatarFallback>{{ initials }}</AvatarFallback>
                                </Avatar>
                                <span class="min-w-0 flex-1 truncate text-sm font-medium">{{
                                    page.props.accountName
                                }}</span>
                                <ChevronsUpDown aria-hidden="true" class="ml-auto" />
                            </SidebarMenuButton>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent :side="isMobile ? 'bottom' : 'right'" align="end" class="min-w-48">
                            <DropdownMenuGroup>
                                <DropdownMenuItem v-if="platformAdminItem" as-child>
                                    <Link :href="platformAdminItem.href" :on-success="() => setOpenMobile(false)">
                                        <ShieldCheck aria-hidden="true" />
                                        {{ t(platformAdminItem.label) }}
                                    </Link>
                                </DropdownMenuItem>
                                <DropdownMenuItem @select="router.post('/logout')">
                                    <LogOut />
                                    {{ t('common.navigation.signOut') }}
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
