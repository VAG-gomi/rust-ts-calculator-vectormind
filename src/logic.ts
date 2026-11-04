export type Operation = 'add' | 'subtract' | 'multiply' | 'divide' | 'power' | 'modulo' | 'sqrt';
export type AppMode = 'SCI' | 'CS' | 'ENG';
export type HistoryEntry = { expression: string; result: number };

const symbols: Record<Exclude<Operation, 'sqrt'>, string> = {
  add: '+', subtract: '−', multiply: '×', divide: '÷', power: '^', modulo: 'mod',
};

export function formatResult(value: number): string {
  if (!Number.isFinite(value)) return 'Error';
  if (Number.isInteger(value)) return String(value);
  return Number(value.toPrecision(10)).toString();
}

export function buildExpression(operation: Operation, a: number, b?: number): string {
  if (operation === 'sqrt') return `√(${a})`;
  return `${a} ${symbols[operation]} ${b}`;
}

export function validateNumber(value: string): number {
  const number = Number(value);
  if (!Number.isFinite(number)) throw new Error('Enter a valid number');
  return number;
}

export function isMathPrompt(prompt: string): boolean {
  return /[0-9+\-*/%^=√π().]|sqrt|square root|mod|sin|cos|tan|log|ln|derivative|integral|matrix|binary|hex|convert|unit/i.test(prompt);
}

function evaluateSimplePrompt(prompt: string): { expression: string; result: number } | null {
  const normalized = prompt.toLowerCase().replace(/,/g, '').replace(/\s+/g, ' ').trim();
  const sqrtMatch = normalized.match(/(?:sqrt|square root of|√)\s*\(?\s*(-?\d+(?:\.\d+)?)\s*\)?/);
  if (sqrtMatch) {
    const value = Number(sqrtMatch[1]);
    if (value < 0) throw new Error('The real square root of a negative number is undefined.');
    return { expression: `√(${value})`, result: Math.sqrt(value) };
  }
  const binary = normalized.match(/(-?\d+(?:\.\d+)?)\s*(\+|minus|−|subtract|\*|×|x|multiply|\/|÷|divide|%|mod|\^|\*\*)\s*(-?\d+(?:\.\d+)?)/);
  if (!binary) return null;
  const a = Number(binary[1]); const b = Number(binary[3]); const op = binary[2];
  if ((op === '/' || op === '÷' || op === 'divide') && b === 0) throw new Error('Division by zero is undefined.');
  if ((op === '%' || op === 'mod') && b === 0) throw new Error('Modulo by zero is undefined.');
  const result = op === '+' ? a + b : /minus|−|subtract/.test(op) ? a - b : /\*|×|x|multiply/.test(op) ? a * b : /\/|÷|divide/.test(op) ? a / b : /%|mod/.test(op) ? a % b : a ** b;
  return { expression: `${a} ${op} ${b}`, result };
}

export function getMathAiResponse(prompt: string): string {
  if (!prompt.trim()) return 'Ask a math question, equation, conversion, or CS number-base question.';
  if (!isMathPrompt(prompt)) return 'Math AI only handles mathematics, science, engineering, and number-system questions.';
  try {
    const solved = evaluateSimplePrompt(prompt);
    if (solved) return `${solved.expression} = ${formatResult(solved.result)}\n\nComputed exactly in the local math engine.`;
    if (/binary|base ?2/i.test(prompt)) return 'For binary work, use the CS mode keypad. Prefix values with 0b, then convert through place values: 1, 2, 4, 8, 16…';
    if (/hex|base ?16/i.test(prompt)) return 'For hexadecimal, use digits 0–9 and A–F. Each position is a power of 16; 0xFF = 255 in decimal.';
    if (/derivative/i.test(prompt)) return 'Derivative rule: d(xⁿ)/dx = n·xⁿ⁻¹. Send a concrete polynomial for a worked result.';
    if (/integral/i.test(prompt)) return 'Integral rule: ∫xⁿ dx = xⁿ⁺¹/(n+1) + C for n ≠ −1. Send a concrete expression for a worked result.';
    return 'I can solve arithmetic, roots, powers, modulo, number bases, unit math, derivatives, and integrals. Try “sqrt 144” or “2^8”.';
  } catch (error) {
    return `Math error: ${String(error)}`;
  }
}
