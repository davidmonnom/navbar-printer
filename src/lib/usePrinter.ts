import { useCallback, useEffect, useState } from "react";
import { api, on, type Config, type Fault, type Job, type Paper, type Status } from "./api";

/** Must match `CAPACITY` in `src-tauri/src/jobs.rs`. */
const MAX_JOBS = 100;

const INITIAL_CONFIG: Config = { port: 8008, paper: "80mm", online: true, checkUpdates: true };
const INITIAL_STATUS: Status = {
  online: false,
  port: 8008,
  error: null,
  addresses: [],
  simulation: null,
};

export interface Printer {
  config: Config;
  status: Status;
  /** Oldest first. */
  jobs: Job[];
  last: Job | undefined;
  /** False until the first snapshot has loaded. */
  ready: boolean;
  setOnline: (online: boolean) => Promise<void>;
  /** Rejects with a user-facing message when the settings are invalid. */
  updateConfig: (port: number, paper: Paper) => Promise<Status>;
  clear: () => Promise<void>;
  /** Simulate a printer fault, or stop with `null`. */
  simulate: (fault: Fault | null) => Promise<void>;
}

/** Mirror of the backend printer state, kept in sync through events. */
export function usePrinter(): Printer {
  const [config, setConfig] = useState(INITIAL_CONFIG);
  const [status, setStatus] = useState(INITIAL_STATUS);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [ready, setReady] = useState(false);

  useEffect(() => {
    let active = true;
    // Subscribe first so no event is missed between snapshot and listen.
    const subscriptions = Promise.all([
      on("status", setStatus),
      on("config", setConfig),
      on("job", (job) => setJobs((jobs) => [...jobs, job].slice(-MAX_JOBS))),
      on("cleared", () => setJobs([])),
    ]);
    subscriptions
      .then(() => api.snapshot())
      .then((snapshot) => {
        if (!active) return;
        setConfig(snapshot.config);
        setStatus(snapshot.status);
        setJobs(snapshot.jobs);
        setReady(true);
      });
    return () => {
      active = false;
      void subscriptions.then((unlisten) => unlisten.forEach((fn) => fn()));
    };
  }, []);

  const setOnline = useCallback(async (online: boolean) => {
    setStatus(await api.setOnline(online));
    setConfig((config) => ({ ...config, online }));
  }, []);

  const updateConfig = useCallback(async (port: number, paper: Paper) => {
    const status = await api.updateConfig(port, paper);
    setStatus(status);
    setConfig((config) => ({ ...config, port, paper }));
    return status;
  }, []);

  const clear = useCallback(() => api.clearJobs(), []);

  const simulate = useCallback(async (fault: Fault | null) => {
    setStatus(await api.setSimulation(fault));
  }, []);

  return {
    config,
    status,
    jobs,
    last: jobs.at(-1),
    ready,
    setOnline,
    updateConfig,
    clear,
    simulate,
  };
}
