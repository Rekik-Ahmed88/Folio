import { create } from "zustand";
import { currentMonthKey } from "./format";
import type { Goal, Transaction } from "./types";

type Editor =
  | { mode: "create" }
  | { mode: "edit"; transaction: Transaction }
  | null;

type GoalEditor =
  | { mode: "create" }
  | { mode: "edit"; goal: Goal }
  | null;

type Theme = "light" | "dark";

type FinanceUi = {
  monthKey: string;
  setMonthKey: (monthKey: string) => void;
  editor: Editor;
  openCreate: () => void;
  openEdit: (transaction: Transaction) => void;
  closeEditor: () => void;
  selectedAccountId: string;
  setSelectedAccountId: (id: string) => void;
  goalEditor: GoalEditor;
  openCreateGoal: () => void;
  openEditGoal: (goal: Goal) => void;
  closeGoalEditor: () => void;
  theme: Theme;
  setTheme: (theme: Theme) => void;
};

export const useFinanceUi = create<FinanceUi>((set) => ({
  monthKey: currentMonthKey(),
  setMonthKey: (monthKey) => set({ monthKey }),
  editor: null,
  openCreate: () => set({ editor: { mode: "create" } }),
  openEdit: (transaction) => set({ editor: { mode: "edit", transaction } }),
  closeEditor: () => set({ editor: null }),
  selectedAccountId: localStorage.getItem("folio-account") ?? "acc-main",
  setSelectedAccountId: (id) => {
    localStorage.setItem("folio-account", id);
    set({ selectedAccountId: id });
  },
  goalEditor: null,
  openCreateGoal: () => set({ goalEditor: { mode: "create" } }),
  openEditGoal: (goal) => set({ goalEditor: { mode: "edit", goal } }),
  closeGoalEditor: () => set({ goalEditor: null }),
  theme: (localStorage.getItem("folio-theme") as Theme) ?? "dark",
  setTheme: (theme) => {
    localStorage.setItem("folio-theme", theme);
    document.documentElement.classList.toggle("dark", theme === "dark");
    set({ theme });
  },
}));
