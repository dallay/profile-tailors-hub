export type ApplicationProduct =
    | 'overview'
    | 'ideas'
    | 'social'
    | 'newsletters'
    | 'feedback'
    | 'links'
    | 'settings'
    | 'platform';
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
    | 'rss'
    | 'send'
    | 'settings'
    | 'shield'
    | 'users';

export type NavigationItem = {
    id: string;
    label: string;
    href: string;
    icon: NavigationIcon;
    matchQuery?: Record<string, string | readonly string[]>;
    defaultQuery?: Record<string, string>;
};

const platformAdminLink: NavigationItem = {
    id: 'platform-admin',
    label: 'common.navigation.platformAdmin',
    href: '/platform',
    icon: 'shield',
};

export function platformAdminNavigationItem(platformAdmin: boolean): NavigationItem | undefined {
    return platformAdmin ? platformAdminLink : undefined;
}

export type NavigationGroup = {
    id: string;
    label: string;
    items: NavigationItem[];
};

export type ProductRailIcon = Exclude<NavigationIcon, 'shield' | 'check' | 'clock' | 'file' | 'image' | 'rss'>;

export type ProductRailItem = {
    id: ApplicationProduct | 'workspaces';
    label: string;
    href: string;
    icon: ProductRailIcon;
};

/** The products a workspace has on, as the server shares them. One it does not name is on. */
export type EnabledFeatures = Partial<Record<ApplicationProduct, boolean>>;

export function productRailItems(workspaceId?: string, features?: EnabledFeatures | null): ProductRailItem[] {
    const products: ProductRailItem[] = workspaceId
        ? [
              {
                  id: 'ideas',
                  label: 'common.navigation.products.ideas',
                  href: `/w/${workspaceId}/ideas`,
                  icon: 'lightbulb',
              },
              {
                  id: 'social',
                  label: 'common.navigation.products.social',
                  href: `/w/${workspaceId}/publishing`,
                  icon: 'send',
              },
              {
                  id: 'newsletters',
                  label: 'common.navigation.products.newsletters',
                  href: `/w/${workspaceId}/newsletters`,
                  icon: 'mail',
              },
              {
                  id: 'feedback',
                  label: 'common.navigation.products.feedback',
                  href: `/w/${workspaceId}/feedback`,
                  icon: 'message',
              },
              {
                  id: 'links',
                  label: 'common.navigation.products.links',
                  href: `/w/${workspaceId}/links`,
                  icon: 'links',
              },
          ]
        : [];

    return [
        { id: 'overview', label: 'common.navigation.items.overview', href: '/', icon: 'dashboard' },
        ...products.filter(({ id }) => features?.[id as ApplicationProduct] !== false),
        ...(workspaceId
            ? [
                  {
                      id: 'settings' as const,
                      label: 'common.navigation.items.settings',
                      href: `/workspaces/${workspaceId}`,
                      icon: 'settings' as const,
                  },
              ]
            : []),
        {
            id: 'workspaces',
            label: 'common.navigation.items.workspaces',
            href: '/workspaces',
            icon: 'users',
        },
    ];
}

export function productForUrl(url: string): ApplicationProduct {
    const pathname = url.split(/[?#]/)[0];
    if (pathname === '/platform') return 'platform';
    if (/^\/workspaces\/(?:\d+|[a-f0-9-]{36})$/.test(pathname)) return 'settings';
    const match = /^\/w\/(?:\d+|[a-f0-9-]{36})\/(ideas|publishing|newsletters|feedback|links)(?:\/|$)/.exec(pathname);

    switch (match?.[1]) {
        case 'ideas':
            return 'ideas';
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
                label: 'common.navigation.groups.platform',
                items: [{ id: 'overview', label: 'common.navigation.items.overview', href: '/', icon: 'dashboard' }],
            },
            {
                id: 'workspace',
                label: 'common.navigation.groups.workspace',
                items: [
                    {
                        id: 'workspaces',
                        label: 'common.navigation.items.workspaces',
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
                    label: 'common.navigation.groups.workspace',
                    items: [
                        {
                            id: 'workspace-settings',
                            label: 'common.navigation.items.workspaceSettings',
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
                    label: 'common.navigation.groups.platform',
                    items: [platformAdminLink],
                },
            ];
        case 'ideas':
            return [
                {
                    id: 'garden',
                    label: 'common.navigation.groups.garden',
                    items: [
                        {
                            id: 'ideas',
                            label: 'common.navigation.items.ideas',
                            href: `${base}/ideas`,
                            icon: 'lightbulb',
                        },
                        {
                            id: 'templates',
                            label: 'common.navigation.items.ideaTemplates',
                            href: `${base}/ideas/templates`,
                            icon: 'file',
                        },
                    ],
                },
                {
                    id: 'discover',
                    label: 'common.navigation.groups.discover',
                    items: [
                        {
                            id: 'feeds',
                            label: 'common.navigation.items.ideaFeeds',
                            href: `${base}/ideas/feeds`,
                            icon: 'rss',
                        },
                    ],
                },
            ];
        case 'social': {
            // Sections show every channel; only preferences belong to the channel being looked at.
            const channel = publishingNetwork && publishingNetwork !== 'all' ? `&network=${publishingNetwork}` : '';
            const socialView = (view: PublishingView) =>
                `${base}/publishing?view=${view}${view === 'preferences' ? channel : ''}`;
            const socialLink = (
                id: string,
                label: string,
                view: PublishingView,
                icon: NavigationIcon,
                match: PublishingView | readonly PublishingView[] = view,
            ): NavigationItem => ({ id, label, href: socialView(view), icon, matchQuery: { view: match } });
            return [
                {
                    id: 'create',
                    label: 'common.navigation.groups.create',
                    items: [
                        socialLink('drafts', 'common.navigation.items.drafts', 'drafts', 'file'),
                        socialLink('media', 'common.navigation.items.mediaLibrary', 'media', 'image'),
                    ],
                },
                {
                    id: 'publish',
                    label: 'common.navigation.groups.publish',
                    items: [
                        socialLink('calendar', 'common.navigation.items.calendar', 'week', 'calendar', [
                            'week',
                            'month',
                        ]),
                        socialLink('queue', 'common.navigation.items.queue', 'queue', 'clock'),
                        socialLink('published', 'common.navigation.items.published', 'published', 'check'),
                        {
                            ...socialLink('posts', 'common.navigation.items.posts', 'list', 'send'),
                            defaultQuery: { view: 'list' },
                        },
                    ],
                },
                {
                    id: 'analyze',
                    label: 'common.navigation.groups.analyze',
                    items: [
                        socialLink('insights', 'common.navigation.items.insights', 'insights', 'dashboard'),
                        socialLink('reports', 'common.navigation.items.reports', 'reports', 'file'),
                    ],
                },
                {
                    id: 'channels',
                    label: 'common.navigation.groups.channels',
                    items: [
                        {
                            id: 'linkedin',
                            label: 'common.navigation.items.linkedin',
                            href: `${base}/publishing?network=linkedin`,
                            icon: 'send',
                            matchQuery: { network: 'linkedin' },
                            defaultQuery: { network: 'linkedin' },
                        },
                        {
                            id: 'threads',
                            label: 'common.navigation.items.threads',
                            href: `${base}/publishing?network=threads`,
                            icon: 'message',
                            matchQuery: { network: 'threads' },
                        },
                    ],
                },
                {
                    id: 'settings',
                    label: 'common.navigation.groups.settings',
                    items: [
                        socialLink('channel-settings', 'common.navigation.items.channels', 'channels', 'users'),
                        socialLink('preferences', 'common.navigation.items.preferences', 'preferences', 'settings'),
                    ],
                },
            ];
        }
        case 'newsletters': {
            const publication = publicationId === undefined ? '' : `publicationId=${publicationId}&`;
            const href = (tab: NewsletterTab) => `${base}/newsletters?${publication}tab=${tab}`;
            const item = (
                id: NewsletterTab,
                label: string,
                icon: NavigationIcon,
                options: Pick<NavigationItem, 'matchQuery' | 'defaultQuery'> = {},
            ): NavigationItem => ({ id, label, href: href(id), icon, matchQuery: { tab: id }, ...options });
            const group = (id: string, label: string, items: NavigationItem[]): NavigationGroup => ({
                id,
                label,
                items,
            });

            return [
                group('home', 'common.navigation.groups.home', [
                    item('overview', 'common.navigation.items.overview', 'dashboard', {
                        defaultQuery: { tab: 'overview' },
                    }),
                ]),
                group('publish', 'common.navigation.groups.publish', [
                    item('issues', 'common.navigation.items.issues', 'mail', {
                        matchQuery: { tab: ['issues', 'campaigns'] },
                    }),
                    item('drafts', 'common.navigation.items.drafts', 'file'),
                    item('templates', 'common.navigation.items.templates', 'file'),
                ]),
                group('audience', 'common.navigation.groups.audience', [
                    item('subscribers', 'common.navigation.items.subscribers', 'users'),
                    item('segments', 'common.navigation.items.segments', 'users'),
                    item('forms', 'common.navigation.items.forms', 'message'),
                ]),
                group('automation', 'common.navigation.groups.automation', [
                    item('workflows', 'common.navigation.items.workflows', 'dashboard'),
                    item('sequences', 'common.navigation.items.sequences', 'clock'),
                ]),
                group('website', 'common.navigation.groups.website', [
                    item('pages', 'common.navigation.items.pages', 'file'),
                    item('appearance', 'common.navigation.items.appearance', 'image'),
                ]),
                group('grow', 'common.navigation.groups.grow', [
                    item('recommendations', 'common.navigation.items.recommendations', 'links'),
                    item('referrals', 'common.navigation.items.referrals', 'users'),
                ]),
                group('analyze', 'common.navigation.groups.analyze', [
                    item('analytics', 'common.navigation.items.analytics', 'dashboard'),
                    item('deliverability', 'common.navigation.items.deliverability', 'send'),
                ]),
                group('settings', 'common.navigation.groups.settings', [
                    item('sending', 'common.navigation.items.sending', 'send'),
                    item('domains', 'common.navigation.items.domains', 'links'),
                ]),
            ];
        }
        case 'feedback':
            return [
                {
                    id: 'feedback',
                    label: 'common.navigation.groups.feedback',
                    items: [
                        {
                            id: 'overview',
                            label: 'common.navigation.items.overview',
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
                    label: 'common.navigation.groups.manage',
                    items: [
                        {
                            id: 'short-links',
                            label: 'common.navigation.items.shortLinks',
                            href: linksUrl('short-links'),
                            icon: 'links',
                            matchQuery: { view: 'short-links' },
                        },
                        {
                            id: 'collections',
                            label: 'common.navigation.items.collections',
                            href: linksUrl('collections'),
                            icon: 'file',
                            matchQuery: { view: 'collections' },
                        },
                    ],
                },
                {
                    id: 'branding',
                    label: 'common.navigation.groups.branding',
                    items: [
                        {
                            id: 'domains',
                            label: 'common.navigation.items.customDomains',
                            href: linksUrl('domains'),
                            icon: 'links',
                            matchQuery: { view: 'domains' },
                        },
                    ],
                },
                {
                    id: 'analyze',
                    label: 'common.navigation.groups.analyze',
                    items: [
                        {
                            id: 'analytics',
                            label: 'common.navigation.items.analytics',
                            href: linksUrl('analytics'),
                            icon: 'dashboard',
                            matchQuery: { view: 'analytics' },
                        },
                    ],
                },
                {
                    id: 'settings',
                    label: 'common.navigation.groups.settings',
                    items: [
                        {
                            id: 'preferences',
                            label: 'common.navigation.items.preferences',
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
    'drafts',
    'media',
    'queue',
    'published',
    'attention',
    'preferences',
    'channels',
    'insights',
    'reports',
] as const;
export type PublishingView = (typeof publishingViews)[number];

export type PublishingNetwork = 'linkedin' | 'threads' | 'all';

export function publishingNetworkFromUrl(url: string): PublishingNetwork | undefined {
    const network = queryValue(url, 'network');
    return network === 'linkedin' || network === 'threads' || network === 'all' ? network : undefined;
}

export function publishingViewFromUrl(url: string): PublishingView {
    const view = queryValue(url, 'view');
    return publishingViews.find((candidate) => candidate === view) ?? 'list';
}

export type NewsletterTab =
    | 'overview'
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
    return tab === 'issues' ||
        tab === 'drafts' ||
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
        : 'overview';
}
