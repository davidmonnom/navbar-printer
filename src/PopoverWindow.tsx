import { Download, Power } from "lucide-react";
import { useEffect, useRef } from "react";
import styles from "./PopoverWindow.module.css";
import { api } from "./lib/api";
import { Receipt } from "./lib/components/Receipt";
import { StatusDot } from "./lib/components/StatusDot";
import { FAULTS, formatTime, hasImage, jobTitle, printerAddress, statusTone } from "./lib/format";
import { paperWidth } from "./lib/receipt/layout";
import { useElementWidth } from "./lib/useElementWidth";
import { usePrinter } from "./lib/usePrinter";

/** Horizontal padding of the ticket area, in px. */
const BODY_PADDING = 24;

/** Tray popover: the last printed ticket at a glance. */
export function PopoverWindow() {
  const { last, status, config, ready } = usePrinter();
  const bodyRef = useRef<HTMLDivElement>(null);
  const bodyWidth = useElementWidth(bodyRef);
  const zoom = Math.min(1, (bodyWidth - BODY_PADDING) / paperWidth(config.paper));

  // Start at the top of each new ticket.
  useEffect(() => {
    bodyRef.current?.scrollTo({ top: 0 });
  }, [last?.id]);

  const statusText = status.online
    ? status.simulation
      ? `Simulating: ${FAULTS[status.simulation].label}`
      : printerAddress(status)
    : status.error
      ? "Could not start"
      : "Printer off";

  return (
    <div className={styles.pop}>
      <header>
        <div>
          <strong>{last ? jobTitle(last) : "Last ticket"}</strong>
          {last && <small className="muted">{formatTime(last.receivedAt)}</small>}
        </div>
        {last && hasImage(last) && (
          <button
            className="icon-btn"
            onClick={() => api.saveReceiptImage(last.id)}
            title="Save image to Downloads"
            aria-label="Save image"
          >
            <Download size={18} />
          </button>
        )}
      </header>

      <div ref={bodyRef} className={styles.body}>
        {last ? (
          <div style={{ zoom }}>
            <Receipt segments={last.segments} paper={config.paper} />
          </div>
        ) : (
          ready && (
            <div className={styles.empty}>
              <img className={styles.icon} src="/app-icon.svg" alt="" width={64} height={64} />
              <strong>Nothing printed yet</strong>
              <small className="muted">Your next ticket will pop up right here.</small>
            </div>
          )
        )}
      </div>

      <footer>
        <span className={styles.status}>
          <StatusDot tone={statusTone(status)} />
          {statusText}
        </span>
        <div className={styles.actions}>
          <button className="btn btn-sm btn-primary" onClick={api.openMainWindow}>
            Open app
          </button>
          <button
            className="icon-btn"
            onClick={api.quitApp}
            title="Quit Navbar Printer"
            aria-label="Quit"
          >
            <Power size={18} />
          </button>
        </div>
      </footer>
    </div>
  );
}
