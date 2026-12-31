//! Execucao de um processo externo curto respeitando o tempo limite.

use std::ffi::OsStr;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Monta um comando que nao abre janela de console no Windows.
pub(crate) fn comando_oculto(programa: impl AsRef<OsStr>) -> Command {
    let mut comando = Command::new(programa);
    comando.creation_flags(CREATE_NO_WINDOW);
    comando
}

/// Devolve a saida padrao aparada, ou `None` em erro ou estouro de tempo.
pub fn executar(caminho: &str, argumentos: &str, tempo_limite_ms: u32) -> Option<String> {
    let mut cmd = comando_oculto(caminho);
    for token in dividir_comando(argumentos) {
        cmd.arg(token);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut filho = cmd.spawn().ok()?;

    let mut stdout = filho.stdout.take()?;
    let leitura_saida = thread::spawn(move || {
        let mut dados = Vec::new();
        let _ = stdout.read_to_end(&mut dados);
        dados
    });
    let mut stderr = filho.stderr.take()?;
    let leitura_erro = thread::spawn(move || {
        let mut dados = Vec::new();
        let _ = stderr.read_to_end(&mut dados);
        dados
    });

    let inicio = Instant::now();
    let limite = Duration::from_millis(tempo_limite_ms as u64);
    loop {
        match filho.try_wait() {
            Ok(Some(_status)) => break,
            Ok(None) => {
                if inicio.elapsed() >= limite {
                    let _ = filho.kill();
                    let _ = filho.wait();
                    // Nao aguardar as leitoras: um neto do processo pode ter
                    // herdado o pipe e so o fecha ao terminar por conta propria.
                    return None;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return None,
        }
    }

    let dados = leitura_saida.join().ok()?;
    let _ = leitura_erro.join();
    Some(String::from_utf8_lossy(&dados).trim().to_string())
}

/// Divide uma linha de comando respeitando aspas, como o `DividirComando` do C#.
pub fn dividir_comando(comando: &str) -> Vec<String> {
    let mut partes: Vec<String> = Vec::new();
    let mut atual = String::new();
    let mut dentro_de_aspas = false;
    let mut tem_token = false;
    for c in comando.chars() {
        if c == '"' {
            dentro_de_aspas = !dentro_de_aspas;
            tem_token = true;
            continue;
        }
        if !dentro_de_aspas && c.is_whitespace() {
            if tem_token || !atual.is_empty() {
                partes.push(std::mem::take(&mut atual));
                tem_token = false;
            }
            continue;
        }
        atual.push(c);
        tem_token = true;
    }
    if tem_token || !atual.is_empty() {
        partes.push(atual);
    }
    partes
}

#[cfg(test)]
mod test {
    use std::time::Duration;

    use super::dividir_comando;
    use super::executar;

    // Processo externo rapido devolve a saida aparada.
    #[test]
    fn executa_e_le_saida() {
        let saida = executar("cmd", "/c echo ola-teste", 5000);
        assert_eq!(saida.as_deref(), Some("ola-teste"));
    }

    // Processo externo lento e encerrado no limite, sem esperar o fim.
    #[test]
    fn respeita_limite_de_tempo() {
        let inicio = std::time::Instant::now();
        let saida = executar("cmd", "/c ping -n 6 127.0.0.1 >nul", 600);
        assert_eq!(saida, None);
        assert!(inicio.elapsed() < Duration::from_secs(3));
    }

    // A divisao de comando respeita aspas e espacos.
    #[test]
    fn divide_respeitando_aspas() {
        assert_eq!(dividir_comando("query -ets"), vec!["query", "-ets"]);
        assert_eq!(
            dividir_comando(r#""C:\Pasta Com Espaço\app.exe" /flag"#),
            vec![r"C:\Pasta Com Espaço\app.exe", "/flag"]
        );
        assert!(dividir_comando("  ").is_empty());
    }
}
