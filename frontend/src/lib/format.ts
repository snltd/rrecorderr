export function formatCatNo(catNo: string | null): string {
	if (catNo == null) {
		return "";
	} else {
		return catNo.replace(" ", "").toLowerCase();
	}
}

export function formatCurrency(value: number | null): string {
	if (value == null) {
		return "--";
	} else {
		return "£" + (value / 100).toFixed(2);
	}
}
const MIN_VALID = Date.UTC(1900, 0, 1);

const dateFmt = new Intl.DateTimeFormat("en-GB", {
	day: "numeric",
	month: "short",
	year: "numeric",
	timeZone: "UTC",
});

function parse(iso: string | null | undefined): Date | null {
	if (!iso) return null;
	const d = new Date(iso);
	const t = d.getTime();
	return Number.isNaN(t) || t < MIN_VALID ? null : d;
}

export function formatDate(iso: string | null | undefined): string {
	const d = parse(iso);
	return d ? dateFmt.format(d) : "";
}
