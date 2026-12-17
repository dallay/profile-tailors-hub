<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { defineAsyncComponent, ref } from 'vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

const DashboardExample = defineAsyncComponent(() => import('@/components/dashboard/DashboardExample.vue'));
const showExample = ref(false);

const props = defineProps<{
    activeWorkspace: { id: number; name: string; role: string };
    overview: {
        memberCount: number;
        pendingInvites: number | null;
        recentActivity: { eventId: number; action: string; occurredAt: number }[];
    };
}>();

const actions: Record<string, string> = {
    created: 'Workspace created',
    renamed: 'Workspace renamed',
    member_removed: 'Member removed',
    ownership_transferred: 'Ownership transferred',
    member_left: 'Member left the workspace',
    archived: 'Workspace archived',
    recovered: 'Workspace restored',
    invitation_issued: 'Invitation created',
    invitation_accepted: 'Invitation accepted',
    invitation_revoked: 'Invitation revoked',
    account_registered: 'Personal workspace provisioned',
};

const dateFormat = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });
function formatActivityTime(timestamp: number) {
    return dateFormat.format(new Date(timestamp * 1000));
}
function workspaceUrl() {
    return '/workspaces/' + props.activeWorkspace.id;
}
</script>

<template>
    <WorkspaceShell :title="showExample ? 'Sample dashboard' : 'Workspace overview'">
        <template #toolbar>
            <Button v-if="showExample" variant="outline" size="sm" @click="showExample = false"
                >Back to workspace overview</Button
            >
            <Button v-else variant="outline" size="sm" @click="showExample = true">Explore sample dashboard</Button>
        </template>

        <template v-if="showExample">
            <div class="flex flex-col items-start gap-2">
                <Badge variant="secondary">Sample data</Badge>
                <h1 class="text-2xl font-semibold tracking-tight">Sample dashboard</h1>
                <p class="text-sm text-muted-foreground">
                    Explore Dashboard-01 with example data. Changes here are not saved to your workspace.
                </p>
            </div>
            <DashboardExample />
        </template>

        <template v-else>
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div class="flex min-w-0 flex-col gap-1">
                    <p class="text-sm text-muted-foreground">Current workspace</p>
                    <h1 class="text-2xl font-semibold break-words">{{ activeWorkspace.name }}</h1>
                </div>
                <Button as-child variant="outline"><Link :href="workspaceUrl()">Workspace settings</Link></Button>
            </div>

            <section
                aria-label="Workspace metrics"
                class="grid min-w-0 gap-4 @lg/main:grid-cols-2 @4xl/main:grid-cols-4"
            >
                <Card class="bg-gradient-to-t from-primary/5 to-card">
                    <CardHeader
                        ><CardDescription>Members</CardDescription
                        ><CardTitle class="text-3xl tabular-nums">{{ overview.memberCount }}</CardTitle></CardHeader
                    >
                    <CardFooter class="text-sm text-muted-foreground">People with access</CardFooter>
                </Card>
                <Card v-if="overview.pendingInvites !== null" class="bg-gradient-to-t from-primary/5 to-card">
                    <CardHeader
                        ><CardDescription>Open invitations</CardDescription
                        ><CardTitle class="text-3xl tabular-nums">{{ overview.pendingInvites }}</CardTitle></CardHeader
                    >
                    <CardFooter class="text-sm text-muted-foreground">Waiting for a response</CardFooter>
                </Card>
                <Card class="bg-gradient-to-t from-primary/5 to-card">
                    <CardHeader
                        ><CardDescription>Recent events</CardDescription
                        ><CardTitle class="text-3xl tabular-nums">{{
                            overview.recentActivity.length
                        }}</CardTitle></CardHeader
                    >
                    <CardFooter class="text-sm text-muted-foreground">Activity shown below</CardFooter>
                </Card>
                <Card class="bg-gradient-to-t from-primary/5 to-card">
                    <CardHeader
                        ><CardDescription>Your role</CardDescription
                        ><CardTitle class="text-3xl capitalize">{{ activeWorkspace.role }}</CardTitle></CardHeader
                    >
                    <CardFooter class="text-sm text-muted-foreground">In this workspace</CardFooter>
                </Card>
            </section>

            <Card>
                <CardHeader
                    ><CardTitle>Recent activity</CardTitle
                    ><CardDescription>Events from this workspace only</CardDescription></CardHeader
                >
                <CardContent>
                    <Table v-if="overview.recentActivity.length">
                        <TableHeader
                            ><TableRow
                                ><TableHead>Activity</TableHead><TableHead>Time</TableHead></TableRow
                            ></TableHeader
                        >
                        <TableBody>
                            <TableRow v-for="event in overview.recentActivity" :key="event.eventId">
                                <TableCell>{{ actions[event.action] ?? 'Workspace activity' }}</TableCell>
                                <TableCell class="text-muted-foreground"
                                    ><time :datetime="new Date(event.occurredAt * 1000).toISOString()">{{
                                        formatActivityTime(event.occurredAt)
                                    }}</time></TableCell
                                >
                            </TableRow>
                        </TableBody>
                    </Table>
                    <p v-else class="text-sm text-muted-foreground">
                        No activity yet. New changes appear when events are processed.
                    </p>
                </CardContent>
            </Card>
        </template>
    </WorkspaceShell>
</template>
