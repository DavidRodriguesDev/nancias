//! Persistencia do estado: o arquivo em disco e o proprio JSON do backup.
//!
//! Gravar sempre em `nancias.json.tmp` e renomear por cima do arquivo real
//! deixa o `nancias.json` intacto se o app morrer no meio da escrita.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use nancias_core::{Estado, exportar_backup, importar_backup};

/// Nome do arquivo de estado dentro do diretorio de dados do app.
pub const ARQUIVO: &str = "nancias.json";

/// Le o estado de `dir/nancias.json`.
///
/// Arquivo ausente nao e erro: app novo comeca vazio.
pub fn carregar(dir: &Path) -> Result<Estado, String> {
    let caminho = dir.join(ARQUIVO);
    let texto = match fs::read_to_string(&caminho) {
        Ok(texto) => texto,
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => return Ok(Estado::default()),
        Err(erro) => {
            return Err(format!(
                "nao foi possivel ler {}: {erro}",
                caminho.display()
            ));
        }
    };
    importar_backup(&texto).map_err(|erro| format!("{}: {erro}", caminho.display()))
}

/// Escreve o estado em `dir/nancias.json` de forma atomica.
pub fn salvar(dir: &Path, estado: &Estado) -> Result<(), String> {
    if let Err(erro) = fs::create_dir_all(dir) {
        return Err(format!("nao foi possivel criar {}: {erro}", dir.display()));
    }
    salvar_texto(&dir.join(ARQUIVO), &exportar_backup(estado))
        .map_err(|erro| format!("nao foi possivel salvar em {}: {erro}", dir.display()))
}

/// Grava `texto` em `caminho` via arquivo temporario no mesmo diretorio.
pub(crate) fn salvar_texto(caminho: &Path, texto: &str) -> std::io::Result<()> {
    let mut temporario = caminho.as_os_str().to_owned();
    temporario.push(".tmp");
    let temporario = PathBuf::from(temporario);

    {
        let mut arquivo = fs::File::create(&temporario)?;
        arquivo.write_all(texto.as_bytes())?;
        arquivo.sync_all()?;
    }
    fs::rename(&temporario, caminho)
}
