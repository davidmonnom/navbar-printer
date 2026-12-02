import type { Job, Status } from "./api";

/** The address to type in the PoS, e.g. `192.168.1.60:8008`. */
export function printerAddress(status: Status): string {
  return `${status.addresses[0] ?? "127.0.0.1"}:${status.port}`;
}

/** Every address the printer can be reached on, best first. */
export function allAddresses(status: Status): string[] {
  return [...status.addresses, "127.0.0.1"].map((host) => `${host}:${status.port}`);
}

export function formatTime(ms: number, now = new Date()): string {
  const date = new Date(ms);
  const time = date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  return date.toDateString() === now.toDateString()
    ? `Today at ${time}`
    : `${date.toLocaleDateString()} at ${time}`;
}

/** Short human label for a job. */
export function jobTitle(job: Job): string {
  if (job.segments.length > 0 && job.segments.every((s) => s.type === "pulse")) {
    return "Cash drawer opened";
  }
  if (!job.success) return "Unreadable ticket";
  return `Ticket #${job.id}`;
}

export function hasImage(job: Job): boolean {
  return job.segments.some((s) => s.type === "image");
}

/** Problems to show the user for this job. */
export function jobProblems(job: Job): string[] {
  return job.success
    ? job.warnings
    : [
        "This ticket could not be read, so the Point of Sale was told printing failed.",
        ...job.warnings,
      ];
}

export type StatusTone = "on" | "off" | "error";

export function statusTone(status: Status): StatusTone {
  if (status.online) return "on";
  return status.error ? "error" : "off";
}
