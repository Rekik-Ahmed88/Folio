import { loadData, saveData } from "@/lib/api";
import { financeSnapshot, useFinanceStore } from "./store";

const SAVE_DELAY_MS = 250;

/**
 * Loads the ledger from the Rust backend (SQLite) on startup and keeps it
 * in sync: store changes are written back to the database, debounced so a
 * burst of edits (typing, slider drags) results in a single write.
 */
export function initDataPersistence(): void {
  void loadData()
    .then((data) => {
      const store = useFinanceStore.getState();
      if (data.initialized) {
        // A database that has been written before is the source of truth.
        store.hydrateData(data);
        store.generateRecurring();
      }
      // Fresh install: keep the in-memory demo seeds. The first change
      // persists them and marks the database initialized.
    })
    .catch((error) => console.error("Folio: failed to load ledger", error));

  let timer: ReturnType<typeof setTimeout> | undefined;
  let pending: ReturnType<typeof financeSnapshot> | undefined;

  const flush = () => {
    if (pending === undefined) return;
    const snapshot = pending;
    pending = undefined;
    void saveData(snapshot).catch((error) =>
      console.error("Folio: failed to save ledger", error),
    );
  };

  useFinanceStore.subscribe((state) => {
    pending = financeSnapshot(state);
    clearTimeout(timer);
    timer = setTimeout(flush, SAVE_DELAY_MS);
  });

  // Don't lose the last edits if the window closes inside the debounce window.
  window.addEventListener("beforeunload", flush);
}
