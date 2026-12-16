import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import {
  commands,
  events,
  type CompareResult,
  type ConnectionDto,
  type Difference,
  type DifferenceKind,
} from "@/services/tauri";

import { useCompareStore } from "./compare";
import { useConnectionStore } from "./connections";

vi.mock("@/services/tauri/bindings", () => ({
  commands: {
    compareLocations: vi.fn(),
    cancelComparison: vi.fn(),
    enqueueCompareCopy: vi.fn(),
  },
  events: { compareProgress: { listen: vi.fn() } },
}));

const mocked = vi.mocked(commands);

function difference(key: string, kind: DifferenceKind): Difference {
  return {
    kind,
    key,
    name: key,
    size: 10,
    lastModified: "2026-12-14T00:00:00Z",
    destinationSize: kind === "MISSING" ? null : 5,
    destinationLastModified: null,
    destinationEtag: kind === "MISSING" ? null : `"${key}"`,
  };
}

const found: CompareResult = {
  differences: [
    difference("new.txt", "MISSING"),
    difference("changed.txt", "SOURCE_NEWER"),
    difference("rewritten.txt", "DESTINATION_NEWER"),
  ],
  truncated: false,
  missing: { count: 1, bytes: 10 },
  sourceNewer: { count: 1, bytes: 10 },
  destinationNewer: { count: 1, bytes: 10 },
  identical: 4,
  sourceObjects: 20,
};

function setup() {
  useConnectionStore().connections = [{ id: "a" }, { id: "b" }] as ConnectionDto[];
  const store = useCompareStore();
  store.ensureConnections();
  store.source.bucket = "old";
  store.destination.bucket = "new";
  return store;
}

describe("useCompareStore", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.resetAllMocks();
    vi.mocked(events.compareProgress.listen).mockResolvedValue(() => {});
    mocked.compareLocations.mockResolvedValue({ status: "ok", data: found });
  });

  it("compares from the start of the first day to the end of the last", async () => {
    const store = setup();
    store.source.folder = "/uploads";
    store.from = "2026-12-13";
    store.until = "2026-12-15";

    await store.run();

    expect(mocked.compareLocations).toHaveBeenCalledWith(
      expect.objectContaining({
        source: { connectionId: "a", bucket: "old", prefix: "uploads/" },
        destination: { connectionId: "b", bucket: "new", prefix: "" },
        modifiedFrom: new Date(2026, 11, 13).toISOString(),
        modifiedBefore: new Date(2026, 11, 16).toISOString(),
      }),
    );
  });

  it("does not preselect objects that are newer at the destination", async () => {
    const store = setup();
    await store.run();
    expect([...store.selected]).toEqual(["new.txt", "changed.txt"]);
  });

  it("copies to the compared places and keeps only what wasn't queued", async () => {
    const store = setup();
    await store.run();
    store.destination.bucket = "edited-afterwards";
    mocked.enqueueCompareCopy.mockResolvedValue({
      status: "ok",
      data: [
        { kind: "queued", transferId: "t1", key: "new.txt" },
        {
          kind: "rejected",
          item: "changed.txt",
          name: "changed.txt",
          error: { code: "INVALID_INPUT", message: "changed", details: null, retryable: false },
        },
      ],
    });

    await store.copySelected();

    const sent = mocked.enqueueCompareCopy.mock.calls[0]![0];
    expect(sent.destination.bucket).toBe("new");
    expect(sent.items).toEqual([
      { key: "new.txt", size: 10, replace: false, destinationEtag: null },
      { key: "changed.txt", size: 10, replace: true, destinationEtag: '"changed.txt"' },
    ]);
    expect(store.result?.differences.map((d) => d.key)).toEqual(["changed.txt", "rewritten.txt"]);
    expect(store.totalOf("MISSING")).toEqual({ count: 0, bytes: 0 });
    expect(store.totalOf("SOURCE_NEWER").count).toBe(1);
    expect([...store.selected]).toEqual(["changed.txt"]);
    expect(store.queued).toBe(1);
  });

  it("treats a stopped comparison as no result, not an error", async () => {
    const store = setup();
    mocked.compareLocations.mockResolvedValue({
      status: "error",
      error: { code: "TRANSFER_CANCELED", message: "stopped", details: null, retryable: false },
    });
    await store.run();
    expect(store.error).toBeNull();
    expect(store.result).toBeNull();
    expect(store.running).toBe(false);
  });

  it("starts from an explorer folder with another connection as the destination", () => {
    const store = setup();
    store.startFrom({ connectionId: "b", bucket: "media", prefix: "2026/" });
    expect({ ...store.source }).toEqual({ connectionId: "b", bucket: "media", folder: "2026/" });
    expect({ ...store.destination }).toEqual({ connectionId: "a", bucket: "", folder: "2026/" });
  });
});
