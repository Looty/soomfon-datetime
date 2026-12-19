// Pure formatting helpers for the Date & Time key. Kept free of any plugin
// I/O so they can be unit-tested without spawning anything (scripts/test-format.js).

// Names and date order per language. Spelled out here rather than taken from
// toLocaleDateString, because the host's Node may lack the locale data.
const LANGUAGES = {
  en: {
    rtl: false,
    weekdays: ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'],
    months: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
    date: (day, month) => `${month} ${day}`,
  },
  he: {
    rtl: true,
    weekdays: ['יום ראשון', 'יום שני', 'יום שלישי', 'יום רביעי', 'יום חמישי', 'יום שישי', 'יום שבת'],
    months: ['ינואר', 'פברואר', 'מרץ', 'אפריל', 'מאי', 'יוני', 'יולי', 'אוגוסט', 'ספטמבר', 'אוקטובר', 'נובמבר', 'דצמבר'],
    date: (day, month) => `${day} ב${month}`,
  },
};

// Unknown or missing language -> English.
const languageFor = (language) => (Object.hasOwn(LANGUAGES, language) ? LANGUAGES[language] : LANGUAGES.en);
const isRtl = (language) => languageFor(language).rtl;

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

// Returns the middle date line, e.g. 'Aug 6' / '6 באוגוסט' (matches the reference look:
// the full weekday name gets its own line below, so it's not repeated here).
function formatDate(date, language) {
  const lang = languageFor(language);
  return lang.date(date.getDate(), lang.months[date.getMonth()]);
}

// Returns the bottom line: the full weekday name, e.g. 'Thursday' / 'יום חמישי'.
function formatWeekday(date, language) {
  return languageFor(language).weekdays[date.getDay()];
}

// Milliseconds until the next minute boundary, plus a small buffer so a render
// kicked off right at the boundary shows the fresh minute (PowerShell spawn
// takes a few hundred ms either way; +120ms just avoids landing before :00).
function msUntilNextMinute(now = new Date()) {
  return (60 - now.getSeconds()) * 1000 - now.getMilliseconds() + 120;
}

module.exports = { formatTime, formatDate, formatWeekday, isRtl, msUntilNextMinute };
