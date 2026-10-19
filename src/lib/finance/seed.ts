import { DEFAULT_BUDGETS } from "./categories";
import type { Account, Budget, Goal, Transaction } from "./types";

function tx(
  id: string,
  date: string,
  type: Transaction["type"],
  category: Transaction["category"],
  amount: number,
  note = "",
  accountId = "acc-main",
): Transaction {
  return { id, date, type, category, amount, note, accountId };
}

export const SEED_STARTING_BALANCE = 18640;

export const SEED_ACCOUNTS: Account[] = [
  { id: "acc-main", name: "Main", type: "checking" },
];

export const SEED_GOALS: Goal[] = [
  { id: "goal-emergency", name: "Emergency fund", targetAmount: 10000, currentAmount: 3200 },
  { id: "goal-vacation", name: "Vacation", targetAmount: 5000, currentAmount: 1800, deadline: "2026-08-01" },
];

export const SEED_TRANSACTIONS: Transaction[] = [
  // July
  tx("j-sal", "2026-07-01", "income", "salary", 7400, "July payroll"),
  tx("j-rent", "2026-07-01", "expense", "housing", 2150, "Rent — July"),
  tx("j-net", "2026-07-01", "expense", "utilities", 79, "Fiber internet"),
  tx("j-el", "2026-07-02", "expense", "utilities", 64.2, "Electric"),
  tx("j-g1", "2026-07-03", "expense", "groceries", 142.8, "Weekly shop"),
  tx("j-d1", "2026-07-05", "expense", "dining", 38, "Lunch with Nia"),
  tx("j-tr", "2026-07-07", "expense", "transport", 96, "Transit pass"),
  tx("j-g2", "2026-07-08", "expense", "groceries", 67.4, "Corner grocer"),
  tx("j-fr1", "2026-07-10", "income", "freelance", 850, "Brand workshop"),
  tx("j-d2", "2026-07-12", "expense", "dining", 86.5, "Dinner, West End"),
  tx("j-ph", "2026-07-14", "expense", "health", 42, "Pharmacy"),
  tx("j-g3", "2026-07-15", "expense", "groceries", 119.2, "Market on 5th"),
  tx("j-en", "2026-07-16", "expense", "entertainment", 28, "Cinema"),
  tx("j-sh", "2026-07-18", "expense", "shopping", 64, "Home goods"),
  tx("j-nf", "2026-07-20", "expense", "subscriptions", 15.99, "Netflix"),
  tx("j-sp", "2026-07-20", "expense", "subscriptions", 11.99, "Spotify"),
  tx("j-ic", "2026-07-20", "expense", "subscriptions", 2.99, "iCloud"),
  tx("j-d3", "2026-07-22", "expense", "dining", 24.6, "Coffee & pastry"),
  tx("j-g4", "2026-07-24", "expense", "groceries", 88.1, "Weekly shop"),
  tx("j-fr2", "2026-07-26", "income", "freelance", 400, "Copy edit"),
  tx("j-d4", "2026-07-28", "expense", "dining", 54, "Weeknight takeout"),
  tx("j-g5", "2026-07-30", "expense", "groceries", 71.5, "Produce"),

  // August
  tx("a-sal", "2026-08-01", "income", "salary", 7400, "August payroll"),
  tx("a-rent", "2026-08-01", "expense", "housing", 2150, "Rent — August"),
  tx("a-net", "2026-08-01", "expense", "utilities", 79, "Fiber internet"),
  tx("a-el", "2026-08-03", "expense", "utilities", 71.4, "Electric"),
  tx("a-g1", "2026-08-04", "expense", "groceries", 156.3, "Weekly shop"),
  tx("a-tr", "2026-08-05", "expense", "transport", 96, "Transit pass"),
  tx("a-d1", "2026-08-06", "expense", "dining", 47.2, "Ramen"),
  tx("a-sh", "2026-08-08", "expense", "shopping", 188, "Fall jacket"),
  tx("a-g2", "2026-08-11", "expense", "groceries", 92.75, "Market on 5th"),
  tx("a-he", "2026-08-12", "expense", "health", 18.5, "Pharmacy"),
  tx("a-en", "2026-08-14", "expense", "entertainment", 64, "Theatre tickets"),
  tx("a-d2", "2026-08-16", "expense", "dining", 112, "Birthday dinner"),
  tx("a-g3", "2026-08-18", "expense", "groceries", 108.4, "Weekly shop"),
  tx("a-nf", "2026-08-20", "expense", "subscriptions", 15.99, "Netflix"),
  tx("a-sp", "2026-08-20", "expense", "subscriptions", 11.99, "Spotify"),
  tx("a-ic", "2026-08-20", "expense", "subscriptions", 2.99, "iCloud"),
  tx("a-d3", "2026-08-22", "expense", "dining", 31.8, "Lunch"),
  tx("a-ot", "2026-08-24", "expense", "other-expense", 40, "Gift"),
  tx("a-g4", "2026-08-26", "expense", "groceries", 84.2, "Corner grocer"),
  tx("a-fr", "2026-08-28", "income", "freelance", 1200, "Quarterly retainers"),
  tx("a-d4", "2026-08-30", "expense", "dining", 22.4, "Coffee"),

  // September
  tx("s-sal", "2026-09-01", "income", "salary", 7400, "September payroll"),
  tx("s-rent", "2026-09-01", "expense", "housing", 2150, "Rent — September"),
  tx("s-net", "2026-09-01", "expense", "utilities", 79, "Fiber internet"),
  tx("s-el", "2026-09-02", "expense", "utilities", 58.9, "Electric"),
  tx("s-tr", "2026-09-03", "expense", "transport", 96, "Transit pass"),
  tx("s-g1", "2026-09-04", "expense", "groceries", 134.6, "Weekly shop"),
  tx("s-tv1", "2026-09-06", "expense", "travel", 186, "Train to Montreal"),
  tx("s-tv2", "2026-09-06", "expense", "travel", 428, "Two nights, hotel"),
  tx("s-d1", "2026-09-07", "expense", "dining", 74.3, "Montreal dinner"),
  tx("s-g2", "2026-09-10", "expense", "groceries", 61.2, "After the trip"),
  tx("s-inv", "2026-09-12", "income", "investments", 126.4, "Dividend"),
  tx("s-en", "2026-09-13", "expense", "entertainment", 18, "Museum"),
  tx("s-d2", "2026-09-15", "expense", "dining", 29.5, "Lunch"),
  tx("s-g3", "2026-09-17", "expense", "groceries", 121.9, "Weekly shop"),
  tx("s-he", "2026-09-18", "expense", "health", 64, "Dental copay"),
  tx("s-nf", "2026-09-20", "expense", "subscriptions", 15.99, "Netflix"),
  tx("s-sp", "2026-09-20", "expense", "subscriptions", 11.99, "Spotify"),
  tx("s-ic", "2026-09-20", "expense", "subscriptions", 2.99, "iCloud"),
  tx("s-sh", "2026-09-22", "expense", "shopping", 48, "Kitchen linens"),
  tx("s-d3", "2026-09-24", "expense", "dining", 41.2, "Weeknight"),
  tx("s-g4", "2026-09-27", "expense", "groceries", 97.35, "Market on 5th"),
  tx("s-fr", "2026-09-29", "income", "freelance", 600, "Illustration"),
  tx("s-d4", "2026-09-30", "expense", "dining", 19.8, "Coffee"),

  // October (partial — “today” is Oct 7)
  tx("o-sal", "2026-10-01", "income", "salary", 7400, "October payroll"),
  tx("o-rent", "2026-10-01", "expense", "housing", 2150, "Rent — October"),
  tx("o-net", "2026-10-01", "expense", "utilities", 79, "Fiber internet"),
  tx("o-g1", "2026-10-02", "expense", "groceries", 128.4, "Weekly shop"),
  tx("o-d1", "2026-10-03", "expense", "dining", 24.5, "Lunch"),
  tx("o-tr", "2026-10-03", "expense", "transport", 96, "Transit pass"),
  tx("o-he", "2026-10-04", "expense", "health", 18.2, "Pharmacy"),
  tx("o-g2", "2026-10-05", "expense", "groceries", 64.1, "Corner grocer"),
  tx("o-d2", "2026-10-05", "expense", "dining", 52, "Dinner"),
  tx("o-nf", "2026-10-06", "expense", "subscriptions", 15.99, "Netflix"),
  tx("o-sp", "2026-10-06", "expense", "subscriptions", 11.99, "Spotify"),
  tx("o-ic", "2026-10-06", "expense", "subscriptions", 2.99, "iCloud"),
  tx("o-d3", "2026-10-07", "expense", "dining", 6.5, "Coffee"),
];

export const SEED_BUDGETS: Budget[] = DEFAULT_BUDGETS.map((b) => ({ ...b }));
