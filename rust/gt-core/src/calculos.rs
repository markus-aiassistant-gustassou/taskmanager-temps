//! Calculos de uso de CPU, disco e mapa de calor.

/// Percentual de CPU a partir da diferenca de tempo de CPU.
pub fn percentual_cpu(delta_ticks: i64, segundos_decorridos: f64, processadores: u32) -> f64 {
    if segundos_decorridos <= 0.0 || processadores == 0 || delta_ticks <= 0 {
        return 0.0;
    }
    let segundos_cpu = delta_ticks as f64 / 10_000_000.0;
    let valor = segundos_cpu / segundos_decorridos * 100.0 / processadores as f64;
    valor.clamp(0.0, 100.0)
}

/// Taxa de bytes por segundo a partir da diferenca acumulada.
pub fn taxa_bytes_por_segundo(delta_bytes: u64, segundos_decorridos: f64) -> f64 {
    if segundos_decorridos <= 0.0 {
        0.0
    } else {
        delta_bytes as f64 / segundos_decorridos
    }
}

/// Intensidade do mapa de calor entre 0 e 1, com reforco visual.
pub fn fracao_mapa_de_calor(valor: f64, maximo: f64) -> f64 {
    if valor <= 0.0 || maximo <= 0.0 {
        return 0.0;
    }
    (valor / maximo).clamp(0.0, 1.0).sqrt()
}

/// Nome sem a extensao do executavel.
pub fn nome_sem_extensao(nome_executavel: &str) -> String {
    let nome = nome_executavel.trim();
    let base = nome.rsplit(['\\', '/']).next().unwrap_or(nome);
    match base.rfind('.') {
        Some(posicao) if posicao > 0 => base[..posicao].to_string(),
        _ => base.to_string(),
    }
}

/// Nome do grupo de um processo na pagina Processos.
pub fn nome_do_grupo(
    pid: u32,
    nome_executavel: &str,
    nome_amigavel: &str,
    primeiro_servico: Option<&str>,
) -> String {
    if pid == 0 || pid == 4 {
        return "NT Kernel & System".to_string();
    }
    let exe = nome_executavel.trim();
    if exe.eq_ignore_ascii_case("svchost.exe") {
        return match primeiro_servico {
            Some(servico) if !servico.trim().is_empty() => {
                format!("Host de Serviço: {}", servico.trim())
            }
            _ => "Host de Serviço".to_string(),
        };
    }
    let amigavel = nome_amigavel.trim();
    if !amigavel.is_empty() {
        return amigavel.to_string();
    }
    nome_sem_extensao(exe)
}

/// Traduz contas conhecidas do NT AUTHORITY para portugues.
pub fn traduzir_usuario(dominio: &str, nome: &str) -> String {
    let dom = dominio.trim();
    let usu = nome.trim();
    if dom.eq_ignore_ascii_case("NT AUTHORITY") {
        if usu.eq_ignore_ascii_case("SYSTEM") {
            return "SISTEMA".to_string();
        }
        if usu.eq_ignore_ascii_case("LOCAL SERVICE") {
            return "SERVIÇO LOCAL".to_string();
        }
        if usu.eq_ignore_ascii_case("NETWORK SERVICE") {
            return "SERVIÇO DE REDE".to_string();
        }
    }
    usu.to_string()
}

/// Nome da conta para exibicao: contas de sistema sempre traduzidas e curtas.
pub fn nome_conta_exibicao(dominio: &str, nome: &str, completo: bool) -> String {
    let n = nome.trim();
    if n.is_empty() {
        return String::new();
    }
    let dom = dominio.trim();
    if dom.eq_ignore_ascii_case("NT AUTHORITY") {
        return traduzir_usuario(dom, n);
    }
    if completo && !dom.is_empty() {
        format!("{dom}\\{n}")
    } else {
        n.to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // CPU de dois nucleos em doze logicos fica perto de 16,67 por cento.
    #[test]
    fn cpu_dois_nucleos_em_doze() {
        let valor = percentual_cpu(20_000_000, 1.0, 12);
        assert!((valor - 16.6667).abs() < 0.01, "{valor}");
    }

    // Sem tempo decorrido ou sem ticks, o percentual de CPU e zero.
    #[test]
    fn cpu_zero_sem_decorrido() {
        assert_eq!(percentual_cpu(1_000_000, 0.0, 12), 0.0);
        assert_eq!(percentual_cpu(0, 1.0, 12), 0.0);
    }

    // Grupo do svchost usa o nome do primeiro servico associado.
    #[test]
    fn grupo_svchost_usa_servico() {
        assert_eq!(
            nome_do_grupo(
                1234,
                "svchost.exe",
                "Host Process",
                Some("Serviço de Teste")
            ),
            "Host de Serviço: Serviço de Teste"
        );
    }

    // PIDs 0 e 4 viram NT Kernel e System.
    #[test]
    fn grupo_sistema_pids_especiais() {
        assert_eq!(
            nome_do_grupo(4, "ntoskrnl.exe", "System", None),
            "NT Kernel & System"
        );
        assert_eq!(nome_do_grupo(0, "", "", None), "NT Kernel & System");
    }

    // Nome amigavel do processo tem prioridade sobre o executavel.
    #[test]
    fn grupo_amigavel_tem_prioridade() {
        assert_eq!(
            nome_do_grupo(99, "explorer.exe", "Explorador de Arquivos", None),
            "Explorador de Arquivos"
        );
    }

    // Fracao do mapa de calor reforca valores do meio da faixa.
    #[test]
    fn mapa_de_calor_reforca_meio() {
        assert_eq!(fracao_mapa_de_calor(0.0, 100.0), 0.0);
        assert!((fracao_mapa_de_calor(25.0, 100.0) - 0.5).abs() < 0.001);
        assert_eq!(fracao_mapa_de_calor(200.0, 100.0), 1.0);
    }

    // Nome sem extensao ignora pasta e mantem nome sem ponto inicial.
    #[test]
    fn nome_sem_extensao_com_caminho() {
        assert_eq!(nome_sem_extensao(r"C:\Apps\app-1.2.3\App.exe"), "App");
        assert_eq!(nome_sem_extensao("semext"), "semext");
        assert_eq!(nome_sem_extensao(".exe"), ".exe");
    }

    // So PIDs 0 e 4 viram NT Kernel e System, como na versao C#.
    #[test]
    fn grupo_pid_um_nao_e_sistema() {
        assert_eq!(nome_do_grupo(1, "Registry.exe", "", None), "Registry");
    }

    // Conta de sistema e sempre traduzida, curta ou completa.
    #[test]
    fn conta_sistema_traduz() {
        assert_eq!(nome_conta_exibicao("NT AUTHORITY", "SYSTEM", false), "SISTEMA");
        assert_eq!(nome_conta_exibicao("NT AUTHORITY", "SYSTEM", true), "SISTEMA");
        assert_eq!(nome_conta_exibicao("NT AUTHORITY", "LOCAL SERVICE", false), "SERVIÇO LOCAL");
        assert_eq!(nome_conta_exibicao("NT AUTHORITY", "NETWORK SERVICE", false), "SERVIÇO DE REDE");
    }

    // Conta comum sai curta sem dominio e completa com dominio.
    #[test]
    fn conta_comum_curta_e_completa() {
        assert_eq!(nome_conta_exibicao("DESKTOP-X", "pessoa.teste", false), "pessoa.teste");
        assert_eq!(nome_conta_exibicao("DESKTOP-X", "pessoa.teste", true), r"DESKTOP-X\pessoa.teste");
        assert_eq!(nome_conta_exibicao("", "", true), "");
    }
}
