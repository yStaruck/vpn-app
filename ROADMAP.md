# Roadmap

Marcos pequenos, cada um entregando algo testável. Datas são intenções, não promessas.

## M0: Fundação (atual)

- [x] Documentação de arquitetura, segurança e stack
- [x] Esqueleto Rust mínimo
- [ ] CI com `cargo fmt --check` e `cargo check`

## M1: Protótipo de túnel (CLI)

- [ ] Ler um `.conf` do WireGuard e validar campos
- [ ] Carregar `wireguard.dll` (wireguard-nt) e criar adaptador
- [ ] Subir e derrubar o túnel por linha de comando (`vpn-app up|down`)
- [ ] Medir RAM e CPU em repouso (meta: abaixo de 30 MB)

## M2: Serviço e IPC

- [ ] Serviço Windows em Rust (instalação e remoção)
- [ ] Named pipe com ACL e protocolo simples (`Connect`, `Disconnect`, `Status`)
- [ ] Reconexão automática ao trocar de rede

## M3: Segredos e perfis

- [ ] Importar perfil e proteger a chave com DPAPI
- [ ] Listar, renomear e remover perfis
- [ ] Zerar chaves em memória após uso

## M4: Kill switch

- [ ] Filtros WFP: bloquear tudo, exceto túnel e endpoint
- [ ] Bloqueio de DNS e IPv6 fora do túnel
- [ ] Modo estrito com filtros persistentes
- [ ] Testes de vazamento documentados

## M5: App de bandeja (Tauri)

- [ ] Ícone na bandeja com estado (desconectado, conectando, conectado)
- [ ] Janela pequena: perfis, conectar, estatísticas
- [ ] Início automático opcional
- [ ] Notificações discretas

## M6: Split tunneling

- [ ] Por rede (CIDR) com `AllowedIPs` e rotas
- [ ] Por aplicativo via WFP
- [ ] Interface para gerenciar a lista

## M7: Polimento e distribuição

- [ ] Instalador (MSI ou NSIS) assinado
- [ ] Atualizações seguras
- [ ] Auditoria de dependências (`cargo audit`)
- [ ] Documentação de usuário em pt-BR

## Fora do escopo (por enquanto)

- Servidor VPN próprio
- Outros sistemas operacionais
- Protocolos além de WireGuard
