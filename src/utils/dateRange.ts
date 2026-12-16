/**
 * The moment a calendar day like `2026-12-13` starts in this computer's time
 * zone, as an ISO instant, or null if it isn't a real date. `offsetDays`
 * moves by whole days, so 1 gives the end of the day.
 */
export function dayStart(day: string, offsetDays = 0): string | null {
  // WebKitGTK shows date inputs as plain text, so anything can be typed.
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(day.trim());
  if (!match) return null;
  const [year, month, date] = match.slice(1).map(Number) as [number, number, number];
  const start = new Date(year, month - 1, date);
  // "2026-02-30" would roll over into March.
  if (start.getMonth() !== month - 1 || start.getDate() !== date) return null;
  start.setDate(date + offsetDays);
  return start.toISOString();
}

/** Today in this computer's time zone, as `YYYY-MM-DD`. */
export function today(now = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}
