/**
 * Geometry of the ticket viewer. The ticket is laid out at the top-left of
 * the stage and moved with Panzoom, whose transform is
 * `scale(s) translate(x, y)` around the element's center (default origin).
 */

export interface Size {
  width: number;
  height: number;
}

export interface Pan {
  x: number;
  y: number;
}

/** Scale that fits `content` in `stage` with `padding` around, never above 1. */
export function fitScale(stage: Size, content: Size, padding: number): number {
  return Math.min(
    1,
    (stage.width - padding) / content.width,
    (stage.height - padding) / content.height,
  );
}

/**
 * Pan that puts the scaled content horizontally centered and either
 * vertically centered (when it fits) or at the top with `padding / 2` above.
 */
export function panFor(
  stage: Size,
  content: Size,
  scale: number,
  padding: number,
  vertical: "center" | "top",
): Pan {
  const scaledHeight = content.height * scale;
  const left = (stage.width - content.width * scale) / 2;
  const top =
    vertical === "center" && scaledHeight <= stage.height
      ? (stage.height - scaledHeight) / 2
      : padding / 2;
  // Screen position of the top-left corner: origin * (1 - s) + s * pan.
  return {
    x: (left - (content.width / 2) * (1 - scale)) / scale,
    y: (top - (content.height / 2) * (1 - scale)) / scale,
  };
}

/** Screen position of the content's top-left corner for a given pan. */
export function topLeft(content: Size, scale: number, pan: Pan): Pan {
  return {
    x: (content.width / 2) * (1 - scale) + scale * pan.x,
    y: (content.height / 2) * (1 - scale) + scale * pan.y,
  };
}
