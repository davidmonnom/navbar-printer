import { X } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { toast } from "sonner";
import type { Paper } from "../api";
import type { Printer } from "../usePrinter";
import styles from "./SettingsDialog.module.css";

interface Props {
  printer: Printer;
  open: boolean;
  onClose: () => void;
}

const PAPERS: { value: Paper; label: string; hint: string }[] = [
  { value: "80mm", label: "80 mm", hint: "Standard receipt" },
  { value: "58mm", label: "58 mm", hint: "Compact receipt" },
];

/** Native modal dialog; the form is mounted fresh from the saved settings on each open. */
export function SettingsDialog({ printer, open, onClose }: Props) {
  const dialogRef = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = dialogRef.current!;
    if (open && !dialog.open) dialog.showModal();
    else if (!open && dialog.open) dialog.close();
  }, [open]);

  return (
    <dialog ref={dialogRef} className={styles.dialog} onClose={onClose}>
      {open && <SettingsForm printer={printer} onClose={onClose} />}
    </dialog>
  );
}

function SettingsForm({ printer, onClose }: Omit<Props, "open">) {
  const [paper, setPaper] = useState<Paper>(printer.config.paper);
  const [port, setPort] = useState(String(printer.config.port));
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const save = async (event: FormEvent) => {
    event.preventDefault();
    setSaving(true);
    try {
      const status = await printer.updateConfig(Number(port), paper);
      setError(status.error);
      if (!status.error) {
        onClose();
        toast.success("Settings saved");
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <form className={styles.form} onSubmit={save}>
      <header>
        <h2>Settings</h2>
        <button type="button" className="icon-btn" onClick={onClose} aria-label="Close">
          <X size={18} />
        </button>
      </header>

      <fieldset>
        <legend>Paper width</legend>
        <div className={styles.choices}>
          {PAPERS.map((option) => (
            <label key={option.value} className={styles.choice}>
              <input
                type="radio"
                name="paper"
                value={option.value}
                checked={paper === option.value}
                onChange={() => setPaper(option.value)}
              />
              <span
                className={`${styles.art} ${option.value === "80mm" ? styles.wide : styles.narrow}`}
              />
              <strong>{option.label}</strong>
              <small>{option.hint}</small>
            </label>
          ))}
        </div>
      </fieldset>

      <div className={styles.field}>
        <label htmlFor="port">Network port</label>
        <input
          id="port"
          type="number"
          min={1}
          max={65535}
          required
          value={port}
          onChange={(e) => setPort(e.currentTarget.value)}
        />
        <small className="muted">Leave it at 8008 unless another app already uses it.</small>
      </div>

      {error && <p className={`small ${styles.error}`}>{error}</p>}

      <footer>
        <button type="button" className="btn" onClick={onClose}>
          Cancel
        </button>
        <button type="submit" className="btn btn-primary" disabled={saving}>
          Save
        </button>
      </footer>
    </form>
  );
}
