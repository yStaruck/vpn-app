# Instruções para o GitHub Copilot

Projeto: **vpn-app**
Stack: Rust (Tauri para a UI no futuro), WireGuard (wireguard-nt), Windows

## Regras gerais

- Responda sempre em **português do Brasil (pt-BR)**.
- Comentários no código podem ser em inglês; documentação e mensagens para o usuário em pt-BR.
- Prefira **mudanças pequenas e focadas**: uma ideia por commit/PR.
- Mantenha tudo **leve**: evite dependências novas sem justificar. Se precisar de uma, explique o custo (tamanho, RAM, tempo de build).
- Não adicione frameworks, bundlers ou abstrações que o projeto ainda não precisa.
- Explique brevemente o "porquê" antes de mudanças grandes.
- Use Conventional Commits em inglês (`feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `refactor:`, `test:`).
- Atualize o `CHANGELOG.md` quando a mudança for visível para quem usa o projeto.

## Específico do projeto


- Foco em **baixo consumo de RAM/CPU**: evite `tokio` completo, runtimes pesados e crates grandes sem necessidade.
- Segurança primeiro: nunca registrar chaves, endpoints completos ou tráfego em logs; sem telemetria.
- Chaves privadas apenas protegidas por DPAPI e zeradas em memória (`zeroize`) após o uso.
- `unsafe` somente em módulos de FFI, sempre com comentário `// SAFETY:`.
- Sem `unwrap()`/`expect()` em código de produção; use `Result` e erros claros.
- Código de interface nunca bloqueia: operações de rede/driver fora da thread da UI.
- Antes de concluir, garanta que `cargo fmt --check` e `cargo check` passam.
- Consulte `docs/ARQUITETURA.md`, `docs/SEGURANCA.md` e `ROADMAP.md` antes de propor mudanças estruturais.

