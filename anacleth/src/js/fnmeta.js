// What the Insert Function and Function Arguments dialogs say about each function
// (GRD-FX-044): category, arguments and descriptions, in Italian and English. Function names
// stay in English (OQ-006). Argument flags: "o" optional, "r" repeats (more boxes appear).

const A = (it, en, dit, den, flags = "") => ({ it, en, dit, den, opt: flags.includes("o") || flags.includes("r"), rep: flags.includes("r") });

const NUM1 = A("num1", "number1", "Il primo numero, cella o intervallo.", "The first number, cell or range.");
const NUMR = A("num2", "number2", "Altri numeri, celle o intervalli (fino a 255).", "More numbers, cells or ranges (up to 255).", "r");
const VAL1 = A("val1", "value1", "Il primo valore, cella o intervallo.", "The first value, cell or range.");
const VALR = A("val2", "value2", "Altri valori, celle o intervalli.", "More values, cells or ranges.", "r");
const LOG1 = A("logico1", "logical1", "La prima condizione, VERO o FALSO.", "The first condition, TRUE or FALSE.");
const LOGR = A("logico2", "logical2", "Altre condizioni.", "More conditions.", "r");
const TEXT1 = A("testo", "text", "Il testo, o la cella che lo contiene.", "The text, or the cell holding it.");
const NUM = A("num", "number", "Il numero, o la cella che lo contiene.", "The number, or the cell holding it.");
const SERIAL = A("num_seriale", "serial_number", "La data o l'ora (un numero seriale o una cella).", "The date or time (a serial number or a cell).");
const DIGITS = A("num_cifre", "num_digits", "Quante cifre decimali tenere (negativo: a sinistra della virgola).", "How many decimal places to keep (negative: left of the point).");

export const CATEGORIES = ["math", "stat", "logic", "text", "date", "info"];

export const FUNCTIONS = {
  ABS: { cat: "math", args: [NUM], it: "Restituisce il valore assoluto di un numero (senza segno).", en: "Returns the absolute value of a number (without its sign)." },
  AND: { cat: "logic", args: [LOG1, LOGR], it: "VERO se tutte le condizioni sono vere.", en: "TRUE when all the conditions are true." },
  AVERAGE: { cat: "stat", args: [NUM1, NUMR], it: "Restituisce la media aritmetica dei numeri.", en: "Returns the arithmetic mean of the numbers." },
  CONCAT: { cat: "text", args: [A("testo1", "text1", "Il primo testo o intervallo.", "The first text or range."), A("testo2", "text2", "Altri testi o intervalli.", "More texts or ranges.", "r")], it: "Unisce più testi o intervalli in uno solo.", en: "Joins several texts or ranges into one." },
  CONCATENATE: { cat: "text", args: [A("testo1", "text1", "Il primo testo.", "The first text."), A("testo2", "text2", "Altri testi.", "More texts.", "r")], it: "Unisce più testi in uno solo.", en: "Joins several texts into one." },
  COUNT: { cat: "stat", args: [VAL1, VALR], it: "Conta le celle che contengono numeri.", en: "Counts the cells that contain numbers." },
  COUNTA: { cat: "stat", args: [VAL1, VALR], it: "Conta le celle non vuote.", en: "Counts the cells that are not empty." },
  COUNTBLANK: { cat: "stat", args: [A("intervallo", "range", "L'intervallo in cui contare le celle vuote.", "The range in which to count empty cells.")], it: "Conta le celle vuote di un intervallo.", en: "Counts the empty cells of a range." },
  DATE: { cat: "date", args: [A("anno", "year", "L'anno (da 1900 a 9999).", "The year (1900 to 9999)."), A("mese", "month", "Il mese (1–12; altri valori spostano l'anno).", "The month (1–12; other values move the year)."), A("giorno", "day", "Il giorno del mese.", "The day of the month.")], it: "Restituisce la data con anno, mese e giorno dati.", en: "Returns the date with the given year, month and day." },
  DAY: { cat: "date", args: [SERIAL], it: "Restituisce il giorno del mese (1–31) di una data.", en: "Returns the day of the month (1–31) of a date." },
  EXACT: { cat: "text", args: [A("testo1", "text1", "Il primo testo.", "The first text."), A("testo2", "text2", "Il secondo testo.", "The second text.")], it: "VERO se i due testi sono identici, maiuscole comprese.", en: "TRUE when the two texts are identical, case included." },
  FALSE: { cat: "logic", args: [], it: "Restituisce il valore logico FALSO.", en: "Returns the logical value FALSE." },
  HOUR: { cat: "date", args: [SERIAL], it: "Restituisce l'ora (0–23) di un orario.", en: "Returns the hour (0–23) of a time." },
  IF: {
    cat: "logic",
    args: [
      A("test", "logical_test", "La condizione da verificare.", "The condition to check."),
      A("se_vero", "value_if_true", "Il risultato quando la condizione è VERA.", "The result when the condition is TRUE.", "o"),
      A("se_falso", "value_if_false", "Il risultato quando la condizione è FALSA.", "The result when the condition is FALSE.", "o"),
    ],
    it: "Restituisce un valore se la condizione è vera, un altro se è falsa.",
    en: "Returns one value when the condition is true, another when it is false.",
  },
  IFERROR: { cat: "logic", args: [A("valore", "value", "Il valore o la formula da controllare.", "The value or formula to check."), A("se_errore", "value_if_error", "Il risultato quando c'è un errore.", "The result when there is an error.")], it: "Restituisce un valore alternativo quando la formula dà un errore.", en: "Returns another value when the formula gives an error." },
  IFNA: { cat: "logic", args: [A("valore", "value", "Il valore o la formula da controllare.", "The value or formula to check."), A("se_nd", "value_if_na", "Il risultato quando il valore è #N/D.", "The result when the value is #N/A.")], it: "Restituisce un valore alternativo quando la formula dà #N/D.", en: "Returns another value when the formula gives #N/A." },
  INT: { cat: "math", args: [NUM], it: "Arrotonda un numero per difetto all'intero più vicino.", en: "Rounds a number down to the nearest integer." },
  ISBLANK: { cat: "info", args: [A("valore", "value", "La cella da controllare.", "The cell to check.")], it: "VERO se la cella è vuota.", en: "TRUE when the cell is empty." },
  ISERROR: { cat: "info", args: [A("valore", "value", "Il valore da controllare.", "The value to check.")], it: "VERO se il valore è un errore.", en: "TRUE when the value is an error." },
  ISNUMBER: { cat: "info", args: [A("valore", "value", "Il valore da controllare.", "The value to check.")], it: "VERO se il valore è un numero.", en: "TRUE when the value is a number." },
  ISTEXT: { cat: "info", args: [A("valore", "value", "Il valore da controllare.", "The value to check.")], it: "VERO se il valore è un testo.", en: "TRUE when the value is text." },
  LEFT: { cat: "text", args: [TEXT1, A("num_caratt", "num_chars", "Quanti caratteri prendere (1 se omesso).", "How many characters to take (1 when left out).", "o")], it: "Restituisce i primi caratteri di un testo.", en: "Returns the first characters of a text." },
  LEN: { cat: "text", args: [TEXT1], it: "Restituisce il numero di caratteri di un testo.", en: "Returns the number of characters in a text." },
  LOWER: { cat: "text", args: [TEXT1], it: "Converte un testo in minuscolo.", en: "Converts a text to lower case." },
  MAX: { cat: "stat", args: [NUM1, NUMR], it: "Restituisce il numero più grande.", en: "Returns the largest number." },
  MID: { cat: "text", args: [TEXT1, A("inizio", "start_num", "La posizione del primo carattere (1 = il primo).", "The position of the first character (1 = the first)."), A("num_caratt", "num_chars", "Quanti caratteri prendere.", "How many characters to take.")], it: "Restituisce i caratteri al centro di un testo.", en: "Returns characters from the middle of a text." },
  MIN: { cat: "stat", args: [NUM1, NUMR], it: "Restituisce il numero più piccolo.", en: "Returns the smallest number." },
  MINUTE: { cat: "date", args: [SERIAL], it: "Restituisce i minuti (0–59) di un orario.", en: "Returns the minutes (0–59) of a time." },
  MOD: { cat: "math", args: [NUM, A("divisore", "divisor", "Il numero per cui dividere.", "The number to divide by.")], it: "Restituisce il resto della divisione.", en: "Returns the remainder of a division." },
  MONTH: { cat: "date", args: [SERIAL], it: "Restituisce il mese (1–12) di una data.", en: "Returns the month (1–12) of a date." },
  NA: { cat: "info", args: [], it: "Restituisce il valore di errore #N/D.", en: "Returns the error value #N/A." },
  NOT: { cat: "logic", args: [A("logico", "logical", "Il valore da invertire.", "The value to reverse.")], it: "Inverte un valore logico: VERO diventa FALSO e viceversa.", en: "Reverses a logical value: TRUE becomes FALSE and back." },
  NOW: { cat: "date", args: [], it: "Restituisce la data e l'ora correnti.", en: "Returns the current date and time." },
  OR: { cat: "logic", args: [LOG1, LOGR], it: "VERO se almeno una condizione è vera.", en: "TRUE when at least one condition is true." },
  PI: { cat: "math", args: [], it: "Restituisce il valore di pi greco (3,14159…).", en: "Returns the value of pi (3.14159…)." },
  POWER: { cat: "math", args: [NUM, A("potenza", "power", "L'esponente.", "The exponent.")], it: "Eleva un numero a una potenza.", en: "Raises a number to a power." },
  PRODUCT: { cat: "math", args: [NUM1, NUMR], it: "Moltiplica tutti i numeri.", en: "Multiplies all the numbers." },
  RIGHT: { cat: "text", args: [TEXT1, A("num_caratt", "num_chars", "Quanti caratteri prendere (1 se omesso).", "How many characters to take (1 when left out).", "o")], it: "Restituisce gli ultimi caratteri di un testo.", en: "Returns the last characters of a text." },
  ROUND: { cat: "math", args: [NUM, DIGITS], it: "Arrotonda un numero al numero di cifre indicato.", en: "Rounds a number to the given number of digits." },
  ROUNDDOWN: { cat: "math", args: [NUM, DIGITS], it: "Arrotonda un numero per difetto (verso lo zero).", en: "Rounds a number down (towards zero)." },
  ROUNDUP: { cat: "math", args: [NUM, DIGITS], it: "Arrotonda un numero per eccesso (lontano dallo zero).", en: "Rounds a number up (away from zero)." },
  SECOND: { cat: "date", args: [SERIAL], it: "Restituisce i secondi (0–59) di un orario.", en: "Returns the seconds (0–59) of a time." },
  SIGN: { cat: "math", args: [NUM], it: "Restituisce il segno: 1 se positivo, 0 se zero, -1 se negativo.", en: "Returns the sign: 1 if positive, 0 if zero, -1 if negative." },
  SQRT: { cat: "math", args: [NUM], it: "Restituisce la radice quadrata.", en: "Returns the square root." },
  SUM: { cat: "math", args: [NUM1, NUMR], it: "Somma tutti i numeri di un intervallo di celle.", en: "Adds all the numbers in a range of cells." },
  TEXT: { cat: "text", args: [A("valore", "value", "Il numero da scrivere come testo.", "The number to write as text."), A("formato", "format_text", "Il formato numerico, tra virgolette (\"0,00\").", "The number format, in quotes (\"0.00\").")], it: "Converte un numero in testo con il formato indicato.", en: "Converts a number to text with the given format." },
  TIME: { cat: "date", args: [A("ora", "hour", "L'ora (0–23).", "The hour (0–23)."), A("minuto", "minute", "I minuti (0–59).", "The minutes (0–59)."), A("secondo", "second", "I secondi (0–59).", "The seconds (0–59).")], it: "Restituisce l'orario con ore, minuti e secondi dati.", en: "Returns the time with the given hours, minutes and seconds." },
  TODAY: { cat: "date", args: [], it: "Restituisce la data di oggi.", en: "Returns today's date." },
  TRIM: { cat: "text", args: [TEXT1], it: "Toglie gli spazi in più da un testo (ne lascia uno tra le parole).", en: "Removes extra spaces from a text (one stays between words)." },
  TRUE: { cat: "logic", args: [], it: "Restituisce il valore logico VERO.", en: "Returns the logical value TRUE." },
  UPPER: { cat: "text", args: [TEXT1], it: "Converte un testo in maiuscolo.", en: "Converts a text to upper case." },
  VALUE: { cat: "text", args: [TEXT1], it: "Converte in numero un testo che rappresenta un numero.", en: "Converts a text that represents a number into a number." },
  WEEKDAY: { cat: "date", args: [SERIAL, A("tipo", "return_type", "1 (o omesso): domenica = 1; 2: lunedì = 1; 3: lunedì = 0.", "1 (or left out): Sunday = 1; 2: Monday = 1; 3: Monday = 0.", "o")], it: "Restituisce il giorno della settimana di una data.", en: "Returns the day of the week of a date." },
  YEAR: { cat: "date", args: [SERIAL], it: "Restituisce l'anno di una data.", en: "Returns the year of a date." },
};
