import { describe, expect, it } from "vitest";

import { dayStart, today } from "./dateRange";

describe("dayStart", () => {
  it("is local midnight, not UTC midnight", () => {
    expect(dayStart("2026-12-13")).toBe(new Date(2026, 11, 13).toISOString());
  });

  it("moves by whole days, across months", () => {
    expect(dayStart("2026-12-31", 1)).toBe(new Date(2027, 0, 1).toISOString());
  });

  it("rejects text and dates that don't exist", () => {
    for (const bad of ["", "13-12-2026", "2026-12", "2026-02-30", "2026-13-01"]) {
      expect(dayStart(bad), bad).toBeNull();
    }
  });
});

it("formats today as a date input value", () => {
  expect(today(new Date(2026, 2, 5, 23, 59))).toBe("2026-03-05");
});
