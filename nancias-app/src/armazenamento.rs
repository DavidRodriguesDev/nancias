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

/// Sufixo do arquivo preservado quando o estado em disco nao era um backup
/// valido: alterar o app nunca destroi o que ja estava la.
pub const INVALIDO: &str = "nancias.json.invalid";

/// Grava `texto` em `caminho` via arquivo temporario no mesmo diretorio.
///
/// O arquivo atual so e tocado depois que o novo estado ja esta inteiro no
/// tmp. Se o arquivo atual nao for um backup valido (ou estiver ilegivel),
/// ele e movido para `nancias.json.invalid` antes da troca, para o conteudo
/// (talvez recuperavel a mao) nao se perder.
pub(crate) fn salvar_texto(caminho: &Path, texto: &str) -> std::io::Result<()> {
    let mut temporario = caminho.as_os_str().to_owned();
    temporario.push(".tmp");
    let temporario = PathBuf::from(temporario);

    {
        let mut arquivo = fs::File::create(&temporario)?;
        arquivo.write_all(texto.as_bytes())?;
        arquivo.sync_all()?;
    }

    // `NotFound` e app novo. Um arquivo presente mas invalido ou ilegivel
    // nunca e sobrescrito: vai para `.invalid`, e o `.invalid` anterior nao e
    // apagado por um sufixo numerado.
    match fs::read_to_string(caminho) {
        Ok(anterior) if importar_backup(&anterior).is_err() => {
            fs::rename(caminho, proximo_invalido(caminho))?;
        }
        Err(erro) if erro.kind() != std::io::ErrorKind::NotFound => {
            fs::rename(caminho, proximo_invalido(caminho))?;
        }
        _ => {}
    }

    fs::rename(&temporario, caminho)?;

    // O rename so e duravel depois que o diretorio tambem vai para o disco.
    #[cfg(unix)]
    if let Some(dir) = caminho.parent() {
        fs::File::open(dir)?.sync_all()?;
    }
    Ok(())
}

/// Caminho livre para preservar o arquivo atual: `.invalid` se ninguem o
/// ocupa, senao `.invalid.1`, `.invalid.2`... Sem isso um segundo arquivo
/// corrompido apagaria o primeiro.
fn proximo_invalido(caminho: &Path) -> PathBuf {
    let base = format!("{}.invalid", caminho.display());
    let primeiro = PathBuf::from(&base);
    if !primeiro.exists() {
        return primeiro;
    }
    (1..)
        .map(|n| PathBuf::from(format!("{base}.{n}")))
        .find(|candidato| !candidato.exists())
        .expect("sempre ha um sufixo livre")
}
