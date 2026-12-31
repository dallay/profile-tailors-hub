import { computed, inject, readonly, ref, type ComputedRef, type InjectionKey, type Ref } from 'vue';

export interface FieldContext {
    readonly errorId: string;
    readonly descriptionId: string;
    readonly errorIds: Readonly<Ref<readonly string[]>>;
    readonly descriptionIds: Readonly<Ref<readonly string[]>>;
    registerError: (id: string) => void;
    unregisterError: (id: string) => void;
    registerDescription: (id: string) => void;
    unregisterDescription: (id: string) => void;
}

export const FIELD_CONTEXT_KEY: InjectionKey<FieldContext> = Symbol('field-context');

function createIdRegistry() {
    const counts = new Map<string, number>();
    const ids = ref<string[]>([]);

    const register = (id: string) => {
        const trimmed = id.trim();
        if (!trimmed) return;
        const next = (counts.get(trimmed) ?? 0) + 1;
        counts.set(trimmed, next);
        if (next === 1) {
            ids.value = [...ids.value, trimmed];
        }
    };

    const unregister = (id: string) => {
        const trimmed = id.trim();
        const current = counts.get(trimmed);
        if (!current) return;
        if (current <= 1) {
            counts.delete(trimmed);
            ids.value = ids.value.filter((item) => item !== trimmed);
        } else {
            counts.set(trimmed, current - 1);
        }
    };

    return {
        ids: readonly(ids),
        register,
        unregister,
    };
}

export function createFieldContext(baseId: string): FieldContext {
    const errors = createIdRegistry();
    const descriptions = createIdRegistry();

    return {
        errorId: `${baseId}-error`,
        descriptionId: `${baseId}-description`,
        errorIds: errors.ids,
        descriptionIds: descriptions.ids,
        registerError: errors.register,
        unregisterError: errors.unregister,
        registerDescription: descriptions.register,
        unregisterDescription: descriptions.unregister,
    };
}

export function mergeDescribedBy(
    explicit: unknown,
    ...groups: ReadonlyArray<ReadonlyArray<string>>
): string | undefined {
    const tokens: string[] = [];
    const seen = new Set<string>();

    const add = (value: string) => {
        for (const token of value.trim().split(/\s+/)) {
            if (token && !seen.has(token)) {
                seen.add(token);
                tokens.push(token);
            }
        }
    };

    if (typeof explicit === 'string') {
        add(explicit);
    }

    for (const group of groups) {
        for (const id of group) {
            add(id);
        }
    }

    return tokens.length > 0 ? tokens.join(' ') : undefined;
}

export function useFieldDescribedBy(explicit: () => unknown): ComputedRef<string | undefined> {
    const fieldContext = inject(FIELD_CONTEXT_KEY, null);

    return computed(() =>
        mergeDescribedBy(explicit(), fieldContext?.errorIds.value ?? [], fieldContext?.descriptionIds.value ?? []),
    );
}
