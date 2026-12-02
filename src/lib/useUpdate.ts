import { useEffect, useState } from "react";
import { api, on, type UpdateState } from "./api";

/** The app update state, kept in sync with the backend (`updater.rs`). */
export function useUpdate(): UpdateState {
  const [state, setState] = useState<UpdateState>({ state: "idle" });

  useEffect(() => {
    let active = true;
    // Subscribe first so no event is missed before the initial state.
    const unlisten = on("update", setState);
    unlisten
      .then(() => api.updateState())
      .then((current) => active && setState(current))
      .catch(() => {});
    return () => {
      active = false;
      void unlisten.then((fn) => fn());
    };
  }, []);

  return state;
}
