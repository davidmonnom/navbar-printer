import { FlaskConical, Settings, TriangleAlert } from "lucide-react";
import { useState } from "react";
import { Toaster } from "sonner";
import styles from "./MainWindow.module.css";
import { AddressCard } from "./lib/components/AddressCard";
import { PowerSwitch } from "./lib/components/PowerSwitch";
import { SettingsDialog } from "./lib/components/SettingsDialog";
import { SimulateMenu } from "./lib/components/SimulateMenu";
import { TicketList } from "./lib/components/TicketList";
import { TicketView } from "./lib/components/TicketView";
import { UpdateBanner } from "./lib/components/UpdateBanner";
import { Welcome } from "./lib/components/Welcome";
import { FAULTS, printerAddress } from "./lib/format";
import { usePrinter } from "./lib/usePrinter";

/** Main window. */
export function MainWindow() {
  const printer = usePrinter();
  const [settingsOpen, setSettingsOpen] = useState(false);

  // Follow the newest ticket; the user can pick another one meanwhile.
  const lastId = printer.last?.id;
  const [picked, setPicked] = useState<number>();
  const [seenLastId, setSeenLastId] = useState(lastId);
  if (lastId !== seenLastId) {
    setSeenLastId(lastId);
    setPicked(undefined);
  }
  const selected = printer.jobs.find((job) => job.id === picked) ?? printer.last;

  return (
    <>
      <Toaster position="bottom-center" theme="system" />

      <header className={styles.topbar} data-tauri-drag-region>
        <div className={styles.brand} data-tauri-drag-region>
          <img src="/app-icon.svg" alt="" width={30} height={30} />
          <span data-tauri-drag-region>Navbar Printer</span>
        </div>
        <div className={styles.actions}>
          <SimulateMenu printer={printer} />
          <PowerSwitch printer={printer} />
          <button
            className="icon-btn"
            onClick={() => setSettingsOpen(true)}
            title="Settings"
            aria-label="Settings"
          >
            <Settings size={18} />
          </button>
        </div>
      </header>

      <UpdateBanner />

      {printer.status.error && (
        <div className={styles.banner} role="alert">
          <TriangleAlert size={18} />
          <span>{printer.status.error}</span>
          <button className="btn btn-sm" onClick={() => setSettingsOpen(true)}>
            Open settings
          </button>
        </div>
      )}

      {printer.status.simulation && (
        <div className={`${styles.banner} ${styles.simulating}`} role="status">
          <FlaskConical size={18} />
          <span>
            Simulating “{FAULTS[printer.status.simulation].label}”.{" "}
            {FAULTS[printer.status.simulation].effect}
          </span>
          <button className="btn btn-sm" onClick={() => printer.simulate(null)}>
            Stop simulation
          </button>
        </div>
      )}

      <div className={styles.layout}>
        <aside>
          <AddressCard status={printer.status} />
          <TicketList
            jobs={printer.jobs}
            selectedId={selected?.id}
            onSelect={setPicked}
            onClear={printer.clear}
          />
        </aside>

        <main>
          {selected ? (
            <TicketView job={selected} paper={printer.config.paper} />
          ) : (
            printer.ready && <Welcome address={printerAddress(printer.status)} />
          )}
        </main>
      </div>

      <SettingsDialog
        printer={printer}
        open={settingsOpen}
        onClose={() => setSettingsOpen(false)}
      />
    </>
  );
}
