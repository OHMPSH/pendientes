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

/// Minúsculas, sin acentos y con espacios simples, pero conservando los signos.
/// Es el texto sobre el que se aplican los patrones de captura de las reglas.
pub fn simplificar(texto: &str) -> String {
    texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(sin_acento)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// ¿Aparece `frase` en `texto` empezando en inicio de palabra? Ambos ya normalizados.
/// Así "test" coincide con "test" o "tests", pero no con "contestaste".
pub fn contiene_palabra(texto: &str, frase: &str) -> bool {
    !frase.is_empty() && format!(" {texto}").contains(&format!(" {frase}"))
}

/// Busca `re` en `texto` sin importar mayúsculas ni acentos y devuelve lo que tomó el
/// grupo `grupo`, pero copiado del texto original (conserva mayúsculas y acentos).
/// El patrón se escribe en minúsculas y sin acentos.
pub fn buscar_en_original(re: &regex::Regex, texto: &str, grupo: &str) -> Option<String> {
    // Cada carácter se pliega a exactamente uno: las posiciones coinciden carácter a carácter.
    let plegado: String = texto
        .chars()
        .map(|c| sin_acento(c.to_lowercase().next().unwrap_or(c)))
        .collect();
    let m = re.captures(&plegado)?.name(grupo)?;
    let inicio = plegado[..m.start()].chars().count();
    let largo = m.as_str().chars().count();
    let valor: String = texto.chars().skip(inicio).take(largo).collect();
    let valor = valor.trim();
    (!valor.is_empty()).then(|| valor.to_string())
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

/// "Computrabajo <x@y.com>" → "Computrabajo".
pub fn remitente_corto(remitente: &str) -> String {
    match remitente
        .split('<')
        .next()
        .map(|s| s.trim().trim_matches('"'))
    {
        Some(nombre) if !nombre.is_empty() => nombre.to_string(),
        _ => remitente.trim_matches(['<', '>']).to_string(),
    }
}
