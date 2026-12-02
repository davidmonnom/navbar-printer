import { Coins, ReceiptText, TriangleAlert } from "lucide-react";
import type { Job } from "../api";
import { formatTime, jobProblems, jobTitle } from "../format";
import styles from "./TicketList.module.css";

interface Props {
  /** Oldest first; shown newest first. */
  jobs: Job[];
  selectedId: number | undefined;
  onSelect: (id: number) => void;
  onClear: () => void;
}

export function TicketList({ jobs, selectedId, onSelect, onClear }: Props) {
  return (
    <section className={styles.tickets}>
      <header>
        <h2>Tickets {jobs.length > 0 && <span className={styles.count}>{jobs.length}</span>}</h2>
        {jobs.length > 0 && (
          <button
            className={styles.clear}
            onClick={onClear}
            title="Remove all tickets from the list"
          >
            Clear all
          </button>
        )}
      </header>

      {jobs.length === 0 ? (
        <p className={`muted small ${styles.empty}`}>Printed tickets will show up here.</p>
      ) : (
        <ul>
          {jobs.toReversed().map((job) => (
            <li key={job.id}>
              <button
                className={`${styles.item} ${job.id === selectedId ? styles.selected : ""}`}
                onClick={() => onSelect(job.id)}
              >
                <Thumbnail job={job} />
                <span className={styles.text}>
                  <strong>{jobTitle(job)}</strong>
                  <small>{formatTime(job.receivedAt)}</small>
                </span>
                {jobProblems(job).length > 0 && (
                  <span className={styles.warn} title="This ticket has a problem">
                    <TriangleAlert size={16} />
                  </span>
                )}
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function Thumbnail({ job }: { job: Job }) {
  const image = job.segments.findLast((s) => s.type === "image");
  const isDrawer = job.segments.every((s) => s.type === "pulse");
  return (
    <span className={styles.thumb}>
      {image?.type === "image" ? (
        <img src={image.png} alt="" />
      ) : isDrawer ? (
        <Coins size={18} />
      ) : (
        <ReceiptText size={18} />
      )}
    </span>
  );
}
