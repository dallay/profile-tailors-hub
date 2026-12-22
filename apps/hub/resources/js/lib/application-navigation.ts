export type ApplicationProduct = 'overview' | 'social' | 'newsletters' | 'feedback' | 'links' | 'settings' | 'platform';
export type NavigationIcon =
    | 'calendar'
    | 'check'
    | 'clock'
    | 'dashboard'
    | 'file'
    | 'image'
    | 'lightbulb'
    | 'links'
    | 'mail'
    | 'message'
    | 'send'
    | 'settings'
    | 'shield'
    | 'users';

export type NavigationItem = {
    id: string;
    label: [string, string];
    href: string;
    icon: NavigationIcon;
    matchQuery?: Record<string, string | readonly string[]>;
    defaultQuery?: Record<string, string>;
};

const platformAdminLink: NavigationItem = {
    id: 'platform-admin',
    label: ['Platform admin', 'Administración de plataforma'],
    href: '/platform',
    icon: 'shield',
};

export function platformAdminNavigationItem(platformAdmin: boolean): NavigationItem | undefined {
    return platformAdmin ? platformAdminLink : undefined;
}

export type NavigationGroup = {
    id: string;
    label: [string, string];
    items: NavigationItem[];
};

export type ProductRailIcon = Exclude<NavigationIcon, 'shield' | 'check' | 'clock' | 'file' | 'image' | 'lightbulb'>;

export type ProductRailItem = {
    id: ApplicationProduct | 'workspaces';
    label: [string, string];
    href: string;
    icon: ProductRailIcon;
};

export function productRailItems(workspaceId?: string): ProductRailItem[] {
    const products: ProductRailItem[] = workspaceId
        ? [
              {
                  id: 'social',
                  label: ['Social', 'Social'],
                  href: `/w/${workspaceId}/publishing`,
                  icon: 'send',
              },
              {
                  id: 'newsletters',
                  label: ['Newsletters', 'Newsletters'],
                  href: `/w/${workspaceId}/newsletters`,
                  icon: 'mail',
              },
              {
                  id: 'feedback',
                  label: ['Feedback', 'Feedback'],
                  href: `/w/${workspaceId}/feedback`,
                  icon: 'message',
              },
              {
                  id: 'links',
                  label: ['Links', 'Enlaces'],
                  href: `/w/${workspaceId}/links`,
                  icon: 'links',
              },
          ]
        : [];

    return [
        { id: 'overview', label: ['Overview', 'Resumen'], href: '/', icon: 'dashboard' },
        ...products,
        ...(workspaceId
            ? [
                  {
                      id: 'settings' as const,
                      label: ['Settings', 'Configuración'] as [string, string],
                      href: `/workspaces/${workspaceId}`,
                      icon: 'settings' as const,
                  },
              ]
            : []),
        {
            id: 'workspaces',
            label: ['Workspaces', 'Espacios de trabajo'],
            href: '/workspaces',
            icon: 'users',
        },
    ];
}

export function productForUrl(url: string): ApplicationProduct {
    const pathname = url.split(/[?#]/)[0];
    if (pathname === '/platform') return 'platform';
    if (/^\/workspaces\/(?:\d+|[a-f0-9-]{36})$/.test(pathname)) return 'settings';
    const match = /^\/w\/(?:\d+|[a-f0-9-]{36})\/(publishing|newsletters|feedback|links)(?:\/|$)/.exec(pathname);

    switch (match?.[1]) {
        case 'publishing':
            return 'social';
        case 'newsletters':
            return 'newsletters';
        case 'feedback':
            return 'feedback';
        case 'links':
            return 'links';
        default:
            return 'overview';
    }
}

export function contextNavigation(
    product: ApplicationProduct,
    workspaceId?: string,
    publicationId?: string,
    publishingNetwork?: PublishingNetwork,
): NavigationGroup[] {
    if (product === 'overview' || (workspaceId === undefined && product !== 'platform')) {
        return [
            {
                id: 'platform',
                label: ['Platform', 'Plataforma'],
                items: [{ id: 'overview', label: ['Overview', 'Resumen'], href: '/', icon: 'dashboard' }],
            },
            {
                id: 'workspace',
                label: ['Workspace', 'Espacio de trabajo'],
                items: [
                    {
                        id: 'workspaces',
                        label: ['Workspaces', 'Espacios de trabajo'],
                        href: '/workspaces',
                        icon: 'users',
                    },
                ],
            },
        ];
    }

    const base = workspaceId === undefined ? '' : `/w/${workspaceId}`;

    switch (product) {
        case 'settings':
            return [
                {
                    id: 'workspace',
                    label: ['Workspace', 'Espacio de trabajo'],
                    items: [
                        {
                            id: 'workspace-settings',
                            label: ['Workspace settings', 'Configuración del espacio'],
                            href: `/workspaces/${workspaceId}`,
                            icon: 'settings',
                        },
                    ],
                },
            ];
        case 'platform':
            return [
                {
                    id: 'platform',
                    label: ['Platform', 'Plataforma'],
                    items: [platformAdminLink],
                },
            ];
        case 'social': {
            const channel = publishingNetwork ? `&network=${publishingNetwork}` : '';
            const socialView = (view: PublishingView) => `${base}/publishing?view=${view}${channel}`;
            return [
                {
                    id: 'create',
                    label: ['Create', 'Crear'],
                    items: [
                        {
                            id: 'ideas',
                            label: ['Ideas', 'Ideas'],
                            href: socialView('ideas'),
                            icon: 'lightbulb',
                            matchQuery: { view: 'ideas' },
                        },
                        {
                            id: 'drafts',
                            label: ['Drafts', 'Borradores'],
                            href: socialView('drafts'),
                            icon: 'file',
                            matchQuery: { view: 'drafts' },
                        },
                        {
                            id: 'media',
                            label: ['Media Library', 'Biblioteca de medios'],
                            href: socialView('media'),
                            icon: 'image',
                            matchQuery: { view: 'media' },
                        },
                    ],
                },
                {
                    id: 'publish',
                    label: ['Publish', 'Publicar'],
                    items: [
                        {
                            id: 'calendar',
                            label: ['Calendar', 'Calendario'],
                            href: socialView('week'),
                            icon: 'calendar',
                            matchQuery: { view: ['week', 'month'] },
                        },
                        {
                            id: 'queue',
                            label: ['Queue', 'Cola'],
                            href: socialView('queue'),
                            icon: 'clock',
                            matchQuery: { view: 'queue' },
                        },
                        {
                            id: 'published',
                            label: ['Published', 'Publicadas'],
                            href: socialView('published'),
                            icon: 'check',
                            matchQuery: { view: 'published' },
                        },
                        {
                            id: 'posts',
                            label: ['Posts', 'Publicaciones'],
                            href: socialView('list'),
                            icon: 'send',
                            matchQuery: { view: 'list' },
                            defaultQuery: { view: 'list' },
                        },
                    ],
                },
                {
                    id: 'engage',
                    label: ['Engage', 'Participación'],
                    items: [
                        {
                            id: 'community',
                            label: ['Community', 'Comunidad'],
                            href: socialView('community'),
                            icon: 'users',
                            matchQuery: { view: 'community' },
                        },
                        {
                            id: 'inbox',
                            label: ['Inbox', 'Bandeja de entrada'],
                            href: socialView('inbox'),
                            icon: 'message',
                            matchQuery: { view: 'inbox' },
                        },
                    ],
                },
                {
                    id: 'analyze',
                    label: ['Analyze', 'Análisis'],
                    items: [
                        {
                            id: 'insights',
                            label: ['Insights', 'Estadísticas'],
                            href: socialView('insights'),
                            icon: 'dashboard',
                            matchQuery: { view: 'insights' },
                        },
                        {
                            id: 'reports',
                            label: ['Reports', 'Informes'],
                            href: socialView('reports'),
                            icon: 'file',
                            matchQuery: { view: 'reports' },
                        },
                    ],
                },
                {
                    id: 'channels',
                    label: ['Channels', 'Canales'],
                    items: [
                        {
                            id: 'linkedin',
                            label: ['LinkedIn', 'LinkedIn'],
                            href: `${base}/publishing?network=linkedin`,
                            icon: 'send',
                            matchQuery: { network: 'linkedin' },
                            defaultQuery: { network: 'linkedin' },
                        },
                        {
                            id: 'threads',
                            label: ['Threads', 'Threads'],
                            href: `${base}/publishing?network=threads`,
                            icon: 'message',
                            matchQuery: { network: 'threads' },
                        },
                    ],
                },
                {
                    id: 'settings',
                    label: ['Settings', 'Configuración'],
                    items: [
                        {
                            id: 'preferences',
                            label: ['Preferences', 'Preferencias'],
                            href: socialView('preferences'),
                            icon: 'settings',
                            matchQuery: { view: 'preferences' },
                        },
                    ],
                },
            ];
        }
        case 'newsletters': {
            const publication = publicationId === undefined ? '' : `publicationId=${publicationId}&`;
            const href = (tab: NewsletterTab) => `${base}/newsletters?${publication}tab=${tab}`;
            const item = (
                id: NewsletterTab,
                label: [string, string],
                icon: NavigationIcon,
                options: Pick<NavigationItem, 'matchQuery' | 'defaultQuery'> = {},
            ): NavigationItem => ({ id, label, href: href(id), icon, matchQuery: { tab: id }, ...options });
            const group = (id: string, label: [string, string], items: NavigationItem[]): NavigationGroup => ({
                id,
                label,
                items,
            });

            return [
                group(
                    'publish',
                    ['Publish', 'Publicar'],
                    [
                        item('issues', ['Issues', 'Ediciones'], 'mail', {
                            matchQuery: { tab: ['issues', 'campaigns'] },
                            defaultQuery: { tab: 'issues' },
                        }),
                        item('drafts', ['Drafts', 'Borradores'], 'file'),
                        item('templates', ['Templates', 'Plantillas'], 'file'),
                    ],
                ),
                group(
                    'audience',
                    ['Audience', 'Audiencia'],
                    [
                        item('subscribers', ['Subscribers', 'Suscriptores'], 'users'),
                        item('segments', ['Segments', 'Segmentos'], 'users'),
                        item('forms', ['Forms', 'Formularios'], 'message'),
                    ],
                ),
                group(
                    'automation',
                    ['Automation', 'Automatización'],
                    [
                        item('workflows', ['Workflows', 'Flujos de trabajo'], 'dashboard'),
                        item('sequences', ['Sequences', 'Secuencias'], 'clock'),
                    ],
                ),
                group(
                    'website',
                    ['Website', 'Sitio web'],
                    [
                        item('pages', ['Pages', 'Páginas'], 'file'),
                        item('appearance', ['Appearance', 'Apariencia'], 'image'),
                    ],
                ),
                group(
                    'grow',
                    ['Grow', 'Crecer'],
                    [
                        item('recommendations', ['Recommendations', 'Recomendaciones'], 'links'),
                        item('referrals', ['Referrals', 'Referidos'], 'users'),
                    ],
                ),
                group(
                    'analyze',
                    ['Analyze', 'Analizar'],
                    [
                        item('analytics', ['Analytics', 'Analítica'], 'dashboard'),
                        item('deliverability', ['Deliverability', 'Entregabilidad'], 'send'),
                    ],
                ),
                group(
                    'settings',
                    ['Settings', 'Ajustes'],
                    [item('sending', ['Sending', 'Envío'], 'send'), item('domains', ['Domains', 'Dominios'], 'links')],
                ),
            ];
        }
        case 'feedback':
            return [
                {
                    id: 'feedback',
                    label: ['Feedback', 'Feedback'],
                    items: [
                        {
                            id: 'overview',
                            label: ['Overview', 'Resumen'],
                            href: `${base}/feedback`,
                            icon: 'message',
                        },
                    ],
                },
            ];
        case 'links': {
            const linksUrl = (view: string) => `${base}/links?view=${view}`;
            return [
                {
                    id: 'manage',
                    label: ['Manage', 'Administrar'],
                    items: [
                        {
                            id: 'short-links',
                            label: ['Short links', 'Enlaces cortos'],
                            href: linksUrl('short-links'),
                            icon: 'links',
                            matchQuery: { view: 'short-links' },
                        },
                        {
                            id: 'collections',
                            label: ['Collections', 'Colecciones'],
                            href: linksUrl('collections'),
                            icon: 'file',
                            matchQuery: { view: 'collections' },
                        },
                    ],
                },
                {
                    id: 'branding',
                    label: ['Branding', 'Marca'],
                    items: [
                        {
                            id: 'domains',
                            label: ['Custom domains', 'Dominios personalizados'],
                            href: linksUrl('domains'),
                            icon: 'links',
                            matchQuery: { view: 'domains' },
                        },
                    ],
                },
                {
                    id: 'analyze',
                    label: ['Analyze', 'Analizar'],
                    items: [
                        {
                            id: 'analytics',
                            label: ['Analytics', 'Analítica'],
                            href: linksUrl('analytics'),
                            icon: 'dashboard',
                            matchQuery: { view: 'analytics' },
                        },
                    ],
                },
                {
                    id: 'settings',
                    label: ['Settings', 'Ajustes'],
                    items: [
                        {
                            id: 'preferences',
                            label: ['Preferences', 'Preferencias'],
                            href: linksUrl('preferences'),
                            icon: 'settings',
                            matchQuery: { view: 'preferences' },
                        },
                    ],
                },
            ];
        }
        default:
            return [];
    }
}

export function isContextItemActive(url: string, item: NavigationItem): boolean {
    const [itemPath, itemSearch = ''] = item.href.split('?');
    const [currentPath, currentSearch = ''] = url.split('?');
    if (currentPath.split('#')[0] !== itemPath) return false;

    const currentQuery = new URLSearchParams(currentSearch.split('#')[0]);
    const requiredQuery = item.matchQuery ?? Object.fromEntries(new URLSearchParams(itemSearch));

    return Object.entries(requiredQuery).every(([key, value]) => {
        const actual = currentQuery.get(key);
        if (Array.isArray(value)) {
            if (actual !== null) return value.includes(actual);
            const defaultValue = item.defaultQuery?.[key];
            return defaultValue !== undefined && value.includes(defaultValue);
        }
        return actual === value || (actual === null && item.defaultQuery?.[key] === value);
    });
}

function queryValue(url: string, key: string): string | null {
    const search = url.split('?')[1]?.split('#')[0] ?? '';
    return new URLSearchParams(search).get(key);
}

const publishingViews = [
    'list',
    'week',
    'month',
    'ideas',
    'drafts',
    'media',
    'queue',
    'published',
    'preferences',
    'community',
    'inbox',
    'insights',
    'reports',
] as const;
export type PublishingView = (typeof publishingViews)[number];

export type PublishingNetwork = 'linkedin' | 'threads';

export function publishingNetworkFromUrl(url: string): PublishingNetwork | undefined {
    const network = queryValue(url, 'network');
    return network === 'linkedin' || network === 'threads' ? network : undefined;
}

export function publishingViewFromUrl(url: string): PublishingView {
    const view = queryValue(url, 'view');
    return publishingViews.find((candidate) => candidate === view) ?? 'list';
}

export type NewsletterTab =
    | 'issues'
    | 'drafts'
    | 'templates'
    | 'subscribers'
    | 'segments'
    | 'forms'
    | 'workflows'
    | 'sequences'
    | 'pages'
    | 'appearance'
    | 'recommendations'
    | 'referrals'
    | 'sending'
    | 'domains'
    | 'analytics'
    | 'deliverability';

export function newsletterTabFromUrl(url: string): NewsletterTab {
    const tab = queryValue(url, 'tab');
    if (tab === 'campaigns') return 'issues';
    return tab === 'drafts' ||
        tab === 'templates' ||
        tab === 'subscribers' ||
        tab === 'segments' ||
        tab === 'forms' ||
        tab === 'workflows' ||
        tab === 'sequences' ||
        tab === 'pages' ||
        tab === 'appearance' ||
        tab === 'recommendations' ||
        tab === 'referrals' ||
        tab === 'sending' ||
        tab === 'domains' ||
        tab === 'analytics' ||
        tab === 'deliverability'
        ? tab
        : 'issues';
}
