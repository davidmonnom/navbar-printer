// Global styles first, so component CSS modules can override them.
import "./styles/theme.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { forwardErrorsToLog } from "./lib/logging";
import { PopoverWindow } from "./PopoverWindow";

forwardErrorsToLog("popover");

createRoot(document.getElementById("app")!).render(
  <StrictMode>
    <PopoverWindow />
  </StrictMode>,
);
