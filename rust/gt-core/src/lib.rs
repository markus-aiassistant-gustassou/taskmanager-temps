//! Tipos puros e calculos do Gerenciador de Tarefas com Temperaturas.
//!
//! Este crate nao conversa com o Windows. Ele guarda os dados que a
//! plataforma produz e oferece formatacao em portugues, calculos de
//! uso, historico circular e leitura das configuracoes do usuario.

pub mod calculos;
pub mod configuracao;
pub mod formatacao;
pub mod historico;
pub mod processo;
