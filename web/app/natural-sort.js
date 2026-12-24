// The natural order of file names, such as scan2.jpg before scan10.jpg.
//
// The order decides which page of the layout a scan belongs to, so it is exactly the one of the
// original Mark2 (the NaturalSort.Extension package with StringComparison.OrdinalIgnoreCase).

// The kinds of characters in the order in which they are sorted
const OTHER = 1;
const DIGIT = 2;
const LETTER = 3;

/** Returns the files sorted by their names. */
export function sortNaturally(files) {
  return files
    .map(file => ({ file, key: sortKey(file.name) }))
    .sort((a, b) => (a.key < b.key ? -1 : Number(a.key > b.key)))
    .map(({ file }) => file);
}

/** Converts a name to a text that only needs to be compared character by character. */
function sortKey(name) {
  let key = '';
  let index = 0;
  // Characters are UTF-16 code units here, as in .NET
  while (index < name.length) {
    const kind = kindOf(name[index]);
    if (kind === DIGIT) {
      const start = index;
      while (index < name.length && kindOf(name[index]) === DIGIT) index++;
      key += String.fromCharCode(DIGIT) + numberKey(name.slice(start, index));
    } else {
      key += String.fromCharCode(kind, position(name[index]));
      index++;
    }
  }
  return key;
}

function kindOf(character) {
  if (/\p{L}/u.test(character)) return LETTER;
  return /\p{Nd}/u.test(character) ? DIGIT : OTHER;
}

/** The number of digits comes first, then the digits, and then the zeros at the beginning. */
function numberKey(digits) {
  const number = digits.replace(/^0+/, '');
  const key = [number.length];
  for (const digit of number) {
    key.push(digitValue(digit), digit.charCodeAt());
  }
  // The same number is sorted before when it has more zeros
  key.push(0xffff - (digits.length - number.length));
  return String.fromCharCode(...key);
}

/** The value of a digit, which can also be a full-width one or one of another script. */
function digitValue(digit) {
  // Unicode has the ten digits of a script in a row
  let value = 0;
  while (kindOf(String.fromCharCode(digit.charCodeAt() - value - 1)) === DIGIT) value++;
  return value;
}

/** The position of a character in Unicode, which is the same for upper and lower case. */
function position(character) {
  const upper = character.toUpperCase();
  // .NET leaves a character as it is when its upper case has more than one (ß), or is the one of an
  // ASCII letter as well (ı and ſ)
  const isKept = upper.length > 1 || (upper < '\x80' && character >= '\x80');
  return (isKept ? character : upper).charCodeAt();
}
