export type SortDir = "asc" | "desc";

export function compare(a: unknown, b: unknown): number {
	if (typeof a === "number" && typeof b === "number") return a - b;
	return (a as number | string) > (b as number | string)
		? 1
		: (a as number | string) < (b as number | string)
			? -1
			: 0;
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
		const sign = dir === "asc" ? 1 : -1;
		return [...this.#items()].sort((a, b) => {
			const av = a[field];
			const bv = b[field];
			const aNull = av == null;
			const bNull = bv == null;
			if (aNull || bNull) return aNull === bNull ? 0 : aNull ? 1 : -1;
			return sign * compare(av, bv);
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
