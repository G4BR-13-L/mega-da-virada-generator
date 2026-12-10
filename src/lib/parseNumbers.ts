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

const MAX_U32 = 4_294_967_295;

export function parseConcursoFilter(raw: string): {
  value: number | null;
  error?: string;
} {
  const trimmed = raw.trim();
  if (!trimmed) {
    return { value: null };
  }
  if (!/^\d+$/.test(trimmed)) {
    return { value: null, error: 'Informe um número de concurso válido (inteiro positivo).' };
  }
  const num = Number.parseInt(trimmed, 10);
  if (!Number.isSafeInteger(num) || num < 1 || num > MAX_U32) {
    return { value: null, error: 'Número do concurso deve ser maior que zero.' };
  }
  return { value: num };
}

export function pickRandomNumbers(count: number, maxNumber: number): number[] {
  const safeCount = Math.max(0, Math.min(count, maxNumber));
  const pool = Array.from({ length: maxNumber }, (_, idx) => idx + 1);
  for (let i = pool.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [pool[i], pool[j]] = [pool[j], pool[i]];
  }
  return pool.slice(0, safeCount).sort((a, b) => a - b);
}
