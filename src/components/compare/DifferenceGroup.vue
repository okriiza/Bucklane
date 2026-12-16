<script setup lang="ts">
import { TriangleAlert } from "@lucide/vue";
import { computed, ref } from "vue";

import { Button } from "@/components/ui/button";
import type { Difference, DifferenceKind, DifferenceTotal } from "@/services/tauri";
import { formatBytes, formatDateTime } from "@/utils/format";

const props = defineProps<{
  kind: DifferenceKind;
  items: Difference[];
  /** May cover more than `items` when the result was cut off. */
  total: DifferenceTotal;
  selected: Set<string>;
}>();
const emit = defineEmits<{ toggle: [keys: string[], checked: boolean] }>();

/** Rows added per step; thousands of rows at once make the page slow. */
const PAGE = 100;
const shown = ref(PAGE);
const visible = computed(() => props.items.slice(0, shown.value));
const selectedCount = computed(() => props.items.filter((d) => props.selected.has(d.key)).length);
const replaces = computed(() => props.kind !== "MISSING");
</script>

<template>
  <section class="overflow-hidden rounded-lg border" :aria-labelledby="`group-${kind}`">
    <header class="bg-muted/40 flex items-start gap-3 border-b px-4 py-3">
      <input
        type="checkbox"
        class="accent-primary mt-0.5 size-3.5 shrink-0"
        :checked="selectedCount === items.length"
        :indeterminate="selectedCount > 0 && selectedCount < items.length"
        :aria-label="$t('compare.selectGroup', { group: $t(`compare.kinds.${kind}.title`) })"
        @change="
          emit(
            'toggle',
            items.map((d) => d.key),
            ($event.target as HTMLInputElement).checked,
          )
        "
      />
      <div class="min-w-0 flex-1">
        <h3 :id="`group-${kind}`" class="flex items-center gap-1.5 text-[13px] font-semibold">
          <TriangleAlert
            v-if="kind === 'DESTINATION_NEWER'"
            class="text-warning size-4 shrink-0"
            aria-hidden="true"
          />
          {{ $t(`compare.kinds.${kind}.title`) }}
        </h3>
        <p class="text-muted-foreground mt-0.5 text-xs">{{ $t(`compare.kinds.${kind}.hint`) }}</p>
      </div>
      <p class="text-muted-foreground tabular shrink-0 text-xs">
        {{ $t("compare.objects", { count: total.count.toLocaleString() }, total.count) }} ·
        {{ formatBytes(total.bytes) }}
      </p>
    </header>

    <table class="w-full table-fixed text-[13px]">
      <thead>
        <tr class="text-muted-foreground border-b text-left text-[11px]">
          <th class="w-10" />
          <th class="px-2 py-2 font-medium">{{ $t("explorer.name") }}</th>
          <th class="w-22 px-2 py-2 text-right font-medium">{{ $t("explorer.size") }}</th>
          <th class="w-42 px-3 py-2 font-medium">{{ $t("compare.modifiedAtSource") }}</th>
          <th v-if="replaces" class="w-42 px-3 py-2 font-medium">
            {{ $t("compare.modifiedAtDestination") }}
          </th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="d in visible"
          :key="d.key"
          class="hover:bg-accent/70 border-border/60 h-9 border-b last:border-b-0"
          :class="{ 'bg-primary/8 hover:bg-primary/12': selected.has(d.key) }"
        >
          <td class="pl-4">
            <input
              type="checkbox"
              class="accent-primary size-3.5 align-middle"
              :checked="selected.has(d.key)"
              :aria-label="$t('explorer.select', { name: d.name })"
              @change="emit('toggle', [d.key], ($event.target as HTMLInputElement).checked)"
            />
          </td>
          <td class="truncate px-2" :title="d.key">{{ d.name }}</td>
          <td class="text-muted-foreground tabular px-2 text-right font-mono text-xs">
            {{ formatBytes(d.size) }}
          </td>
          <td class="text-muted-foreground tabular truncate px-3 text-xs">
            {{ formatDateTime(d.lastModified) }}
          </td>
          <td
            v-if="replaces"
            class="text-muted-foreground tabular truncate px-3 text-xs"
            :title="formatBytes(d.destinationSize)"
          >
            {{ formatDateTime(d.destinationLastModified) }}
          </td>
        </tr>
      </tbody>
    </table>
    <div v-if="items.length > shown" class="flex justify-center border-t p-2">
      <Button variant="ghost" size="sm" @click="shown += PAGE">
        {{ $t("compare.showMore", { shown, total: items.length.toLocaleString() }) }}
      </Button>
    </div>
  </section>
</template>
