//! Normalización de texto para comparar sin importar acentos, mayúsculas ni signos.

/// Convierte a minúsculas, quita acentos y deja solo letras, números y un espacio
/// entre palabras. Ej.: "  Soporte Técnico, N1 " → "soporte tecnico n1".
pub fn normalizar(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut espacio_pendiente = false;
    for c in texto.chars().flat_map(char::to_lowercase) {
        let c = sin_acento(c);
        if c.is_alphanumeric() {
            if espacio_pendiente && !salida.is_empty() {
                salida.push(' ');
            }
            espacio_pendiente = false;
            salida.push(c);
        } else {
            espacio_pendiente = true;
        }
    }
    salida
}

/// Quita el acento de las vocales y la tilde de la ñ (suficiente para español).
fn sin_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        otro => otro,
    }
}
