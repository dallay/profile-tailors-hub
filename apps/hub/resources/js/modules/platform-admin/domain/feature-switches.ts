/** The products an administrator can switch, by the name the server stores. */
export type FeatureName = 'ideas' | 'social' | 'newsletters' | 'feedback' | 'links';

/** What an administrator asks for; `inherit` makes a workspace follow everyone again. */
export type SwitchState = 'enabled' | 'disabled' | 'inherit';

export type FeatureSummary = {
    name: FeatureName;
    enabled: boolean;
    /** How many workspaces have a value of their own, each way. */
    enabledWorkspaces: number;
    disabledWorkspaces: number;
};

/** A workspace and only the values it has of its own. */
export type WorkspaceSwitches = {
    id: string;
    name: string;
    switches: Partial<Record<FeatureName, boolean>>;
};

export type FeatureAdministration = {
    features: FeatureSummary[];
    exceptions: WorkspaceSwitches[];
    exceptionCount: number;
};

/** What the last search asked for and the workspaces it found. */
export type WorkspaceSearch = { text: string; workspaces: WorkspaceSwitches[] };

/** One change: for a workspace, or for everyone without one. */
export type SwitchChange = { feature: FeatureName; state: SwitchState; workspaceId?: string };

export function workspaceState(workspace: WorkspaceSwitches, feature: FeatureName): SwitchState {
    const own = workspace.switches[feature];
    if (own === undefined) return 'inherit';
    return own ? 'enabled' : 'disabled';
}

export function switchUrl({ feature, workspaceId }: Pick<SwitchChange, 'feature' | 'workspaceId'>): string {
    return workspaceId === undefined
        ? `/platform/features/${feature}`
        : `/platform/workspaces/${workspaceId}/features/${feature}`;
}
