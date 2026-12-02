import type { Paper, Segment } from "../api";

type TextSegment = Extract<Segment, { type: "text" }>;

export interface TextRun {
  text: string;
  bold: boolean;
  underline: boolean;
  reverse: boolean;
  width: number;
  height: number;
}

export interface TextLine {
  align: string;
  runs: TextRun[];
}

/** What the receipt renders, in order. */
export type Block =
  { type: "text"; lines: TextLine[] } | Exclude<Segment, TextSegment | { type: "unsupported" }>;

/** Printable width in dots (must match `Paper::dots` in Rust). */
export const PAPER_DOTS: Record<Paper, number> = { "80mm": 576, "58mm": 384 };
/** Paper margin around the printable area, in dots. */
export const PAPER_MARGIN = 24;

export const paperWidth = (paper: Paper) => PAPER_DOTS[paper] + 2 * PAPER_MARGIN;

/**
 * Split consecutive text segments into lines. A line takes the alignment of
 * its first run, as a thermal printer does.
 */
export function toLines(segments: TextSegment[]): TextLine[] {
  const lines: TextLine[] = [];
  let current: TextSegment[] = [];
  const endLine = (segment: TextSegment) => {
    // A blank line keeps the style (height) of the segment that produced it.
    const runs = current.length ? current : [{ ...segment, text: "" }];
    lines.push({ align: runs[0].align, runs: runs.map(toRun) });
    current = [];
  };

  for (const segment of segments) {
    segment.text
      .replace(/\r\n?/g, "\n")
      .split("\n")
      .forEach((part, i) => {
        if (i > 0) endLine(segment);
        if (part) current.push({ ...segment, text: part });
      });
  }
  if (current.length) lines.push({ align: current[0].align, runs: current.map(toRun) });
  return lines;
}

function toRun({ text, bold, underline, reverse, width, height }: TextSegment): TextRun {
  return { text, bold, underline, reverse, width, height };
}

/** Group segments into renderable blocks (text runs merged into lines). */
export function toBlocks(segments: Segment[]): Block[] {
  const blocks: Block[] = [];
  let text: TextSegment[] = [];
  const flushText = () => {
    if (text.length) blocks.push({ type: "text", lines: toLines(text) });
    text = [];
  };

  for (const segment of segments) {
    if (segment.type === "text") {
      text.push(segment);
    } else if (segment.type !== "unsupported") {
      flushText();
      blocks.push(segment);
    }
  }
  flushText();
  return blocks;
}
