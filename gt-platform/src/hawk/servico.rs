//! Criacao e inicio do servico de kernel HAWK no gerenciador de servicos.

use std::path::Path;

use super::dispositivo::Hawk;
use super::erro::ErroHawk;
use super::winapi::{
    CreateServiceW, ERRO_SERVICO_INEXISTENTE, ERRO_SERVICO_JA_INICIADO, Handle, OpenSCManagerW,
    OpenServiceW, SC_MANAGER_CONNECT, SC_MANAGER_CREATE_SERVICE, SERVICE_DEMAND_START,
    SERVICE_ERROR_NORMAL, SERVICE_KERNEL_DRIVER, SERVICE_QUERY_STATUS, SERVICE_START,
    StartServiceW, fechar_servico, invalido, para_wide, ultimo_erro,
};

impl Hawk {
    /// Garante o servico HAWK criado e iniciado a partir do arquivo dado.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o arquivo nao existe ou o gerenciador de servicos
    /// recusa criar ou iniciar o servico.
    pub fn garantir_servico(caminho_sys: &Path) -> Result<(), ErroHawk> {
        if !caminho_sys.exists() {
            return Err(ErroHawk::ArquivoAusente(
                caminho_sys.to_string_lossy().into_owned(),
            ));
        }
        let nome = para_wide("HAWK");
        let binario = para_wide(&caminho_sys.to_string_lossy());
        let gerenciador = abrir_gerenciador()?;
        let resultado =
            abrir_ou_criar_servico(gerenciador, &nome, &binario).and_then(iniciar_servico);
        fechar_servico(gerenciador);
        resultado
    }
}

/// Abre o gerenciador de servicos local com acesso para criar e iniciar.
fn abrir_gerenciador() -> Result<Handle, ErroHawk> {
    // SAFETY: ponteiros nulos significam maquina local e banco padrao.
    let gerenciador = unsafe {
        OpenSCManagerW(
            std::ptr::null(),
            std::ptr::null(),
            SC_MANAGER_CONNECT | SC_MANAGER_CREATE_SERVICE,
        )
    };
    if invalido(gerenciador) {
        return Err(ErroHawk::ServicoFalhou {
            etapa: "abrir gerenciador de servicos".to_string(),
            codigo: ultimo_erro(),
        });
    }
    Ok(gerenciador)
}

/// Abre o servico HAWK existente ou cria um novo do arquivo dado.
fn abrir_ou_criar_servico(
    gerenciador: Handle,
    nome: &[u16],
    binario: &[u16],
) -> Result<Handle, ErroHawk> {
    // SAFETY: gerenciador valido ate o fechamento pelo chamador; nome terminado em zero.
    let servico = unsafe {
        OpenServiceW(
            gerenciador,
            nome.as_ptr(),
            SERVICE_QUERY_STATUS | SERVICE_START,
        )
    };
    if !invalido(servico) {
        return Ok(servico);
    }
    if ultimo_erro() != ERRO_SERVICO_INEXISTENTE {
        return Err(ErroHawk::ServicoFalhou {
            etapa: "abrir servico HAWK".to_string(),
            codigo: ultimo_erro(),
        });
    }
    criar_servico(gerenciador, nome, binario)
}

/// Cria o servico de kernel HAWK apontando para o arquivo dado.
fn criar_servico(gerenciador: Handle, nome: &[u16], binario: &[u16]) -> Result<Handle, ErroHawk> {
    // SAFETY: gerenciador valido; textos terminados em zero e ponteiros
    // nulos para os campos opcionais do CreateServiceW.
    let servico = unsafe {
        CreateServiceW(
            gerenciador,
            nome.as_ptr(),
            nome.as_ptr(),
            SERVICE_START | SERVICE_QUERY_STATUS,
            SERVICE_KERNEL_DRIVER,
            SERVICE_DEMAND_START,
            SERVICE_ERROR_NORMAL,
            binario.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if invalido(servico) {
        return Err(ErroHawk::ServicoFalhou {
            etapa: "criar servico HAWK".to_string(),
            codigo: ultimo_erro(),
        });
    }
    Ok(servico)
}

/// Inicia o servico e fecha o handle dele ao terminar.
fn iniciar_servico(servico: Handle) -> Result<(), ErroHawk> {
    // SAFETY: servico valido; sem argumentos (quantidade zero e ponteiro nulo).
    let iniciou = unsafe { StartServiceW(servico, 0, std::ptr::null()) };
    let codigo = if iniciou == 0 { ultimo_erro() } else { 0 };
    fechar_servico(servico);
    if iniciou == 0 && codigo != ERRO_SERVICO_JA_INICIADO {
        return Err(ErroHawk::ServicoFalhou {
            etapa: "iniciar servico HAWK".to_string(),
            codigo,
        });
    }
    Ok(())
}
