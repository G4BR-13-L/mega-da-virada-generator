export interface ParseNumbersResult {
  numbers: number[];
  invalidTokens: string[];
  duplicates: number[];
}

export function parseNumbersInput(raw: string, min: number, max: number): ParseNumbersResult {
  const tokens = raw
    .split(/[\s,;|\-/]+/)
    .map((t) => t.trim())
    .filter(Boolean);

  const seen = new Set<number>();
  const numbers: number[] = [];
  const duplicates: number[] = [];
  const invalidTokens: string[] = [];

  for (const token of tokens) {
    if (!/^\d+$/.test(token)) {
      invalidTokens.push(token);
      continue;
    }
    const val = Number.parseInt(token, 10);
    if (val < min || val > max) {
      invalidTokens.push(token);
      continue;
    }
    if (seen.has(val)) {
      if (!duplicates.includes(val)) {
        duplicates.push(val);
      }
      continue;
    }
    seen.add(val);
    numbers.push(val);
  }

  return { numbers, invalidTokens, duplicates };
}
