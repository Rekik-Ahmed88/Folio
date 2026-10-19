import { create } from "zustand";
import { currentMonthKey } from "./format";
import { SEED_ACCOUNTS, SEED_BUDGETS, SEED_GOALS, SEED_STARTING_BALANCE, SEED_TRANSACTIONS, buildSeedTransactions } from "./seed";
import type { Account, Budget, ExpenseCategory, FinanceSnapshot, Goal, Transaction } from "./types";

export type FinanceState = {
  transactions: Transaction[];
  budgets: Budget[];
  startingBalance: number;
  goals: Goal[];
  accounts: Account[];
  addTransaction: (input: Omit<Transaction, "id">) => void;
  updateTransaction: (id: string, input: Omit<Transaction, "id">) => void;
  deleteTransaction: (id: string) => void;
  setBudget: (category: ExpenseCategory, amount: number) => void;
  addGoal: (input: Omit<Goal, "id">) => void;
  updateGoal: (id: string, input: Omit<Goal, "id">) => void;
  deleteGoal: (id: string) => void;
  addAccount: (input: Omit<Account, "id">) => void;
  updateAccount: (id: string, input: Omit<Account, "id">) => void;
  deleteAccount: (id: string) => void;
  hydrateData: (snapshot: FinanceSnapshot) => void;
  generateRecurring: () => void;
  importTransactions: (txs: Transaction[]) => void;
  restoreDemo: () => void;
  clearAll: () => void;
};

/** The persistable slice of the store, shared by saves and exports. */
export function financeSnapshot(state: FinanceState): FinanceSnapshot {
  return {
    transactions: state.transactions,
    budgets: state.budgets,
    startingBalance: state.startingBalance,
    goals: state.goals,
    accounts: state.accounts,
  };
}

export function sortTransactions(list: Transaction[]): Transaction[] {
  return [...list].sort((a, b) => {
    if (a.date === b.date) return b.id.localeCompare(a.id);
    return a.date < b.date ? 1 : -1;
  });
}

export const useFinanceStore = create<FinanceState>((set) => ({
  transactions: SEED_TRANSACTIONS,
  budgets: SEED_BUDGETS,
  startingBalance: SEED_STARTING_BALANCE,
  goals: SEED_GOALS,
  accounts: SEED_ACCOUNTS,
  addTransaction: (input) =>
    set((state) => ({
      transactions: sortTransactions([
        { ...input, id: crypto.randomUUID() },
        ...state.transactions,
      ]),
    })),
  updateTransaction: (id, input) =>
    set((state) => ({
      transactions: sortTransactions(
        state.transactions.map((t) => (t.id === id ? { ...input, id } : t)),
      ),
    })),
  deleteTransaction: (id) =>
    set((state) => ({
      transactions: state.transactions.filter((t) => t.id !== id),
    })),
  setBudget: (category, amount) =>
    set((state) => ({
      budgets: state.budgets.some((b) => b.category === category)
        ? state.budgets.map((b) =>
            b.category === category ? { ...b, amount } : b,
          )
        : [...state.budgets, { category, amount }],
    })),
  addGoal: (input) =>
    set((state) => ({
      goals: [...state.goals, { ...input, id: crypto.randomUUID() }],
    })),
  updateGoal: (id, input) =>
    set((state) => ({
      goals: state.goals.map((g) => (g.id === id ? { ...input, id } : g)),
    })),
  deleteGoal: (id) =>
    set((state) => ({
      goals: state.goals.filter((g) => g.id !== id),
    })),
  addAccount: (input) =>
    set((state) => ({
      accounts: [...state.accounts, { ...input, id: crypto.randomUUID() }],
    })),
  updateAccount: (id, input) =>
    set((state) => ({
      accounts: state.accounts.map((a) => (a.id === id ? { ...input, id } : a)),
    })),
  deleteAccount: (id) =>
    set((state) => ({
      accounts: state.accounts.filter((a) => a.id !== id),
    })),
  hydrateData: (snapshot) =>
    set({
      transactions: snapshot.transactions,
      budgets: snapshot.budgets,
      startingBalance: snapshot.startingBalance,
      goals: snapshot.goals ?? [],
      accounts: snapshot.accounts ?? [],
    }),
  generateRecurring: () =>
    set((state) => {
      const monthKey = currentMonthKey();
      const newTxs: Transaction[] = [];
      for (const tx of state.transactions) {
        if (!tx.recurring) continue;
        const candidate = `${monthKey}-${tx.date.slice(8, 10)}`;
        if (Number.isNaN(new Date(candidate).getTime())) continue;
        const alreadyExists = state.transactions.some(
          (t) =>
            t.date === candidate &&
            t.category === tx.category &&
            t.amount === tx.amount &&
            t.note === tx.note,
        );
        if (alreadyExists) continue;
        newTxs.push({ ...tx, id: crypto.randomUUID(), date: candidate, recurring: false });
      }
      return {
        transactions: newTxs.length > 0
          ? sortTransactions([...newTxs, ...state.transactions])
          : state.transactions,
      };
    }),
  importTransactions: (txs) =>
    set((state) => ({
      transactions: sortTransactions([...txs, ...state.transactions]),
    })),
  restoreDemo: () =>
    set({
      transactions: buildSeedTransactions(),
      budgets: SEED_BUDGETS,
      startingBalance: SEED_STARTING_BALANCE,
      goals: SEED_GOALS,
      accounts: SEED_ACCOUNTS,
    }),
  clearAll: () =>
    set({
      transactions: [],
      budgets: SEED_BUDGETS.map((b) => ({ ...b })),
      startingBalance: 0,
      goals: [],
      accounts: SEED_ACCOUNTS,
    }),
}));
