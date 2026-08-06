// Pure formatting helpers for the Date & Time key. Kept free of any plugin
// I/O so they can be unit-tested without spawning anything (scripts/test-format.js).

const WEEKDAYS_FULL = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

const pad = (n) => String(n).padStart(2, '0');

// Returns the time half of the display.
//  - '24h' -> { text: '18:13', ampm: '' }
//  - '12h' -> { text: '6:13',  ampm: 'PM' }  (hour without leading zero, like a watch face)
function formatTime(date, timeFormat) {
  const h = date.getHours();
  if (timeFormat === '12h') {
    const hour12 = h % 12 === 0 ? 12 : h % 12;
    return { text: `${hour12}:${pad(date.getMinutes())}`, ampm: h < 12 ? 'AM' : 'PM' };
  }
  return { text: `${pad(h)}:${pad(date.getMinutes())}`, ampm: '' };
}

// Returns the middle date line, e.g. 'Aug 6' (matches the reference look:
// the full weekday name gets its own line below, so it's not repeated here).
function formatDate(date) {
  return `${MONTHS[date.getMonth()]} ${date.getDate()}`;
}

// Returns the bottom line: the full weekday name, e.g. 'Thursday'.
function formatWeekday(date) {
  return WEEKDAYS_FULL[date.getDay()];
}

// Milliseconds until the next minute boundary, plus a small buffer so a render
// kicked off right at the boundary shows the fresh minute (PowerShell spawn
// takes a few hundred ms either way; +120ms just avoids landing before :00).
function msUntilNextMinute(now = new Date()) {
  return (60 - now.getSeconds()) * 1000 - now.getMilliseconds() + 120;
}

module.exports = { formatTime, formatDate, formatWeekday, msUntilNextMinute };
