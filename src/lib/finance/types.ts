export type TxType = "income" | "expense";

export type IncomeCategory =
  | "salary"
  | "freelance"
  | "investments"
  | "other-income";

export type ExpenseCategory =
  | "housing"
  | "groceries"
  | "dining"
  | "transport"
  | "utilities"
  | "health"
  | "entertainment"
  | "shopping"
  | "subscriptions"
  | "travel"
  | "other-expense";

export type CategoryId = IncomeCategory | ExpenseCategory;

export type AccountType = "checking" | "savings" | "credit" | "cash";

export type Account = {
  id: string;
  name: string;
  type: AccountType;
};

export type Goal = {
  id: string;
  name: string;
  targetAmount: number;
  currentAmount: number;
  deadline?: string;
};

export type Transaction = {
  id: string;
  type: TxType;
  category: CategoryId;
  amount: number;
  date: string;
  note: string;
  recurring?: boolean;
  accountId?: string;
};

export type Budget = {
  category: ExpenseCategory;
  amount: number;
};

export type FinanceSnapshot = {
  transactions: Transaction[];
  budgets: Budget[];
  startingBalance: number;
  goals: Goal[];
  accounts: Account[];
};
