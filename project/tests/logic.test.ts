import assert from 'node:assert/strict';
import test from 'node:test';
import { buildExpression, validateNumber } from '../src/logic.ts';
test('formats unary sqrt expressions', () => assert.equal(buildExpression('sqrt', 144), 'sqrt(144)'));
test('formats binary expressions', () => assert.equal(buildExpression('add', 10, 5), '10 + 5'));
test('rejects invalid UI input', () => assert.throws(() => validateNumber('not-a-number'), /Enter a valid number/));
