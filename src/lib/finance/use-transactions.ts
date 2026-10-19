import { useMemo } from "react";
import { useFinanceStore } from "./store";
import type { Transaction } from "./types";
import { useFinanceUi } from "./ui";

/**
 * Transactions that belong to the account picked in the sidebar. Entries
 * without an account are treated as belonging to every account.
 */
export function useAccountTransactions(): Transaction[] {
  const transactions = useFinanceStore((s) => s.transactions);
  const accountId = useFinanceUi((s) => s.selectedAccountId);

  return useMemo(
    () =>
      transactions.filter(
        (t) => !t.accountId || t.accountId === accountId,
      ),
    [transactions, accountId],
  );
}
