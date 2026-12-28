<script setup lang="ts">
import { ChevronDown, ChevronUp, FolderSearch, Pause, Play, RotateCw, X } from "@lucide/vue";
import { computed, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";

import { Button } from "@/components/ui/button";
import { toAppError, type TransferDto } from "@/services/tauri";
import { useTransferStore } from "@/stores/transfers";
import { formatBytes, formatDuration, formatSpeed } from "@/utils/format";
import {
  firstTransfers,
  TRANSFER_ICONS,
  transferKind,
  transferName as name,
} from "@/utils/transfer";

const store = useTransferStore();
const { t: translate } = useI18n();
/** Rows added per step; thousands of rows at once block the window. */
const PAGE = 100;
const shown = ref(PAGE);
const rows = computed(() => firstTransfers(store.transfers, shown.value));
/** The file manager has a different name on each platform. */
const revealLabel = translate(
  navigator.userAgent.includes("Mac")
    ? "transfers.revealMac"
    : navigator.userAgent.includes("Windows")
      ? "transfers.revealWindows"
      : "transfers.revealLinux",
);

function resumeLabel(t: TransferDto) {
  return t.resumableBytes
    ? translate("transfers.resume", {
        done: formatBytes(t.resumableBytes),
        total: formatBytes(t.bytesTotal),
      })
    : translate("transfers.resumeStart");
}

/** Failed and canceled transfers can be started again from the beginning. */
function againLabel(t: TransferDto) {
  if (t.status === "FAILED") return translate("transfers.retry");
  return translate(AGAIN[transferKind(t)]);
}

/** Its connections still exist, so it can be started again. */
function connected(t: TransferDto) {
  return !!t.connectionId && (!t.source || !!t.source.connectionId);
}

const AGAIN = {
  UPLOAD: "transfers.uploadAgain",
  DOWNLOAD: "transfers.downloadAgain",
  COPY: "transfers.copyAgain",
  MOVE: "transfers.moveAgain",
} as const;
const LABELS = {
  UPLOAD: "transfers.upload",
  DOWNLOAD: "transfers.download",
  COPY: "transfers.copy",
  MOVE: "transfers.move",
} as const;
// Collapsed while idle so it doesn't take space from the page. It opens when
// a transfer starts, and closes again shortly after a batch finishes cleanly.
// Failures keep it open, and a manual toggle always wins.
const AUTO_COLLAPSE_MS = 3000;
const collapsed = ref(store.activeCount === 0);
let userToggled = false;
let failedAtBatchStart = store.failedCount;
let collapseTimer: ReturnType<typeof setTimeout> | undefined;

watch(
  () => store.activeCount,
  (count, previous = 0) => {
    if (count > 0 && previous === 0) {
      failedAtBatchStart = store.failedCount;
      userToggled = false;
      clearTimeout(collapseTimer);
      collapsed.value = false;
    } else if (count === 0 && previous > 0 && store.failedCount <= failedAtBatchStart) {
      collapseTimer = setTimeout(() => {
        if (!userToggled && store.activeCount === 0) collapsed.value = true;
      }, AUTO_COLLAPSE_MS);
    }
  },
);

function toggle() {
  userToggled = true;
  clearTimeout(collapseTimer);
  collapsed.value = !collapsed.value;
}

onUnmounted(() => clearTimeout(collapseTimer));

function percent(t: TransferDto) {
  if (t.status === "COMPLETED") return 100;
  if (!t.bytesTotal) return null;
  return Math.min(100, Math.floor(((t.bytesTransferred ?? 0) / t.bytesTotal) * 100));
}

async function run(action: () => Promise<void>) {
  try {
    await action();
  } catch (err) {
    toast.error(toAppError(err).message);
  }
}

const STATUS_CLASS: Record<TransferDto["status"], string> = {
  QUEUED: "text-muted-foreground",
  RUNNING: "text-primary",
  COMPLETED: "text-success",
  FAILED: "text-destructive",
  CANCELED: "text-muted-foreground",
};
</script>

<template>
  <section
    class="bg-sidebar/50 flex flex-col border-t transition-[height] duration-200"
    :class="collapsed ? 'h-9' : 'h-52'"
  >
    <header class="flex h-9 shrink-0 items-center gap-3 border-b px-4 text-xs">
      <button
        type="button"
        class="flex items-center gap-1.5 font-medium"
        :aria-expanded="!collapsed"
        @click="toggle"
      >
        <ChevronDown v-if="!collapsed" class="size-3.5" />
        <ChevronUp v-else class="size-3.5" />
        {{ $t("transfers.title") }}
      </button>
      <span
        v-if="store.activeCount"
        class="bg-primary/12 text-primary tabular rounded px-1.5 py-0.5 text-[11px] font-medium"
      >
        {{ $t("transfers.active", { count: store.activeCount }) }}
      </span>
      <span
        v-if="store.failedCount"
        class="bg-destructive/12 text-destructive tabular rounded px-1.5 py-0.5 text-[11px] font-medium"
      >
        {{ $t("transfers.failed", { count: store.failedCount }) }}
      </span>
      <span
        v-if="store.pausedCount"
        class="bg-warning/15 text-warning tabular rounded px-1.5 py-0.5 text-[11px] font-medium"
      >
        {{ $t("transfers.paused", { count: store.pausedCount }) }}
      </span>
      <Button
        v-if="store.hasFinished && !collapsed"
        variant="ghost"
        size="sm"
        class="ml-auto h-6 text-xs"
        @click="run(store.clearFinished)"
      >
        {{ $t("transfers.clearFinished") }}
      </Button>
    </header>

    <div v-if="!collapsed" class="min-h-0 flex-1 overflow-auto">
      <p v-if="store.loadError" class="text-destructive p-4 text-sm">
        {{ store.loadError.message }}
      </p>
      <p
        v-else-if="!store.transfers.length"
        class="text-muted-foreground flex h-full items-center justify-center text-sm"
      >
        {{ $t("transfers.empty") }}
      </p>
      <ul v-else class="divide-y text-xs">
        <li
          v-for="t in rows"
          :key="t.id"
          class="hover:bg-accent/40 grid grid-cols-[1rem_minmax(0,1fr)_10rem_9rem_3.5rem] items-center gap-3 px-4 py-2 transition-colors"
        >
          <component
            :is="TRANSFER_ICONS[transferKind(t)]"
            class="text-muted-foreground size-3.5"
            :aria-label="$t(LABELS[transferKind(t)])"
          />
          <div class="min-w-0">
            <div class="truncate font-medium" :title="t.objectKey">{{ name(t) }}</div>
            <div class="text-muted-foreground truncate">
              <template v-if="t.sourceKept && t.error">
                <span class="text-warning" :title="t.error.message">{{ t.error.message }}</span>
              </template>
              <template v-else-if="t.error && t.status !== 'CANCELED'">
                <span class="text-destructive" :title="t.error.message">{{ t.error.message }}</span>
              </template>
              <template v-else-if="t.source">
                {{ t.source.connectionNameSnapshot }} · {{ t.source.bucket }} →
                {{ t.connectionNameSnapshot }} · {{ t.bucket }}/{{ t.objectKey }}
              </template>
              <template v-else>
                {{ t.connectionNameSnapshot }} · {{ t.bucket }}/{{ t.objectKey }}
              </template>
            </div>
          </div>
          <div>
            <div
              class="bg-muted h-1 overflow-hidden rounded-full"
              role="progressbar"
              :aria-valuenow="percent(t) ?? undefined"
              aria-valuemin="0"
              aria-valuemax="100"
            >
              <div
                class="h-full rounded-full transition-[width] duration-300"
                :class="
                  t.resumableBytes || t.paused
                    ? 'bg-warning'
                    : t.status === 'FAILED'
                      ? 'bg-destructive'
                      : 'bg-primary'
                "
                :style="{ width: `${percent(t) ?? 0}%` }"
              />
            </div>
            <div class="text-muted-foreground tabular mt-1 font-mono text-[11px]">
              {{ formatBytes(t.bytesTransferred) }}
              <template v-if="t.bytesTotal != null">/ {{ formatBytes(t.bytesTotal) }}</template>
            </div>
          </div>
          <div class="min-w-0">
            <div v-if="t.paused" class="text-warning">{{ $t("transfers.status.PAUSED") }}</div>
            <div v-else :class="STATUS_CLASS[t.status]">
              {{ $t(`transfers.status.${t.status}`) }}
              <template v-if="t.status === 'RUNNING' && percent(t) != null">
                {{ percent(t) }}%
              </template>
            </div>
            <div
              v-if="t.resumableBytes"
              class="text-muted-foreground tabular truncate text-[11px]"
              :title="t.error?.message"
            >
              {{ $t("transfers.resumable", { size: formatBytes(t.resumableBytes) }) }}
            </div>
            <div
              v-else-if="t.status === 'RUNNING' && store.speedOf(t.id) != null"
              class="text-muted-foreground tabular truncate font-mono text-[11px]"
            >
              {{ formatSpeed(store.speedOf(t.id)) }}
              <template v-if="store.etaOf(t) != null">
                · {{ $t("transfers.eta", { time: formatDuration(store.etaOf(t)) }) }}
              </template>
            </div>
          </div>
          <div class="flex justify-end gap-0.5">
            <template v-if="t.status === 'QUEUED' || t.status === 'RUNNING'">
              <Button
                variant="ghost"
                size="icon"
                class="size-6"
                :title="$t('transfers.pause')"
                :aria-label="$t('transfers.pause')"
                @click="run(() => store.pause(t.id))"
              >
                <Pause class="fill-current" />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                class="size-6"
                :title="$t('transfers.cancel')"
                :aria-label="$t('transfers.cancel')"
                @click="run(() => store.cancel(t.id))"
              >
                <X />
              </Button>
            </template>
            <Button
              v-else-if="t.status === 'COMPLETED' && t.direction !== 'COPY'"
              variant="ghost"
              size="icon"
              class="size-6"
              :title="revealLabel"
              :aria-label="revealLabel"
              @click="run(() => store.reveal(t.id))"
            >
              <FolderSearch />
            </Button>
            <Button
              v-else-if="connected(t) && (t.paused || t.resumableBytes)"
              variant="ghost"
              size="icon"
              class="text-primary size-6"
              :title="resumeLabel(t)"
              :aria-label="resumeLabel(t)"
              @click="run(() => store.retry(t.id))"
            >
              <Play class="fill-current" />
            </Button>
            <Button
              v-else-if="connected(t) && (t.status === 'FAILED' || t.status === 'CANCELED')"
              variant="ghost"
              size="icon"
              class="size-6"
              :title="againLabel(t)"
              :aria-label="againLabel(t)"
              @click="run(() => store.retry(t.id))"
            >
              <RotateCw />
            </Button>
          </div>
        </li>
        <li v-if="store.transfers.length > rows.length" class="flex justify-center p-2">
          <Button variant="ghost" size="sm" @click="shown += PAGE">
            {{
              $t("transfers.showMore", {
                shown: rows.length.toLocaleString(),
                total: store.transfers.length.toLocaleString(),
              })
            }}
          </Button>
        </li>
      </ul>
    </div>
  </section>
</template>
