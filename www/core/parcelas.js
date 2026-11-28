// Divisao de um valor em parcelas inteiras que somam exatamente o total.

export function dividirParcelas(total, n) {
  if (!Number.isInteger(total) || total < 0) {
    throw new Error("total deve ser inteiro e maior ou igual a zero");
  }
  if (!Number.isInteger(n) || n < 1) {
    throw new Error("numero de parcelas deve ser inteiro e maior que zero");
  }
  const base = Math.floor(total / n);
  const sobra = total - base * n;
  return Array.from({ length: n }, (_, indice) => (indice < sobra ? base + 1 : base));
}
