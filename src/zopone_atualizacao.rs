// Zopone (SCIC-434): atualização automática do Acesso Remoto Zopone instalado, pelo servidor da Zopone.
//
// Substitui a do RustDesk (que baixaria o RustDesk oficial do GitHub). Roda no `--server` do RustDesk instalado (SYSTEM,
// via updater.rs), sem admin e sem clique de ninguém:
//   1. lê a versão do instalador Acesso Remoto Zopone (Programas instalados, chave do Inno) e o canal (aceite|producao,
//      gravado pelo instalador em HKLM\SOFTWARE\Zopone\Acesso Remoto);
//   2. pede o manifesto do canal ao servidor do SmartCIC: { versao, url, sha256, tamanho, assinatura };
//   3. só segue se a versão do manifesto for MAIOR que a instalada (nunca volta versão) e a assinatura ed25519 de
//      "acesso-remoto-zopone\n<versao>\n<sha256>\n" conferir com a chave pública abaixo (o servidor sozinho não consegue
//      mandar um setup: a chave privada fica fora dele);
//   4. baixa o setup para %ProgramData%\Zopone\acesso-remoto\atualizacao (só admin e SYSTEM escrevem lá), confere tamanho
//      e sha256 e roda o setup silencioso em modo atualização (/ATUALIZACAO=1: mantém ID, senha e cadastro no ZHelp).
// Servidor fora, manifesto vazio (204), assinatura ou hash errados: não faz nada e tenta de novo mais tarde.
use hbb_common::{bail, log, sodiumoxide::crypto::sign, ResultType};
use sha2::{Digest, Sha256};
use std::{io::Read, path::PathBuf, time::Duration};

/// Chave pública (ed25519, base64) que assina as atualizações. A privada fica com a TI da Zopone, fora do servidor e do
/// repositório. Trocar a chave = nova versão deste fork.
const CHAVE_PUBLICA: &str = "2bm4gZCsZrv647wOwj+DmQjXaDQSKU/AEWswnTzZkaU=";

const MANIFESTO_PRODUCAO: &str = "https://api.prod.zopone.com.br/smartcic/atualizacoes/acesso-remoto.json";
const MANIFESTO_ACEITE: &str = "https://api-aceite.zopone.com.br/smartcic/atualizacoes/acesso-remoto.json";

/// Chave do Inno Setup do instalador (AppId "Acesso Remoto Zopone").
const CHAVE_INSTALADOR: &str =
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Acesso Remoto Zopone_is1";
const CHAVE_ZOPONE: &str = r"SOFTWARE\Zopone\Acesso Remoto";

/// Teto do setup (o 3.0 tem ~23 MB).
const TAMANHO_MAXIMO: u64 = 200 * 1024 * 1024;

#[derive(Debug, PartialEq)]
pub struct Manifesto {
    pub versao: String,
    pub url: String,
    pub sha256: String,
    pub tamanho: u64,
    pub assinatura: String,
}

/// "x.y.z" -> (x, y, z); qualquer outra coisa -> None.
pub fn versao(v: &str) -> Option<(u32, u32, u32)> {
    let mut p = v.trim().split('.');
    let x = p.next()?.parse().ok()?;
    let y = p.next()?.parse().ok()?;
    let z = p.next()?.parse().ok()?;
    if p.next().is_some() {
        return None;
    }
    Some((x, y, z))
}

/// A versão do manifesto é maior que a instalada? (igual ou menor = nada a fazer; nunca volta versão)
pub fn e_mais_nova(publicada: &str, instalada: &str) -> bool {
    match (versao(publicada), versao(instalada)) {
        (Some(p), Some(i)) => p > i,
        _ => false,
    }
}

pub fn mensagem_assinada(versao: &str, sha256: &str) -> String {
    format!("acesso-remoto-zopone\n{}\n{}\n", versao, sha256)
}

pub fn assinatura_confere(chave_publica_b64: &str, m: &Manifesto) -> bool {
    let Some(pk) = crate::common::get_rs_pk(chave_publica_b64) else {
        return false;
    };
    let Ok(sig) = crate::common::decode64(m.assinatura.trim()) else {
        return false;
    };
    if sig.len() != sign::SIGNATUREBYTES {
        return false;
    }
    // forma "assinada" do sodium (assinatura seguida da mensagem): a mesma verificação usada no resto do RustDesk
    let msg = mensagem_assinada(&m.versao, &m.sha256);
    let mut assinada = sig;
    assinada.extend_from_slice(msg.as_bytes());
    matches!(sign::verify(&assinada, &pk), Ok(v) if v == msg.as_bytes())
}

/// O manifesto em JSON, conferido no formato (o conteúdo é conferido pela assinatura).
pub fn le_manifesto(json: &str) -> ResultType<Manifesto> {
    let v: serde_json::Value = serde_json::from_str(json)?;
    let texto = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_owned();
    let m = Manifesto {
        versao: texto("versao"),
        url: texto("url"),
        sha256: texto("sha256").to_lowercase(),
        tamanho: v.get("tamanho").and_then(|x| x.as_u64()).unwrap_or(0),
        assinatura: texto("assinatura"),
    };
    if versao(&m.versao).is_none() {
        bail!("versao invalida no manifesto");
    }
    if m.sha256.len() != 64 || !m.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("sha256 invalido no manifesto");
    }
    if m.tamanho == 0 || m.tamanho > TAMANHO_MAXIMO {
        bail!("tamanho invalido no manifesto");
    }
    if !m.url.starts_with("https://") {
        bail!("url do setup fora de https");
    }
    Ok(m)
}

/// O manifesto com `?base=<servidor>`: o servidor do SmartCIC fica atrás de um proxy em subcaminho (/smartcic) e devolve a
/// URL do setup no endereço que o cliente manda (como o latest.json do app de PC).
pub fn com_base(manifesto: &str) -> String {
    let base = manifesto
        .rsplit_once("/atualizacoes/")
        .map(|(b, _)| b)
        .unwrap_or(manifesto);
    let codificada: String = base
        .bytes()
        .map(|c| match c {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (c as char).to_string(),
            _ => format!("%{:02X}", c),
        })
        .collect();
    format!("{}?base={}", manifesto, codificada)
}

/// O setup tem que vir do mesmo servidor do manifesto.
pub fn mesmo_servidor(manifesto: &str, setup: &str) -> bool {
    let host = |u: &str| {
        u.strip_prefix("https://")
            .and_then(|r| r.split('/').next())
            .map(|h| h.to_lowercase())
    };
    matches!((host(manifesto), host(setup)), (Some(a), Some(b)) if a == b)
}

fn le_registro(chave: &str, valor: &str) -> Option<String> {
    use winreg::{enums::*, RegKey};
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let k = hklm
        .open_subkey_with_flags(chave, KEY_READ | KEY_WOW64_64KEY)
        .ok()?;
    let v: String = k.get_value(valor).ok()?;
    let v = v.trim().to_owned();
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

/// Versão do instalador Acesso Remoto Zopone (a do Inno, em Programas instalados); None = não instalado por ele.
pub fn versao_instalada() -> Option<String> {
    le_registro(CHAVE_INSTALADOR, "DisplayVersion")
}

fn url_do_canal() -> &'static str {
    match le_registro(CHAVE_ZOPONE, "Canal").as_deref() {
        Some("aceite") => MANIFESTO_ACEITE,
        _ => MANIFESTO_PRODUCAO,
    }
}

fn pasta_de_download() -> PathBuf {
    let base = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_owned());
    PathBuf::from(base).join(r"Zopone\acesso-remoto\atualizacao")
}

fn sha256_do_arquivo(p: &PathBuf) -> ResultType<String> {
    let mut f = std::fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

/// O passo do updater.rs: confere e, se houver versão nova válida, baixa e devolve o setup pronto para rodar.
pub fn baixar_se_houver() -> ResultType<Option<(String, PathBuf)>> {
    let Some(instalada) = versao_instalada() else {
        log::debug!("[zopone] sem o instalador Acesso Remoto Zopone: nada a atualizar");
        return Ok(None);
    };
    let url = url_do_canal();
    let cliente = crate::hbbs_http::create_http_client_with_url(url);
    let r = cliente
        .get(com_base(url))
        .header("cache-control", "no-cache")
        .timeout(Duration::from_secs(30))
        .send()?;
    if r.status().as_u16() == 204 {
        log::debug!("[zopone] nada publicado em {}", url);
        return Ok(None);
    }
    if !r.status().is_success() {
        bail!("manifesto {}: HTTP {}", url, r.status());
    }
    let m = le_manifesto(&r.text()?)?;
    if !e_mais_nova(&m.versao, &instalada) {
        log::debug!("[zopone] instalada {} >= publicada {}", instalada, m.versao);
        return Ok(None);
    }
    if !assinatura_confere(CHAVE_PUBLICA, &m) {
        bail!("assinatura da versao {} nao confere: ignorada", m.versao);
    }
    if !mesmo_servidor(url, &m.url) {
        bail!("setup fora do servidor do manifesto: {}", m.url);
    }
    log::info!("[zopone] versao nova {} (instalada {}), baixando", m.versao, instalada);

    let pasta = pasta_de_download();
    std::fs::create_dir_all(&pasta)?;
    // só um setup por vez na pasta: sobras de tentativas anteriores saem
    if let Ok(itens) = std::fs::read_dir(&pasta) {
        for i in itens.flatten() {
            std::fs::remove_file(i.path()).ok();
        }
    }
    let destino = pasta.join(format!("Acesso-Remoto-Zopone-Setup-{}.exe", m.versao));
    let cliente = crate::hbbs_http::create_http_client_with_url(&m.url);
    let mut r = cliente
        .get(&m.url)
        .timeout(Duration::from_secs(600))
        .send()?;
    if !r.status().is_success() {
        bail!("setup {}: HTTP {}", m.url, r.status());
    }
    {
        let mut f = std::fs::File::create(&destino)?;
        let n = std::io::copy(&mut (&mut r).take(TAMANHO_MAXIMO + 1), &mut f)?;
        if n != m.tamanho {
            drop(f);
            std::fs::remove_file(&destino).ok();
            bail!("setup com {} bytes, o manifesto diz {}", n, m.tamanho);
        }
    }
    let sha = sha256_do_arquivo(&destino)?;
    if sha != m.sha256 {
        std::fs::remove_file(&destino).ok();
        bail!("sha256 do setup {} nao confere com o manifesto", sha);
    }
    log::info!("[zopone] setup {} conferido (sha256 {})", m.versao, sha);
    Ok(Some((m.versao, destino)))
}

/// Linha de comando do setup em modo atualização (silencioso, sem reiniciar, log ao lado).
pub fn comando_do_setup(setup: &PathBuf) -> String {
    let log = setup.with_extension("log");
    format!(
        "\"{}\" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /ATUALIZACAO=1 /LOG=\"{}\"",
        setup.display(),
        log.display()
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    fn manifesto(versao: &str, sha: &str, assinatura: &str) -> Manifesto {
        Manifesto {
            versao: versao.into(),
            url: "https://api-aceite.zopone.com.br/smartcic/atualizacoes/x.exe".into(),
            sha256: sha.into(),
            tamanho: 10,
            assinatura: assinatura.into(),
        }
    }

    #[test]
    fn nunca_volta_versao() {
        assert!(e_mais_nova("3.0.1", "3.0.0"));
        assert!(e_mais_nova("3.1.0", "3.0.9"));
        assert!(e_mais_nova("3.0.10", "3.0.9"));
        assert!(!e_mais_nova("3.0.0", "3.0.0"));
        assert!(!e_mais_nova("2.9.9", "3.0.0"));
        assert!(!e_mais_nova("3.0", "2.0.0"));
        assert!(!e_mais_nova("3.0.1", "dev"));
    }

    #[test]
    fn assinatura() {
        let (pk, sk) = sign::gen_keypair();
        let sha = "a".repeat(64);
        let assinada = sign::sign(mensagem_assinada("3.0.1", &sha).as_bytes(), &sk);
        let pk64 = crate::common::encode64(&pk.0);
        let s64 = crate::common::encode64(&assinada[..sign::SIGNATUREBYTES]);
        assert!(assinatura_confere(&pk64, &manifesto("3.0.1", &sha, &s64)));
        // a mesma assinatura não vale para outra versão nem para outro arquivo
        assert!(!assinatura_confere(&pk64, &manifesto("3.0.2", &sha, &s64)));
        assert!(!assinatura_confere(&pk64, &manifesto("3.0.1", &"b".repeat(64), &s64)));
        assert!(!assinatura_confere(&pk64, &manifesto("3.0.1", &sha, "")));
        assert!(!assinatura_confere(CHAVE_PUBLICA, &manifesto("3.0.1", &sha, &s64)));
    }

    #[test]
    fn formato_do_manifesto() {
        let sha = "A".repeat(64);
        let ok = format!(
            r#"{{"versao":"3.0.1","url":"https://h/a.exe","sha256":"{}","tamanho":5,"assinatura":"x"}}"#,
            sha
        );
        let m = le_manifesto(&ok).unwrap();
        assert_eq!(m.sha256, "a".repeat(64));
        assert!(le_manifesto(&ok.replace("https://", "http://")).is_err());
        assert!(le_manifesto(&ok.replace("3.0.1", "3.0")).is_err());
        assert!(le_manifesto(&ok.replace("\"tamanho\":5", "\"tamanho\":0")).is_err());
        assert!(le_manifesto("{}").is_err());
    }

    #[test]
    fn manifesto_com_base() {
        assert_eq!(
            com_base(MANIFESTO_ACEITE),
            "https://api-aceite.zopone.com.br/smartcic/atualizacoes/acesso-remoto.json?base=https%3A%2F%2Fapi-aceite.zopone.com.br%2Fsmartcic"
        );
    }

    #[test]
    fn setup_do_mesmo_servidor() {
        assert!(mesmo_servidor(MANIFESTO_ACEITE, "https://api-aceite.zopone.com.br/smartcic/atualizacoes/a.exe"));
        assert!(!mesmo_servidor(MANIFESTO_ACEITE, "https://outro.com/a.exe"));
        assert!(!mesmo_servidor(MANIFESTO_ACEITE, "https://api-aceite.zopone.com.br.outro.com/a.exe"));
    }
}
