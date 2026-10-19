import { cloneElement, isValidElement } from "react";
import type { ButtonHTMLAttributes, ReactElement, ReactNode } from "react";
import { cn } from "@/lib/utils";

/**
 * Minimal `asChild` support: renders the single child element with this
 * component's props merged in (class names combined).
 */
function Slot({
  children,
  className,
  ...slotProps
}: { children?: ReactNode; className?: string } & Record<string, unknown>) {
  if (!isValidElement(children)) return null;
  const child = children as ReactElement<Record<string, unknown>>;
  return cloneElement(child, {
    ...slotProps,
    className: cn(child.props.className as string | undefined, className),
  });
}

const BASE =
  "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-[background-color,color,box-shadow,transform,opacity] duration-150 ease-out focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/70 disabled:pointer-events-none disabled:opacity-40 [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0 active:not-disabled:scale-[0.96]";

const VARIANTS: Record<string, string> = {
  default: "bg-primary text-primary-foreground hover:bg-primary/90",
  secondary:
    "bg-secondary text-secondary-foreground shadow-[var(--shadow-border)] hover:shadow-[var(--shadow-border-hover)]",
  outline:
    "bg-transparent text-foreground shadow-[var(--shadow-border)] hover:bg-accent",
  ghost: "bg-transparent text-foreground hover:bg-accent",
  destructive: "bg-destructive/15 text-destructive hover:bg-destructive/25",
  link: "text-foreground underline-offset-4 hover:underline",
};

const SIZES: Record<string, string> = {
  default: "h-11 px-4",
  sm: "h-9 rounded-sm px-3 text-sm",
  lg: "h-12 rounded-lg px-5",
  icon: "size-11",
  "icon-sm": "size-9 rounded-sm",
};

type Variant = keyof typeof VARIANTS;
type Size = keyof typeof SIZES;

function buttonVariants({
  variant = "default",
  size = "default",
}: { variant?: Variant; size?: Size } = {}) {
  return cn(BASE, VARIANTS[variant], SIZES[size]);
}

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: Variant;
  size?: Size;
  asChild?: boolean;
};

function Button({
  className,
  variant,
  size,
  asChild = false,
  ...props
}: ButtonProps) {
  const Comp = asChild ? Slot : "button";
  return (
    <Comp
      data-slot="button"
      className={cn(buttonVariants({ variant, size }), className)}
      {...props}
    />
  );
}

export { Button, buttonVariants };
