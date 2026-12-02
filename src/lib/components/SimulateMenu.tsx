import { Check, FlaskConical } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import type { Fault } from "../api";
import { FAULT_IDS, FAULTS } from "../format";
import type { Printer } from "../usePrinter";
import styles from "./SimulateMenu.module.css";

const OPTIONS: { fault: Fault | null; label: string; effect: string }[] = [
  { fault: null, label: "Working normally", effect: "Tickets print as usual." },
  ...FAULT_IDS.map((fault) => ({ fault, ...FAULTS[fault] })),
];

/** Topbar menu to make the printer answer like a real one in trouble. */
export function SimulateMenu({ printer }: { printer: Printer }) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const active = printer.status.simulation;

  // Close on a click outside or Escape, like a native menu.
  useEffect(() => {
    if (!open) return;
    const onPointer = (e: PointerEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    document.addEventListener("pointerdown", onPointer);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("pointerdown", onPointer);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  const pick = async (fault: Fault | null) => {
    setOpen(false);
    try {
      await printer.simulate(fault);
    } catch (e) {
      toast.error(String(e));
    }
  };

  return (
    <div ref={rootRef} className={styles.root}>
      <button
        className={`btn btn-sm ${active ? styles.active : ""}`}
        onClick={() => setOpen((o) => !o)}
        aria-haspopup="menu"
        aria-expanded={open}
        title="Make the printer behave like a real one in trouble"
      >
        <FlaskConical size={15} />
        {active ? FAULTS[active].label : "Simulate"}
      </button>

      {open && (
        <div className={styles.menu} role="menu">
          <p className={styles.intro}>
            Check how your Point of Sale reacts when the printer has a problem.
          </p>
          {OPTIONS.map((option) => (
            <button
              key={option.fault ?? "none"}
              role="menuitemradio"
              aria-checked={option.fault === active}
              className={styles.item}
              onClick={() => pick(option.fault)}
            >
              <span className={styles.check}>{option.fault === active && <Check size={15} />}</span>
              <span className={styles.text}>
                <strong>{option.label}</strong>
                <small>{option.effect}</small>
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
