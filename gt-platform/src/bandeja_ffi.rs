//! Declaracoes Win32 usadas pela bandeja.

use std::ffi::c_void;

use crate::bandeja::{ClasseJanela, NotifyIconDataW, Ponto};

pub(crate) const WM_NULL: u32 = 0;
pub(crate) const WM_APP: u32 = 0x8000;
pub(crate) const MENSAGEM_BANDEJA: u32 = WM_APP + 1;
pub(crate) const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub(crate) const WM_RBUTTONUP: u32 = 0x0205;
pub(crate) const WM_CONTEXTMENU: u32 = 0x007B;
pub(crate) const WM_COMMAND: u32 = 0x0111;
pub(crate) const NIM_ADD: u32 = 0;
pub(crate) const NIM_MODIFY: u32 = 1;
pub(crate) const NIM_DELETE: u32 = 2;
pub(crate) const NIF_MESSAGE: u32 = 0x1;
pub(crate) const NIF_ICON: u32 = 0x2;
pub(crate) const NIF_TIP: u32 = 0x4;
pub(crate) const NIF_INFO: u32 = 0x10;
pub(crate) const NIIF_WARNING: u32 = 0x2;
pub(crate) const MF_STRING: u32 = 0x0000;
pub(crate) const TPM_RIGHTBUTTON: u32 = 0x0002;
pub(crate) const TPM_NONOTIFY: u32 = 0x0080;
pub(crate) const TPM_RETURNCMD: u32 = 0x0100;
pub(crate) const COMANDO_ABRIR: u32 = 1;
pub(crate) const COMANDO_SAIR: u32 = 2;
pub(crate) const GWLP_USERDATA: i32 = -21;
pub(crate) const IDI_APPLICATION: usize = 32512;
pub(crate) const ERROR_CLASS_ALREADY_EXISTS: i32 = 1410;

#[link(name = "shell32")]
unsafe extern "system" {
    pub(crate) fn  Shell_NotifyIconW(mensagem: u32, dados: *mut NotifyIconDataW) -> i32;
    pub(crate) fn  ExtractIconExW(
        arquivo: *const u16,
        indice: i32,
        grande: *mut *mut c_void,
        pequeno: *mut *mut c_void,
        quantos: u32,
    ) -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    pub(crate) fn  RegisterClassExW(classe: *const ClasseJanela) -> u16;
    pub(crate) fn  CreateWindowExW(
        estilo_extra: u32,
        classe: *const u16,
        titulo: *const u16,
        estilo: u32,
        x: i32,
        y: i32,
        largura: i32,
        altura: i32,
        pai: *mut c_void,
        menu: *mut c_void,
        instancia: *mut c_void,
        parametro: *mut c_void,
    ) -> *mut c_void;
    pub(crate) fn  DefWindowProcW(janela: *mut c_void, mensagem: u32, wparam: usize, lparam: isize) -> isize;
    pub(crate) fn  DestroyWindow(janela: *mut c_void) -> i32;
    pub(crate) fn  SetWindowLongPtrW(janela: *mut c_void, indice: i32, valor: isize) -> isize;
    pub(crate) fn  GetWindowLongPtrW(janela: *mut c_void, indice: i32) -> isize;
    pub(crate) fn  LoadIconW(instancia: *mut c_void, nome: *const u16) -> *mut c_void;
    pub(crate) fn  DestroyIcon(icone: *mut c_void) -> i32;
    pub(crate) fn  CreatePopupMenu() -> *mut c_void;
    pub(crate) fn  AppendMenuW(menu: *mut c_void, flags: u32, novo_id: usize, texto: *const u16) -> i32;
    pub(crate) fn  DestroyMenu(menu: *mut c_void) -> i32;
    pub(crate) fn  TrackPopupMenu(
        menu: *mut c_void,
        flags: u32,
        x: i32,
        y: i32,
        reservado: i32,
        janela: *mut c_void,
        retangulo: *const c_void,
    ) -> i32;
    pub(crate) fn  SetForegroundWindow(janela: *mut c_void) -> i32;
    pub(crate) fn  GetCursorPos(ponto: *mut Ponto) -> i32;
    pub(crate) fn  PostMessageW(janela: *mut c_void, mensagem: u32, wparam: usize, lparam: isize) -> i32;
    pub(crate) fn  RegisterWindowMessageW(nome: *const u16) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub(crate) fn  GetModuleHandleW(nome: *const u16) -> *mut c_void;
}
