import type { StatusTone } from "../format";
import styles from "./StatusDot.module.css";

export function StatusDot({ tone }: { tone: StatusTone }) {
  return <span className={`${styles.dot} ${styles[tone]}`} aria-hidden="true" />;
}
