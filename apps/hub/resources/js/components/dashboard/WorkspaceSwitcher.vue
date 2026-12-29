<script lang="ts" setup>
// Sidebar-07 TeamSwitcher from shadcn-vue, bound to verified workspace membership.
import { Building2, Check, ChevronsUpDown, Plus } from '@lucide/vue';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem, useSidebar } from '@/components/ui/sidebar';
import { t } from '@/lib/locale';
import { workspaceRoleLabel } from '@/lib/workspace-roles';

type Workspace = { id: string; name: string; role: string };
defineProps<{ active?: Workspace | null; workspaces: Workspace[]; busy: boolean }>();
defineEmits<{ select: [id: string]; create: [] }>();
const { isMobile } = useSidebar();
</script>

<template>
    <SidebarMenu>
        <SidebarMenuItem>
            <DropdownMenu>
                <DropdownMenuTrigger as-child>
                    <SidebarMenuButton
                        :disabled="busy"
                        class="data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground"
                        size="lg"
                    >
                        <span class="sr-only">{{ t('Switch workspace', 'Cambiar de espacio') }}</span>
                        <div
                            class="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground"
                        >
                            <Building2 aria-hidden="true" />
                        </div>
                        <div class="grid min-w-0 flex-1 text-left text-sm leading-tight">
                            <span class="truncate font-medium">{{
                                active?.name ?? t('Workspaces', 'Espacios de trabajo')
                            }}</span>
                            <span class="truncate text-xs capitalize">{{
                                active?.role
                                    ? workspaceRoleLabel(active.role, t)
                                    : t('Choose a workspace', 'Elige un espacio')
                            }}</span>
                        </div>
                        <ChevronsUpDown aria-hidden="true" class="ml-auto" />
                    </SidebarMenuButton>
                </DropdownMenuTrigger>
                <DropdownMenuContent
                    :side="isMobile ? 'bottom' : 'right'"
                    :side-offset="4"
                    align="start"
                    class="min-w-56 rounded-lg"
                >
                    <DropdownMenuLabel class="text-xs text-muted-foreground"
                        >{{ t('Workspaces', 'Espacios de trabajo') }}
                    </DropdownMenuLabel>
                    <DropdownMenuGroup>
                        <DropdownMenuItem
                            v-for="space in workspaces"
                            :key="space.id"
                            :aria-current="space.id === active?.id ? 'true' : undefined"
                            class="gap-2 p-2"
                            @select="$emit('select', space.id)"
                        >
                            <div class="flex size-6 shrink-0 items-center justify-center rounded-sm border">
                                <Building2 aria-hidden="true" class="size-3.5" />
                            </div>
                            <span class="min-w-0 flex-1 truncate">{{ space.name }}</span>
                            <Check v-if="space.id === active?.id" aria-hidden="true" />
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator v-if="workspaces.length" />
                    <DropdownMenuGroup>
                        <DropdownMenuItem class="gap-2 p-2" @select="$emit('create')">
                            <div class="flex size-6 items-center justify-center rounded-md border">
                                <Plus aria-hidden="true" />
                            </div>
                            <span class="font-medium text-muted-foreground">{{
                                t('Add workspace', 'Añadir espacio')
                            }}</span>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </SidebarMenuItem>
    </SidebarMenu>
</template>
