import { toast } from "sonner";
import type { Printer } from "../usePrinter";
import styles from "./PowerSwitch.module.css";

export function PowerSwitch({ printer }: { printer: Printer }) {
  const { status } = printer;
  const subtitle = status.online
    ? "Ready to print"
    : status.error
      ? "Could not start"
      : "Not receiving tickets";

  const toggle = async (online: boolean) => {
    try {
      await printer.setOnline(online);
    } catch (e) {
      toast.error(String(e));
    }
  };

  return (
    <label className={styles.power} title="Turn the printer on or off">
      <span className={styles.label}>
        <strong>{status.online ? "Printer on" : "Printer off"}</strong>
        <small>{subtitle}</small>
      </span>
      <input
        type="checkbox"
        role="switch"
        className={styles.switch}
        checked={status.online}
        onChange={(e) => toggle(e.currentTarget.checked)}
      />
    </label>
  );
}
