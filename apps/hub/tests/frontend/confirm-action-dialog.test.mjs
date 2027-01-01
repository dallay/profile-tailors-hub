import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const jsRoot = fileURLToPath(new URL('../../resources/js/', import.meta.url));

function walk(dir) {
    return readdirSync(dir).flatMap((name) => {
        const full = join(dir, name);
        if (statSync(full).isDirectory()) return walk(full);
        return /\.(vue|ts|js|mjs)$/.test(name) ? [full] : [];
    });
}

function readJs(relPath) {
    return readFileSync(join(jsRoot, relPath), 'utf8');
}

test('no window.confirm calls remain in apps/hub/resources/js', () => {
    const matches = [];
    for (const file of walk(jsRoot)) {
        const source = readFileSync(file, 'utf8');
        if (/\bwindow\.confirm\s*\(/.test(source)) {
            matches.push(relative(jsRoot, file));
        }
    }
    assert.deepEqual(
        matches,
        [],
        'All destructive confirmations must use ConfirmActionDialog instead of window.confirm.',
    );
});

test('ConfirmActionDialog exposes required props, slot, and alert-dialog primitives', () => {
    const source = readJs('components/ConfirmActionDialog.vue');
    for (const token of [
        "from '@/components/ui/alert-dialog'",
        'AlertDialogAction',
        'AlertDialogCancel',
        'AlertDialogContent',
        'open: boolean',
        'title: string',
        'description?: string',
        'confirmLabel?: string',
        'cancelLabel?: string',
        "confirmVariant?: ButtonVariants['variant']",
        'busy?: boolean',
        'confirmDisabled?: boolean',
        'error?: string',
        '<slot />',
        ':disabled="busy"',
        ':disabled="busy || confirmDisabled"',
        ':variant="confirmVariant"',
        '@escape-key-down="handleEscapeKeyDown"',
    ]) {
        assert.ok(source.includes(token), `ConfirmActionDialog.vue should contain ${token}`);
    }
});

test('all standardized views use ConfirmActionDialog and no migrated view imports AlertDialog directly', () => {
    const standardized = [
        'modules/social/presentation/pages/Publishing.vue',
        'pages/PlatformAdmin.vue',
        'pages/Links.vue',
        'pages/Workspaces/Settings.vue',
        'modules/social/presentation/components/MediaLibrary.vue',
        'modules/social/presentation/components/ChannelsSettings.vue',
        'modules/social/presentation/components/AccountSharing.vue',
        'modules/social/presentation/components/WorkspaceSharing.vue',
        'components/newsletters/NewsletterDomains.vue',
        'components/newsletters/NewsletterSending.vue',
        'components/newsletters/NewsletterTemplates.vue',
        'components/newsletters/NewsletterSegments.vue',
        'components/newsletters/NewsletterRecommendations.vue',
        'components/newsletters/NewsletterSubscribers.vue',
    ];

    for (const file of standardized) {
        const source = readJs(file);
        assert.ok(
            source.includes("from '@/components/ConfirmActionDialog.vue'"),
            `${file} must import ConfirmActionDialog`,
        );
        assert.ok(source.includes('<ConfirmActionDialog'), `${file} must render ConfirmActionDialog`);
        assert.ok(
            !source.includes("from '@/components/ui/alert-dialog'"),
            `${file} must not import inline AlertDialog primitives directly`,
        );
    }
});
