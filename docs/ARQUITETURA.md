# Arquitetura

## Visão geral

```mermaid
flowchart LR
    UI[App de bandeja / UI] -->|IPC local| SVC[Serviço Windows<br/>privilegiado]
    SVC --> WG[Túnel WireGuard<br/>wireguard-nt]
    SVC --> WFP[Kill switch<br/>Windows Filtering Platform]
    SVC --> RT[Rotas / DNS<br/>split tunneling]
    CFG[(Config + chaves<br/>DPAPI)] --> SVC
    WG --> NET((Internet))
```

Dois processos com privilégios diferentes:

1. **UI (usuário comum)**: ícone na bandeja, janela pequena para importar perfil e ver status. Não toca em rede nem em chaves em texto claro.
2. **Serviço (SYSTEM)**: cria o adaptador, aplica rotas e regras de firewall. Conversa com a UI por **named pipe** local com ACL restrita ao usuário.

Separar assim evita pedir UAC a cada conexão e reduz a superfície de ataque.

## WireGuard no Windows

| Opção | Prós | Contras |
|-------|------|---------|
| `wireguard-nt` (driver de kernel) | Mais rápido, menos CPU/RAM, API em DLL (`wireguard.dll`) | Só Windows, precisa distribuir a DLL assinada |
| `wireguard-go` + Wintun | Userspace, portável | Mais CPU e RAM |

**Decisão inicial:** `wireguard-nt` via `wireguard.dll`; `wireguard-go` fica como fallback documentado.

## Fluxo de conexão

1. UI envia `Connect(perfil)` ao serviço.
2. Serviço lê o perfil, descriptografa a chave privada (DPAPI) em memória.
3. Cria o adaptador, aplica a configuração (peer, endpoint, AllowedIPs).
4. Configura IPs, rotas e DNS.
5. Ativa o kill switch (se habilitado) **antes** de abrir o túnel, para evitar vazamento.
6. Publica o estado `Connected` para a UI.

## Kill switch

Implementado com **Windows Filtering Platform (WFP)**, em modo "bloquear tudo, exceto":

- permitir tráfego pela interface do túnel;
- permitir o endpoint do servidor WireGuard (UDP) pela interface física;
- permitir loopback e DHCP;
- bloquear todo o resto (IPv4 e IPv6).

Filtros WFP ficam num sublayer próprio e são removidos ao desconectar de forma intencional. Se o app cair, os filtros persistentes mantêm o bloqueio (modo estrito, opcional).

## Split tunneling

Duas estratégias, da mais simples para a mais complexa:

1. **Por rede (CIDR)**: ajustar `AllowedIPs` e rotas. Simples e confiável.
2. **Por aplicativo**: marcar processos que devem ficar fora do túnel usando filtros WFP por caminho do executável (`FWPM_CONDITION_ALE_APP_ID`) e roteamento por interface.

Primeiro entregar (1); depois (2).

## Meta de memória mínima

- Processo da UI com webview do sistema (WebView2, sem Chromium embutido).
- Serviço em Rust puro, sem runtime pesado; sem `tokio` completo (usar apenas o necessário).
- Sem polling agressivo: estatísticas do túnel a cada 1 s somente com a janela aberta.
- Binário em `release` com `opt-level = "s"`, `lto`, `strip` e `panic = "abort"`.
- Medir com o Gerenciador de Tarefas (Working Set privado) a cada marco.

## Estrutura de código planejada

```
src/
├── main.rs        # ponto de entrada
├── config.rs      # perfil, split tunneling
├── tunnel.rs      # wrapper do wireguard-nt (futuro)
├── killswitch.rs  # filtros WFP (futuro)
├── secrets.rs     # DPAPI (futuro)
└── ipc.rs         # named pipe UI <-> serviço (futuro)
```
