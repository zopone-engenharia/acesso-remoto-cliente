# Acesso Remoto Zopone: build, prova e atualização

## O que a Zopone mudou (sobre a branch `upstream`)

| Arquivo | Mudança |
|---|---|
| `libs/hbb_common/src/config.rs` | `RENDEZVOUS_SERVERS` e `RS_PUB_KEY` vêm de `option_env!("ZOPONE_RD_HOST")` e `option_env!("ZOPONE_RD_KEY")`. Sem elas, o cliente fica sem servidor (nunca cai no público) |
| `src/common.rs` | `ZOPONE_DISPLAY_NAME`/`get_display_name()`; `load_zopone_settings()` (esconde servidor, proxy, websocket, "powered by" e a aba Impressora; `disable-account`; `disable-installation`; `enable-check-update=N`); `check_software_update()` não faz nada; `using_public_server()` é falso com o servidor embutido |
| `src/lang.rs`, `src/tray.rs`, `src/flutter_ffi.rs` (`main_get_app_name_sync`), `src/flutter.rs` (`get_rustdesk_app_name`) | textos, bandeja, título da janela e a busca da janela aberta usam o nome visível |
| `flutter/lib/common.dart`, `flutter/lib/desktop/pages/server_page.dart` | verde da Zopone (`#008143`, `#00882D`, `#2DB459`) no lugar do azul |
| `flutter/lib/desktop/pages/desktop_setting_page.dart` | "Sobre" (`v1.4.9-zopone.5`, SCIC-434): "Acesso Remoto Zopone", versão do instalador (a do RustDesk-base menor ao lado), ID e data da build; embaixo, em texto pequeno e cinza, o que a AGPL-3.0 pede (copyright original, aviso de modificação, licença sem garantia, links "Código-fonte (AGPL-3.0)" e "Licença"). Sem o slogan e sem o bloco verde |
| `src/flutter_ffi.rs` | `main_get_common("zopone-versao-instalador")`: a versão do instalador Acesso Remoto Zopone (DisplayVersion do Inno) para a tela Sobre |
| `flutter/windows/runner/Runner.rc`, `Cargo.toml`, `libs/portable/Cargo.toml` | versão do exe: produto e descrição "Acesso Remoto Zopone", empresa Zopone |
| `res/icon.ico`, `res/tray-icon.ico`, `flutter/windows/runner/resources/app_icon.ico`, `flutter/assets/icon.svg` | ícone da Zopone (o `zopone.ico` e o `zopone-favicon.svg` do instalador Acesso Remoto Zopone) |
| `src/core_main.rs` | `--silent-install` funciona mesmo com `disable-installation` (a tela continua sem instalar; a linha de comando, que exige admin, é o caminho do instalador Acesso Remoto Zopone 3.0). `--connect` sem `--password` lê a senha de `ZOPONE_RD_SENHA` (`v1.4.9-zopone.3`). `--zopone-set-senha <senha>`: grava a senha permanente do RustDesk instalado **sem admin** pela IPC do serviço (o app de PC do SmartCIC invoca; só o próprio exe instalado passa a IPC), ajusta `approve-mode`/`verification-method` e sai com 0=feito/1=falhou (`v1.4.9-zopone.4`, SCIC-433) |
| `src/updater.rs`, `src/zopone_atualizacao.rs` | o cliente instalado nunca baixa o RustDesk oficial por cima de si (`v1.4.9-zopone.3`); desde a `v1.4.9-zopone.5` (SCIC-434) se atualiza pelo instalador Acesso Remoto Zopone publicado no servidor da Zopone (ver "Atualização automática") |
| `.github/` | só o workflow `zopone-windows.yml` e o `third-party-RustDeskTempTopMostWindow.yml` que ele usa |

Fica igual de propósito: `APP_NAME = "RustDesk"`, por isso `%APPDATA%\RustDesk\config\RustDesk*.toml`,
`%LOCALAPPDATA%\rustdesk` (portátil), serviço, pasta de instalação e `rustdesk://`. O app de PC do SmartCIC e o instalador
dependem desses caminhos. `approve-mode`, `verification-method` e a senha também não são fixados: quem os grava são o app
de PC (aceite / acesso da TI sem aceite) e o instalador.

## Cartões e avisos da tela inicial (revisados em 17/12/2026, `v1.4.9-zopone.2`)

O portátil não pode se instalar por cima do instalador da TI, e a tela não deve mandar a pessoa a lugar nenhum.

| Cartão / aviso (Windows) | Decisão | Como |
|---|---|---|
| "Devido ao UAC… clique no botão abaixo para instalar" + **Instalar** | sai | `disable-installation` (HARD); também desliga o setup por clique (exe com nome terminado em `install.exe`) |
| "Your installation is lower version" + "Click to upgrade" | sai | o mesmo `disable-installation` |
| Nova versão (Download/Update) | já saía | `enable-check-update=N` e `check_software_update()` vazio |
| Rodapé "Pronto, para uma conexão mais rápida, configure seu próprio servidor" | sai (fica só o status) | `using_public_server()` falso com `ZOPONE_RD_HOST`; de quebra, a TI pode usar qualidade e FPS personalizados acima do teto do servidor público |
| Aba Configurações > Impressora ("requer o cliente instalado", "Instalar impressora") | sai | `hide-remote-printer-settings` (BUILTIN) |
| Erro do sistema (`systemError`) | fica | é erro real do serviço local, a TI precisa ver |
| "Iniciar serviço" no rodapé, quando parado | fica | é a pessoa ligando o próprio portátil, não instala nada |
| Permissões, driver, SELinux, Wayland | não aparecem no Windows | são cartões de macOS/Linux |

A linha de comando continua: `--silent-install` (exige admin) é o caminho do instalador Acesso Remoto Zopone 3.0. Até a
`v1.4.9-zopone.2`, o `disable-installation` também barrava o `--silent-install` (saía sem fazer nada); da `zopone.3` em diante
só a tela fica sem instalar.

## Variante instalável (`v1.4.9-zopone.3`, SCIC-431)

O mesmo build serve aos dois usos: o portátil (o exe empacotado, que o app de PC do SmartCIC leva) e a instalação como
serviço (o zip `-instalavel.zip` com os mesmos arquivos, sem o empacotador). O instalador Acesso Remoto Zopone 3.0
(GitLab `zopone/acesso-remoto`) descompacta o zip numa pasta temporária e roda `rustdesk.exe --silent-install printer=0`
de lá. Instalado, o RustDesk roda como o serviço `RustDesk` (LocalSystem), atende sem ninguém logado e captura a tela
segura (login, bloqueio, UAC), com servidor e chave embutidos.

| Ponto | Comportamento |
|---|---|
| Atualização automática do RustDesk instalado | desligada (`updater.rs`): sem ela, a opção "atualizar sozinho" baixaria o RustDesk oficial |
| Cartão "Instalar" / "Click to upgrade" | fora (o `disable-installation` continua para a tela) |
| `--connect <id>` com `ZOPONE_RD_SENHA` | a senha entra sem aparecer na linha de comando (só sem `--password`; a variável sai do ambiente do processo). O SmartCIC ainda não usa |
| Pasta do portátil | o instalador não usa o exe empacotado: o empacotador desempacota em `%LOCALAPPDATA%\rustdesk` de quem roda, a mesma pasta do portátil do SmartCIC, e com o portátil aberto rodaria o exe antigo |

Resultado de `v1.4.9-zopone.3` (19/12/2026, DESK-PAT-7188, instalador Acesso Remoto Zopone 3.0.0): instalação limpa e por cima
do 2.0.0 e do 1.4.9 (troca o oficial pelo verde, mesmo ID, `approve-mode` de volta a "clique OU senha"); serviço LocalSystem
automático com o `--server` como SYSTEM na sessão do console; TI com senha entra (vídeo), sem senha cai no aceite (`--cm` na
sessão da pessoa); depois de reiniciar, sem ninguém logado, a TI entra na tela de login (desktop seguro); desinstalar não deixa
nada do RustDesk instalado. O exe novo é barrado pelo Bitdefender no PC da TI até a exceção por hash.

Resultado de `v1.4.9-zopone.4` (21/12/2026, DESK-PAT-7188, instalador 3.0.0, SCIC-433): a flag `--zopone-set-senha <senha>`
gravou a senha permanente do serviço instalado pela IPC principal — `exit 0`, o `password` do perfil do serviço
(`ServiceProfiles\LocalService\...\RustDesk.toml`) trocou de valor e o log do `--server` registrou `ipc.rs:910
permanent-password updated`; a config ficou em `verification-method=use-permanent-password` com `approve-mode` no padrão
("clique OU senha") — o mesmo estado que a `zopone.3` provou deixar a TI entrar com senha sem aceite. Esta execução foi
elevada (passou por `peer_is_elevated`); o caminho do app de PC (não-admin, mesma sessão do `--server`) é garantido pela
regra de autorização `is_allowed_windows_session_scoped_peer` (igualdade de session-id, sem elevação) — é como a própria
tela de Ajustes do RustDesk instalado troca a senha sem admin — e é o que a TI valida ponta a ponta no ACEITE.

O `install_me` importa a config do perfil de quem instala para o serviço (`--import-config`): ID e par de chaves do portátil
dessa conta passam para o instalado.

O `install_me` do RustDesk lê `stop-service` do perfil de quem instala: com `stop-service = 'Y'` (sobra de um "parar
serviço" ou de um `--uninstall-service`) ele não cria o serviço. O instalador 3.0 tira essa linha antes e confere o
serviço depois.

## Atualização automática (`v1.4.9-zopone.5`, SCIC-434)

O RustDesk instalado (serviço, `--server` como SYSTEM) confere o servidor da Zopone 1–5 min depois de subir e depois a cada
6 h (30 min depois de uma falha), sem admin e sem clique:

1. versão instalada = `DisplayVersion` do instalador (`HKLM\...\Uninstall\Acesso Remoto Zopone_is1`); sem ela, não faz nada;
2. canal = `HKLM\SOFTWARE\Zopone\Acesso Remoto\Canal` (`aceite`; qualquer outro valor ou nada = produção), gravado pelo
   instalador com `/CANAL=aceite`;
3. `GET https://api-aceite.zopone.com.br/smartcic/atualizacoes/acesso-remoto.json` (aceite) ou
   `https://api.prod.zopone.com.br/smartcic/atualizacoes/acesso-remoto.json` (produção): `{versao, url, sha256, tamanho,
   assinatura}`; 204, erro ou servidor fora = nada acontece;
4. segue só se `versao` > instalada (nunca volta versão), a `url` é https no mesmo servidor do manifesto e a assinatura
   ed25519 de `"acesso-remoto-zopone\n<versao>\n<sha256>\n"` confere com a chave pública do `zopone_atualizacao.rs` (a
   privada fica com a TI, fora do servidor e deste repositório: o servidor sozinho não consegue mandar um setup);
5. baixa para `%ProgramData%\Zopone\acesso-remoto\atualizacao` (só admin e SYSTEM escrevem), confere tamanho e sha256;
6. sem conexão ativa, roda como SYSTEM `setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /ATUALIZACAO=1 /LOG=...`: o
   instalador troca os arquivos e sobe o serviço de novo, sem gerar senha nova nem recadastrar no ZHelp (ID, senha e
   cadastro ficam).

A opção `allow-auto-update` do RustDesk não conta. O portátil (não instalado) nunca confere. Publicar: `publicar-atualizacao.ps1`
do instalador (GitLab `zopone/acesso-remoto`).

Resultado (21/12/2026, DESK-PAT-7188, SCIC-434): instalador 3.0.0 com o atualizador (build de teste sem a tela nova, run
50813569711, `rustdesk.exe` a9098509…) e `/CANAL=aceite`; publicada a 3.0.1 (`v1.4.9-zopone.5`) no manifesto do aceite; 2 min
depois de o serviço subir a máquina baixou, conferiu e rodou o setup sozinha (`/ATUALIZACAO=1`, como SYSTEM, sem reinício):
`DisplayVersion` 3.0.1, `rustdesk.exe` d0e1fd68… (o da release), mesmo ID (1086426870), a mesma senha no perfil do serviço,
o mesmo `zhelpId`, serviço `Running` com `--service`, `--server` e `--tray` de volta.

## Limites do RustDesk que valem para este cliente (medidos em 17/12/2026)

- **ID é da máquina, não do usuário.** O ID automático sai do endereço MAC (`get_auto_id`, `libs/hbb_common/src/config.rs`)
  e o `uuid` mandado ao servidor sai do `MachineGuid` (`hbb_common::get_uuid`). Dois usuários do mesmo PC geram o mesmo ID
  (na DESK-PAT-7188, o portátil do `victor.duma` pegou o 206524240, o mesmo do portátil do `sapmanager`). O par de chaves é
  por perfil (`%APPDATA%\RustDesk\config`), então quem registrar por último no servidor fica com o ID.
- **Chave trocada derruba a criptografia da primeira conexão.** O servidor guarda a chave pública do último perfil que
  registrou o ID. Um perfil cuja chave já está marcada como confirmada não registra de novo ao abrir. A primeira conexão
  da TI então sai sem criptografia ponta a ponta ("pk mismatch, fall back to non-secure" no log da TI). Nessa conexão o
  cliente percebe e registra a chave de novo ("Force to update pk" e "register_pk ... key not confirmed"), e a próxima
  já sai cifrada. Medido em 17/12 na DESK-PAT-7188: 1ª conexão `pk mismatch`, 2ª `secure_connection ok`. Só acontece
  quando mais de um perfil usa o RustDesk no mesmo PC.
- **Um RustDesk aberto por máquina.** O pipe de IPC é `\\.\pipe\RustDesk\query` (`Config::ipc_path`), sem o usuário nem a
  sessão no nome. Com dois abertos em usuários diferentes, o segundo tenta falar com o primeiro, é recusado
  ("Rejected unauthorized connection on ipc channel") e um deles cai. Visto em 17/12: o portátil do `victor.duma` (sessão
  0, SSH) fechou 6 s depois de o do `sapmanager` abrir. Vale igual para o RustDesk oficial e para o instalado (mesmo
  `APP_NAME`).
- Consequência para quem usa o cliente: senha por máquina guardada pelo ID (SmartCIC SCIC-422) fica presa ao perfil de
  quem gravou por último. Em PC compartilhado, a senha guardada pode não ser a do perfil que está com o RustDesk aberto
  agora: a TI cai no aceite.

## Build

1. Secrets do repositório (Settings > Secrets and variables > Actions): `ZOPONE_RD_HOST` e `ZOPONE_RD_KEY` (chave pública
   do servidor, 44 caracteres). O job `segredos` para o workflow sem eles.
2. Actions > "Acesso Remoto Zopone (Windows x64)" > Run workflow (ou tag `zopone-*`).
3. Artefato `acesso-remoto-zopone-windows-x64` (90 dias):
   - `acesso-remoto-zopone-<versão>-x64-<build>.exe`: o portátil (desempacota em `%LOCALAPPDATA%\rustdesk` e abre);
   - `.sha256` dele e `-arquivos.sha256` com os exe/dll que ele desempacota.
   O workflow confere que o host está na `librustdesk.dll` e que o servidor público não está.
Duração: ~1–1,5 h no primeiro build (vcpkg do zero), menos com cache.

## Prova antes de distribuir

Numa máquina sem o RustDesk instalado, com usuário **sem admin**:
1. abrir o exe: nenhum pedido de admin; janela, barra de tarefas e bandeja com o nome e o ícone da Zopone;
2. Configurações > Rede: sem a tela de servidor; o ID aparece (registrado no servidor da Zopone, sem config externa);
3. conectar a partir da TI: o pedido de aceite aparece e funciona; com a senha gravada pelo app de PC, entra sem aceite;
4. sem aviso de nova versão e sem acesso a `api.rustdesk.com`;
5. antivírus: o Defender **ligado** não barra (abrir e conectar); o Bitdefender não barra (ou barra e a exceção resolve).

Resultado de `v1.4.9-zopone.1` (17/12/2026, DESK-PAT-7188, perfil sem admin, Defender ligado, Bitdefender parado na máquina):
- itens 2 e 4: ok; registrou em `rd.zopone.com.br` sem config externa e sem tela de servidor;
- item 3, com senha: ok, a TI entrou com a senha gravada no perfil; sem senha: a conexão chega, mas o aceite precisa de
  sessão com tela (a prova por SSH roda na sessão 0, sem área de trabalho);
- item 5: o Defender não acusou nada (varredura e tempo real, 0 ameaças); o Bitdefender não removeu o exe parado em disco
  no PC da TI, mas a execução não foi testada lá, porque o PC já tem o RustDesk instalado (um por máquina);
- item 1 e o clique em Aceitar ficam com a prova na tela.

## Assinatura e antivírus

Decisão (17/12/2026): **o exe sai sem assinatura Authenticode** por enquanto. Consequências:
- SmartScreen: só avisa em arquivo baixado da internet. O portátil que o app de PC do SmartCIC copia dos recursos dele não
  tem essa marca, então não há aviso.
- Bitdefender (GravityZone): exe novo sem reputação pode ser negado ("Acesso negado"). A TI pede/cria a exceção no console:
  - **onde**: GravityZone > Configuration > Exclusions (lista de exclusões ligada à política das estações) ou, na
    política, Antimalware > Settings > Custom Exclusions;
  - **tipo**: *File hash* (SHA-256), um por arquivo: o do exe portátil e os do `-arquivos.sha256` (pelo menos
    `rustdesk.exe` e `librustdesk.dll`, que rodam de `%LOCALAPPDATA%\rustdesk`);
  - **módulos**: On-access e Advanced Threat Control;
  - **não usar** exceção por pasta (`%LOCALAPPDATA%\rustdesk` é gravável pelo usuário: qualquer exe ali passaria);
  - refazer a cada build novo (o hash muda).
- Defender: se marcar, enviar como falso positivo em https://www.microsoft.com/wdsi/filesubmission (software de empresa).

Com um certificado de assinatura de código no futuro, a exceção pode passar a ser pelo certificado (*Certificate
thumbprint*) e não precisa ser refeita a cada versão.

## Atualizar para uma versão nova do RustDesk

1. Só por correção de segurança ou necessidade real (as versões saem a cada 1–2 meses).
2. Num clone deste repo:
   ```bash
   git checkout upstream
   # copiar o fonte da tag nova do rustdesk/rustdesk, com o libs/hbb_common do commit do submódulo, sem .gitmodules
   git add -A -f            # -f: o .gitignore do RustDesk ignora *svg/*png que o upstream rastreia
   git commit -m "RustDesk <x.y.z> (upstream)"
   git checkout main && git rebase upstream   # ou merge; resolver conflitos nos arquivos da tabela acima
   ```
   Conferir que o `upstream` tem os mesmos blobs da tag oficial (`git ls-tree -r` dos dois).
3. Atualizar as versões no topo do `zopone-windows.yml` pelo `flutter-build.yml` e `bridge.yml` da tag nova (Rust, LLVM,
   Flutter, vcpkg, bridge) e o `VERSION`.
4. Build, prova (acima) e exceção no antivírus pelos hashes novos.
5. Trocar o exe e o sha256 nos consumidores: app de PC do SmartCIC (`scripts/rustdesk-portatil.mjs`) e o instalador
   Acesso Remoto Zopone (`compilar.ps1`: zip `-instalavel.zip` e o sha256 dele).
