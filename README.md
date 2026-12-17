# Acesso Remoto Zopone (cliente)

Cliente de acesso remoto usado nas máquinas da Zopone. É um **fork modificado do [RustDesk](https://github.com/rustdesk/rustdesk)**
(AGPL-3.0). Não é o RustDesk oficial, e nem o projeto RustDesk nem a Purslane Tech têm relação com ele.

O que muda em relação ao RustDesk 1.4.9:

- nome visível "Acesso Remoto Zopone", ícones e cores da Zopone (o nome interno continua `RustDesk`: pastas de
  configuração, serviço e o esquema `rustdesk://` ficam iguais);
- servidor e chave pública do servidor próprio da Zopone embutidos na compilação (não ficam no fonte);
- sem aviso de nova versão, sem login em conta e sem as telas de servidor e proxy;
- só Windows x64, compilado pelo workflow `.github/workflows/zopone-windows.yml`.

Processo de build, segredos, prova e atualização: [ZOPONE.md](ZOPONE.md).
Branch `upstream`: o fonte oficial de cada versão, sem mudança. Branch `main`: `upstream` + as mudanças da Zopone.

## Licença

AGPL-3.0, a mesma do RustDesk: [LICENCE](LICENCE). O fonte de cada binário distribuído é o commit da `main` que o gerou
(o número do build no nome do arquivo é o da execução do workflow, que aponta o commit).

---

*English: this is a modified fork of RustDesk (AGPL-3.0) used internally by Zopone, with its own branding and its
self-hosted server built in. It is not affiliated with RustDesk or Purslane Tech. Upstream docs remain in [docs/](docs/).*
