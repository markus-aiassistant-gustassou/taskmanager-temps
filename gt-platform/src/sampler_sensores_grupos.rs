//! Leitores por grupo do amostrador unificado de sensores.

use std::time::Instant;

use gt_core::sensores::{GrupoSensor, SensoresLeitura};

use crate::gpu_nvapi::{GpuNvapi, TemperaturaGpu};
use crate::nvidia_smi::executar_sensores;
use crate::placa_hawk::SensorPlacaHawk;
use crate::sampler_sensores::SensorSampler;
use crate::sensores_cpu::SensorCpu;
use crate::temperatura_disco;

const TTL_NVIDIA: std::time::Duration = std::time::Duration::from_secs(5);

impl SensorSampler {
    /// Sensores de temperatura, potencia e frequencia da CPU.
    pub(crate) fn ler_cpu(&mut self, leitura: &mut SensoresLeitura) {
        if !self.cpu_tentado {
            self.cpu_tentado = true;
            let deteccao = self
                .deteccao
                .as_ref()
                .map(|(_, deteccao)| deteccao.clone())
                .unwrap_or_default();
            if deteccao.instalado && !deteccao.servico_em_execucao {
                match crate::servicos::iniciar_servico("PawnIO") {
                    Ok(()) => {
                        crate::diagnostico::registrar(
                            "PawnIO",
                            "Servico iniciado pelo aplicativo.",
                        );
                        self.deteccao = None;
                        leitura.pid_valido = true;
                    }
                    Err(codigo) => {
                        crate::diagnostico::registrar(
                            "PawnIO",
                            &format!("Nao foi possivel iniciar o servico (erro {codigo})."),
                        );
                    }
                }
            }
            match SensorCpu::abrir() {
                Ok(cpu) => self.cpu = Some(cpu),
                Err(erro) => {
                    self.falhas.acrescentar_obrigatoria(&format!("CPU: {erro}"));
                    if leitura.pawnio_instalado
                        && crate::pawnio::erro_indica_reparo(&erro)
                    {
                        self.pawnio_precisa_reparo = true;
                    }
                    crate::diagnostico::registrar("PawnIO", &erro.to_string());
                }
            }
        }
        let Some(cpu) = self.cpu.as_mut() else {
            return;
        };
        let lido = cpu.ler();
        let hardware = self.cpu_curta();
        let fonte = "PawnIO MSR";
        let mut temperaturas_nucleos: Vec<(usize, f64)> = Vec::new();
        for (i, valor) in lido.nucleos.iter().enumerate() {
            if let Some(v) = valor {
                if (0.0..=125.0).contains(v) {
                    temperaturas_nucleos.push((i, *v));
                }
            }
        }
        let valores: Vec<f64> = temperaturas_nucleos.iter().map(|(_, v)| *v).collect();
        if !valores.is_empty() {
            let maximo = valores.iter().copied().fold(f64::MIN, f64::max);
            let soma: f64 = valores.iter().sum();
            let media = soma / valores.len() as f64;
            let s1 = self.criar_sensor("cpu/core-max", GrupoSensor::Processador, "Core Max", &hardware, maximo, "°C", fonte);
            leitura.processador.push(s1);
            let s2 = self.criar_sensor("cpu/core-avg", GrupoSensor::Processador, "Core Average", &hardware, media, "°C", fonte);
            leitura.processador.push(s2);
        }
        for (i, valor) in &temperaturas_nucleos {
            let nome = format!("CPU Core #{}", i + 1);
            let id = format!("cpu/core-{}", i + 1);
            let sensor = self.criar_sensor(&id, GrupoSensor::Processador, &nome, &hardware, *valor, "°C", fonte);
            leitura.processador.push(sensor);
        }
        if let Some(pacote) = lido.pacote {
            let sensor = self.criar_sensor("cpu/package", GrupoSensor::Processador, "CPU Package", &hardware, pacote, "°C", fonte);
            leitura.processador.push(sensor);
            leitura.temperatura_cpu = pacote;
            leitura.cpu_tem_temperatura = true;
        } else if let Some(maximo) = valores.iter().copied().reduce(f64::max) {
            leitura.temperatura_cpu = maximo;
            leitura.cpu_tem_temperatura = true;
        }
        for (i, valor) in &temperaturas_nucleos {
            let distancia = lido.tj_max - valor;
            let nome = format!("CPU Core #{} Distance to TjMax", i + 1);
            let id = format!("cpu/core-{}-dist", i + 1);
            let sensor = self.criar_sensor(&id, GrupoSensor::Processador, &nome, &hardware, distancia, "°C", fonte);
            leitura.processador.push(sensor);
        }
        leitura.frequencia_cpu_ghz = lido.frequencia_ghz;
        leitura.potencia_cpu_w = lido.potencia_pacote_w;
    }

    /// Temperaturas e ventoinhas da placa mae pelo driver Hawk.
    pub(crate) fn ler_placa(&mut self, leitura: &mut SensoresLeitura) {
        if !self.placa_tentada {
            self.placa_tentada = true;
            let caminho = crate::hawk_instalador::caminho_driver();
            match SensorPlacaHawk::abrir(&caminho) {
                Ok(placa) => self.placa = Some(placa),
                Err(erro) => {
                    self.falhas.registrar_placa(&erro.to_string());
                    crate::diagnostico::registrar("Sensores placa", self.falhas.placa());
                }
            }
        }
        let Some(placa) = self.placa.as_ref() else {
            return;
        };
        let lido = placa.ler();
        let hardware = self.hardware_placa();
        for (i, valor) in lido.temperaturas.iter().enumerate() {
            if let Some(v) = valor {
                if *v > 0.0 && *v <= 105.0 {
                    let nome = format!("Temperature #{}", i + 1);
                    let id = format!("placa/temp-{}", i + 1);
                    let sensor = self.criar_sensor(&id, GrupoSensor::PlacaMae, &nome, &hardware, *v, "°C", "Hawk");
                    leitura.placa_mae.push(sensor);
                }
            }
        }
        for (i, valor) in lido.ventoinhas_rpm.iter().enumerate() {
            if let Some(v) = valor {
                if *v >= 100.0 {
                    let nome = format!("Ventoinha {}", i + 1);
                    let id = format!("placa/fan-{}", i + 1);
                    let sensor = self.criar_sensor(&id, GrupoSensor::Ventoinha, &nome, &hardware, *v, "RPM", "Hawk");
                    leitura.ventoinhas.push(sensor);
                }
            }
        }
    }

    /// Temperaturas, clocks e potencia da GPU pelo NVAPI e nvidia-smi.
    pub(crate) fn ler_gpu(&mut self, leitura: &mut SensoresLeitura) {
        if !self.nvapi_tentado {
            self.nvapi_tentado = true;
            self.nvapi = GpuNvapi::abrir();
        }
        let nome_gpu = self
            .nvapi
            .as_ref()
            .map(|gpu| gpu.nome().to_string())
            .unwrap_or_default();
        let temperaturas: Vec<TemperaturaGpu> = self
            .nvapi
            .as_ref()
            .map(|gpu| gpu.temperaturas())
            .unwrap_or_default();
        let hardware = if nome_gpu.is_empty() {
            "NVIDIA".to_string()
        } else {
            nome_gpu.clone()
        };
        let mut tem_core_nvapi = false;
        for temperatura in &temperaturas {
            let id = format!("gpu/{}", temperatura.nome.to_lowercase().replace(' ', "-"));
            let sensor = self.criar_sensor(
                &id,
                GrupoSensor::PlacaDeVideo,
                &temperatura.nome,
                &hardware,
                temperatura.celsius,
                "°C",
                "NVAPI",
            );
            leitura.placa_de_video.push(sensor);
            if temperatura.nome == "GPU Core" {
                tem_core_nvapi = true;
                if !leitura.gpu_tem_temperatura || temperatura.celsius < leitura.temperatura_gpu {
                    leitura.temperatura_gpu = temperatura.celsius;
                }
                leitura.gpu_tem_temperatura = true;
            }
        }
        let agora = Instant::now();
        let precisa_nvidia = self
            .ultima_nvidia
            .is_none_or(|quando| agora.saturating_duration_since(quando) >= TTL_NVIDIA);
        if precisa_nvidia {
            self.ultima_nvidia = Some(agora);
            match executar_sensores() {
                Some(lida) => self.nvidia.registrar(lida, agora),
                None => self.nvidia.falhar(),
            }
        }
        let recente = self.nvidia.vigente(agora);
        let temp_nvidia = recente
            .and_then(|lida| lida.temperatura_c)
            .filter(|valor| *valor > 0.0);
        let clock_gr = recente
            .and_then(|lida| lida.clock_gr_mhz)
            .filter(|valor| *valor > 0.0);
        let clock_mem = recente
            .and_then(|lida| lida.clock_mem_mhz)
            .filter(|valor| *valor > 0.0);
        let potencia = recente
            .and_then(|lida| lida.potencia_w)
            .filter(|valor| *valor > 0.0);
        if !tem_core_nvapi {
            if let Some(temperatura) = temp_nvidia {
                let sensor = self.criar_sensor(
                    "gpu/core-nvidia",
                    GrupoSensor::PlacaDeVideo,
                    "GPU Core",
                    "NVIDIA",
                    temperatura,
                    "°C",
                    "nvidia-smi",
                );
                leitura.placa_de_video.push(sensor);
                leitura.temperatura_gpu = temperatura;
                leitura.gpu_tem_temperatura = true;
            }
        }
        if leitura.clock_gpu_mhz.is_none() {
            if let Some(valor) = clock_gr {
                leitura.clock_gpu_mhz = Some(valor);
            }
        }
        if leitura.clock_memoria_gpu_mhz.is_none() {
            if let Some(valor) = clock_mem {
                leitura.clock_memoria_gpu_mhz = Some(valor);
            }
        }
        if leitura.potencia_gpu_w.is_none() {
            if let Some(valor) = potencia {
                leitura.potencia_gpu_w = Some(valor);
            }
        }
    }

    /// Temperaturas dos discos NVMe e SATA.
    pub(crate) fn ler_discos(&mut self, leitura: &mut SensoresLeitura) {
        for (indice, modelo, interface, valor) in temperatura_disco::ler_todos() {
            let (nome, fonte) = if interface.eq_ignore_ascii_case("NVMe") {
                ("Temperatura do disco", "NVMe")
            } else {
                ("Temperature", "SMART")
            };
            let id = format!("disco:{indice}");
            let sensor = self.criar_sensor(
                &id,
                GrupoSensor::Armazenamento,
                nome,
                &modelo,
                valor,
                "°C",
                fonte,
            );
            leitura.armazenamento.push(sensor);
        }
    }
}
