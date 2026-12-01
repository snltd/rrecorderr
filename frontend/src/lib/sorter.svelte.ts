export type SortDir = "asc" | "desc";

export function compare(a: unknown, b: unknown): number {
  if (typeof a === "number" && typeof b === "number") return a - b;
  return (a as any) > (b as any) ? 1 : (a as any) < (b as any) ? -1 : 0;
}

export class Sorter<T> {
  field = $state<keyof T>() as keyof T;
  dir = $state<SortDir>("asc");
  #items: () => T[];

  constructor(items: () => T[], field: keyof T, dir: SortDir = "asc") {
    this.#items = items;
    this.field = field;
    this.dir = dir;
  }

  sorted = $derived.by(() => {
    const { field, dir } = this;
    return [...this.#items()].sort((a, b) => {
      const cmp = compare(a[field] ?? "", b[field] ?? "");
      return dir === "asc" ? cmp : -cmp;
    });
  });

  toggle = (field: keyof T) => {
    if (this.field === field) {
      this.dir = this.dir === "asc" ? "desc" : "asc";
    } else {
      this.field = field;
      this.dir = "asc";
    }
  };
}
