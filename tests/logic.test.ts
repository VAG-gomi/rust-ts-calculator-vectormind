import assert from 'node:assert/strict';
import test from 'node:test';
import { buildExpression, getMathAiResponse, validateNumber } from '../src/logic.ts';
test('formats unary sqrt expressions', () => assert.equal(buildExpression('sqrt', 144), '√(144)'));
test('formats binary expressions', () => assert.equal(buildExpression('add', 10, 5), '10 + 5'));
test('rejects invalid UI input', () => assert.throws(() => validateNumber('not-a-number'), /Enter a valid number/));
test('math AI computes a simple expression', () => assert.match(getMathAiResponse('sqrt 144'), /√\(144\) = 12/));
test('math AI rejects non-math prompts', () => assert.match(getMathAiResponse('write me a poem'), /only handles mathematics/));
test('math AI handles divide by zero cleanly', () => assert.match(getMathAiResponse('10 / 0'), /Division by zero/));
