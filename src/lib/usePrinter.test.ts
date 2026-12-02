import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { Job, Snapshot, Status } from "./api";
import { usePrinter } from "./usePrinter";

const status: Status = {
  online: true,
  port: 8008,
  error: null,
  addresses: ["192.168.1.5"],
  simulation: null,
};

const job = (id: number): Job => ({
  id,
  receivedAt: 0,
  path: "/cgi-bin/epos/service.cgi",
  success: true,
  code: "",
  simulated: null,
  segments: [{ type: "cut" }],
  warnings: [],
  xml: "",
});

/** Fake backend answering the commands used by the hook. */
function mockBackend(jobs: Job[] = []) {
  const snapshot: Snapshot = {
    config: { port: 8008, paper: "58mm", online: true, checkUpdates: true },
    status,
    jobs,
  };
  mockIPC(
    (cmd, args) => {
      switch (cmd) {
        case "get_snapshot":
          return snapshot;
        case "set_online":
          return { ...status, online: (args as { online: boolean }).online };
        case "set_simulation":
          return { ...status, simulation: (args as { fault: Status["simulation"] }).fault };
      }
    },
    { shouldMockEvents: true },
  );
}

afterEach(clearMocks);

describe("usePrinter", () => {
  it("loads the snapshot", async () => {
    mockBackend([job(1)]);
    const { result } = renderHook(() => usePrinter());
    await waitFor(() => expect(result.current.ready).toBe(true));
    expect(result.current.config.paper).toBe("58mm");
    expect(result.current.last?.id).toBe(1);
  });

  it("follows job and cleared events", async () => {
    mockBackend();
    const { result } = renderHook(() => usePrinter());
    await waitFor(() => expect(result.current.ready).toBe(true));

    await act(() => emit("job", job(7)));
    expect(result.current.jobs.map((j) => j.id)).toEqual([7]);

    await act(() => emit("cleared"));
    expect(result.current.jobs).toEqual([]);
  });

  it("switches the printer off", async () => {
    mockBackend();
    const { result } = renderHook(() => usePrinter());
    await waitFor(() => expect(result.current.ready).toBe(true));

    await act(() => result.current.setOnline(false));
    expect(result.current.status.online).toBe(false);
    expect(result.current.config.online).toBe(false);
  });

  it("starts and stops a simulation", async () => {
    mockBackend();
    const { result } = renderHook(() => usePrinter());
    await waitFor(() => expect(result.current.ready).toBe(true));

    await act(() => result.current.simulate("paperEnd"));
    expect(result.current.status.simulation).toBe("paperEnd");
    await act(() => result.current.simulate(null));
    expect(result.current.status.simulation).toBeNull();
  });
});
