import Panzoom, { type PanzoomObject } from "@panzoom/panzoom";
import { Maximize, ZoomIn, ZoomOut } from "lucide-react";
import { useCallback, useEffect, useRef, useState, type MouseEvent } from "react";
import type { Paper, Segment } from "../api";
import { fitScale, panFor, type Size } from "../receipt/viewport";
import { Receipt } from "./Receipt";
import styles from "./ReceiptViewer.module.css";

interface Props {
  segments: Segment[];
  paper: Paper;
}

const MIN_SCALE = 0.1;
const MAX_SCALE = 4;
const ZOOM_STEP = 1.25;
/** Free space kept around the paper when fitting, in px. */
const FIT_PADDING = 32;
const MOD = navigator.userAgent.includes("Mac") ? "⌘" : "Ctrl+";

const clamp = (s: number) => Math.min(MAX_SCALE, Math.max(MIN_SCALE, s));

type Point = { clientX: number; clientY: number };

/** Layout size, unaffected by Panzoom's transform. */
const sizeOf = (el: HTMLElement): Size => ({ width: el.offsetWidth, height: el.offsetHeight });
/** WebKit-only trackpad pinch event. */
type GestureEvent = UIEvent & { scale: number } & Point;

/**
 * Shows a ticket fitted to the available space, with zoom and pan (buttons,
 * ⌘/Ctrl +/−/0, Ctrl/⌘ + wheel, trackpad pinch, drag, double-click).
 */
export function ReceiptViewer({ segments, paper }: Props) {
  const stageRef = useRef<HTMLDivElement>(null);
  const contentRef = useRef<HTMLDivElement>(null);
  const panzoomRef = useRef<PanzoomObject>(null);
  /** Follow the window size until the user zooms manually. */
  const fittedRef = useRef(true);
  const [fitted, setFitted] = useState(true);
  const [scale, setScale] = useState(1);

  const setFit = useCallback((value: boolean) => {
    fittedRef.current = value;
    setFitted(value);
  }, []);

  /** Zoom to `scale` and position the ticket in the stage (see viewport.ts). */
  const place = useCallback((scale: number, vertical: "center" | "top") => {
    const [panzoom, stage, content] = [panzoomRef.current, stageRef.current, contentRef.current];
    if (!panzoom || !stage || !content) return;
    const { x, y } = panFor(sizeOf(stage), sizeOf(content), scale, FIT_PADDING, vertical);
    panzoom.zoom(scale, { animate: false });
    panzoom.pan(x, y, { animate: false, force: true });
  }, []);

  const fit = useCallback(() => {
    const [stage, content] = [stageRef.current, contentRef.current];
    if (!stage || !content) return;
    setFit(true);
    place(clamp(fitScale(sizeOf(stage), sizeOf(content), FIT_PADDING)), "center");
  }, [place, setFit]);

  /** Zoom around `point`, or around the middle of the stage. */
  const zoomTo = useCallback(
    (s: number, point?: Point) => {
      const [panzoom, stage] = [panzoomRef.current, stageRef.current];
      if (!panzoom || !stage) return;
      setFit(false);
      const rect = stage.getBoundingClientRect();
      const focal = point ?? {
        clientX: rect.left + rect.width / 2,
        clientY: rect.top + rect.height / 2,
      };
      panzoom.zoomToPoint(clamp(s), focal, { animate: false });
    },
    [setFit],
  );

  const zoomBy = useCallback(
    (factor: number) => zoomTo((panzoomRef.current?.getScale() ?? 1) * factor),
    [zoomTo],
  );

  // Panzoom instance and native listeners.
  useEffect(() => {
    const stage = stageRef.current!;
    const content = contentRef.current!;
    const panzoom = Panzoom(content, {
      minScale: MIN_SCALE,
      maxScale: MAX_SCALE,
      canvas: true, // drag anywhere on the stage
      cursor: "grab",
    });
    panzoomRef.current = panzoom;

    const onChange = (e: Event) => setScale((e as CustomEvent<{ scale: number }>).detail.scale);

    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      if (e.ctrlKey || e.metaKey) {
        // Ctrl/⌘ + wheel, and trackpad pinch in Chromium-based webviews.
        setFit(false);
        panzoom.zoomWithWheel(e, { animate: false });
      } else {
        // Plain scrolling moves the ticket (transform units are unscaled).
        const s = panzoom.getScale();
        panzoom.pan(-e.deltaX / s, -e.deltaY / s, { relative: true, animate: false });
      }
    };

    // Trackpad pinch in WebKit webviews (macOS, Linux).
    let gestureStart = 1;
    const onGestureStart = (e: Event) => {
      e.preventDefault();
      gestureStart = panzoom.getScale();
    };
    const onGestureChange = (e: Event) => {
      e.preventDefault();
      const g = e as GestureEvent;
      zoomTo(gestureStart * g.scale, g);
    };

    // Refit when the window or the ticket size changes.
    const observer = new ResizeObserver(() => fittedRef.current && fit());
    observer.observe(stage);
    observer.observe(content);

    content.addEventListener("panzoomchange", onChange);
    stage.addEventListener("wheel", onWheel, { passive: false });
    stage.addEventListener("gesturestart", onGestureStart);
    stage.addEventListener("gesturechange", onGestureChange);
    fit();

    return () => {
      observer.disconnect();
      content.removeEventListener("panzoomchange", onChange);
      stage.removeEventListener("wheel", onWheel);
      stage.removeEventListener("gesturestart", onGestureStart);
      stage.removeEventListener("gesturechange", onGestureChange);
      panzoom.destroy();
      panzoomRef.current = null;
    };
  }, [fit, setFit, zoomTo]);

  // New ticket or paper: refit, or show its top when zoomed manually.
  useEffect(() => {
    if (fittedRef.current) fit();
    else place(panzoomRef.current?.getScale() ?? 1, "top");
  }, [segments, paper, fit, place]);

  // Keyboard shortcuts.
  useEffect(() => {
    const onKeydown = (e: KeyboardEvent) => {
      if (!(e.metaKey || e.ctrlKey) || document.querySelector("dialog[open]")) return;
      if (e.key === "=" || e.key === "+") zoomBy(ZOOM_STEP);
      else if (e.key === "-") zoomBy(1 / ZOOM_STEP);
      else if (e.key === "0") fit();
      else return;
      e.preventDefault();
    };
    window.addEventListener("keydown", onKeydown);
    return () => window.removeEventListener("keydown", onKeydown);
  }, [fit, zoomBy]);

  const onDoubleClick = (e: MouseEvent) => {
    if (fitted && scale < 1) zoomTo(1, e);
    else fit();
  };

  return (
    <div
      ref={stageRef}
      className={styles.stage}
      onDoubleClick={onDoubleClick}
      role="img"
      aria-label="Ticket preview"
    >
      <div ref={contentRef} className={styles.content}>
        <Receipt segments={segments} paper={paper} crisp={scale >= 1} />
      </div>

      <div className={styles.zoom} role="group" aria-label="Zoom">
        <button
          className="icon-btn"
          onClick={() => zoomBy(1 / ZOOM_STEP)}
          title={`Zoom out (${MOD}−)`}
          aria-label="Zoom out"
        >
          <ZoomOut size={16} />
        </button>
        <span className={styles.value}>{Math.round(scale * 100)}%</span>
        <button
          className="icon-btn"
          onClick={() => zoomBy(ZOOM_STEP)}
          title={`Zoom in (${MOD}+)`}
          aria-label="Zoom in"
        >
          <ZoomIn size={16} />
        </button>
        <button
          className={`icon-btn ${fitted ? "active" : ""}`}
          onClick={fit}
          title={`Fit to window (${MOD}0)`}
          aria-label="Fit to window"
        >
          <Maximize size={16} />
        </button>
      </div>
    </div>
  );
}
