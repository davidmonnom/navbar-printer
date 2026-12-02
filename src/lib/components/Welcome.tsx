import styles from "./Welcome.module.css";

/** Empty state of the main window: how to connect the Point of Sale. */
export function Welcome({ address }: { address: string }) {
  const steps = [
    {
      title: "Open your Point of Sale settings",
      detail: "In Odoo: Point of Sale › Configuration › Settings › ePos Printer.",
    },
    { title: "Enter the printer address", detail: `Type ${address} as the printer's IP address.` },
    {
      title: "Print a ticket",
      detail: "Try it from the Point of Sale: it appears here instantly.",
    },
  ];

  return (
    <div className={styles.welcome}>
      <img className={styles.art} src="/app-icon.svg" alt="" width={96} height={96} />
      <h1>Ready to receive your tickets</h1>
      <p className="muted">
        This app acts like a receipt printer for your Point of Sale. Connect it in three easy steps,
        and every ticket will show up right here.
      </p>
      <ol>
        {steps.map((step, i) => (
          <li key={step.title}>
            <span className={styles.num}>{i + 1}</span>
            <div>
              <strong>{step.title}</strong>
              <small>{step.detail}</small>
            </div>
          </li>
        ))}
      </ol>
    </div>
  );
}
