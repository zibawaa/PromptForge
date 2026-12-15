import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { MiniHud } from "./components/MiniHud";
import "./index.css";

const isHudMode =
  typeof window !== "undefined" &&
  new URLSearchParams(window.location.search).get("mode") === "hud";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {isHudMode ? <MiniHud /> : <App />}
  </React.StrictMode>
);
