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
