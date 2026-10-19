import { invoke } from "@tauri-apps/api/core";
import {
  financeSnapshot,
  sortTransactions,
  useFinanceStore,
} from "./finance/store";
import type { FinanceSnapshot } from "./finance/types";

/**
 * P2P, end-to-end encrypted sync.
 *
 * The Rust side (`src-tauri/src/sync.rs`) is transport only: it pairs the
 * two devices (Noise handshake keyed by the pairing code, so the channel is
 * encrypted and authenticated end to end) and exchanges one snapshot in each
 * direction. This module owns the data side: building the local snapshot,
 * merging the peer's snapshot into it, and reloading the store — the store's
 * persistence subscription then writes the merged result back to disk.
 *
 * Merge policy: union by id. Entries that exist on only one device are
 * added; on conflicts (same id edited on both) the local device wins, and
 * deletes are not propagated (no tombstones), so a merge never destroys
 * data on either side.
 */

const HOST_TIMEOUT_MS = 120_000;

export type SyncStats = { added: number };

function localSnapshotJson(): string {
  return JSON.stringify(financeSnapshot(useFinanceStore.getState()));
}

function unionById<T extends { id: string }>(local: T[], remote: T[]): [T[], number] {
  const seen = new Set(local.map((item) => item.id));
  const added = remote.filter((item) => !seen.has(item.id));
  return [local.concat(added), added.length];
}

export function mergeSnapshots(
  local: FinanceSnapshot,
  remote: FinanceSnapshot,
): { snapshot: FinanceSnapshot; added: number } {
  const [transactions, txAdded] = unionById(local.transactions, remote.transactions);
  const [accounts, accAdded] = unionById(local.accounts, remote.accounts);
  const [goals, goalAdded] = unionById(local.goals, remote.goals);

  const categories = new Set(local.budgets.map((b) => b.category));
  const extraBudgets = remote.budgets.filter((b) => !categories.has(b.category));

  return {
    snapshot: {
      transactions: sortTransactions(transactions),
      budgets: [...local.budgets, ...extraBudgets],
      // Keep this device's setting; adopt the peer's only if unset here.
      startingBalance: local.startingBalance || remote.startingBalance,
      goals,
      accounts,
    },
    added: txAdded + accAdded + goalAdded + extraBudgets.length,
  };
}

function applyRemote(remoteJson: string): SyncStats {
  const remote = JSON.parse(remoteJson) as FinanceSnapshot;
  const local = financeSnapshot(useFinanceStore.getState());
  const { snapshot, added } = mergeSnapshots(local, remote);
  useFinanceStore.getState().hydrateData(snapshot);
  return { added };
}

// ── Hosting (the device that shows the code) ────────────────────────────────

/** Binds a listener and returns the pairing code to show the peer. */
export function startHosting(): Promise<string> {
  return invoke("sync_host_open");
}

/** Waits for one peer, exchanges snapshots, and merges the result. */
export async function finishHosting(): Promise<SyncStats> {
  const remote = await invoke<string>("sync_host_wait", {
    payload: localSnapshotJson(),
    timeout: HOST_TIMEOUT_MS,
  });
  return applyRemote(remote);
}

/** Cancels hosting: drops the listener and wakes a waiting `finishHosting`. */
export function cancelHosting(): void {
  void invoke("sync_host_cancel");
}

// ── Joining (the device that enters the code) ───────────────────────────────

export async function connectWithCode(code: string): Promise<SyncStats> {
  const normalized = normalizeCode(code);
  if (!normalized) {
    throw new Error("Enter the 8-character pairing code");
  }
  const remote = await invoke<string>("sync_connect", {
    code: normalized,
    payload: localSnapshotJson(),
  });
  return applyRemote(remote);
}

const CODE_PATTERN = /^[0-9ABCDEFGHJKMNPQRSTVWXYZ]{8}$/;

/**
 * Canonicalizes a pairing code: strips formatting, uppercases, and maps
 * easily misread letters (`I`/`L` → `1`, `O` → `0` — the alphabet itself
 * never contains them). Returns null unless the result is a valid code, so
 * `K7M2-QP4X`, `k7m2qp4x` and a wrapped paste all work.
 */
export function normalizeCode(raw: string): string | null {
  const mapped = raw
    .toUpperCase()
    .replace(/[^A-Z0-9]/g, "")
    .replace(/[IL]/g, "1")
    .replace(/O/g, "0");
  return CODE_PATTERN.test(mapped) ? mapped : null;
}

/** `K7M2QP4X` → `K7M2-QP4X`, for display and for the input while typing. */
export function formatCode(raw: string): string {
  const compact = raw.toUpperCase().replace(/[^A-Z0-9]/g, "").slice(0, 8);
  return compact.length > 4 ? `${compact.slice(0, 4)}-${compact.slice(4)}` : compact;
}

/** True when the text can be submitted as a pairing code. */
export function isPairingCode(raw: string): boolean {
  return normalizeCode(raw) !== null;
}

/** Normalizes errors thrown by invoke (plain strings or Errors) for display. */
export function syncErrorMessage(error: unknown): string {
  if (typeof error === "string" && error) return error;
  if (error instanceof Error && error.message) return error.message;
  return "Sync failed";
}
