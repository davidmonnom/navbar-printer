import { Download, LoaderCircle, TriangleAlert } from "lucide-react";
import { useEffect } from "react";
import { toast } from "sonner";
import { api } from "../api";
import { useUpdate } from "../useUpdate";
import styles from "./UpdateBanner.module.css";

/** Announces a new version in the main window. */
export function UpdateBanner() {
  const update = useUpdate();

  // One-off answers to "Check for Updates…".
  useEffect(() => {
    if (update.state === "upToDate") toast.success("Navbar Printer is up to date");
  }, [update]);

  switch (update.state) {
    case "available":
      return (
        <div className={styles.banner} role="status">
          <Download size={18} />
          <span>
            <strong>Version {update.version} is available.</strong> The printer restarts in a few
            seconds once installed.
          </span>
          <button className="btn btn-sm btn-primary" onClick={() => api.installUpdate()}>
            Install and restart
          </button>
        </div>
      );
    case "installing":
      return (
        <div className={styles.banner} role="status">
          <LoaderCircle size={18} className={styles.spin} />
          <span>Installing the update… The app will restart by itself.</span>
        </div>
      );
    case "failed":
      return (
        <div className={`${styles.banner} ${styles.failed}`} role="alert">
          <TriangleAlert size={18} />
          <span>{update.message}</span>
          <button className="btn btn-sm" onClick={() => api.checkForUpdates()}>
            Try again
          </button>
        </div>
      );
    default:
      return null;
  }
}
