import { createRoot } from "react-dom/client";
import { RouterProvider } from "@tanstack/react-router";
import { initDataPersistence } from "./lib/finance/data-service";
import { getRouter } from "./router";
import "./styles.css";

const container = document.getElementById("root");
if (!container) throw new Error("Root element #root not found");

initDataPersistence();
createRoot(container).render(<RouterProvider router={getRouter()} />);
