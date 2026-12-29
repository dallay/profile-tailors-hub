import { computed, ref, type MaybeRefOrGetter, toValue } from 'vue';

/** The workspace's media path, and a counter that tells an open library to load it again. */
export function useMediaLibrary(workspaceId: MaybeRefOrGetter<string>) {
    const mediaBase = computed(() => '/w/' + toValue(workspaceId) + '/media');
    const mediaRefresh = ref(0);

    // An in-flight media mutation can complete after the composer unmounts. Only invalidate
    // the current workspace, while keeping picker selection local to the originating component.
    function invalidateMedia(path: string) {
        if (path === mediaBase.value) mediaRefresh.value++;
    }

    return { mediaBase, mediaRefresh, invalidateMedia };
}
