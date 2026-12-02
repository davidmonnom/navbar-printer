import { describe, expect, it } from "vitest";
import { fitScale, panFor, topLeft } from "./viewport";

const stage = { width: 1000, height: 800 };
const tallTicket = { width: 624, height: 3000 };
const shortTicket = { width: 624, height: 400 };

describe("fitScale", () => {
  it("shrinks tall tickets to the stage height", () => {
    expect(fitScale(stage, tallTicket, 32)).toBeCloseTo((800 - 32) / 3000);
  });

  it("never enlarges small tickets", () => {
    expect(fitScale(stage, shortTicket, 32)).toBe(1);
  });
});

describe("panFor", () => {
  it("centers a fitted tall ticket inside the stage", () => {
    const s = fitScale(stage, tallTicket, 32);
    const corner = topLeft(tallTicket, s, panFor(stage, tallTicket, s, 32, "center"));
    expect(corner.y).toBeCloseTo(16);
    expect(corner.x).toBeCloseTo((1000 - 624 * s) / 2);
    // Bottom edge stays visible.
    expect(corner.y + 3000 * s).toBeLessThanOrEqual(800);
  });

  it("shows the top of a ticket taller than the stage", () => {
    const corner = topLeft(tallTicket, 1, panFor(stage, tallTicket, 1, 32, "center"));
    expect(corner).toEqual({ x: (1000 - 624) / 2, y: 16 });
  });

  it("can pin a small ticket to the top", () => {
    const corner = topLeft(shortTicket, 1, panFor(stage, shortTicket, 1, 32, "top"));
    expect(corner.y).toBe(16);
  });
});
