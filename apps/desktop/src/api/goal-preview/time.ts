import { isIsoDate } from "../../domain/dates";
/** Synthetic browser clock handling follows the native strict gap/overlap policy. */
export function localInstant(
  local: string,
  zone: string,
  allowRepeated = false,
): number {
  if (
    !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(local) ||
    !isIsoDate(local.slice(0, 10))
  )
    throw new Error("Invalid goal time");
  const guess = Date.parse(`${local}Z`);
  const format = new Intl.DateTimeFormat("en-CA", {
    timeZone: zone,
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    hourCycle: "h23",
  });
  const render = (at: number) => {
    const f = Object.fromEntries(
      format.formatToParts(new Date(at)).map((p) => [p.type, p.value]),
    );
    return `${f.year.padStart(4, "0")}-${f.month}-${f.day}T${f.hour}:${f.minute}:${f.second}`;
  };
  const offsets = new Set(
    [-36, 0, 36].map((d) => {
      const at = guess + d * 3600000;
      return Date.parse(`${render(at)}Z`) - at;
    }),
  );
  const matches = [...offsets]
    .map((o) => guess - o)
    .filter((at) => render(at) === `${local}:00`);
  if (!matches.length || (matches.length !== 1 && !allowRepeated))
    throw new Error("Choose an unambiguous goal time");
  return Math.max(...matches) / 1000;
}
export function localDate(at: number, zone: string): string {
  const f = Object.fromEntries(
    new Intl.DateTimeFormat("en-CA", {
      timeZone: zone,
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
    })
      .formatToParts(new Date(at * 1000))
      .map((p) => [p.type, p.value]),
  );
  return `${f.year.padStart(4, "0")}-${f.month}-${f.day}`;
}
