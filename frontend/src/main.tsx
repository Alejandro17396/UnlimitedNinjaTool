import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { RuntimeStatusHelp } from "./status-help/runtime";
import { initializeLocale } from "./i18n";
import "./style.css";
initializeLocale();
ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <RuntimeStatusHelp>
      <App />
    </RuntimeStatusHelp>
  </React.StrictMode>,
);
