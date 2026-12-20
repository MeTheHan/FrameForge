import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { HudOverlay } from "./components/HudOverlay";
import "./index.css";

const isHudMode =
  new URLSearchParams(window.location.search).get("view") === "hud";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>{isHudMode ? <HudOverlay /> : <App />}</React.StrictMode>
);
