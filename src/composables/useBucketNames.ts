import { ref, watch, type Ref } from "vue";

import { commands } from "@/services/tauri";

/**
 * Buckets to suggest for a connection: the ones its keys can list plus the
 * bookmarked ones. Suggestions only; a bucket the keys can't list can still
 * be typed in.
 */
export function useBucketNames(connectionId: Ref<string>) {
  const buckets = ref<string[]>([]);
  const loading = ref(false);

  watch(
    connectionId,
    async (id) => {
      buckets.value = [];
      loading.value = false;
      if (!id) return;
      loading.value = true;
      const [listed, bookmarks] = await Promise.all([
        commands.listBuckets(id),
        commands.listBucketBookmarks(id),
      ]);
      if (connectionId.value !== id) return;
      const names = new Set<string>();
      if (listed.status === "ok") listed.data.forEach((b) => names.add(b.name));
      if (bookmarks.status === "ok") bookmarks.data.forEach((b) => names.add(b.bucketName));
      buckets.value = [...names].sort((a, b) => a.localeCompare(b));
      loading.value = false;
    },
    { immediate: true },
  );

  return { buckets, loading };
}
