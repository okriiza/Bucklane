<script setup lang="ts">
import { ArrowRightLeft, CircleAlert, CopyPlus } from "@lucide/vue";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { toast } from "vue-sonner";

import ConfirmDialog from "@/components/common/ConfirmDialog.vue";
import DifferenceGroup from "@/components/compare/DifferenceGroup.vue";
import LocationFields from "@/components/compare/LocationFields.vue";
import { Button } from "@/components/ui/button";
import Input from "@/components/ui/input/Input.vue";
import Label from "@/components/ui/label/Label.vue";
import { toAppError, type DifferenceKind, type StorageLocation } from "@/services/tauri";
import { useCompareStore } from "@/stores/compare";
import { useConnectionStore } from "@/stores/connections";
import { dayStart, today } from "@/utils/dateRange";
import { formatBytes, formatDate } from "@/utils/format";

const KINDS: DifferenceKind[] = ["MISSING", "SOURCE_NEWER", "DESTINATION_NEWER"];

const { t } = useI18n();
const compare = useCompareStore();
const connections = useConnectionStore();

watch(() => connections.connections, compare.ensureConnections, { immediate: true });

const dateError = computed(() => {
  const start = compare.from && dayStart(compare.from);
  const end = compare.until && dayStart(compare.until);
  if (start === null || end === null) return t("compare.invalidDate");
  return start && end && start > end ? t("compare.endBeforeStart") : null;
});
const ready = computed(
  () => !!compare.source.bucket.trim() && !!compare.destination.bucket.trim() && !dateError.value,
);

const groups = computed(() =>
  KINDS.map((kind) => ({
    kind,
    total: compare.totalOf(kind),
    items: compare.result?.differences.filter((d) => d.kind === kind) ?? [],
  })).filter((g) => g.items.length),
);

/** "from 13 December 2026", for the dates the result was compared with. */
const period = computed(() => {
  const { from = "", until = "" } = compare.compared ?? {};
  const dates = { from: formatDate(from), until: formatDate(until) };
  if (from && until) return t("compare.period.between", dates);
  if (from) return t("compare.period.from", dates);
  if (until) return t("compare.period.until", dates);
  return t("compare.period.any");
});

const heading = computed(() => {
  if (groups.value.length) return t("compare.found");
  // Queued copies may still fail, so don't call the destination up to date.
  if (compare.queued) return t("compare.allQueued");
  return compare.result?.identical ? t("compare.upToDate") : t("compare.nothingFound");
});

function describe(location: StorageLocation | undefined) {
  if (!location) return "";
  const name = connections.byId(location.connectionId)?.name ?? "";
  return `${name} · ${location.bucket}/${location.prefix}`;
}

const selectedBytes = computed(() =>
  compare.selectedItems.reduce((sum, d) => sum + (d.size ?? 0), 0),
);
const replaced = computed(() => compare.selectedItems.filter((d) => d.kind !== "MISSING").length);
const undone = computed(
  () => compare.selectedItems.filter((d) => d.kind === "DESTINATION_NEWER").length,
);
const confirmOpen = ref(false);

/** Replacing anything asks first, like everywhere else. */
function requestCopy() {
  if (replaced.value) confirmOpen.value = true;
  else void copy();
}

async function copy() {
  try {
    const results = await compare.copySelected();
    const queued = results.filter((r) => r.kind === "queued").length;
    const rejected = results.filter((r) => r.kind === "rejected");
    if (queued) {
      toast.success(t("transfers.queued", { count: queued }, queued));
    }
    if (rejected.length) {
      toast.error(t("compare.rejected", { count: rejected.length }, rejected.length), {
        description: rejected[0]?.error.message,
        duration: 10_000,
      });
    }
  } catch (err) {
    toast.error(toAppError(err).message);
  }
}
</script>

<template>
  <div class="@container relative mx-auto flex min-h-full max-w-4xl flex-col px-10 pt-6">
    <h1 class="text-2xl font-semibold tracking-[-0.015em]">{{ $t("compare.title") }}</h1>
    <p class="text-muted-foreground mt-1 max-w-prose text-[13px]">{{ $t("compare.subtitle") }}</p>

    <div v-if="connections.loaded && !connections.connections.length" class="mt-8">
      <p class="text-[13px]">{{ $t("compare.noConnections") }}</p>
      <Button class="mt-3" @click="connections.openCreateForm()">
        {{ $t("nav.addConnection") }}
      </Button>
    </div>

    <form v-else class="mt-6 grid gap-5" @submit.prevent="ready && compare.run()">
      <div class="grid gap-x-4 gap-y-5 @2xl:grid-cols-[1fr_auto_1fr]">
        <LocationFields
          id-prefix="compare-source"
          :model-value="compare.source"
          :legend="$t('compare.source')"
          :disabled="compare.running"
        />
        <Button
          type="button"
          variant="outline"
          size="icon"
          class="self-center justify-self-center"
          :disabled="compare.running"
          :title="$t('compare.swap')"
          :aria-label="$t('compare.swap')"
          @click="compare.swap()"
        >
          <ArrowRightLeft class="rotate-90 @2xl:rotate-0" />
        </Button>
        <LocationFields
          id-prefix="compare-destination"
          :model-value="compare.destination"
          :legend="$t('compare.destination')"
          :disabled="compare.running"
        />
      </div>

      <fieldset class="border-t pt-5" :disabled="compare.running">
        <!-- Needs the page's `relative`, or it stretches the window. -->
        <legend class="sr-only">{{ $t("compare.dates") }}</legend>
        <div class="flex flex-wrap items-end gap-4">
          <div class="grid w-44 gap-1.5">
            <Label for="compare-from">{{ $t("compare.from") }}</Label>
            <Input
              id="compare-from"
              v-model="compare.from"
              type="date"
              :max="today()"
              placeholder="YYYY-MM-DD"
              :aria-invalid="!!dateError"
              aria-describedby="compare-dates-hint"
            />
          </div>
          <div class="grid w-44 gap-1.5">
            <Label for="compare-until">
              {{ $t("compare.until") }}
              <span class="text-muted-foreground font-normal">({{ $t("common.optional") }})</span>
            </Label>
            <Input
              id="compare-until"
              v-model="compare.until"
              type="date"
              :max="today()"
              placeholder="YYYY-MM-DD"
              :aria-invalid="!!dateError"
              aria-describedby="compare-dates-hint"
            />
          </div>
          <Button
            v-if="!compare.running"
            type="submit"
            class="ml-auto"
            :variant="compare.result ? 'outline' : 'default'"
            :disabled="!ready"
          >
            {{ compare.result ? $t("compare.again") : $t("compare.run") }}
          </Button>
        </div>
        <p
          id="compare-dates-hint"
          class="mt-2 text-xs"
          :class="dateError ? 'text-destructive' : 'text-muted-foreground'"
        >
          {{ dateError ?? $t("compare.datesHint") }}
        </p>
      </fieldset>
    </form>

    <div
      v-if="compare.running"
      class="mt-6 flex items-center gap-4 rounded-lg border px-4 py-3"
      role="status"
    >
      <p class="tabular flex-1 text-[13px]">
        {{
          compare.progress.destination
            ? $t("compare.listingDestination", {
                count: compare.progress.destination.toLocaleString(),
              })
            : $t("compare.listingSource", { count: compare.progress.source.toLocaleString() })
        }}
      </p>
      <Button variant="outline" size="sm" @click="compare.cancel()">
        {{ $t("folderOps.stop") }}
      </Button>
    </div>

    <p
      v-if="compare.error"
      class="border-destructive/40 bg-destructive/10 text-destructive mt-6 flex gap-2 rounded-md border p-3 text-sm select-text"
      role="alert"
    >
      <CircleAlert class="mt-0.5 size-4 shrink-0" />
      {{ compare.error.message }}
    </p>

    <template v-if="compare.result">
      <div class="mt-8 grid gap-1" role="status">
        <h2 class="text-[15px] font-semibold tracking-tight">
          {{ heading }}
        </h2>
        <p class="text-muted-foreground text-[13px] break-all">
          {{ describe(compare.compared?.source) }} → {{ describe(compare.compared?.destination) }}
        </p>
        <p class="text-muted-foreground text-[13px]">
          {{
            $t("compare.summary", {
              period,
              identical: compare.result.identical.toLocaleString(),
              total: compare.result.sourceObjects.toLocaleString(),
            })
          }}
        </p>
        <p v-if="compare.queued" class="text-[13px]">
          {{ $t("compare.queued", { count: compare.queued.toLocaleString() }, compare.queued) }}
          {{ $t("compare.verifyHint") }}
        </p>
        <p v-if="compare.result.truncated" class="text-[13px]">{{ $t("compare.truncated") }}</p>
      </div>

      <div class="mt-4 grid gap-4 pb-6">
        <DifferenceGroup
          v-for="g in groups"
          :key="g.kind"
          :kind="g.kind"
          :items="g.items"
          :total="g.total"
          :selected="compare.selected"
          @toggle="compare.setSelected"
        />
      </div>

      <div
        v-if="groups.length"
        class="bg-background sticky bottom-0 -mx-10 mt-auto flex items-center gap-4 border-t px-10 py-3"
      >
        <p class="tabular flex-1 text-[13px]">
          {{
            $t("compare.selected", {
              count: compare.selectedItems.length.toLocaleString(),
              size: formatBytes(selectedBytes),
            })
          }}
        </p>
        <Button :disabled="!compare.selectedItems.length || compare.copying" @click="requestCopy">
          <CopyPlus />
          {{ compare.copying ? $t("compare.queueing") : $t("compare.copy") }}
        </Button>
      </div>
    </template>
    <div v-else class="pb-12" />

    <ConfirmDialog
      v-model:open="confirmOpen"
      :title="$t('compare.replaceTitle', { count: replaced.toLocaleString() }, replaced)"
      :description="
        undone
          ? $t('compare.replaceNewer', { count: undone.toLocaleString() }, undone)
          : $t('compare.replaceOlder')
      "
      :confirm-label="$t('ops.overwrite')"
      destructive
      @confirm="copy"
    />
  </div>
</template>
