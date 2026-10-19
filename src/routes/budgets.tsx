import { createFileRoute } from "@tanstack/react-router";
import { BudgetsPage } from "@/components/budgets/budgets-page";

export const Route = createFileRoute("/budgets")({ component: Budgets });

function Budgets() {
  return <BudgetsPage />;
}
