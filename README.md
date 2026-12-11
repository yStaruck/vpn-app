<div align="center">

# 🛡️ vpn-app

**Cliente VPN leve para Windows, baseado em WireGuard.**

<sub>Rust · WireGuard · WFP · DPAPI · parte do [grimório do staruck](https://github.com/yStaruck)</sub>

[![CI](https://github.com/yStaruck/vpn-app/actions/workflows/ci.yml/badge.svg)](https://github.com/yStaruck/vpn-app/actions/workflows/ci.yml) ![Rust](https://img.shields.io/badge/Rust-stable-b7410e?style=flat-square&logo=rust&logoColor=white&labelColor=1a1030) ![WireGuard](https://img.shields.io/badge/WireGuard-nativo-88171a?style=flat-square&logo=wireguard&logoColor=white&labelColor=1a1030) ![Status](https://img.shields.io/badge/status-planejamento-f5c46b?style=flat-square&labelColor=1a1030) ![Licença](https://img.shields.io/badge/licen%C3%A7a-todos%20os%20direitos%20reservados-8b5cf6?style=flat-square&labelColor=1a1030)

</div>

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

**Todos os direitos reservados.** O código está aberto para consulta e portfólio, mas não pode ser copiado, usado ou redistribuído sem autorização. Veja [LICENSE](LICENSE).

---

<div align="center"><sub>✦ feito por <a href="https://github.com/yStaruck">Germano Staruck</a> · o Mago do Código ✦</sub></div>
