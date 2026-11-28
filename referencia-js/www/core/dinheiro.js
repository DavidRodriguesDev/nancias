// Formatacao e leitura de dinheiro em centavos inteiros.

export function formatarBRL(centavos) {
  if (!Number.isInteger(centavos)) {
    throw new Error("valor deve ser inteiro em centavos");
  }
  const negativo = centavos < 0;
  const absoluto = Math.abs(centavos);
  const reais = Math.floor(absoluto / 100);
  const restante = absoluto % 100;
  const reaisTexto = String(reais).replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  const texto = `R$ ${reaisTexto},${String(restante).padStart(2, "0")}`;
  return negativo ? `-${texto}` : texto;
}

export function lerBRL(texto) {
  if (typeof texto !== "string") {
    throw new Error("valor invalido");
  }
  let limpo = texto.trim();
  if (limpo === "") {
    throw new Error("valor vazio");
  }
  limpo = limpo.replace(/^R\$\s*/, "").trim();
  if (limpo === "") {
    throw new Error("valor vazio");
  }
  if (limpo.includes("-")) {
    throw new Error("valor negativo nao permitido");
  }
  if (!/^(?:\d{1,3}(?:\.\d{3})+|\d+)(?:,\d{1,2})?$/.test(limpo)) {
    throw new Error("valor invalido");
  }
  const [inteiro, decimal = ""] = limpo.split(",");
  const semPontos = inteiro.replace(/\./g, "");
  const centavos = Number(semPontos) * 100 + Number(decimal.padEnd(2, "0") || "0");
  return centavos;
}
