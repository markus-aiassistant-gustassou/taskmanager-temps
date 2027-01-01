use std::path::Path;

use super::*;

/// Apaga a tarefa de teste ao final, mesmo se houver falha.
struct GuardaTarefa {
    nome: String,
}

impl Drop for GuardaTarefa {
    /// Apaga a tarefa temporaria criada pelo teste.
    fn drop(&mut self) {
        let _ = schtasks(&[
            "/Delete".to_string(),
            "/TN".to_string(),
            self.nome.clone(),
            "/F".to_string(),
        ]);
    }
}

// XML escapa caminhos com caracteres especiais e usa o usuario e o privilegio certos.
#[test]
fn xml_com_escape_usuario_e_privilegio() {
    let exe = Path::new(r"C:\Program Files\A & B\taskmanager-temps.exe");
    let xml = gerar_xml_comando(exe, ARGUMENTO_TAREFA, Path::new(r"C:\Program Files\A & B"), "S-1-5-21-1");
    assert!(xml.contains("<Command>C:\\Program Files\\A &amp; B\\taskmanager-temps.exe</Command>"));
    assert!(xml.contains("<Arguments>--iniciado-pela-tarefa</Arguments>"));
    assert!(xml.contains("<WorkingDirectory>C:\\Program Files\\A &amp; B</WorkingDirectory>"));
    assert!(xml.contains("<UserId>S-1-5-21-1</UserId>"));
    assert!(xml.contains("<LogonType>InteractiveToken</LogonType>"));
    assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
    assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
    assert!(xml.contains("<AllowStartOnDemand>true</AllowStartOnDemand>"));
    assert!(xml.contains("<MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>"));
    assert!(tarefa_confere_xml(&xml, exe));
    assert!(!tarefa_confere_xml(&xml, Path::new(r"C:\Outra\app.exe")));
}

// Comparacao de comando ignora aspas, maiusculas e barra final.
#[test]
fn comparacao_de_comando_normaliza() {
    let xml = r#"<Task><Actions><Exec><Command>"C:\Program Files\App\APP.EXE"</Command></Exec></Actions></Task>"#;
    assert!(tarefa_confere_xml(xml, Path::new(r"c:\program files\app\app.exe\")));
    assert!(!tarefa_confere_xml(xml, Path::new(r"c:\program files\outro\app.exe")));
    assert!(!tarefa_confere_xml("<Task></Task>", Path::new(r"C:\app.exe")));
}

// Pastas protegidas exigem o separador depois do nome, para nao confundir nomes parecidos.
#[test]
fn caminho_protegido_respeita_limite_da_pasta() {
    let pastas = [r"C:\Program Files", r"C:\Program Files (x86)"];
    assert!(caminho_protegido(
        Path::new(r"C:\Program Files\Gerenciador de Temperaturas\taskmanager-temps.exe"),
        &pastas
    ));
    assert!(caminho_protegido(
        Path::new(r"c:\program files (x86)\App\app.exe"),
        &pastas
    ));
    assert!(!caminho_protegido(
        Path::new(r"C:\Program Files Outro\app.exe"),
        &pastas
    ));
    assert!(!caminho_protegido(
        Path::new(r"C:\Users\Exemplo\Downloads\taskmanager-temps.exe"),
        &pastas
    ));
}

// Cria, consulta, inicia e apaga uma tarefa temporaria real no Windows.
#[test]
fn tarefa_temporaria_e_criada_consultada_iniciada_e_apagada() {
    if !crate::elevacao::processo_elevado() {
        eprintln!("pulado: o teste de tarefa agendada exige administrador");
        return;
    }
    let nome = format!("GT-Teste-Tarefa-{}", std::process::id());
    let _guarda = GuardaTarefa { nome: nome.clone() };
    let sid = crate::historico_sampler::sid_usuario_atual().expect("SID do usuario atual");
    let comando = Path::new(r"C:\Windows\System32\cmd.exe");
    let xml = gerar_xml_comando(comando, "/c exit 0", Path::new(r"C:\Windows\System32"), &sid);
    registrar_tarefa_com_xml(&nome, &xml).expect("criar tarefa temporaria");
    let lido = consultar_xml_com(&nome).expect("consultar tarefa temporaria");
    assert!(tarefa_confere_xml(&lido, comando));
    iniciar_tarefa_com(&nome).expect("iniciar tarefa temporaria");
    remover_tarefa_com(&nome).expect("apagar tarefa temporaria");
    assert!(consultar_xml_com(&nome).is_none());
}
