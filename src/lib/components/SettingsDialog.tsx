import { X } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { toast } from "sonner";
import { getVersion } from "@tauri-apps/api/app";
import { api, type Paper } from "../api";
import { useUpdate } from "../useUpdate";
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

      <OpenAtLogin />
      <Updates printer={printer} />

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

/** Applied right away, like a system setting; not part of the Save button. */
function OpenAtLogin() {
  const [enabled, setEnabled] = useState<boolean>();

  useEffect(() => {
    api.openAtLogin().then(setEnabled, () => setEnabled(false));
  }, []);

  const toggle = async (value: boolean) => {
    setEnabled(value);
    try {
      await api.setOpenAtLogin(value);
    } catch (e) {
      setEnabled(!value);
      toast.error(`Could not change this setting: ${e}`);
    }
  };

  return (
    <label className={styles.toggle}>
      <span>
        <strong>Open at login</strong>
        <small className="muted">Start the printer in the menu bar when you log in.</small>
      </span>
      <input
        type="checkbox"
        role="switch"
        className="switch"
        checked={enabled ?? false}
        disabled={enabled === undefined}
        onChange={(e) => toggle(e.currentTarget.checked)}
      />
    </label>
  );
}

/** Automatic update checks, applied right away like "Open at login". */
function Updates({ printer }: { printer: Printer }) {
  const [enabled, setEnabled] = useState(printer.config.checkUpdates);
  const [version, setVersion] = useState<string>();
  const update = useUpdate();

  useEffect(() => {
    getVersion().then(setVersion, () => {});
  }, []);

  const toggle = async (value: boolean) => {
    setEnabled(value);
    try {
      await api.setCheckUpdates(value);
    } catch (e) {
      setEnabled(!value);
      toast.error(`Could not change this setting: ${e}`);
    }
  };

  return (
    <div className={styles.updates}>
      <label className={styles.toggle}>
        <span>
          <strong>Check for updates automatically</strong>
          <small className="muted">
            {version ? `You have version ${version}.` : "Look for a new version every day."}
          </small>
        </span>
        <input
          type="checkbox"
          role="switch"
          className="switch"
          checked={enabled}
          onChange={(e) => toggle(e.currentTarget.checked)}
        />
      </label>
      <button
        type="button"
        className="btn btn-sm"
        disabled={update.state === "checking" || update.state === "installing"}
        onClick={() => api.checkForUpdates()}
      >
        {update.state === "checking" ? "Checking…" : "Check now"}
      </button>
    </div>
  );
}
