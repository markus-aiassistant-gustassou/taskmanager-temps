//! Tipos puros e calculos do Gerenciador de Tarefas com Temperaturas.
//!
//! Este crate nao conversa com o Windows. Ele guarda os dados que a
//! plataforma produz e oferece textos e formatacao nos idiomas suportados,
//! calculos de uso, historico circular e leitura das configuracoes do usuario.

pub mod arvore;
pub mod atualizacao;
pub mod calculos;
pub mod configuracao;
pub mod diff;
pub mod desempenho;
pub mod filtros;
pub mod formatacao;
pub mod grafico;
pub mod historico;
pub mod historico_agregador;
pub mod historico_aplicativos;
pub mod idioma;
pub mod modulos;
pub mod modulos_catalogo;
pub mod paginas;
pub mod perfis_modulos;
pub mod politica;
pub mod processo;
pub mod sensores;
pub mod tempo;
