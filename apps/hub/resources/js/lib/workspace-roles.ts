const WORKSPACE_ROLE_LABELS: Record<string, readonly [string, string]> = {
    owner: ['owner', 'propietario'],
    member: ['member', 'miembro'],
};

export function workspaceRoleLabel(role: string, translate: (en: string, es: string) => string): string {
    const label = Object.hasOwn(WORKSPACE_ROLE_LABELS, role) ? WORKSPACE_ROLE_LABELS[role] : undefined;
    return label ? translate(...label) : role;
}
