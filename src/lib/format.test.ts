import { describe, expect, it } from "vitest";
import type { Job, Status } from "./api";
import {
  allAddresses,
  formatTime,
  jobProblems,
  jobTitle,
  printerAddress,
  statusTone,
} from "./format";

const status = (addresses: string[]): Status => ({
  online: true,
  port: 8008,
  error: null,
  addresses,
  simulation: null,
});

const job = (overrides: Partial<Job> = {}): Job => ({
  id: 3,
  receivedAt: 0,
  path: "/cgi-bin/epos/service.cgi",
  success: true,
  code: "",
  simulated: null,
  segments: [{ type: "cut" }],
  warnings: [],
  xml: "",
  ...overrides,
});

describe("addresses", () => {
  it("uses the first LAN address", () => {
    expect(printerAddress(status(["192.168.1.5", "10.0.0.1"]))).toBe("192.168.1.5:8008");
  });

  it("falls back to localhost", () => {
    expect(printerAddress(status([]))).toBe("127.0.0.1:8008");
    expect(allAddresses(status(["10.0.0.1"]))).toEqual(["10.0.0.1:8008", "127.0.0.1:8008"]);
  });
});

describe("jobTitle", () => {
  it("names regular tickets by id", () => {
    expect(jobTitle(job())).toBe("Ticket #3");
  });

  it("recognizes cash drawer kicks", () => {
    expect(jobTitle(job({ segments: [{ type: "pulse" }] }))).toBe("Cash drawer opened");
  });

  it("flags rejected tickets", () => {
    expect(jobTitle(job({ success: false }))).toBe("Unreadable ticket");
    expect(jobProblems(job({ success: false, warnings: ["x"] }))).toHaveLength(2);
  });
});

describe("formatTime", () => {
  it("says today for same-day jobs", () => {
    const now = new Date(2026, 0, 2, 15, 0);
    expect(formatTime(new Date(2026, 0, 2, 9, 30).getTime(), now)).toMatch(/^Today at /);
    expect(formatTime(new Date(2026, 0, 1, 9, 30).getTime(), now)).not.toMatch(/^Today/);
  });
});

describe("simulated faults", () => {
  it("explains why a ticket was refused", () => {
    const refused = job({ success: false, code: "EPTR_REC_EMPTY", simulated: "paperEnd" });
    expect(jobTitle(refused)).toBe("Ticket #3");
    expect(jobProblems(refused)[0]).toContain("Out of paper");
    expect(jobProblems(refused)[0]).toContain("EPTR_REC_EMPTY");
  });

  it("shows a simulating status", () => {
    expect(statusTone({ ...status([]), simulation: "slow" })).toBe("simulating");
    expect(statusTone({ ...status([]), online: false, simulation: "slow" })).toBe("off");
  });
});
