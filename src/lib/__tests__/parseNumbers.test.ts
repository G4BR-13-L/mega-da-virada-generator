import { describe, expect, it } from 'vitest';
import { parseConcursoFilter, parseNumbersInput } from '../parseNumbers';

describe('parseNumbersInput', () => {
  it('parses numbers separated by spaces, commas, hyphens, or semicolons', () => {
    const res = parseNumbersInput('05, 12 - 23 34; 45 58', 1, 60);
    expect(res.numbers).toEqual([5, 12, 23, 34, 45, 58]);
    expect(res.invalidTokens).toEqual([]);
    expect(res.duplicates).toEqual([]);
  });

  it('reports duplicate numbers and out-of-range or non-numeric tokens', () => {
    const res = parseNumbersInput('05 05 0 61 abc 12', 1, 60);
    expect(res.numbers).toEqual([5, 12]);
    expect(res.duplicates).toEqual([5]);
    expect(res.invalidTokens).toEqual(['0', '61', 'abc']);
  });
});

describe('parseConcursoFilter', () => {
  it('returns null for empty input and valid u32 for positive integers', () => {
    expect(parseConcursoFilter('')).toEqual({ value: null });
    expect(parseConcursoFilter('  2700 ')).toEqual({ value: 2700 });
  });

  it('rejects zero, negative, and > u32::MAX values instead of crashing WASM', () => {
    expect(parseConcursoFilter('0').error).toBeDefined();
    expect(parseConcursoFilter('-1').error).toBeDefined();
    expect(parseConcursoFilter('5000000000').error).toBeDefined();
    expect(parseConcursoFilter('abc').error).toBeDefined();
  });
});
