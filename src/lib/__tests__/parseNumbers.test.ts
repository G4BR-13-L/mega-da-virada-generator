import { describe, expect, it } from 'vitest';
import { parseNumbersInput } from '../parseNumbers';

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
