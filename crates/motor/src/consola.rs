//! El binario no abre consola propia (para que el Programador de tareas no muestre
//! ventanas); si se lanza desde una terminal, se engancha a ella para imprimir.

#[cfg(windows)]
pub fn adjuntar() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: llamada sin punteros; si no hay consola padre simplemente falla.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
pub fn adjuntar() {}
