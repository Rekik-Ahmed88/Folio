import { createRootRoute, Outlet } from "@tanstack/react-router";
import { AppShell } from "@/components/layout/app-shell";
import { Toaster } from "@/components/ui/sonner";
import { useFinanceUi } from "@/lib/finance/ui";

export const Route = createRootRoute({
  component: Root,
});

function Root() {
  const theme = useFinanceUi((s) => s.theme);

  return (
    <>
      <AppShell>
        <Outlet />
      </AppShell>
      <Toaster theme={theme} />
    </>
  );
}
