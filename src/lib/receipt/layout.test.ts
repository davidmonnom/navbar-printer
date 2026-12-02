import { describe, expect, it } from "vitest";
import type { Segment } from "../api";
import { toBlocks, toLines } from "./layout";

const text = (value: string, extra: Partial<Segment & { type: "text" }> = {}) =>
  ({
    type: "text",
    text: value,
    bold: false,
    underline: false,
    reverse: false,
    width: 1,
    height: 1,
    align: "left",
    ...extra,
  }) as const;

describe("toLines", () => {
  it("splits on newlines and keeps blank lines", () => {
    const lines = toLines([text("A\n\nB")]);
    expect(lines.map((l) => l.runs.map((r) => r.text).join(""))).toEqual(["A", "", "B"]);
  });

  it("joins runs of the same line", () => {
    const lines = toLines([text("Total "), text("5.00", { bold: true }), text("\n")]);
    expect(lines).toHaveLength(1);
    expect(lines[0].runs.map((r) => r.bold)).toEqual([false, true]);
  });

  it("aligns a line like its first run", () => {
    const lines = toLines([text("Shop\n", { align: "center" }), text("Item", { align: "left" })]);
    expect(lines.map((l) => l.align)).toEqual(["center", "left"]);
  });

  it("turns feeds into blank lines", () => {
    const lines = toLines([text("abc\n"), text("\n\n")]);
    expect(lines.map((l) => l.runs[0].text)).toEqual(["abc", "", ""]);
  });

  it("normalizes CRLF", () => {
    expect(toLines([text("A\r\nB")])).toHaveLength(2);
  });
});

describe("toBlocks", () => {
  it("groups text between other segments and drops unsupported ones", () => {
    const blocks = toBlocks([
      text("A\n"),
      text("B\n"),
      { type: "cut" },
      { type: "unsupported", element: "sound" },
      text("C"),
    ]);
    expect(blocks.map((b) => b.type)).toEqual(["text", "cut", "text"]);
  });
});
