<script setup lang="ts">
import { computed, watch } from "vue";

import SuggestInput from "@/components/common/SuggestInput.vue";
import Input from "@/components/ui/input/Input.vue";
import Label from "@/components/ui/label/Label.vue";
import NativeSelect from "@/components/ui/native-select/NativeSelect.vue";
import { useBucketNames } from "@/composables/useBucketNames";
import type { LocationForm } from "@/stores/compare";
import { useConnectionStore } from "@/stores/connections";

const props = defineProps<{ idPrefix: string; legend: string; disabled?: boolean }>();
const location = defineModel<LocationForm>({ required: true });

const connections = useConnectionStore();
const connectionId = computed(() => location.value.connectionId);
const { buckets, loading } = useBucketNames(connectionId);

watch(buckets, (names) => {
  if (!location.value.bucket && names.length === 1) location.value.bucket = names[0] ?? "";
});

function setConnection(id: string) {
  location.value.connectionId = id;
  location.value.bucket = "";
}
</script>

<template>
  <fieldset class="grid min-w-0 content-start gap-3" :disabled="disabled">
    <legend class="mb-3 text-[13px] font-semibold">{{ props.legend }}</legend>
    <div class="grid gap-1.5">
      <Label :for="`${idPrefix}-connection`">{{ $t("copyTo.connection") }}</Label>
      <NativeSelect
        :id="`${idPrefix}-connection`"
        :model-value="location.connectionId"
        @update:model-value="(id) => setConnection(String(id))"
      >
        <option v-for="c in connections.connections" :key="c.id" :value="c.id">{{ c.name }}</option>
      </NativeSelect>
    </div>
    <div class="grid gap-1.5">
      <Label :for="`${idPrefix}-bucket`">{{ $t("copyTo.bucket") }}</Label>
      <SuggestInput
        :id="`${idPrefix}-bucket`"
        v-model="location.bucket"
        :suggestions="buckets"
        spellcheck="false"
        :placeholder="loading ? $t('explorer.loading') : $t('copyTo.bucketPlaceholder')"
        class="font-mono text-xs"
      />
    </div>
    <div class="grid gap-1.5">
      <Label :for="`${idPrefix}-folder`">
        {{ $t("copyTo.folder") }}
        <span class="text-muted-foreground font-normal">({{ $t("common.optional") }})</span>
      </Label>
      <Input
        :id="`${idPrefix}-folder`"
        v-model="location.folder"
        autocomplete="off"
        spellcheck="false"
        :placeholder="$t('compare.wholeBucket')"
        class="font-mono text-xs"
      />
    </div>
  </fieldset>
</template>
