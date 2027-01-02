import { describe, expect, it } from "vitest";
import { isValidBackupPassphrase } from "@/domain/backup-passphrase";

describe("isValidBackupPassphrase", () => {
  it("accepts strong passphrases, multi-word phrases, and Unicode scalar counts", () => {
    for (const valid of [
      "strong-recovery-passphrase-2026",
      "frase-chave-segura-2026",
      "cafe livro nuvem pedra",
      "MinhaSenha2026",
      "😀😀😀😀😀😀aA1!2@",
      "abcdefghijkⅠ", // Unicode Uppercase (Nl) + lowercase
      "ABCDEFGHJKLª", // Unicode Lowercase (Lo) + uppercase
      "cafe\u00A0livro\u2003nuvem\u00A0pedra", // Unicode White_Space separators
    ]) {
      expect(isValidBackupPassphrase(valid)).toBe(true);
    }
  });

  it("rejects untrimmed, short, overlong, control-character, BOM, and low-entropy passphrases", () => {
    const tooLong = `Aa1!${"b".repeat(125)}`;
    for (const invalid of [
      "short",
      " 1234567890ab",
      "1234567890ab ",
      " 1234567890ab ",
      "\u00A0MinhaSenha2026",
      "MinhaSenha2026\u2003",
      "\uFEFFMinhaSenha2026",
      "Minha\uFEFFSenha2026",
      "aaaaaaaaaaaa",
      "abababababab",
      "123456789012",
      "abcdefghijkl",
      "abcdefghijkª", // Both are Unicode Lowercase -> only 1 class, < 4 words
      "ab\ncdefgh12345",
      "ab\tcdefgh12345",
      "😀😀😀😀😀aA1!2", // 10 Unicode scalars even though UTF-16 length is 15
      tooLong,
    ]) {
      expect(isValidBackupPassphrase(invalid)).toBe(false);
    }
  });
});
