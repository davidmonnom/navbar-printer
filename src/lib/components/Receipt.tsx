import type { CSSProperties } from "react";
import type { Paper, Segment } from "../api";
import { PAPER_DOTS, PAPER_MARGIN, toBlocks, type TextLine } from "../receipt/layout";
import styles from "./Receipt.module.css";

interface Props {
  segments: Segment[];
  paper: Paper;
  /** Pixel-sharp images (when shown at 100% or more). */
  crisp?: boolean;
}

const JUSTIFY: Record<string, string> = { center: "center", right: "flex-end" };
/** Zero-width space: gives blank lines their height. */
const EMPTY_LINE = "​";

/**
 * A ticket drawn on white paper at 1 CSS px per printer dot. Text uses a 20px
 * monospace font, where one column is ~12px (= 12 dots).
 */
export function Receipt({ segments, paper, crisp = false }: Props) {
  const style = {
    "--dots": `${PAPER_DOTS[paper]}px`,
    "--margin": `${PAPER_MARGIN}px`,
  } as CSSProperties;

  return (
    <div className={`${styles.paper} ${crisp ? styles.crisp : ""}`} style={style}>
      {toBlocks(segments).map((block, i) => {
        switch (block.type) {
          case "text":
            return <TextBlock key={i} lines={block.lines} />;
          case "image":
            return (
              <img
                key={i}
                src={block.png}
                width={block.width}
                height={block.height}
                alt="Printed ticket"
              />
            );
          case "cut":
            return <div key={i} className={styles.cut} aria-label="Paper cut" />;
          case "pulse":
            return (
              <div key={i} className={styles.note}>
                💰 Cash drawer opened
              </div>
            );
          case "code":
            return (
              <div key={i} className={styles.note}>
                ▦ {block.data || block.kind}
              </div>
            );
        }
      })}
    </div>
  );
}

function TextBlock({ lines }: { lines: TextLine[] }) {
  return (
    <div className={styles.text}>
      {lines.map((line, i) => (
        <div
          key={i}
          className={styles.line}
          style={{ justifyContent: JUSTIFY[line.align] ?? "flex-start" }}
        >
          {line.runs.map((run, j) => (
            <span
              key={j}
              className={[
                run.bold && styles.bold,
                run.underline && styles.underline,
                run.reverse && styles.reverse,
              ]
                .filter(Boolean)
                .join(" ")}
              style={{
                fontSize: 20 * run.height,
                letterSpacing: 12 * (run.width - run.height),
              }}
            >
              {run.text || EMPTY_LINE}
            </span>
          ))}
        </div>
      ))}
    </div>
  );
}
