import { Link, useRouterState } from "@tanstack/react-router";
import {
  BarChart3,
  ChevronDown,
  LayoutGrid,
  List,
  PanelLeftClose,
  PanelLeftOpen,
  PiggyBank,
  Plus,
  Settings,
  Wallet,
} from "lucide-react";
import { useState, type ReactNode } from "react";
import { MonthSwitcher } from "@/components/finance/month-switcher";
import { TransactionDialog } from "@/components/finance/transaction-dialog";
import { AccountDialog } from "@/components/layout/account-dialog";
import { PageTransition } from "@/components/layout/page-transition";
import { SettingsDialog } from "@/components/layout/settings-dialog";
import { SplashScreen } from "@/components/layout/splash-screen";
import { TourGuide } from "@/components/layout/tour-guide";
import { Button } from "@/components/ui/button";
import { useFinanceStore } from "@/lib/finance/store";
import { useFinanceUi } from "@/lib/finance/ui";
import { cn } from "@/lib/utils";
import { isAndroid } from "@/lib/platform";

const NAV = [
  { to: "/", label: "Overview", icon: LayoutGrid },
  { to: "/activity", label: "Activity", icon: List },
  { to: "/budgets", label: "Budgets", icon: PiggyBank },
  { to: "/insights", label: "Insights", icon: BarChart3 },
] as const;

type NavItem = (typeof NAV)[number];

function Logo({ className, textClassName }: { className?: string; textClassName?: string }) {
  return (
    <Link to="/" className={cn("flex items-center gap-2.5", className)}>
      <span className="flex size-8 items-center justify-center rounded-sm bg-primary text-primary-foreground">
        <Wallet className="size-4" />
      </span>
      <span className={cn("font-serif tracking-tight", textClassName)}>Folio</span>
    </Link>
  );
}

function NavLink({
  item,
  pathname,
  layout,
  collapsed = false,
}: {
  item: NavItem;
  pathname: string;
  layout: "rail" | "dock";
  collapsed?: boolean;
}) {
  const active =
    item.to === "/" ? pathname === "/" : pathname.startsWith(item.to);

  if (layout === "dock") {
    return (
      <Link
        to={item.to}
        data-tour={item.label.toLowerCase()}
        className={cn(
          "flex h-12 flex-col items-center justify-center gap-0.5 text-xs font-medium",
          active ? "text-foreground" : "text-muted-foreground",
        )}
      >
        <item.icon className="size-4" />
        {item.label}
      </Link>
    );
  }

  return (
    <Link
      to={item.to}
      data-tour={item.label.toLowerCase()}
      title={collapsed ? item.label : undefined}
      className={cn(
        "flex h-11 items-center rounded-md text-sm font-medium transition-colors duration-150",
        collapsed ? "justify-center" : "gap-3 px-3",
        active
          ? "bg-accent text-foreground"
          : "text-muted-foreground hover:bg-accent/60 hover:text-foreground",
      )}
    >
      <item.icon className="size-4" />
      {!collapsed && item.label}
    </Link>
  );
}

export function AppShell({ children }: { children: ReactNode }) {
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const openCreate = useFinanceUi((s) => s.openCreate);
  const accounts = useFinanceStore((s) => s.accounts);
  const selectedAccountId = useFinanceUi((s) => s.selectedAccountId);
  const [accountDialogOpen, setAccountDialogOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [splashDone, setSplashDone] = useState(false);
  // Desktop sidebar: expanded by default, remembered between launches.
  const [sidebarOpen, setSidebarOpen] = useState(
    () => localStorage.getItem("folio-sidebar") !== "collapsed",
  );

  const toggleSidebar = () => {
    setSidebarOpen((open) => {
      localStorage.setItem("folio-sidebar", open ? "collapsed" : "expanded");
      return !open;
    });
  };

  const accountName =
    accounts.find((a) => a.id === selectedAccountId)?.name ?? "Main";

  return (
    <div className="min-h-dvh bg-background text-foreground">
      {!splashDone && <SplashScreen onDone={() => setSplashDone(true)} />}

      <aside
        className={cn(
          "fixed inset-y-0 left-0 z-20 hidden flex-col border-r border-border/80 bg-background px-4 py-6 pb-20 transition-[width,opacity] duration-300 md:flex",
          splashDone ? "opacity-100" : "opacity-0",
          sidebarOpen ? "w-56" : "w-16",
        )}
      >
        <Logo
          className={cn("mb-8", sidebarOpen ? "px-2" : "justify-center")}
          textClassName={cn("text-xl", !sidebarOpen && "hidden")}
        />
        <nav className="flex flex-1 flex-col gap-1">
          {NAV.map((item) => (
            <NavLink
              key={item.to}
              item={item}
              pathname={pathname}
              layout="rail"
              collapsed={!sidebarOpen}
            />
          ))}
        </nav>
        <div className="mt-4 border-t border-border/80 pt-4">
          <button
            type="button"
            onClick={() => setAccountDialogOpen(true)}
            title={!sidebarOpen ? accountName : undefined}
            className={cn(
              "flex w-full items-center rounded-md py-2 text-sm transition-colors hover:bg-accent/60",
              sidebarOpen ? "justify-between px-3" : "justify-center",
            )}
          >
            <span className="flex items-center gap-2">
              <Wallet className="size-4" />
              {sidebarOpen && accountName}
            </span>
            {sidebarOpen && (
              <ChevronDown className="size-3 text-muted-foreground" />
            )}
          </button>
        </div>
        <button
          data-tour="settings"
          type="button"
          onClick={() => setSettingsOpen(true)}
          title={!sidebarOpen ? "Settings" : undefined}
          className={cn(
            "mt-3 flex w-full items-center rounded-md py-2 text-sm text-muted-foreground transition-colors hover:bg-accent/60 hover:text-foreground",
            sidebarOpen ? "gap-2 px-3" : "justify-center",
          )}
        >
          <Settings className="size-4" />
          {sidebarOpen && "Settings"}
        </button>
      </aside>

      <div
        className={cn(
          "flex min-h-dvh flex-col transition-[opacity,padding-left] duration-300",
          sidebarOpen ? "md:pl-56" : "md:pl-16",
          splashDone ? "opacity-100" : "opacity-0",
        )}
      >
        <header className="sticky top-0 z-10 border-b border-border/80 bg-background px-4 pt-safe-top pb-3 md:px-8">
          <div className="mx-auto flex max-w-5xl items-center gap-3">
            {!isAndroid() && (
              <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                className="hidden shrink-0 md:inline-flex"
                onClick={toggleSidebar}
                aria-label={sidebarOpen ? "Collapse sidebar" : "Expand sidebar"}
                title={sidebarOpen ? "Collapse sidebar" : "Expand sidebar"}
              >
                {sidebarOpen ? <PanelLeftClose /> : <PanelLeftOpen />}
              </Button>
            )}
            <Logo className="shrink-0 md:hidden" textClassName="text-lg" />
            <div className="hidden min-w-0 flex-1 md:block">
              <MonthSwitcher />
            </div>
            <div className="ml-auto flex shrink-0 items-center gap-1">
              <Button
                data-tour="add"
                type="button"
                size="sm"
                onClick={openCreate}
                className="hidden sm:inline-flex"
              >
                <Plus />
                Add transaction
              </Button>
              <Button
                data-tour="add"
                type="button"
                size="icon"
                onClick={openCreate}
                className="sm:hidden"
                aria-label="Add transaction"
              >
                <Plus />
              </Button>
              <Button
                data-tour="settings"
                type="button"
                variant="ghost"
                size="icon"
                onClick={() => setSettingsOpen(true)}
                className="md:hidden"
                aria-label="Settings"
              >
                <Settings />
              </Button>
            </div>
          </div>
          <div className="mx-auto mt-2 flex max-w-5xl justify-center md:hidden">
            <MonthSwitcher />
          </div>
        </header>

        <main className="mx-auto w-full min-w-0 max-w-5xl flex-1 px-4 py-6 pb-28 md:px-8 md:pb-10">
          <PageTransition>{children}</PageTransition>
        </main>
      </div>

      <nav
        className={cn(
          "fixed inset-x-0 bottom-0 z-20 border-t border-border/80 bg-background px-2 pt-1 pb-dock transition-opacity duration-300 md:hidden",
          splashDone ? "opacity-100" : "opacity-0",
        )}
      >
        <ul className="grid grid-cols-4">
          {NAV.map((item) => (
            <li key={item.to}>
              <NavLink item={item} pathname={pathname} layout="dock" />
            </li>
          ))}
        </ul>
      </nav>

      <TransactionDialog />
      <SettingsDialog open={settingsOpen} onOpenChange={setSettingsOpen} />
      <AccountDialog open={accountDialogOpen} onOpenChange={setAccountDialogOpen} />
      <TourGuide ready={splashDone} />
    </div>
  );
}
