import { error, warn } from "@tauri-apps/plugin-log";

/**
 * Forward frontend errors to the app log (terminal in dev, log file in
 * release), since webview consoles are not visible otherwise.
 */
export function forwardErrorsToLog(windowName: string) {
  const prefix = `[${windowName}]`;
  const describe = (value: unknown) =>
    value instanceof Error ? `${value.message}\n${value.stack ?? ""}` : String(value);

  window.addEventListener(
    "error",
    (e) => void error(`${prefix} ${describe(e.error ?? e.message)}`),
  );
  window.addEventListener(
    "unhandledrejection",
    (e) => void error(`${prefix} unhandled rejection: ${describe(e.reason)}`),
  );
  for (const [level, log] of [
    ["error", error],
    ["warn", warn],
  ] as const) {
    const original = console[level];
    console[level] = (...args: unknown[]) => {
      original(...args);
      void log(`${prefix} ${args.map(describe).join(" ")}`);
    };
  }
}
