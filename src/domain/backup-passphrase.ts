export const MIN_BACKUP_PASSPHRASE_CHARS = 12;
export const MAX_BACKUP_PASSPHRASE_CHARS = 128;
const MIN_BACKUP_PASSPHRASE_DISTINCT_CHARS = 6;
const MIN_BACKUP_PASSPHRASE_WORDS = 4;

export const BACKUP_PASSPHRASE_ERROR_MESSAGE =
  "A frase-chave de recuperação deve ter pelo menos 12 caracteres (máx. 128), sem espaços nas pontas, com ao menos 6 caracteres diferentes e 2 tipos (letras, números ou símbolos) ou 4 palavras.";

const EDGE_WHITESPACE_REGEX = /^\p{White_Space}|\p{White_Space}$/u;
const WHITESPACE_RUN_REGEX = /\p{White_Space}+/u;
const CONTROL_OR_BOM_REGEX = /[\p{Cc}\uFEFF]/u;
const LOWERCASE_REGEX = /\p{Lowercase}/u;
const UPPERCASE_REGEX = /\p{Uppercase}/u;
const DIGIT_REGEX = /[0-9]/;
const SYMBOL_REGEX = /[^\p{Alphabetic}\p{Number}\p{White_Space}]/u;

/**
 * Mirrors Rust `domain::value_objects::validate_backup_passphrase` using Unicode scalar value
 * counts (`Array.from`) and identical Unicode binary properties so frontend validation and
 * backend SQLCipher encryption stay consistent across edge cases.
 */
export function isValidBackupPassphrase(passphrase: string): boolean {
  if (EDGE_WHITESPACE_REGEX.test(passphrase)) {
    return false;
  }
  if (CONTROL_OR_BOM_REGEX.test(passphrase)) {
    return false;
  }

  const chars = Array.from(passphrase);
  if (chars.length < MIN_BACKUP_PASSPHRASE_CHARS || chars.length > MAX_BACKUP_PASSPHRASE_CHARS) {
    return false;
  }

  const distinct = new Set(chars);
  if (distinct.size < MIN_BACKUP_PASSPHRASE_DISTINCT_CHARS) {
    return false;
  }

  const wordCount = passphrase.split(WHITESPACE_RUN_REGEX).filter(Boolean).length;
  const classCount =
    Number(LOWERCASE_REGEX.test(passphrase)) +
    Number(UPPERCASE_REGEX.test(passphrase)) +
    Number(DIGIT_REGEX.test(passphrase)) +
    Number(SYMBOL_REGEX.test(passphrase));

  return wordCount >= MIN_BACKUP_PASSPHRASE_WORDS || classCount >= 2;
}
