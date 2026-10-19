import { Toaster as Sonner, type ToasterProps } from "sonner";

function Toaster(props: ToasterProps) {
  return (
    <Sonner
      className="toaster group"
      // Toasts sit below the status bar when the window is edge-to-edge
      // (env() is 0 elsewhere, so desktop keeps the stock 24px/16px offsets).
      offset={{ top: "calc(env(safe-area-inset-top, 0px) + 24px)" }}
      mobileOffset={{ top: "calc(env(safe-area-inset-top, 0px) + 16px)" }}
      toastOptions={{
        classNames: {
          toast:
            "bg-popover text-popover-foreground shadow-[var(--shadow-popover)] border-0",
          description: "text-muted-foreground",
          actionButton: "bg-primary text-primary-foreground",
          cancelButton: "bg-muted text-muted-foreground",
        },
      }}
      {...props}
    />
  );
}

export { Toaster };
