export type TokenKind =
  | 'ident'
  | 'number'
  | 'string'
  | 'comma'
  | 'colon'
  | 'lbracket'
  | 'rbracket'
  | 'lparen'
  | 'rparen'
  | 'plus'
  | 'minus'
  | 'star'
  | 'slash'
  | 'percent'
  | 'shl'
  | 'shr'
  | 'amp'
  | 'pipe'
  | 'caret'
  | 'tilde'
  | 'eq'
  | 'dot'
  | 'question'
  | 'dollar';

export interface Token {
  kind: TokenKind;
  text: string;
  upper: string;
  numValue?: number;
  column: number;
}

export function stripComments(line: string): string {
  let quote: string | null = null;
  for (let i = 0; i < line.length; i++) {
    const ch = line[i];
    if (quote) {
      if (ch === quote) {
        if (i + 1 < line.length && line[i + 1] === quote) {
          i++;
        } else {
          quote = null;
        }
      }
      continue;
    }
    if (ch === "'" || ch === '"') {
      quote = ch;
    } else if (ch === ';') {
      return line.slice(0, i);
    }
  }
  return line;
}

export function parseNumberLiteral(raw: string, defaultRadix: 2 | 8 | 10 | 16 = 10): number | null {
  if (!raw) return null;
  const s = raw.replace(/_/g, '').toUpperCase();

  if (s.startsWith('0X')) {
    const body = s.slice(2);
    if (!body || !/^[0-9A-F]+$/.test(body)) return null;
    return parseInt(body, 16);
  }
  if (s.startsWith('0B') && !s.endsWith('H') && s.length > 2 && /^[01]+$/.test(s.slice(2)) && defaultRadix !== 16) {
    return parseInt(s.slice(2), 2);
  }

  const last = s[s.length - 1];
  if (last === 'H' && s.length > 1) {
    const body = s.slice(0, -1);
    if (!/^[0-9A-F]+$/.test(body)) return null;
    return parseInt(body, 16);
  }
  if (last === 'B' && s.length > 1 && defaultRadix !== 16) {
    const body = s.slice(0, -1);
    if (/^[01]+$/.test(body)) return parseInt(body, 2);
  }
  if ((last === 'O' || last === 'Q') && s.length > 1) {
    const body = s.slice(0, -1);
    if (/^[0-7]+$/.test(body)) return parseInt(body, 8);
  }
  if (last === 'D' && s.length > 1 && defaultRadix !== 16) {
    const body = s.slice(0, -1);
    if (/^[0-9]+$/.test(body)) return parseInt(body, 10);
  }

  if (defaultRadix === 16 && /^[0-9][0-9A-F]*$/.test(s)) {
    return parseInt(s, 16);
  }
  if (defaultRadix === 8 && /^[0-7]+$/.test(s)) {
    return parseInt(s, 8);
  }
  if (defaultRadix === 2 && /^[01]+$/.test(s)) {
    return parseInt(s, 2);
  }
  if (/^[0-9]+$/.test(s)) {
    return parseInt(s, 10);
  }
  return null;
}

export function tokenize(input: string, defaultRadix: 2 | 8 | 10 | 16 = 10): Token[] {
  const tokens: Token[] = [];
  let i = 0;
  const len = input.length;

  while (i < len) {
    const ch = input[i];
    if (ch === ' ' || ch === '\t' || ch === '\r' || ch === '\n') {
      i++;
      continue;
    }

    if (ch === ';') break;

    const col = i + 1;

    if (ch === "'" || ch === '"') {
      const quote = ch;
      let val = '';
      i++;
      while (i < len) {
        if (input[i] === quote) {
          if (i + 1 < len && input[i + 1] === quote) {
            val += quote;
            i += 2;
            continue;
          }
          i++;
          break;
        }
        val += input[i++];
      }
      tokens.push({ kind: 'string', text: val, upper: val, column: col });
      continue;
    }

    if (ch === '<' && i + 1 < len && input[i + 1] === '<') {
      tokens.push({ kind: 'shl', text: '<<', upper: '<<', column: col });
      i += 2;
      continue;
    }
    if (ch === '>' && i + 1 < len && input[i + 1] === '>') {
      tokens.push({ kind: 'shr', text: '>>', upper: '>>', column: col });
      i += 2;
      continue;
    }

    const singleMap: Record<string, TokenKind> = {
      ',': 'comma',
      ':': 'colon',
      '[': 'lbracket',
      ']': 'rbracket',
      '(': 'lparen',
      ')': 'rparen',
      '+': 'plus',
      '-': 'minus',
      '*': 'star',
      '/': 'slash',
      '%': 'percent',
      '&': 'amp',
      '|': 'pipe',
      '^': 'caret',
      '~': 'tilde',
      '=': 'eq',
      '.': 'dot',
    };

    if (singleMap[ch]) {
      tokens.push({ kind: singleMap[ch], text: ch, upper: ch, column: col });
      i++;
      continue;
    }

    if (ch === '?' && (i + 1 >= len || !/[A-Za-z0-9_@$?]/.test(input[i + 1]))) {
      tokens.push({ kind: 'question', text: '?', upper: '?', column: col });
      i++;
      continue;
    }

    if (ch === '$') {
      // emu8086 supports $3 meaning $+3, or plain $ for current location counter
      let j = i + 1;
      if (j < len && /[0-9]/.test(input[j])) {
        while (j < len && /[0-9]/.test(input[j])) j++;
        const num = parseInt(input.slice(i + 1, j), 10);
        tokens.push({ kind: 'dollar', text: '$', upper: '$', column: col });
        tokens.push({ kind: 'plus', text: '+', upper: '+', column: col + 1 });
        tokens.push({ kind: 'number', text: input.slice(i + 1, j), upper: input.slice(i + 1, j), numValue: num, column: col + 1 });
        i = j;
        continue;
      }
      tokens.push({ kind: 'dollar', text: '$', upper: '$', column: col });
      i++;
      continue;
    }

    if (/[0-9]/.test(ch)) {
      let j = i + 1;
      while (j < len && /[0-9A-Za-z_]/.test(input[j])) j++;
      const raw = input.slice(i, j);
      const parsed = parseNumberLiteral(raw, defaultRadix);
      if (parsed !== null) {
        tokens.push({ kind: 'number', text: raw, upper: raw.toUpperCase(), numValue: parsed, column: col });
      } else {
        tokens.push({ kind: 'ident', text: raw, upper: raw.toUpperCase(), column: col });
      }
      i = j;
      continue;
    }

    if (/[A-Za-z_@?]/.test(ch)) {
      let j = i + 1;
      while (j < len && /[A-Za-z0-9_@$?]/.test(input[j])) j++;
      const raw = input.slice(i, j);
      tokens.push({ kind: 'ident', text: raw, upper: raw.toUpperCase(), column: col });
      i = j;
      continue;
    }

    // Unknown char: skip gracefully
    i++;
  }

  return tokens;
}

export function splitTopLevelCommas(tokens: Token[]): Token[][] {
  if (tokens.length === 0) return [];
  const parts: Token[][] = [];
  let cur: Token[] = [];
  let depth = 0;
  for (const tok of tokens) {
    if (tok.kind === 'lparen' || tok.kind === 'lbracket') depth++;
    else if ((tok.kind === 'rparen' || tok.kind === 'rbracket') && depth > 0) depth--;

    if (tok.kind === 'comma' && depth === 0) {
      parts.push(cur);
      cur = [];
    } else {
      cur.push(tok);
    }
  }
  parts.push(cur);
  return parts;
}
