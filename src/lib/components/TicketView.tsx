import { Code, Download, TriangleAlert } from "lucide-react";
import { toast } from "sonner";
import { api, type Job, type Paper } from "../api";
import { formatTime, hasImage, jobProblems, jobTitle } from "../format";
import { ReceiptViewer } from "./ReceiptViewer";
import styles from "./TicketView.module.css";

export function TicketView({ job, paper }: { job: Job; paper: Paper }) {
  const saveImage = async () => {
    try {
      await api.saveReceiptImage(job.id);
      toast.success("Saved to your Downloads folder");
    } catch (e) {
      toast.error(String(e));
    }
  };

  return (
    <div className={styles.view}>
      <header>
        <div>
          <h1>{jobTitle(job)}</h1>
          <p className="muted small">{formatTime(job.receivedAt)}</p>
        </div>
        {hasImage(job) && (
          <button className="btn" onClick={saveImage}>
            <Download size={16} /> Save image
          </button>
        )}
      </header>

      {jobProblems(job).map((problem) => (
        <div key={problem} className={styles.notice}>
          <TriangleAlert size={16} />
          <span>{problem}</span>
        </div>
      ))}

      <div className={styles.stage}>
        <ReceiptViewer segments={job.segments} paper={paper} />
      </div>

      <details className={styles.details}>
        <summary>
          <Code size={14} /> Technical details
        </summary>
        <pre>{job.xml}</pre>
      </details>
    </div>
  );
}
