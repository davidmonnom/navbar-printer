// Global styles first, so component CSS modules can override them.
import "./styles/theme.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { MainWindow } from "./MainWindow";
import { forwardErrorsToLog } from "./lib/logging";

forwardErrorsToLog("main");

if (navigator.userAgent.includes("Mac")) document.documentElement.classList.add("mac");
createRoot(document.getElementById("app")!).render(
  <StrictMode>
    <MainWindow />
  </StrictMode>,
);
