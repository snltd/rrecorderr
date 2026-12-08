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

function parse(isoDate: string | null | undefined): Date | null {
	if (!isoDate) return null;

	const d = new Date(isoDate);
	const t = d.getTime();

	return Number.isNaN(t) || t < MIN_VALID ? null : d;
}

export function formatDate(
	iso: string | null | undefined,
	cutoff: boolean = false,
): string {
	const d = parse(iso);
	const cutoffDate = cutoff ? new Date("1973-01-30T12:34:56Z") : null;

	if (cutoffDate && d && d < cutoffDate) {
		return "--";
	}

	return d ? dateFmt.format(d) : "";
}
