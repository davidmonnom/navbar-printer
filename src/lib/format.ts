import type { Fault, Job, Status } from "./api";

/**
 * Simulated printer faults: what each one makes the printer answer.
 * Labels mirror `Fault::label` in `src-tauri/src/printer/simulation.rs`.
 */
export const FAULTS: Record<Fault, { label: string; effect: string }> = {
  paperEnd: {
    label: "Out of paper",
    effect: "Tickets are refused with the error EPTR_REC_EMPTY.",
  },
  coverOpen: {
    label: "Cover open",
    effect: "Tickets are refused with the error EPTR_COVER_OPEN.",
  },
  cutterError: {
    label: "Paper cutter jammed",
    effect: "Tickets are refused with the error EPTR_CUTTER.",
  },
  offline: {
    label: "Printer offline",
    effect: "The printer answers after a few seconds with the error EX_TIMEOUT.",
  },
  wrongDeviceId: {
    label: "Wrong device ID",
    effect: "Tickets are refused with the error DeviceNotFound.",
  },
  slow: {
    label: "Slow printing",
    effect: "Tickets print, but the answer takes 5 seconds.",
  },
};

export const FAULT_IDS = Object.keys(FAULTS) as Fault[];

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
  if (!job.success && !job.simulated) return "Unreadable ticket";
  return `Ticket #${job.id}`;
}

export function hasImage(job: Job): boolean {
  return job.segments.some((s) => s.type === "image");
}

/** Problems to show the user for this job. */
export function jobProblems(job: Job): string[] {
  if (job.success) return job.warnings;
  const reason = job.simulated
    ? `Not printed: you were simulating “${FAULTS[job.simulated].label}”. The Point of Sale received the error ${job.code}.`
    : "This ticket could not be read, so the Point of Sale was told printing failed.";
  return [reason, ...job.warnings];
}

export type StatusTone = "on" | "off" | "error" | "simulating";

export function statusTone(status: Status): StatusTone {
  if (status.online) return status.simulation ? "simulating" : "on";
  return status.error ? "error" : "off";
}
