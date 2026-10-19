const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];
const WEEKDAYS_LONG = [
  "Sunday",
  "Monday",
  "Tuesday",
  "Wednesday",
  "Thursday",
  "Friday",
  "Saturday",
];
const MONTHS_SHORT = [
  "Jan",
  "Feb",
  "Mar",
  "Apr",
  "May",
  "Jun",
  "Jul",
  "Aug",
  "Sep",
  "Oct",
  "Nov",
  "Dec",
];

function parseIso(iso: string): Date {
  const [y, m, d] = iso.split("-").map(Number);
  return new Date(y, m - 1, d);
}

let centsFormatter: Intl.NumberFormat | null = null;
let wholeFormatter: Intl.NumberFormat | null = null;

function currencyFormatter(showCents: boolean): Intl.NumberFormat {
  if (showCents) {
    if (!centsFormatter) {
      centsFormatter = new Intl.NumberFormat("en-US", {
        style: "currency",
        currency: "USD",
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
      });
    }
    return centsFormatter;
  }
  if (!wholeFormatter) {
    wholeFormatter = new Intl.NumberFormat("en-US", {
      style: "currency",
      currency: "USD",
      minimumFractionDigits: 0,
      maximumFractionDigits: 0,
    });
  }
  return wholeFormatter;
}

export function formatMoney(
  value: number,
  options?: { signed?: boolean; cents?: boolean },
): string {
  const abs = Math.abs(value);
  const showCents = options?.cents ?? abs % 1 !== 0;
  const formatted = currencyFormatter(showCents).format(abs);

  if (options?.signed) {
    if (value > 0) return `+${formatted}`;
    if (value < 0) return `−${formatted}`;
    return formatted;
  }
  if (value < 0) return `−${formatted}`;
  return formatted;
}

export function formatMonthTitle(monthKey: string): string {
  const date = parseIso(`${monthKey}-01`);
  return `${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
}

export function formatMonthShort(monthKey: string): string {
  const date = parseIso(`${monthKey}-01`);
  return MONTHS_SHORT[date.getMonth()];
}

export function formatDayLong(iso: string): string {
  const date = parseIso(iso);
  return `${WEEKDAYS_LONG[date.getDay()]}, ${MONTHS_SHORT[date.getMonth()]} ${date.getDate()}`;
}

export function currentMonthKey(now = new Date()): string {
  return `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}`;
}

export function shiftMonth(monthKey: string, delta: number): string {
  const [year, month] = monthKey.split("-").map(Number);
  const date = new Date(year, month - 1 + delta, 1);
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`;
}

export function percent(part: number, whole: number): number {
  if (whole <= 0) return 0;
  return (part / whole) * 100;
}
