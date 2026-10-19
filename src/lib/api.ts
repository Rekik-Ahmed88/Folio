import { invoke } from "@tauri-apps/api/core";
import type { FinanceSnapshot } from "./finance/types";

/** What the backend returns: a snapshot plus whether it was ever written. */
export type LoadedLedger = FinanceSnapshot & { initialized: boolean };

export function loadData(): Promise<LoadedLedger> {
  return invoke("load_data");
}

export function saveData(snapshot: FinanceSnapshot): Promise<void> {
  return invoke("save_data", { snapshot });
}

export function exportFile(path: string): Promise<string> {
  return invoke("export_file", { path });
}

export function importFile(path: string): Promise<void> {
  return invoke("import_file", { path });
}

/** Renders a pairing code as an SVG QR code. */
export function qrSvg(text: string): Promise<string> {
  return invoke("qr_svg", { text });
}
