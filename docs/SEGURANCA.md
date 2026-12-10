# Segurança

## Modelo de ameaças

| Ameaça | Mitigação |
|--------|-----------|
| Vazamento de tráfego fora do túnel (queda do túnel, boot, troca de rede) | Kill switch WFP com regras persistentes opcionais |
| Vazamento de DNS | DNS forçado pelo túnel; bloquear porta 53 fora da interface do túnel |
| Vazamento por IPv6 | Bloquear IPv6 fora do túnel quando o perfil não tiver IPv6 |
| Roubo da chave privada do disco | Chave protegida com DPAPI; nunca em texto claro em disco |
| Outro usuário/processo local controlando o serviço | Named pipe com ACL restrita; validar mensagens; serviço com mínimo de privilégios |
| Binário ou DLL adulterados | Assinar o executável; verificar assinatura da `wireguard.dll`; atualização apenas por canal confiável |
| Perfil `.conf` malicioso | Validar campos (endpoints, AllowedIPs, scripts `PostUp` ignorados) |

### Fora de escopo

- Anonimato contra um adversário global (isto é uma VPN, não o Tor).
- Malware com privilégio de administrador na máquina.
- Confiança no provedor de VPN: ele vê o tráfego que sai do servidor.

## Política de logs: sem logs

- **Nenhum registro de tráfego, DNS, IPs de destino ou tempo de sessão.**
- Logs de diagnóstico ficam **apenas em memória**, em buffer circular pequeno, e só são exibidos se o usuário pedir.
- Nada é enviado pela rede (sem telemetria, sem relatórios de erro automáticos).
- Mensagens de erro nunca incluem chaves, endpoints completos ou conteúdo de perfil.

## Armazenamento de chaves com DPAPI

Windows **DPAPI** (`CryptProtectData` / `CryptUnprotectData`) criptografa dados com uma chave ligada ao usuário (ou à máquina).

Plano:

1. Ao importar um perfil, extrair `PrivateKey` do `.conf`.
2. Proteger com `CryptProtectData` usando `CRYPTPROTECT_UI_FORBIDDEN` e entropia adicional específica do app.
3. Gravar apenas o blob protegido (`%LOCALAPPDATA%\vpn-app\profiles\<id>.bin`).
4. Apagar o `.conf` original se o usuário concordar.
5. Ao conectar, descriptografar em memória, passar ao driver e **zerar** o buffer (crate `zeroize`).

Observações:

- Escopo do usuário (padrão) para o app de uso pessoal. Se o serviço rodar como SYSTEM, avaliar `CRYPTPROTECT_LOCAL_MACHINE` e o impacto no modelo de ameaças.
- DPAPI protege contra cópia do disco para outra máquina/usuário, não contra malware rodando como o próprio usuário.

## Práticas de desenvolvimento

- Dependências mínimas e revisadas; `cargo audit` no CI futuramente.
- `unsafe` somente em módulos de FFI, com comentário `// SAFETY:`.
- Sem `unwrap()` em código de produção.
- Segredos nunca em commits (o `.gitignore` bloqueia `*.conf` e `*.key`).

## Reportando problemas

Abra uma issue marcada como segurança sem detalhes sensíveis, ou contate o mantenedor pelo perfil do GitHub.
