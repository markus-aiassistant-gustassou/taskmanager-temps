//! Agregacao pura dos registros do SRUM em linhas por aplicativo.

use std::collections::HashMap;
use std::path::Path;

use crate::historico_aplicativos::{
    ItemHistoricoAplicativo, RegistroUsoSrum, TipoAplicativoHistorico, PERIODO_SEGUNDOS,
};

/// Contas de sistema sempre incluidas quando o programa roda como administrador.
const CONTAS_SISTEMA: [&str; 3] = ["S-1-5-18", "S-1-5-19", "S-1-5-20"];
/// Inicio do periodo de 30 dias para um instante informado.
pub fn periodo_inicio(agora_unix: i64) -> i64 {
    agora_unix - PERIODO_SEGUNDOS
}

/// Segundos de CPU a partir dos ciclos e da frequencia informada.
pub fn segundos_de_cpu(ciclos: u64, ciclos_por_segundo: f64) -> f64 {
    if ciclos_por_segundo > 0.0 {
        ciclos as f64 / ciclos_por_segundo
    } else {
        0.0
    }
}

/// Valor de um campo do registro: tipo 1 guarda 64 bits, tipo 0 guarda 32 bits.
pub fn valor_de_campo(campos: &[(u32, u32, u64)], id_procurado: u32) -> u64 {
    for (id, tipo, valor) in campos {
        if *id != id_procurado {
            continue;
        }
        return match *tipo {
            1 => *valor,
            0 => (*valor & 0xFFFF_FFFF) as u64,
            _ => 0,
        };
    }
    0
}

/// Familia de um pacote no formato nome_versao_arquitetura_recurso_publicador.
pub fn familia_do_pacote(nome_completo: &str) -> String {
    let partes: Vec<&str> = nome_completo.split('_').collect();
    if partes.len() == 5 {
        format!("{}_{}", partes[0], partes[4])
    } else {
        nome_completo.to_string()
    }
}

/// Nome curto de um aplicativo a partir do nome bruto do registro.
pub fn nome_curto(tipo: TipoAplicativoHistorico, nome_app: &str) -> String {
    match tipo {
        TipoAplicativoHistorico::Pacote => nome_app.split('_').next().unwrap_or(nome_app).to_string(),
        TipoAplicativoHistorico::Servico => nome_app.to_string(),
        TipoAplicativoHistorico::Programa => nome_app
            .rsplit('\\')
            .next()
            .unwrap_or(nome_app)
            .to_string(),
    }
}

/// Chave estavel do aplicativo: programas ignoram pastas de versao, pacotes usam a familia.
pub fn chave_do_aplicativo(tipo: TipoAplicativoHistorico, nome_app: &str) -> String {
    match tipo {
        TipoAplicativoHistorico::Pacote => {
            format!("package:{}", familia_do_pacote(nome_app).to_uppercase())
        }
        TipoAplicativoHistorico::Servico => format!("service:{}", nome_app.to_uppercase()),
        TipoAplicativoHistorico::Programa => format!("program:{}", chave_programa(nome_app)),
    }
}

/// Chave de programa sem as pastas intermediarias de versao.
fn chave_programa(caminho_nt: &str) -> String {
    let maiusculo = caminho_nt.to_uppercase();
    let partes: Vec<&str> = maiusculo.split('\\').collect();
    let total = partes.len();
    let mut resultado = String::with_capacity(maiusculo.len());
    let mut primeiro = true;
    for (indice, parte) in partes.iter().enumerate() {
        if indice + 1 < total && eh_pasta_versao(parte) {
            continue;
        }
        if !primeiro {
            resultado.push('\\');
        }
        primeiro = false;
        resultado.push_str(parte);
    }
    resultado
}

/// Verdadeiro quando a pasta parece ser uma versao ou um hash de build.
fn eh_pasta_versao(parte: &str) -> bool {
    if parte.is_empty() || !parte.chars().any(|c| c.is_ascii_digit()) {
        return false;
    }
    parte.contains('.')
        || (parte.len() >= 8 && parte.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Verdadeiro quando o SID entra no historico exibido.
pub fn eh_sid_incluido(sid: Option<&str>, usuario_atual: Option<&str>) -> bool {
    let Some(sid) = sid else {
        return true;
    };
    if sid.is_empty() {
        return true;
    }
    if let Some(atual) = usuario_atual {
        if sid.eq_ignore_ascii_case(atual) {
            return true;
        }
    }
    CONTAS_SISTEMA.iter().any(|conta| sid.eq_ignore_ascii_case(conta))
}

/// Verdadeiro quando o nome corresponde ao texto de busca.
pub fn corresponde_busca(nome: &str, filtro: &str) -> bool {
    let termo = filtro.trim();
    if termo.is_empty() {
        return true;
    }
    nome.to_lowercase().contains(&termo.to_lowercase())
}

/// Converte um caminho NT do SRUM para letra de unidade usando o mapa informado.
pub fn converter_com_mapa(caminho_nt: &str, mapa: &HashMap<String, String>) -> Option<String> {
    let bytes = caminho_nt.as_bytes();
    if bytes.len() >= 3 && bytes[1] == b':' && bytes[2] == b'\\' {
        return Some(caminho_nt.to_string());
    }
    const PREFIXO: &str = "\\Device\\";
    let inicio = caminho_nt.get(..PREFIXO.len())?;
    if !inicio.eq_ignore_ascii_case(PREFIXO) {
        return None;
    }
    let fim_dispositivo = caminho_nt[PREFIXO.len()..].find('\\').map(|pos| pos + PREFIXO.len())?;
    if fim_dispositivo <= 0 {
        return None;
    }
    let dispositivo = &caminho_nt[..fim_dispositivo];
    for (chave, letra) in mapa {
        if chave.eq_ignore_ascii_case(dispositivo) {
            return Some(format!("{letra}{}", &caminho_nt[fim_dispositivo..]));
        }
    }
    None
}

/// Acumulador interno de um aplicativo durante a agregacao.
struct Acumulador {
    tipo: TipoAplicativoHistorico,
    nome: String,
    nome_so_minusculo: bool,
    ciclos: u64,
    enviados: u64,
    recebidos: u64,
    notificacoes: u64,
    ultimo_caminho_nt: Option<String>,
    ultimo_momento: i64,
}

impl Acumulador {
    /// Soma um registro e guarda o caminho mais recente de programas.
    fn somar(&mut self, registro: &RegistroUsoSrum, curto: &str, curto_tem_maiuscula: bool) {
        self.ciclos = self.ciclos.saturating_add(registro.ciclos);
        self.enviados = self.enviados.saturating_add(registro.bytes_enviados);
        self.recebidos = self.recebidos.saturating_add(registro.bytes_recebidos);
        self.notificacoes = self.notificacoes.saturating_add(registro.bytes_notificacoes);

        if self.nome_so_minusculo && curto_tem_maiuscula {
            self.nome = curto.to_string();
            self.nome_so_minusculo = false;
        }
        if registro.tipo == TipoAplicativoHistorico::Programa && registro.momento_unix >= self.ultimo_momento {
            self.ultimo_momento = registro.momento_unix;
            self.ultimo_caminho_nt = Some(registro.nome_app.clone());
        }
    }
}

/// Soma os registros em uma linha por aplicativo, resolvendo nome e caminho
/// pelas funcoes injetadas.
pub fn agregar<F, R, D>(
    registros: &[RegistroUsoSrum],
    ciclos_por_segundo: f64,
    filtro_sid: F,
    resolver_caminho: R,
    obter_descricao: D,
) -> Vec<ItemHistoricoAplicativo>
where
    F: Fn(Option<&str>) -> bool,
    R: Fn(&str) -> Option<String>,
    D: Fn(&str) -> String,
{
    let mut ordem: Vec<String> = Vec::new();
    let mut apps: HashMap<String, Acumulador> = HashMap::new();
    let mut cache: HashMap<(TipoAplicativoHistorico, &str), (String, String, bool)> = HashMap::new();
    for registro in registros {
        if registro.nome_app.is_empty() || !filtro_sid(registro.sid.as_deref()) {
            continue;
        }
        let assinatura = (registro.tipo, registro.nome_app.as_str());
        let (chave, curto, curto_tem_maiuscula) = match cache.get(&assinatura) {
            Some(entrada) => entrada,
            None => {
                let chave = chave_do_aplicativo(registro.tipo, &registro.nome_app);
                let curto = nome_curto(registro.tipo, &registro.nome_app);
                let tem_maiuscula = curto != curto.to_lowercase();
                cache.insert(
                    (registro.tipo, registro.nome_app.as_str()),
                    (chave, curto, tem_maiuscula),
                );
                &cache[&assinatura]
            }
        };
        if let Some(app) = apps.get_mut(chave) {
            app.somar(registro, curto, *curto_tem_maiuscula);
        } else {
            let mut app = Acumulador {
                tipo: registro.tipo,
                nome: curto.clone(),
                nome_so_minusculo: curto == &curto.to_lowercase(),
                ciclos: 0,
                enviados: 0,
                recebidos: 0,
                notificacoes: 0,
                ultimo_caminho_nt: None,
                ultimo_momento: i64::MIN,
            };
            app.somar(registro, curto, *curto_tem_maiuscula);
            ordem.push(chave.clone());
            apps.insert(chave.clone(), app);
        }
    }

    let mut itens = Vec::new();
    for chave in ordem {
        let Some(app) = apps.get(&chave) else {
            continue;
        };
        let mut caminho_dos: Option<String> = None;
        let mut nome_exibicao = app.nome.clone();
        if app.tipo == TipoAplicativoHistorico::Programa {
            if let Some(ultimo) = &app.ultimo_caminho_nt {
                caminho_dos = resolver_caminho(ultimo);
                if let Some(caminho) = &caminho_dos {
                    let descricao = obter_descricao(caminho);
                    let descricao = descricao.trim();
                    if !descricao.is_empty() {
                        nome_exibicao = descricao.to_string();
                    }
                    if !Path::new(caminho).exists() {
                        caminho_dos = None;
                    }
                }
            }
        }
        itens.push(ItemHistoricoAplicativo {
            chave,
            nome: app.nome.clone(),
            nome_exibicao,
            tipo: app.tipo,
            caminho_imagem: caminho_dos.unwrap_or_default(),
            cpu_segundos: segundos_de_cpu(app.ciclos, ciclos_por_segundo),
            bytes_enviados: app.enviados,
            bytes_recebidos: app.recebidos,
            bytes_notificacoes: app.notificacoes,
        });
    }
    itens
}
#[cfg(test)]
mod test {
    use crate::historico_aplicativos::TipoAplicativoHistorico::*;
    use super::*;

    // Monta um registro SRUM de teste com SID informado.
    fn registro(tipo: TipoAplicativoHistorico, nome: &str, sid: Option<&str>, momento: i64) -> RegistroUsoSrum {
        RegistroUsoSrum {
            momento_unix: momento,
            tipo,
            nome_app: nome.to_string(),
            sid: sid.map(str::to_string),
            ciclos: 0,
            bytes_enviados: 0,
            bytes_recebidos: 0,
            bytes_notificacoes: 0,
        }
    }

    // Periodo, conversao de ciclos e leitura de campo seguem o C#.
    #[test]
    fn periodo_ciclos_e_campos() {
        assert_eq!(periodo_inicio(1_000_000), 1_000_000 - PERIODO_SEGUNDOS);
        assert!((segundos_de_cpu(4_000_000_000, 1e9) - 4.0).abs() < 0.001);
        let campos = [(3u32, 1u32, 0x1_0000_0300u64)];
        assert_eq!(valor_de_campo(&campos, 3), 0x1_0000_0300);
        let campos32 = [(3u32, 0u32, 0x1_0000_0300u64)];
        assert_eq!(valor_de_campo(&campos32, 3), 0x300);
        let campos_outro = [(3u32, 2u32, 123u64)];
        assert_eq!(valor_de_campo(&campos_outro, 3), 0);
    }

    // Chaves ignoram pasta de versao, usam familia no pacote e ignoram caixa no servico.
    #[test]
    fn chaves_de_aplicativo() {
        let antiga = chave_do_aplicativo(Programa, r"\Device\HarddiskVolume3\Users\G\App\app-1.2.3\App.exe");
        let nova = chave_do_aplicativo(Programa, r"\device\harddiskvolume3\users\g\app\app.exe");
        assert_eq!(antiga, nova);
        assert_eq!(
            chave_do_aplicativo(Pacote, "Vendor.App_1.0.0.0_x64__abc"),
            "package:VENDOR.APP_ABC"
        );
        assert_eq!(
            chave_do_aplicativo(Servico, "DiagTrack"),
            chave_do_aplicativo(Servico, "diagtrack")
        );
        assert_eq!(nome_curto(Pacote, "Vendor.App_1.0_x64__abc"), "Vendor.App");
        assert_eq!(nome_curto(Programa, r"C:\Apps\App.exe"), "App.exe");
    }

    // SID ausente, do usuario e de sistema entram; o de outro usuario nao.
    #[test]
    fn sid_incluido() {
        assert!(eh_sid_incluido(None, Some("S-1-5-21-1")));
        assert!(eh_sid_incluido(Some("S-1-5-21-1"), Some("s-1-5-21-1")));
        assert!(eh_sid_incluido(Some("S-1-5-18"), Some("S-1-5-21-1")));
        assert!(!eh_sid_incluido(Some("S-1-5-21-9999"), Some("S-1-5-21-1")));
        assert!(corresponde_busca("Aplicativo Amigável", "amigável"));
        assert!(!corresponde_busca("Aplicativo Amigável", "zzzz"));
    }

    // Conversao de caminho NT usa o mapa de dispositivos informado.
    #[test]
    fn converte_caminho_nt() {
        let mut mapa = HashMap::new();
        mapa.insert(r"\Device\HarddiskVolume3".to_string(), "C:".to_string());
        assert_eq!(
            converter_com_mapa(r"\Device\HarddiskVolume3\Apps\App.exe", &mapa).as_deref(),
            Some(r"C:\Apps\App.exe")
        );
        assert_eq!(converter_com_mapa(r"C:\Apps\App.exe", &mapa).as_deref(), Some(r"C:\Apps\App.exe"));
        assert_eq!(converter_com_mapa(r"\Outro\App.exe", &mapa), None);
    }

    // Registros de teste do C#: soma programa, exclui outro usuario e mantem sistema.
    #[test]
    fn agregar_soma_e_filtra() {
        let usuario = "S-1-5-21-1000";
        let mut r1 = registro(Programa, r"\Device\HarddiskVolume3\App\App.exe", Some(usuario), 100);
        r1.ciclos = 3_000_000_000;
        r1.bytes_enviados = 1000;
        r1.bytes_recebidos = 5000;
        r1.bytes_notificacoes = 2048;
        let mut r2 = registro(Programa, r"\device\harddiskvolume3\app\app.exe", Some(usuario), 200);
        r2.ciclos = 1_000_000_000;
        let r3 = registro(Servico, "DiagTrack", Some("S-1-5-18"), 100);
        let r4 = registro(Pacote, "Vendor.App_1.0.0.0_x64__abc", Some(usuario), 100);
        let r5_raw = registro(Programa, r"\Device\HarddiskVolume3\App\Outro.exe", Some("S-1-5-21-9999"), 100);
        let mut r5 = r5_raw;
        r5.ciclos = 999_000_000_000;
        let registros = vec![r1, r2, r3, r4, r5];

        let itens = agregar(
            &registros,
            1e9,
            |sid| eh_sid_incluido(sid, Some(usuario)),
            |caminho| {
                if caminho.to_lowercase().contains("app.exe") {
                    Some(r"C:\Apps\App.exe".to_string())
                } else {
                    None
                }
            },
            |_| "Aplicativo Amigável".to_string(),
        );
        assert_eq!(itens.len(), 3);
        let programa = itens.iter().find(|i| i.tipo == Programa).expect("programa");
        assert!((programa.cpu_segundos - 4.0).abs() < 0.001);
        assert_eq!(programa.bytes_enviados, 1000);
        assert_eq!(programa.bytes_recebidos, 5000);
        assert_eq!(programa.bytes_notificacoes, 2048);
        assert_eq!(programa.nome_exibicao, "Aplicativo Amigável");
        assert!(itens.iter().all(|i| !i.nome.contains("Outro")));
        assert!(itens.iter().any(|i| i.nome == "DiagTrack"));
    }
}
