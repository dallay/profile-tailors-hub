const WORKSPACE_ROLE_KEYS: Record<string, string> = {
    owner: 'common.workspaceRoles.owner',
    member: 'common.workspaceRoles.member',
};

export function workspaceRoleLabel(role: string, translate: (key: string) => string): string {
    const key = Object.hasOwn(WORKSPACE_ROLE_KEYS, role) ? WORKSPACE_ROLE_KEYS[role] : undefined;
    return key ? translate(key) : role;
}
