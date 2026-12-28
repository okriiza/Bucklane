import { ArrowDown, ArrowUp, CopyPlus, FolderInput } from "@lucide/vue";

import type { TransferDto } from "@/services/tauri";

export type TransferKind = "UPLOAD" | "DOWNLOAD" | "COPY" | "MOVE";

/** A move is a COPY transfer that deletes its source afterwards. */
export function transferKind(t: TransferDto): TransferKind {
  return t.direction === "COPY" && t.source?.deleteAfterCopy ? "MOVE" : t.direction;
}

export const TRANSFER_ICONS = {
  UPLOAD: ArrowUp,
  DOWNLOAD: ArrowDown,
  COPY: CopyPlus,
  MOVE: FolderInput,
} as const;

/**
 * The first `limit` transfers to show. When the list doesn't fit, what is
 * running and what needs attention come first, or thousands of queued files
 * would hide them.
 */
export function firstTransfers(transfers: TransferDto[], limit: number): TransferDto[] {
  if (transfers.length <= limit) return transfers;
  const running = transfers.filter((t) => t.status === "RUNNING");
  const failed = transfers.filter((t) => t.status === "FAILED");
  const rest = transfers.filter((t) => t.status !== "RUNNING" && t.status !== "FAILED");
  return [...running, ...failed, ...rest].slice(0, limit);
}

/** The file name; folder markers (`photos/2026/`) show as `2026/`. */
export function transferName(t: TransferDto): string {
  if (t.direction === "UPLOAD") return t.localFileName;
  const key = t.objectKey;
  if (key.endsWith("/")) return `${key.slice(0, -1).split("/").pop() ?? key}/`;
  return key.split("/").pop() ?? key;
}
