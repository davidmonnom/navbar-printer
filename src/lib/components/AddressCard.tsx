import { Copy } from "lucide-react";
import type { Status } from "../api";
import { copyText } from "../clipboard";
import { allAddresses, statusTone } from "../format";
import styles from "./AddressCard.module.css";
import { StatusDot } from "./StatusDot";

export function AddressCard({ status }: { status: Status }) {
  const [main, ...others] = allAddresses(status);

  return (
    <section className={styles.card}>
      <header>
        <StatusDot tone={statusTone(status)} />
        <h2>Printer address</h2>
      </header>
      <p className="muted small">
        Type this address in your Point of Sale as the printer's IP address.
      </p>

      <button className={styles.address} onClick={() => copyText(main)} title="Click to copy">
        <span>{main}</span>
        <Copy size={16} />
      </button>

      {others.length > 0 && (
        <details>
          <summary>Not working? Try another address</summary>
          <ul>
            {others.map((address) => (
              <li key={address}>
                <button
                  className={`${styles.address} ${styles.small}`}
                  onClick={() => copyText(address)}
                >
                  <span>{address}</span>
                  <Copy size={14} />
                </button>
              </li>
            ))}
          </ul>
        </details>
      )}
    </section>
  );
}
