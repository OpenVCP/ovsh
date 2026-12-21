# Auditoria de boot e instalador

Fonte analisada: `/opt/openvcp/pt/boot.md` em 21 de dezembro de 2026.

Este repositório contém o shell administrativo OVSH. Ele não é o repositório do kernel, initramfs ou imagem ISO. Por isso, os itens de boot físico são classificados pelo que o OVSH pode verificar ou integrar, sem simular evidência.

| Componente | Estado | Evidência | Limitação |
| --- | --- | --- | --- |
| Parser e execução nativa | VERIFIED | `crates/ovsh-parser`, `crates/ovsh-runtime` e testes | Linguagem ainda inicial |
| Integração OVC | PARTIAL | `crates/ovsh-ovc` usa argumentos estruturados | Manifesto de capacidades ainda pendente |
| Perfil do appliance | IMPLEMENTED | `crates/ovsh-config` e arquivos `profiles/` | Perfil desconhecido permanece seguro |
| Preflight de hardware | IMPLEMENTED | `ovsh preflight` lê `/proc`, `/sys/class/net` e `/sys/block` | Não substitui preflight do instalador |
| Plano de instalação LAB/PREVIEW | IMPLEMENTED | `ovsh install plan lab` e crate `ovsh-installer` | Somente plano, sem escrita em disco |
| Validação de configuração | IMPLEMENTED | `ovsh-installer::validate` | Sem particionamento real |
| Máquina de estados do instalador | PARTIAL | `InstallPhase` enum cobre as fases do contrato | Executor persistente ainda pendente |
| Bootloader GRUB | NOT_IMPLEMENTED | Nenhum arquivo de bootloader neste repositório | Responsabilidade do OpenVCP OS |
| Kernel e initramfs | NOT_IMPLEMENTED | Não pertencem ao OVSH | Requer validação em VM |
| TUI de instalação | NOT_IMPLEMENTED | O shell expõe plano textual seguro | Ratatui e backend compartilhado ainda pendentes |
| GUI de instalação | NOT_IMPLEMENTED | Nenhum navegador é exigido pelo OVSH | Deve usar backend do instalador |
| Recovery não destrutivo | PARTIAL | `ovsh recovery` declara limite diagnóstico | Fluxos de recuperação ainda no OpenVCP OS |
| Auditoria | PARTIAL | `ovsh-audit` codifica eventos | Persistência append-only ainda pendente |
| Login shell | PARTIAL | Binário e política existem | Ativação deve ocorrer no appliance após validação |
| Alpine APK | PARTIAL | `packaging/alpine/APKBUILD` inicial | Ainda não validado em Alpine real |

## Testes executados

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --locked`
- Execução de `ovsh -c` com bloqueio real de `/bin/sh`
- Plano LAB sem operações destrutivas

## Limites importantes

Um container LXC não prova GRUB, UEFI, initramfs, kernel próprio, boot persistente, KVM acelerado ou reinicialização independente. Esses itens exigem uma VM de laboratório e evidências de boot reais.

