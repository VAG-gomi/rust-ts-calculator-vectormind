export type Operation = 'add' | 'subtract' | 'multiply' | 'divide' | 'power' | 'modulo' | 'sqrt';
export type HistoryEntry = { expression: string; result: number };
export function formatResult(value: number): string { return Number.isInteger(value) ? String(value) : String(value); }
export function buildExpression(operation: Operation, a: number, b?: number): string {
  if (operation === 'sqrt') return `sqrt(${a})`;
  const symbols: Record<Exclude<Operation, 'sqrt'>, string> = { add: '+', subtract: '-', multiply: '*', divide: '/', power: '^', modulo: '%' };
  return `${a} ${symbols[operation]} ${b}`;
}
export function validateNumber(value: string): number { const number = Number(value); if (!Number.isFinite(number)) throw new Error('Enter a valid number'); return number; }
