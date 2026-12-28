import { defineStore } from "pinia";
import { computed, ref, shallowRef, triggerRef } from "vue";

import {
  commands,
  events,
  toAppError,
  unwrap,
  type AppError,
  type TransferDto,
} from "@/services/tauri";

type Listener = (t: TransferDto) => void;

/** Weight of the newest sample in the smoothed speed (exponential average). */
const SPEED_SMOOTHING = 0.3;
/** Samples closer together than this are merged to avoid noisy spikes. */
const MIN_SAMPLE_MS = 250;
/**
 * Events are applied together this often. A queue of thousands of small files
 * sends far more events than the list can be redrawn for.
 */
const FLUSH_MS = 200;

interface SpeedSample {
  bytes: number;
  at: number;
  /** Smoothed bytes per second; null until two samples exist. */
  rate: number | null;
}

/**
 * Transfer queue and history. The list is loaded from SQLite on startup and
 * kept current by `transferUpdate` events, which are informational only: on
 * (re)start the backend list is authoritative (TSD §6.7).
 */
export const useTransferStore = defineStore("transfers", () => {
  // Changed in place and triggered once per batch; copying thousands of
  // entries for every event would block the window.
  const byId = shallowRef(new Map<string, TransferDto>());
  const loadError = ref<AppError | null>(null);
  const completionListeners = new Set<Listener>();
  const speeds = shallowRef(new Map<string, SpeedSample>());
  /** Latest state of transfers with events since the last flush. */
  const pending = new Map<string, TransferDto>();
  let flushTimer: ReturnType<typeof setTimeout> | undefined;
  let started = false;

  const transfers = computed(() =>
    // ISO dates in UTC sort as plain strings, much faster than localeCompare.
    [...byId.value.values()].sort((a, b) =>
      a.createdAt < b.createdAt ? 1 : a.createdAt > b.createdAt ? -1 : 0,
    ),
  );
  const counts = computed(() => {
    const result = { active: 0, failed: 0, paused: 0, finished: 0 };
    for (const t of byId.value.values()) {
      if (t.status === "QUEUED" || t.status === "RUNNING") result.active++;
      else result.finished++;
      if (t.paused) result.paused++;
      // Paused transfers are FAILED in the backend but are not failures.
      else if (t.status === "FAILED") result.failed++;
    }
    return result;
  });
  const activeCount = computed(() => counts.value.active);
  const failedCount = computed(() => counts.value.failed);
  const pausedCount = computed(() => counts.value.paused);
  const hasFinished = computed(() => counts.value.finished > 0);

  /** Updates the smoothed speed of a running transfer from a progress event. */
  function sampleSpeed(t: TransferDto) {
    const next = speeds.value;
    if (t.status !== "RUNNING") {
      next.delete(t.id);
      return;
    }
    const now = Date.now();
    const bytes = t.bytesTransferred ?? 0;
    const prev = next.get(t.id);
    if (!prev || bytes < prev.bytes) {
      // First sample, or progress restarted (e.g. a retry).
      next.set(t.id, { bytes, at: now, rate: null });
    } else {
      const elapsed = now - prev.at;
      if (elapsed < MIN_SAMPLE_MS) return;
      const instant = ((bytes - prev.bytes) / elapsed) * 1000;
      const rate =
        prev.rate === null ? instant : prev.rate + SPEED_SMOOTHING * (instant - prev.rate);
      next.set(t.id, { bytes, at: now, rate });
    }
  }

  /** Bytes per second, or null when not running or not yet measured. */
  function speedOf(id: string): number | null {
    return speeds.value.get(id)?.rate ?? null;
  }

  /** Seconds remaining, or null when it can't be estimated. */
  function etaOf(t: TransferDto): number | null {
    const rate = speedOf(t.id);
    if (!rate || rate <= 0 || t.bytesTotal == null) return null;
    return Math.max(0, (t.bytesTotal - (t.bytesTransferred ?? 0)) / rate);
  }

  async function reveal(id: string) {
    await unwrap(commands.revealTransfer(id));
  }

  function apply(updates: Iterable<TransferDto>) {
    const completed: TransferDto[] = [];
    for (const t of updates) {
      sampleSpeed(t);
      if (t.status === "COMPLETED" && byId.value.get(t.id)?.status !== "COMPLETED") {
        completed.push(t);
      }
      byId.value.set(t.id, t);
    }
    triggerRef(byId);
    triggerRef(speeds);
    for (const t of completed) completionListeners.forEach((listener) => listener(t));
  }

  function upsert(t: TransferDto) {
    apply([t]);
  }

  /** Takes a backend event; it shows up with the next flush. */
  function receive(t: TransferDto) {
    pending.set(t.id, t);
    flushTimer ??= setTimeout(flush, FLUSH_MS);
  }

  function flush() {
    clearTimeout(flushTimer);
    flushTimer = undefined;
    if (!pending.size) return;
    const updates = [...pending.values()];
    pending.clear();
    apply(updates);
  }

  async function load() {
    try {
      // Older than the list about to be read, so they must not replace it.
      flush();
      const list = await unwrap(commands.listTransfers());
      byId.value = new Map(list.map((t) => [t.id, t]));
      loadError.value = null;
    } catch (err) {
      loadError.value = toAppError(err);
    }
  }

  /** Subscribes to backend events once, then loads the authoritative list. */
  async function start() {
    if (started) return;
    started = true;
    await events.transferUpdate.listen((event) => receive(event.payload));
    await load();
  }

  /** Called whenever a transfer reaches COMPLETED; returns an unsubscribe fn. */
  function onCompleted(listener: Listener) {
    completionListeners.add(listener);
    return () => completionListeners.delete(listener);
  }

  async function cancel(id: string) {
    await unwrap(commands.cancelTransfer(id));
  }

  /** Stops a download but keeps what it has downloaded so far. */
  async function pause(id: string) {
    await unwrap(commands.pauseTransfer(id));
  }

  async function retry(id: string) {
    upsert(await unwrap(commands.retryTransfer(id)));
  }

  async function clearFinished() {
    await unwrap(commands.clearTransferHistory());
    await load();
  }

  return {
    transfers,
    activeCount,
    failedCount,
    pausedCount,
    hasFinished,
    loadError,
    start,
    load,
    upsert,
    receive,
    speedOf,
    etaOf,
    reveal,
    onCompleted,
    cancel,
    pause,
    retry,
    clearFinished,
  };
});
