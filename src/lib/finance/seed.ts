import { DEFAULT_BUDGETS } from "./categories";
import { currentMonthKey, shiftMonth } from "./format";
import type { Account, Budget, Goal, Transaction } from "./types";

export const SEED_STARTING_BALANCE = 18640;

export const SEED_ACCOUNTS: Account[] = [
  { id: "acc-main", name: "Main", type: "checking" },
];

export const SEED_GOALS: Goal[] = [
  { id: "goal-emergency", name: "Emergency fund", targetAmount: 10000, currentAmount: 3200 },
  { id: "goal-vacation", name: "Vacation", targetAmount: 5000, currentAmount: 1800, deadline: "2026-08-01" },
];

export const SEED_BUDGETS: Budget[] = DEFAULT_BUDGETS.map((b) => ({ ...b }));

/**
 * A realistic month of activity. `note` receives the month name so payroll and
 * rent read naturally ("October payroll", "Rent — October").
 */
const MONTHLY_TEMPLATE: Array<{
  day: number;
  type: Transaction["type"];
  category: Transaction["category"];
  amount: number;
  note: (month: string) => string;
}> = [
  { day: 1, type: "income", category: "salary", amount: 7400, note: (m) => `${m} payroll` },
  { day: 1, type: "expense", category: "housing", amount: 2150, note: (m) => `Rent — ${m}` },
  { day: 1, type: "expense", category: "utilities", amount: 79, note: () => "Fiber internet" },
  { day: 2, type: "expense", category: "utilities", amount: 64.2, note: () => "Electric" },
  { day: 3, type: "expense", category: "transport", amount: 96, note: () => "Transit pass" },
  { day: 4, type: "expense", category: "groceries", amount: 142.8, note: () => "Weekly shop" },
  { day: 6, type: "expense", category: "dining", amount: 47.2, note: () => "Dinner" },
  { day: 8, type: "expense", category: "shopping", amount: 188, note: () => "Fall jacket" },
  { day: 11, type: "expense", category: "groceries", amount: 92.75, note: () => "Market on 5th" },
  { day: 12, type: "expense", category: "health", amount: 18.5, note: () => "Pharmacy" },
  { day: 14, type: "expense", category: "entertainment", amount: 64, note: () => "Theatre tickets" },
  { day: 16, type: "expense", category: "dining", amount: 112, note: () => "Birthday dinner" },
  { day: 18, type: "expense", category: "groceries", amount: 108.4, note: () => "Weekly shop" },
  { day: 20, type: "expense", category: "subscriptions", amount: 15.99, note: () => "Netflix" },
  { day: 20, type: "expense", category: "subscriptions", amount: 11.99, note: () => "Spotify" },
  { day: 20, type: "expense", category: "subscriptions", amount: 2.99, note: () => "iCloud" },
  { day: 22, type: "expense", category: "dining", amount: 31.8, note: () => "Lunch" },
  { day: 24, type: "expense", category: "other-expense", amount: 40, note: () => "Gift" },
  { day: 26, type: "expense", category: "groceries", amount: 84.2, note: () => "Corner grocer" },
  { day: 28, type: "income", category: "freelance", amount: 1200, note: () => "Freelance" },
  { day: 30, type: "expense", category: "dining", amount: 22.4, note: () => "Coffee" },
];

function monthName(monthKey: string): string {
  const [year, month] = monthKey.split("-").map(Number);
  return new Date(year, month - 1, 1).toLocaleString("en-US", { month: "long" });
}

function dateIn(monthKey: string, day: number): string {
  return `${monthKey}-${String(day).padStart(2, "0")}`;
}

/** Newest-first, matching the store's sort so the demo reads like a live ledger. */
function sortDesc(list: Transaction[]): Transaction[] {
  return [...list].sort((a, b) =>
    a.date === b.date ? b.id.localeCompare(a.id) : a.date < b.date ? 1 : -1,
  );
}

/**
 * Builds the demo ledger relative to `now`: the current month filled up to
 * today, plus two complete prior months. Regenerating on restore keeps the
 * "current month" from looking half-empty whenever the demo is reloaded.
 */
export function buildSeedTransactions(now: Date = new Date()): Transaction[] {
  const currentKey = currentMonthKey(now);
  const today = now.getDate();
  const txs: Transaction[] = [];
  for (let offset = -2; offset <= 0; offset++) {
    const monthKey = offset === 0 ? currentKey : shiftMonth(currentKey, offset);
    const month = monthName(monthKey);
    for (const t of MONTHLY_TEMPLATE) {
      if (offset === 0 && t.day > today) continue;
      txs.push({
        id: `${monthKey}-${t.category}-${t.day}-${t.amount}`,
        date: dateIn(monthKey, t.day),
        type: t.type,
        category: t.category,
        amount: t.amount,
        note: t.note(month),
        accountId: "acc-main",
      });
    }
  }
  return sortDesc(txs);
}

/** Seed for a fresh install's initial in-memory state. */
export const SEED_TRANSACTIONS: Transaction[] = buildSeedTransactions();
