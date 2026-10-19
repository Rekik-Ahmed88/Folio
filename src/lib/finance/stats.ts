import { categoryMeta, EXPENSE_CATEGORIES } from "./categories";
import { currentMonthKey, percent, shiftMonth } from "./format";
import type { Budget, CategoryId, Transaction } from "./types";

function daysInMonthOf(monthKey: string): number {
  const [y, m] = monthKey.split("-").map(Number);
  return new Date(y, m, 0).getDate();
}

export function monthTransactions(transactions: Transaction[], monthKey: string) {
  return transactions.filter((t) => t.date.startsWith(monthKey));
}

export function sumBy(
  transactions: Transaction[],
  predicate: (t: Transaction) => boolean,
): number {
  let total = 0;
  for (const t of transactions) {
    if (predicate(t)) total += t.amount;
  }
  return total;
}

export function balanceThrough(
  transactions: Transaction[],
  startingBalance: number,
  throughDate?: string,
): number {
  let total = startingBalance;
  for (const t of transactions) {
    if (throughDate && t.date > throughDate) continue;
    total += t.type === "income" ? t.amount : -t.amount;
  }
  return total;
}

export type CategorySpend = {
  id: CategoryId;
  label: string;
  amount: number;
  budget: number;
  share: number;
};

export type MonthStats = {
  monthKey: string;
  income: number;
  expense: number;
  net: number;
  savingsRate: number;
  transactionCount: number;
  budgetTotal: number;
  budgetSpent: number;
  budgetRemaining: number;
  byExpenseCategory: CategorySpend[];
  byIncomeCategory: CategorySpend[];
  daysElapsed: number;
  daysInMonth: number;
  projectedExpense: number;
  dailySpend: number;
};

export function computeMonthStats(
  transactions: Transaction[],
  budgets: Budget[],
  monthKey: string,
  now = new Date(),
): MonthStats {
  const monthTx = monthTransactions(transactions, monthKey);
  const income = sumBy(monthTx, (t) => t.type === "income");
  const expense = sumBy(monthTx, (t) => t.type === "expense");
  const budgetMap = new Map(budgets.map((b) => [b.category, b.amount]));
  const budgetTotal = budgets.reduce((s, b) => s + b.amount, 0);

  const byExpenseCategory: CategorySpend[] = EXPENSE_CATEGORIES.map((c) => {
    const amount = sumBy(
      monthTx,
      (t) => t.type === "expense" && t.category === c.id,
    );
    return {
      id: c.id,
      label: c.label,
      amount,
      budget: budgetMap.get(c.id) ?? 0,
      share: percent(amount, expense),
    };
  }).sort((a, b) => b.amount - a.amount);

  const byIncomeCategory: CategorySpend[] = [];
  const incomeSeen = new Map<CategoryId, number>();
  for (const t of monthTx) {
    if (t.type !== "income") continue;
    incomeSeen.set(t.category, (incomeSeen.get(t.category) ?? 0) + t.amount);
  }
  for (const [id, amount] of incomeSeen) {
    byIncomeCategory.push({
      id,
      label: categoryMeta(id).label,
      amount,
      budget: 0,
      share: percent(amount, income),
    });
  }
  byIncomeCategory.sort((a, b) => b.amount - a.amount);

  const thisMonth = currentMonthKey(now) === monthKey;
  const daysInMonth = daysInMonthOf(monthKey);
  const daysElapsed = thisMonth ? Math.max(1, now.getDate()) : daysInMonth;
  const dailySpend = expense / daysElapsed;
  const projectedExpense = dailySpend * daysInMonth;

  return {
    monthKey,
    income,
    expense,
    net: income - expense,
    savingsRate: percent(income - expense, income),
    transactionCount: monthTx.length,
    budgetTotal,
    budgetSpent: expense,
    budgetRemaining: budgetTotal - expense,
    byExpenseCategory,
    byIncomeCategory,
    daysElapsed,
    daysInMonth,
    projectedExpense,
    dailySpend,
  };
}

export type MonthPoint = {
  key: string;
  income: number;
  expense: number;
  net: number;
};

export function monthlySeries(
  transactions: Transaction[],
  endMonthKey: string,
  count = 6,
): MonthPoint[] {
  const keys: string[] = [];
  for (let i = count - 1; i >= 0; i -= 1) {
    keys.push(shiftMonth(endMonthKey, -i));
  }
  return keys.map((key) => {
    const monthTx = monthTransactions(transactions, key);
    const income = sumBy(monthTx, (t) => t.type === "income");
    const expense = sumBy(monthTx, (t) => t.type === "expense");
    return { key, income, expense, net: income - expense };
  });
}

export function previousMonthDelta(
  transactions: Transaction[],
  budgets: Budget[],
  monthKey: string,
) {
  const current = computeMonthStats(transactions, budgets, monthKey);
  const prev = computeMonthStats(transactions, budgets, shiftMonth(monthKey, -1));
  return {
    current,
    prev,
    incomeDelta: current.income - prev.income,
    expenseDelta: current.expense - prev.expense,
    netDelta: current.net - prev.net,
  };
}

