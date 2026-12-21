<script lang="ts">
const shownOnThisPage = new Set<string>();
</script>

<script setup lang="ts">
import { driver, type Driver, type PopoverDOM } from 'driver.js';
import 'driver.js/dist/driver.css';
import { CircleHelp } from '@lucide/vue';
import { nextTick, onBeforeUnmount, onMounted, useTemplateRef } from 'vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

const props = defineProps<{ accountId: string }>();
const launcher = useTemplateRef<HTMLSpanElement>('launcher');
let tour: Driver | undefined;
let mounted = false;

const steps = [
    {
        target: 'workspace',
        title: ['Your workspace', 'Tu espacio de trabajo'],
        description: [
            'This is your workspace overview. Find recent activity and see who has access.',
            'Este es el resumen de tu espacio. Aquí puedes ver la actividad reciente y quién tiene acceso.',
        ],
    },
    {
        target: 'publishing',
        title: ['Plan a publication', 'Planifica una publicación'],
        description: [
            'Open Publishing to work on drafts and plan your posts. This tour won’t publish anything.',
            'Abre Publicaciones para trabajar en borradores y planificar tus posts. La visita no publica nada.',
        ],
    },
    {
        target: 'settings',
        title: ['Manage your workspace', 'Gestiona tu espacio'],
        description: [
            'Open workspace settings to see your team and the options available to your role.',
            'Abre la configuración para ver a tu equipo y las opciones disponibles según tu rol.',
        ],
    },
] as const;

const storageKinds = ['localStorage', 'sessionStorage'] as const;

function visitKey() {
    return `profile-tailors.workspace-tour.v1:${props.accountId}`;
}

function alreadyOpened(key: string) {
    return (
        shownOnThisPage.has(key) ||
        storageKinds.some((kind) => {
            try {
                return window[kind].getItem(key) === 'shown';
            } catch {
                return false;
            }
        })
    );
}

function recordOpened(key: string) {
    shownOnThisPage.add(key);
    for (const kind of storageKinds) {
        try {
            window[kind].setItem(key, 'shown');
            return;
        } catch {
            // The tour still works with a session-only marker if storage is blocked.
        }
    }
}

function constrainPopover({ wrapper }: PopoverDOM) {
    const { left, width } = wrapper.getBoundingClientRect();
    const margin = 12;
    const maxLeft = Math.max(margin, document.documentElement.clientWidth - width - margin);
    const constrainedLeft = Math.min(Math.max(left, margin), maxLeft);
    if (constrainedLeft !== left) {
        wrapper.style.left = `${constrainedLeft}px`;
        wrapper.style.right = 'auto';
    }
}

function startTour(automatic = false) {
    const key = visitKey();
    if (!mounted || !props.accountId || tour || (automatic && alreadyOpened(key))) return;

    const availableSteps = steps.flatMap(({ target, title, description }) => {
        const element = document.querySelector<HTMLElement>(`[data-workspace-tour="${target}"]`);
        if (!element?.getClientRects().length) return [];
        return [
            {
                element,
                popover: { title: t(title[0], title[1]), description: t(description[0], description[1]) },
            },
        ];
    });

    if (availableSteps.length === 0) return;

    const instance = driver({
        steps: availableSteps,
        showProgress: true,
        progressText: t('{{current}} of {{total}}', '{{current}} de {{total}}'),
        nextBtnText: t('Next', 'Siguiente'),
        prevBtnText: t('Previous', 'Anterior'),
        doneBtnText: t('Finish tour', 'Terminar visita'),
        closeBtnLabel: t('Close tour', 'Cerrar visita'),
        popoverClass: 'workspace-tour-popover',
        animate: !window.matchMedia('(prefers-reduced-motion: reduce)').matches,
        allowKeyboardControl: true,
        allowPageInteraction: false,
        disableActiveInteraction: true,
        skipMissingElement: true,
        focus: 'popover',
        onPopoverRender: ({ wrapper, title }) => {
            title.setAttribute('role', 'heading');
            title.setAttribute('aria-level', '2');
            wrapper.setAttribute('role', 'dialog');
            wrapper.setAttribute('aria-modal', 'true');
            if (!alreadyOpened(key)) recordOpened(key);
        },
        onPopoverPositioned: constrainPopover,
        onDestroyed: () => {
            tour = undefined;
            if (mounted) {
                window.requestAnimationFrame(() => launcher.value?.querySelector('button')?.focus());
            }
        },
    });
    tour = instance;
    instance.drive();
}

onMounted(async () => {
    mounted = true;
    await nextTick();
    startTour(true);
});

onBeforeUnmount(() => {
    mounted = false;
    tour?.destroy();
});
</script>

<template>
    <span ref="launcher" class="inline-flex">
        <Button type="button" variant="outline" size="sm" @click="startTour()">
            <CircleHelp class="size-4" aria-hidden="true" />
            {{ t('Guided tour', 'Visita guiada') }}
        </Button>
    </span>
</template>

<style>
.driver-popover.workspace-tour-popover {
    box-sizing: border-box;
    width: min(28rem, calc(100vw - 2rem));
    max-width: calc(100vw - 2rem);
    background: var(--popover) !important;
    color: var(--popover-foreground) !important;
    border: 1px solid var(--border) !important;
    border-radius: var(--radius);
    box-shadow: 0 12px 32px rgb(0 0 0 / 24%);
    font-family: var(--font-sans);
}

.driver-popover.workspace-tour-popover .driver-popover-title {
    margin: 0 2.5rem 0.5rem 0;
    color: var(--popover-foreground);
    font-size: 1.125rem;
    line-height: 1.4;
}

.driver-popover.workspace-tour-popover .driver-popover-description {
    color: var(--popover-foreground);
    font-size: 1rem;
    line-height: 1.6;
    overflow-wrap: anywhere;
}

.driver-popover.workspace-tour-popover .driver-popover-progress-text {
    color: var(--muted-foreground);
    font-size: 0.875rem;
}

.driver-popover.workspace-tour-popover .driver-popover-footer {
    gap: 0.75rem;
}

.driver-popover.workspace-tour-popover .driver-popover-navigation-btns {
    flex-wrap: wrap;
    gap: 0.5rem;
}

.driver-popover.workspace-tour-popover .driver-popover-arrow-side-left {
    border-left-color: var(--popover) !important;
}

.driver-popover.workspace-tour-popover .driver-popover-arrow-side-right {
    border-right-color: var(--popover) !important;
}

.driver-popover.workspace-tour-popover .driver-popover-arrow-side-top {
    border-top-color: var(--popover) !important;
}

.driver-popover.workspace-tour-popover .driver-popover-arrow-side-bottom {
    border-bottom-color: var(--popover) !important;
}

.driver-popover.workspace-tour-popover button {
    min-height: 2.75rem;
    border-radius: calc(var(--radius) * 0.75);
    font: inherit;
}

.driver-popover.workspace-tour-popover .driver-popover-next-btn {
    border-color: var(--primary) !important;
    background: var(--primary) !important;
    color: var(--primary-foreground) !important;
}

.driver-popover.workspace-tour-popover .driver-popover-prev-btn {
    border-color: var(--border) !important;
    background: var(--background) !important;
    color: var(--foreground) !important;
}

.driver-popover.workspace-tour-popover .driver-popover-close-btn {
    min-width: 2.75rem;
    min-height: 2.75rem;
    color: var(--muted-foreground) !important;
}

.driver-popover.workspace-tour-popover :focus-visible {
    outline: 3px solid var(--ring);
    outline-offset: 2px;
}

@media (max-width: 36rem) {
    .driver-popover.workspace-tour-popover {
        width: calc(100vw - 1.5rem);
        max-width: calc(100vw - 1.5rem);
        padding: 1rem;
    }

    .driver-popover.workspace-tour-popover .driver-popover-footer {
        align-items: flex-start;
        flex-direction: column;
    }

    .driver-popover.workspace-tour-popover .driver-popover-navigation-btns {
        justify-content: flex-start;
    }
}
</style>
