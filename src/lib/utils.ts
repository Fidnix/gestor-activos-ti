export function toPascalCase(raw: string): string {
  return raw
    .trim()
    .replace(/(^\w|-\w)/g, (match) => match.replace("-", "").toUpperCase());
}
