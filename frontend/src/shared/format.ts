export function localDate(value: string): string {
  return new Date(`${value.replace(' ', 'T')}Z`).toLocaleString();
}

export function localDateOnly(value: string): string {
  return new Date(`${value.replace(' ', 'T')}Z`).toLocaleDateString();
}
