// Pure-logic tests for plugin/clock.js — no I/O, no device needed.
// Run:  node scripts/test-format.js
const assert = require('assert');
const { formatTime, formatDate, msUntilNextMinute } = require('../com.soomfondatetime.sdPlugin/plugin/clock');

const d = (y, mo, da, h, mi, s = 0, ms = 0) => new Date(y, mo, da, h, mi, s, ms);

// --- formatTime: 24h ---
assert.deepStrictEqual(formatTime(d(2026, 7, 6, 18, 13), '24h'), { text: '18:13', ampm: '' });
assert.deepStrictEqual(formatTime(d(2026, 7, 6, 0, 5), '24h'), { text: '00:05', ampm: '' });
assert.deepStrictEqual(formatTime(d(2026, 7, 6, 9, 0), '24h'), { text: '09:00', ampm: '' });

// --- formatTime: 12h ---
assert.deepStrictEqual(formatTime(d(2026, 7, 6, 18, 13), '12h'), { text: '6:13', ampm: 'PM' });
assert.deepStrictEqual(formatTime(d(2026, 7, 6, 6, 13), '12h'), { text: '6:13', ampm: 'AM' });
assert.deepStrictEqual(formatTime(d(2026, 7, 6, 12, 0), '12h'), { text: '12:00', ampm: 'PM' }); // noon
assert.deepStrictEqual(formatTime(d(2026, 7, 6, 0, 0), '12h'), { text: '12:00', ampm: 'AM' }); // midnight
assert.deepStrictEqual(formatTime(d(2026, 7, 6, 9, 5), '12h'), { text: '9:05', ampm: 'AM' });  // no leading zero

// --- formatDate ---
assert.strictEqual(formatDate(d(2026, 7, 6, 18, 13)), 'Thu, Aug 6'); // Aug 6 2026 is a Thursday (matches the screenshot)
assert.strictEqual(formatDate(d(2026, 0, 1, 0, 0)), 'Thu, Jan 1');
assert.strictEqual(formatDate(d(2026, 11, 31, 23, 59)), 'Thu, Dec 31');

// --- msUntilNextMinute ---
assert.strictEqual(msUntilNextMinute(d(2026, 7, 6, 18, 13, 0, 0)), 60_120);
assert.strictEqual(msUntilNextMinute(d(2026, 7, 6, 18, 13, 59, 900)), 220);
assert.strictEqual(msUntilNextMinute(d(2026, 7, 6, 18, 13, 30, 500)), 29_620);

console.log('test-format.js: all assertions passed');
