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

export function productRailItems(workspaceId?: number): ProductRailItem[] {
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
    if (/^\/workspaces\/\d+$/.test(pathname)) return 'settings';
    const match = /^\/w\/\d+\/(publishing|newsletters|feedback|links)(?:\/|$)/.exec(pathname);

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
    workspaceId?: number,
    publicationId?: number,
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
        case 'social':
            return [
                {
                    id: 'create',
                    label: ['Create', 'Crear'],
                    items: [
                        {
                            id: 'ideas',
                            label: ['Ideas', 'Ideas'],
                            href: `${base}/publishing?view=ideas`,
                            icon: 'lightbulb',
                            matchQuery: { view: 'ideas' },
                        },
                        {
                            id: 'drafts',
                            label: ['Drafts', 'Borradores'],
                            href: `${base}/publishing?view=drafts`,
                            icon: 'file',
                            matchQuery: { view: 'drafts' },
                        },
                        {
                            id: 'media',
                            label: ['Media Library', 'Biblioteca de medios'],
                            href: `${base}/publishing?view=media`,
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
                            href: `${base}/publishing?view=week`,
                            icon: 'calendar',
                            matchQuery: { view: ['week', 'month'] },
                        },
                        {
                            id: 'queue',
                            label: ['Queue', 'Cola'],
                            href: `${base}/publishing?view=queue`,
                            icon: 'clock',
                            matchQuery: { view: 'queue' },
                        },
                        {
                            id: 'published',
                            label: ['Published', 'Publicadas'],
                            href: `${base}/publishing?view=published`,
                            icon: 'check',
                            matchQuery: { view: 'published' },
                        },
                        {
                            id: 'posts',
                            label: ['Posts', 'Publicaciones'],
                            href: `${base}/publishing?view=list`,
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
                            href: `${base}/publishing?view=community`,
                            icon: 'users',
                            matchQuery: { view: 'community' },
                        },
                        {
                            id: 'inbox',
                            label: ['Inbox', 'Bandeja de entrada'],
                            href: `${base}/publishing?view=inbox`,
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
                            href: `${base}/publishing?view=insights`,
                            icon: 'dashboard',
                            matchQuery: { view: 'insights' },
                        },
                        {
                            id: 'reports',
                            label: ['Reports', 'Informes'],
                            href: `${base}/publishing?view=reports`,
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
                            href: `${base}/publishing?view=preferences`,
                            icon: 'settings',
                            matchQuery: { view: 'preferences' },
                        },
                    ],
                },
            ];
        case 'newsletters': {
            const publication = publicationId === undefined ? '' : `publicationId=${publicationId}&`;
            const href = (tab: NewsletterTab) => `${base}/newsletters?${publication}tab=${tab}`;
            return [
                {
                    id: 'publish',
                    label: ['Publish', 'Publicar'],
                    items: [
                        {
                            id: 'issues',
                            label: ['Issues', 'Ediciones'],
                            href: href('issues'),
                            icon: 'mail',
                            matchQuery: { tab: ['issues', 'campaigns'] },
                            defaultQuery: { tab: 'issues' },
                        },
                        {
                            id: 'drafts',
                            label: ['Drafts', 'Borradores'],
                            href: href('drafts'),
                            icon: 'file',
                            matchQuery: { tab: 'drafts' },
                        },
                        {
                            id: 'templates',
                            label: ['Templates', 'Plantillas'],
                            href: href('templates'),
                            icon: 'file',
                            matchQuery: { tab: 'templates' },
                        },
                    ],
                },
                {
                    id: 'audience',
                    label: ['Audience', 'Audiencia'],
                    items: [
                        {
                            id: 'subscribers',
                            label: ['Subscribers', 'Suscriptores'],
                            href: href('subscribers'),
                            icon: 'users',
                            matchQuery: { tab: 'subscribers' },
                        },
                        {
                            id: 'segments',
                            label: ['Segments', 'Segmentos'],
                            href: href('segments'),
                            icon: 'users',
                            matchQuery: { tab: 'segments' },
                        },
                        {
                            id: 'forms',
                            label: ['Forms', 'Formularios'],
                            href: href('forms'),
                            icon: 'message',
                            matchQuery: { tab: 'forms' },
                        },
                    ],
                },
                {
                    id: 'automation',
                    label: ['Automation', 'Automatización'],
                    items: [
                        {
                            id: 'workflows',
                            label: ['Workflows', 'Flujos de trabajo'],
                            href: href('workflows'),
                            icon: 'dashboard',
                            matchQuery: { tab: 'workflows' },
                        },
                        {
                            id: 'sequences',
                            label: ['Sequences', 'Secuencias'],
                            href: href('sequences'),
                            icon: 'clock',
                            matchQuery: { tab: 'sequences' },
                        },
                    ],
                },
                {
                    id: 'website',
                    label: ['Website', 'Sitio web'],
                    items: [
                        {
                            id: 'pages',
                            label: ['Pages', 'Páginas'],
                            href: href('pages'),
                            icon: 'file',
                            matchQuery: { tab: 'pages' },
                        },
                        {
                            id: 'appearance',
                            label: ['Appearance', 'Apariencia'],
                            href: href('appearance'),
                            icon: 'image',
                            matchQuery: { tab: 'appearance' },
                        },
                    ],
                },
                {
                    id: 'grow',
                    label: ['Grow', 'Crecer'],
                    items: [
                        {
                            id: 'recommendations',
                            label: ['Recommendations', 'Recomendaciones'],
                            href: href('recommendations'),
                            icon: 'links',
                            matchQuery: { tab: 'recommendations' },
                        },
                        {
                            id: 'referrals',
                            label: ['Referrals', 'Referidos'],
                            href: href('referrals'),
                            icon: 'users',
                            matchQuery: { tab: 'referrals' },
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
                            href: href('analytics'),
                            icon: 'dashboard',
                            matchQuery: { tab: 'analytics' },
                        },
                        {
                            id: 'deliverability',
                            label: ['Deliverability', 'Entregabilidad'],
                            href: href('deliverability'),
                            icon: 'send',
                            matchQuery: { tab: 'deliverability' },
                        },
                    ],
                },
                {
                    id: 'settings',
                    label: ['Settings', 'Ajustes'],
                    items: [
                        {
                            id: 'sending',
                            label: ['Sending', 'Envío'],
                            href: href('sending'),
                            icon: 'send',
                            matchQuery: { tab: 'sending' },
                        },
                        {
                            id: 'domains',
                            label: ['Domains', 'Dominios'],
                            href: href('domains'),
                            icon: 'links',
                            matchQuery: { tab: 'domains' },
                        },
                    ],
                },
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
