import type { LucideIcon } from "lucide-react";
import {
  Banknote,
  Briefcase,
  Car,
  CircleDashed,
  HeartPulse,
  Home,
  Laptop,
  Plane,
  Repeat,
  ShoppingBag,
  ShoppingBasket,
  Ticket,
  TrendingUp,
  Utensils,
  Zap,
} from "lucide-react";
import type { CategoryId, ExpenseCategory, IncomeCategory, TxType } from "./types";

export type CategoryMeta<T extends CategoryId = CategoryId> = {
  id: T;
  label: string;
  icon: LucideIcon;
};

export const INCOME_CATEGORIES: CategoryMeta<IncomeCategory>[] = [
  { id: "salary", label: "Salary", icon: Briefcase },
  { id: "freelance", label: "Freelance", icon: Laptop },
  { id: "investments", label: "Investments", icon: TrendingUp },
  { id: "other-income", label: "Other income", icon: Banknote },
];

export const EXPENSE_CATEGORIES: CategoryMeta<ExpenseCategory>[] = [
  { id: "housing", label: "Housing", icon: Home },
  { id: "groceries", label: "Groceries", icon: ShoppingBasket },
  { id: "dining", label: "Dining", icon: Utensils },
  { id: "transport", label: "Transport", icon: Car },
  { id: "utilities", label: "Utilities", icon: Zap },
  { id: "health", label: "Health", icon: HeartPulse },
  { id: "entertainment", label: "Entertainment", icon: Ticket },
  { id: "shopping", label: "Shopping", icon: ShoppingBag },
  { id: "subscriptions", label: "Subscriptions", icon: Repeat },
  { id: "travel", label: "Travel", icon: Plane },
  { id: "other-expense", label: "Other", icon: CircleDashed },
];

const ALL: Record<string, CategoryMeta> = Object.fromEntries(
  [...INCOME_CATEGORIES, ...EXPENSE_CATEGORIES].map((c) => [c.id, c]),
);

export function categoriesFor(type: TxType): CategoryMeta[] {
  return type === "income" ? INCOME_CATEGORIES : EXPENSE_CATEGORIES;
}

export function categoryMeta(id: string): CategoryMeta {
  return ALL[id] ?? { id: "other-expense", label: "Other", icon: CircleDashed };
}

export const DEFAULT_BUDGETS: { category: ExpenseCategory; amount: number }[] = [
  { category: "housing", amount: 2200 },
  { category: "groceries", amount: 550 },
  { category: "dining", amount: 320 },
  { category: "transport", amount: 180 },
  { category: "utilities", amount: 180 },
  { category: "health", amount: 120 },
  { category: "entertainment", amount: 150 },
  { category: "shopping", amount: 200 },
  { category: "subscriptions", amount: 80 },
  { category: "travel", amount: 250 },
  { category: "other-expense", amount: 80 },
];
