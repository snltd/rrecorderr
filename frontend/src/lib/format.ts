export function formatCatNo(catNo: string): string {
  if (catNo === null) {
    return ""
  } else {
    return catNo.replace(" ", "").toLowerCase();
  }
}

export function formatCurrency(value: number): string {
  return '£' + value.toFixed(2);
}
