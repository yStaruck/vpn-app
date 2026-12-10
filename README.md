# vpn-app

Fundação de planejamento para um **cliente VPN leve para Windows**, baseado em **WireGuard**.

> Status: planejamento. Este repositório contém documentação, roadmap e um esqueleto Rust mínimo. Ainda não há funcionalidade de VPN.

## Objetivos

- **Leve**: alvo de menos de 30 MB de RAM em repouso, instalador pequeno, sem processos extras desnecessários.
- **Sem travamentos**: UI nunca bloqueia; operações de rede e driver rodam fora da thread de interface.
- **Seguro por padrão**: kill switch, chaves protegidas pelo Windows (DPAPI), sem logs de tráfego.
- **Simples**: ícone na bandeja, importar um `.conf`, conectar.

## Funcionalidades planejadas

- Túnel WireGuard (`wireguard-nt` como driver nativo, `wireguard-go`/wintun como alternativa)
- Aplicativo de bandeja (tray) com status e conectar/desconectar
- Kill switch via Windows Filtering Platform (WFP)
- Split tunneling (por aplicativo e por rede/CIDR)
- Armazenamento de chaves com DPAPI
- Início automático opcional

## Documentação

| Documento | Conteúdo |
|-----------|----------|
| [docs/ARQUITETURA.md](docs/ARQUITETURA.md) | Componentes, fluxo de conexão, kill switch, split tunneling |
| [docs/SEGURANCA.md](docs/SEGURANCA.md) | Modelo de ameaças, política de logs, DPAPI |
| [docs/STACK.md](docs/STACK.md) | Rust + Tauri vs C#/.NET e recomendação |
| [ROADMAP.md](ROADMAP.md) | Marcos do projeto |
| [docs/PROXIMOS-PASSOS.md](docs/PROXIMOS-PASSOS.md) | Tarefas pequenas, uma por dia |

## Rodando o esqueleto

Requer [Rust](https://rustup.rs/) estável.

```bash
cargo run
cargo fmt --check
cargo check
```

## Aviso

Este é um projeto de estudo. Não use como garantia de anonimato. Leia `docs/SEGURANCA.md`.

## Licença

MIT. Veja [LICENSE](LICENSE).
