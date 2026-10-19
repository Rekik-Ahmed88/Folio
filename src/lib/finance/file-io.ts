import { open, save } from "@tauri-apps/plugin-dialog";
import { readTextFile } from "@tauri-apps/plugin-fs";
import { exportFile, importFile } from "@/lib/api";

/**
 * Opens a native save dialog and writes the ledger to the chosen path
 * via the Rust backend. Resolves to `false` when the user cancels.
 */
export async function saveLedger(filename: string): Promise<boolean> {
  const path = await save({
    defaultPath: filename,
    filters: [{ name: "JSON", extensions: ["json"] }],
  });
  if (!path) return false;
  await exportFile(path);
  return true;
}

/**
 * Opens a native file dialog and imports the ledger from the chosen path
 * via the Rust backend. Resolves to `false` when the user cancels.
 */
export async function importLedger(): Promise<boolean> {
  const path = await open({
    filters: [{ name: "JSON", extensions: ["json"] }],
  });
  if (!path) return false;
  await importFile(path);
  return true;
}

/**
 * Opens a native file dialog and returns the file content as a string.
 * Used for CSV transaction import (not ledger persistence).
 * Resolves to `null` when the user cancels.
 */
export async function pickCsvFile(): Promise<string | null> {
  const path = await open({
    filters: [{ name: "CSV", extensions: ["csv"] }],
  });
  if (!path) return null;
  return readTextFile(path);
}
