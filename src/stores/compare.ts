import { defineStore } from "pinia";
import { computed, reactive, ref, shallowRef } from "vue";

import {
  commands,
  events,
  toAppError,
  unwrap,
  type AppError,
  type CompareResult,
  type Difference,
  type DifferenceKind,
  type DifferenceTotal,
  type EnqueueItemResult,
  type StorageLocation,
} from "@/services/tauri";
import { useConnectionStore } from "@/stores/connections";
import { dayStart } from "@/utils/dateRange";
import { toFolderPrefix } from "@/utils/prefix";

export interface LocationForm {
  connectionId: string;
  bucket: string;
  folder: string;
}

/** What a result was compared with; the form may have changed since. */
export interface ComparedRange {
  source: StorageLocation;
  destination: StorageLocation;
  from: string;
  until: string;
}

const TOTALS = {
  MISSING: "missing",
  SOURCE_NEWER: "sourceNewer",
  DESTINATION_NEWER: "destinationNewer",
} as const satisfies Record<DifferenceKind, keyof CompareResult>;

const emptyLocation = (): LocationForm => ({ connectionId: "", bucket: "", folder: "" });

/**
 * Compares two buckets or folders and copies what the second is missing, e.g.
 * to catch up after a migration. Kept in a store so a long comparison and its
 * result survive leaving the page.
 */
export const useCompareStore = defineStore("compare", () => {
  const connections = useConnectionStore();

  const source = reactive(emptyLocation());
  const destination = reactive(emptyLocation());
  /** Calendar days, `YYYY-MM-DD`; empty for no limit. Both are inclusive. */
  const from = ref("");
  const until = ref("");

  const runningId = ref<string | null>(null);
  const progress = ref({ source: 0, destination: 0 });
  const error = ref<AppError | null>(null);
  const result = shallowRef<CompareResult | null>(null);
  const compared = shallowRef<ComparedRange | null>(null);
  const selected = shallowRef(new Set<string>());
  const copying = ref(false);
  /** Copies queued from the current result; they may still be running. */
  const queued = ref(0);

  const running = computed(() => runningId.value !== null);
  const selectedItems = computed(
    () => result.value?.differences.filter((d) => selected.value.has(d.key)) ?? [],
  );

  function totalOf(kind: DifferenceKind): DifferenceTotal {
    return result.value?.[TOTALS[kind]] ?? { count: 0, bytes: 0 };
  }

  /** Picks connections the first time, or when a chosen one was deleted. */
  function ensureConnections() {
    const all = connections.connections;
    if (!connections.byId(source.connectionId)) {
      Object.assign(source, emptyLocation(), { connectionId: all[0]?.id ?? "" });
    }
    if (!connections.byId(destination.connectionId)) {
      const other = all.find((c) => c.id !== source.connectionId) ?? all[0];
      Object.assign(destination, emptyLocation(), { connectionId: other?.id ?? "" });
    }
  }

  /** Starts from a folder open in the explorer. */
  function startFrom(location: StorageLocation) {
    Object.assign(source, {
      connectionId: location.connectionId,
      bucket: location.bucket,
      folder: location.prefix,
    });
    if (destination.connectionId === location.connectionId) {
      Object.assign(destination, emptyLocation());
    }
    ensureConnections();
    // A migration usually keeps the folder structure.
    destination.folder = location.prefix;
    if (!running.value) {
      result.value = null;
      error.value = null;
    }
  }

  function swap() {
    const previous = { ...source };
    Object.assign(source, destination);
    Object.assign(destination, previous);
  }

  function toLocation(form: LocationForm): StorageLocation {
    return {
      connectionId: form.connectionId,
      bucket: form.bucket.trim(),
      prefix: toFolderPrefix(form.folder),
    };
  }

  async function run() {
    if (running.value) return;
    const id = crypto.randomUUID();
    const range = {
      source: toLocation(source),
      destination: toLocation(destination),
      from: from.value.trim(),
      until: until.value.trim(),
    };
    runningId.value = id;
    progress.value = { source: 0, destination: 0 };
    error.value = null;
    result.value = null;
    selected.value = new Set();
    queued.value = 0;
    const unlisten = await events.compareProgress.listen(({ payload }) => {
      if (payload.comparisonId !== id) return;
      progress.value = { source: payload.sourceObjects, destination: payload.destinationObjects };
    });
    try {
      const found = await unwrap(
        commands.compareLocations({
          comparisonId: id,
          source: range.source,
          destination: range.destination,
          modifiedFrom: range.from ? dayStart(range.from) : null,
          modifiedBefore: range.until ? dayStart(range.until, 1) : null,
        }),
      );
      compared.value = range;
      result.value = found;
      // Never preselect what would undo a newer change at the destination.
      selected.value = new Set(
        found.differences.filter((d) => d.kind !== "DESTINATION_NEWER").map((d) => d.key),
      );
    } catch (err) {
      const appError = toAppError(err);
      if (appError.code !== "TRANSFER_CANCELED") error.value = appError;
    } finally {
      unlisten();
      runningId.value = null;
    }
  }

  async function cancel() {
    if (runningId.value) await commands.cancelComparison(runningId.value);
  }

  function setSelected(keys: string[], checked: boolean) {
    const next = new Set(selected.value);
    for (const key of keys) {
      if (checked) next.add(key);
      else next.delete(key);
    }
    selected.value = next;
  }

  /** Queues the selected copies and drops the queued ones from the result. */
  async function copySelected(): Promise<EnqueueItemResult[]> {
    const items = selectedItems.value;
    const range = compared.value;
    if (!items.length || !range || copying.value) return [];
    copying.value = true;
    try {
      const results = await unwrap(
        commands.enqueueCompareCopy({
          source: range.source,
          destination: range.destination,
          items: items.map((d) => ({
            key: d.key,
            size: d.size,
            replace: d.kind !== "MISSING",
            destinationEtag: d.destinationEtag,
          })),
        }),
      );
      queued.value += results.filter((r) => r.kind === "queued").length;
      const rejected = new Set(results.flatMap((r) => (r.kind === "rejected" ? [r.item] : [])));
      removeFromResult(items.filter((d) => !rejected.has(d.key)));
      return results;
    } finally {
      copying.value = false;
    }
  }

  function removeFromResult(items: Difference[]) {
    const current = result.value;
    if (!current) return;
    const keys = new Set(items.map((d) => d.key));
    const next = {
      ...current,
      differences: current.differences.filter((d) => !keys.has(d.key)),
    };
    for (const d of items) {
      const total = next[TOTALS[d.kind]];
      next[TOTALS[d.kind]] = {
        count: total.count - 1,
        bytes: (total.bytes ?? 0) - (d.size ?? 0),
      };
    }
    result.value = next;
    setSelected([...keys], false);
  }

  return {
    source,
    destination,
    from,
    until,
    running,
    progress,
    error,
    result,
    compared,
    selected,
    selectedItems,
    copying,
    queued,
    totalOf,
    ensureConnections,
    startFrom,
    swap,
    run,
    cancel,
    setSelected,
    copySelected,
  };
});
