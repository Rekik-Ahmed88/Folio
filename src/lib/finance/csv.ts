import type { CategoryId, Transaction, TxType } from "./types";

const CATEGORY_MAP: Record<string, CategoryId> = {
  housing: "housing",
  rent: "housing",
  mortgage: "housing",
  groceries: "groceries",
  grocery: "groceries",
  food: "groceries",
  dining: "dining",
  restaurant: "dining",
  eating: "dining",
  transport: "transport",
  transportation: "transport",
  gas: "transport",
  car: "transport",
  utilities: "utilities",
  utility: "utilities",
  electric: "utilities",
  water: "utilities",
  internet: "utilities",
  health: "health",
  medical: "health",
  doctor: "health",
  entertainment: "entertainment",
  fun: "entertainment",
  movies: "entertainment",
  shopping: "shopping",
  clothes: "shopping",
  clothing: "shopping",
  subscriptions: "subscriptions",
  subscription: "subscriptions",
  travel: "travel",
  vacation: "travel",
  salary: "salary",
  paycheck: "salary",
  freelance: "freelance",
  investments: "investments",
  investment: "investments",
  interest: "investments",
};

function normalizeDate(raw: string): string | null {
  const trimmed = raw.trim();
  if (/^\d{4}-\d{2}-\d{2}$/.test(trimmed)) return trimmed;
  const usMatch = trimmed.match(/^(\d{1,2})\/(\d{1,2})\/(\d{4})$/);
  if (usMatch) {
    const [, m, d, y] = usMatch;
    return `${y}-${m.padStart(2, "0")}-${d.padStart(2, "0")}`;
  }
  const euMatch = trimmed.match(/^(\d{1,2})-(\d{1,2})-(\d{4})$/);
  if (euMatch) {
    const [, d, m, y] = euMatch;
    return `${y}-${m.padStart(2, "0")}-${d.padStart(2, "0")}`;
  }
  return null;
}

export function parseCsv(text: string): Transaction[] {
  const lines = text.split(/\r?\n/).filter((l) => l.trim());
  if (lines.length < 2) return [];

  const header = lines[0]
    .split(",")
    .map((h) => h.trim().replace(/^"(.*)"$/, "$1").toLowerCase());

  const dateIdx = header.findIndex((h) => h === "date");
  const descIdx = header.findIndex((h) =>
    ["description", "payee", "memo", "note"].includes(h),
  );
  const amountIdx = header.findIndex((h) => h === "amount");
  const catIdx = header.findIndex((h) => h === "category");

  if (dateIdx < 0 || amountIdx < 0) return [];

  const txs: Transaction[] = [];
  for (let i = 1; i < lines.length; i++) {
    const cols = lines[i].split(",");
    const date = normalizeDate(cols[dateIdx] ?? "");
    if (!date) continue;

    const rawAmount = (cols[amountIdx] ?? "").replace(/[$,]/g, "").trim();
    const amount = parseFloat(rawAmount);
    if (isNaN(amount)) continue;

    const type: TxType = amount < 0 ? "expense" : "income";
    const category: CategoryId =
      (catIdx >= 0
        ? CATEGORY_MAP[(cols[catIdx] ?? "").trim().toLowerCase()]
        : undefined) ?? (type === "income" ? "other-income" : "other-expense");

    txs.push({
      id: crypto.randomUUID(),
      type,
      category,
      amount: Math.abs(Math.round(amount * 100) / 100),
      date,
      note: descIdx >= 0 ? (cols[descIdx] ?? "").replace(/^"(.*)"$/, "$1").trim() : "",
    });
  }
  return txs;
}
