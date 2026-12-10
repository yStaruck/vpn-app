# Próximos passos

Uma tarefa por dia, cada uma vira um commit pequeno. Use o Copilot/Claude Code, revise o diff e rode `cargo fmt --check && cargo check && cargo test`.

1. **Parser de `.conf`, parte 1**: criar `src/parser.rs` que lê seções `[Interface]` e `[Peer]` em linhas chave/valor (sem dependências), com testes.
2. **Validação de campos**: validar `Address`, `ListenPort` e `Endpoint` com erros claros (`enum ParseError`).
3. **Validar chaves WireGuard**: checar se `PrivateKey`/`PublicKey` são Base64 de 32 bytes (decodificador simples).
4. **Parser de AllowedIPs**: tipo `Cidr` com IPv4/IPv6 e testes de borda.
5. **Subcomando CLI**: `vpn-app validate <arquivo.conf>` usando só `std::env::args`.
6. **Tipo de erro do app**: `src/error.rs` com `AppError` e `impl Display`.
7. **Estado da conexão**: `enum ConnectionState { Disconnected, Connecting, Connected, Error }` com transições testadas.
8. **Esboço do protocolo IPC**: `enum Request/Response` em `src/ipc.rs` (sem rede ainda) e serialização textual simples.
9. **Medidor de RAM**: script PowerShell em `scripts/ram.ps1` que mostra o Working Set privado do processo.
10. **Perfil release enxuto**: medir o tamanho do binário e anotar no `CHANGELOG.md`.
11. **Módulo `secrets.rs` (stub)**: trait `SecretStore` com implementação em memória para testes; DPAPI virá depois.
12. **Dependência `zeroize`**: adicionar e usar em um tipo `PrivateKey` que zera ao sair de escopo.
13. **Diagrama de estados**: adicionar um Mermaid dos estados de conexão em `docs/ARQUITETURA.md`.
14. **Lista de testes de vazamento**: `docs/TESTES-VAZAMENTO.md` com passos para DNS, IPv6 e queda do túnel.
15. **Glossário**: `docs/GLOSSARIO.md` (WFP, DPAPI, Wintun, AllowedIPs, endpoint, handshake).
16. **Badge de CI no README** e link para o roadmap.
17. **`cargo clippy` no CI**: adicionar o step e corrigir avisos iniciais.
18. **`cargo audit` (opcional)**: workflow semanal separado, só informativo.
19. **Estudo: wireguard-nt**: anotar em `docs/PESQUISA-WIREGUARD-NT.md` as funções da API que serão usadas.
20. **Estudo: WFP**: anotar em `docs/PESQUISA-WFP.md` camadas, sublayers e condições necessárias ao kill switch.
