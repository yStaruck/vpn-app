# Stack: Rust + Tauri vs C#/.NET

## Critérios

1. Consumo de RAM e tamanho do instalador
2. Acesso a APIs do Windows (WFP, DPAPI, serviços)
3. Segurança de memória
4. Produtividade e manutenção
5. Facilidade de uso com Copilot/Claude Code

## Comparação

| Critério | Rust + Tauri | C# / .NET (WPF/WinUI/WinForms) |
|----------|--------------|--------------------------------|
| RAM em repouso (UI de bandeja) | ~10-30 MB (WebView2 do sistema) | ~40-80 MB (runtime + UI); AOT reduz |
| Instalador | ~3-10 MB | ~5-70 MB (depende de self-contained/AOT) |
| Serviço sem UI | Binário nativo pequeno | Precisa do runtime ou Native AOT |
| APIs Windows | Crate `windows` (oficial da Microsoft), cobertura total | P/Invoke ou CsWin32, muito bom |
| Segurança de memória | Garantida pelo compilador | Garantida (GC), mas `unsafe`/P/Invoke existem |
| Curva de aprendizado | Maior (ownership) | Menor |
| UI | Web (HTML/CSS/JS), leve e flexível | Nativa, ótima para formulários |
| Ecossistema WireGuard | Bindings simples para `wireguard.dll`; boringtun em Rust | Existe, porém menos comum |
| Atualização/Distribuição | Updater do Tauri, MSI/NSIS | MSIX, ClickOnce, MSI |

## Recomendação: Rust + Tauri

Para a meta de **baixo consumo e sem travamentos**, a recomendação é **Rust + Tauri**:

- Serviço e UI compartilham o mesmo código Rust (config, IPC, tipos).
- Tauri usa o WebView2 já presente no Windows 11, evitando embutir um navegador.
- Binários pequenos e rápidos, ideais para um app que fica sempre ativo na bandeja.
- A crate `windows` dá acesso a WFP, DPAPI e Service Control Manager sem camadas intermediárias.
- Segurança de memória sem GC, importante para código que manipula chaves.

### Riscos e mitigação

- **Curva de Rust:** usar Copilot/Claude Code, manter módulos pequenos e testes unitários.
- **WebView2 ausente:** instalador inclui bootstrapper (Windows 11 já traz).
- **FFI com `wireguard.dll`:** isolar em `tunnel.rs`, com `unsafe` documentado.

### Quando reconsiderar C#/.NET

- Se a UI crescer muito e precisar de controles nativos complexos.
- Se a manutenção por mais pessoas conhecedoras de .NET for prioridade.
- Se Native AOT atingir o mesmo footprint nas medições do marco M1.

## Decisão

Começar com **Rust + Tauri**. Validar o consumo de RAM no marco M1; se a meta não for atingida, reavaliar.
