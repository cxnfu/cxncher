pub const REPORT_URL: &str = "https://reportes.cxnfu.beer/report";

pub fn scrub_extra(text: &str, username: &str) -> String {
    // Rutas de perfil de Windows: C:\Users\<quien-sea>\... -> C:\%USER%\...
    let path_re = regex::Regex::new(r"(?i)([A-Z]:[\\/]Users[\\/])[^\\/]+").unwrap();
    let mut result = path_re
        .replace_all(text, |caps: &regex::Captures| {
            format!("{}%USER%", caps.get(1).unwrap().as_str())
        })
        .to_string();

    // Nombre de usuario suelto (palabra completa, sin importar mayusculas):
    // se reemplazan TODAS las apariciones, no solo la primera por linea.
    if !username.is_empty() {
        let name_re =
            regex::Regex::new(&format!(r"(?i){}", regex::escape(username))).unwrap();
        let original = result.clone();
        result = name_re
            .replace_all(&original, |caps: &regex::Captures| {
                let m = caps.get(0).unwrap();
                let before_ok = m.start() == 0
                    || !original[..m.start()]
                        .chars()
                        .next_back()
                        .unwrap()
                        .is_alphanumeric();
                let after_ok = m.end() >= original.len()
                    || !original[m.end()..]
                        .chars()
                        .next()
                        .unwrap()
                        .is_alphanumeric();
                if before_ok && after_ok {
                    "%USER%".to_string()
                } else {
                    m.as_str().to_string()
                }
            })
            .to_string();
    }

    // IPv4 reales (cuatro octetos con puntos). Los numeros sueltos, las
    // versiones (0.7.7) y los conteos (91228) NO son IPs y quedan intactos.
    let ip_re = regex::Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap();
    result = ip_re
        .replace_all(&result, |caps: &regex::Captures| {
            let ip = caps.get(0).unwrap().as_str();
            if ip == "127.0.0.1" || ip == "0.0.0.0" {
                ip.to_string()
            } else {
                "[ip]".to_string()
            }
        })
        .to_string();
    result
}

pub fn cap_report(text: String, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text;
    }
    let prefix = "[... reporte truncado: se conservan las lineas mas recientes ...]\n";
    let available = max_bytes - prefix.len();
    let mut start = text.len() - available;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    let mut cut_text = text[start..].to_string();
    if let Some(pos) = cut_text.get(0..200).and_then(|s| s.find('\n')) {
        if pos + 1 < cut_text.len() {
            cut_text = cut_text[pos + 1..].to_string();
        }
    }
    format!("{prefix}{cut_text}")
}

pub fn payload_json(version: &str, build: &str, kind: &str, crash_summary: Option<&str>, report: &str) -> String {
    let payload = serde_json::json!({
        "app": "cxncher",
        "version": version,
        "build": build,
        "kind": kind,
        "crash": crash_summary,
        "report": report,
    });
    payload.to_string()
}

pub fn send(payload: &str) -> Result<String, String> {
    let response = reqwest::blocking::Client::new()
        .post(REPORT_URL)
        .header("Content-Type", "application/json")
        .header("X-Cxncher-Report", "1")
        .timeout(std::time::Duration::from_secs(15))
        .body(payload.to_string())
        .send()
        .map_err(|e| e.to_string())?;
        
    let status = response.status();
    if status.as_u16() == 200 {
        let body: serde_json::Value = response.json().map_err(|e| e.to_string())?;
        body.get("folio")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "Folio no encontrado en la respuesta del servidor".to_string())
    } else {
        Err(format!("Error de servidor: {}", status))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scrub_extra() {
        let text = "User: John in C:\\Users\\John\\Desktop. IP: 1.1.1.1, TS: 100.101.102.103, Local: 127.0.0.1, Zero: 0.0.0.0 and john.";
        let scrubbed = scrub_extra(text, "John");
        assert!(scrubbed.contains("%USER%"));
        assert!(scrubbed.contains("[ip]"));
        assert!(scrubbed.contains("127.0.0.1"));
        assert!(scrubbed.contains("0.0.0.0"));
        assert!(!scrubbed.contains("John"));
        assert!(!scrubbed.contains("1.1.1.1"));
        assert!(!scrubbed.contains("100.101.102.103"));
        
        let empty = scrub_extra(text, "");
        assert!(empty.contains("John"));
        assert!(empty.contains("[ip]")); // IPs se limpian de todos modos por la regla de IPv4, si la implementamos global
    }

    #[test]
    fn test_scrub_no_mata_numeros() {
        let text = "Version 0.7.7 build 20261221 pipelines 91228/91228 en 3.5 s";
        let scrubbed = scrub_extra(text, "usuario");
        assert_eq!(scrubbed, text);
    }

    #[test]
    fn test_scrub_usuario_repetido() {
        let scrubbed = scrub_extra("usuario abrio C:\\Users\\usuario\\x y usuario cerro", "usuario");
        assert!(!scrubbed.to_lowercase().contains("usuario"));
        assert_eq!(scrubbed.matches("%USER%").count(), 3);
    }

    #[test]
    fn test_cap_report() {
        let mut large = String::new();
        for i in 0..1000 {
            large.push_str(&format!("linea numero {}\n", i));
        }
        let capped = cap_report(large, 100);
        assert!(capped.len() <= 100 + 60);
        assert!(capped.contains("linea numero 999"));
        assert!(!capped.contains("linea numero 0"));
        assert!(capped.starts_with("[... reporte truncado"));
    }

    #[test]
    fn test_payload_json() {
        let json = payload_json("1.0", "123", "manual", Some("Crash"), "Reporte");
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["app"], "cxncher");
        assert_eq!(parsed["version"], "1.0");
        assert_eq!(parsed["build"], "123");
        assert_eq!(parsed["kind"], "manual");
        assert_eq!(parsed["crash"], "Crash");
        assert_eq!(parsed["report"], "Reporte");
        
        let json2 = payload_json("1.0", "123", "crash", None, "Reporte");
        let parsed2: serde_json::Value = serde_json::from_str(&json2).unwrap();
        assert!(parsed2["crash"].is_null());
    }
}
