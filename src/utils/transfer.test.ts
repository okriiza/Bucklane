import { describe, expect, it } from "vitest";

import type { TransferDto } from "@/services/tauri";

import { firstTransfers, transferKind, transferName } from "./transfer";

const base = {
  direction: "COPY",
  objectKey: "archive/brand/logo.svg",
  localFileName: "",
  source: null,
} as unknown as TransferDto;

describe("transfer helpers", () => {
  it("tells moves apart from copies", () => {
    expect(transferKind(base)).toBe("COPY");
    const move = {
      ...base,
      source: {
        connectionId: "c1",
        connectionNameSnapshot: "S3",
        bucket: "b",
        key: "k",
        deleteAfterCopy: true,
      },
    };
    expect(transferKind(move)).toBe("MOVE");
  });

  it("names files and folder markers", () => {
    expect(transferName(base)).toBe("logo.svg");
    expect(transferName({ ...base, objectKey: "archive/brand/" })).toBe("brand/");
    expect(transferName({ ...base, direction: "UPLOAD", localFileName: "a.txt" })).toBe("a.txt");
  });

  it("shows running and failed transfers first when the list is cut off", () => {
    const list = ["QUEUED", "QUEUED", "FAILED", "COMPLETED", "RUNNING"].map(
      (status, i) => ({ ...base, id: `${i}`, status }) as TransferDto,
    );
    const ids = (limit: number) => firstTransfers(list, limit).map((t) => t.id);
    expect(ids(5)).toEqual(["0", "1", "2", "3", "4"]);
    expect(ids(3)).toEqual(["4", "2", "0"]);
  });
});
