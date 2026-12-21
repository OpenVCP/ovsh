# OVSH

Open Virtual Shell é o shell administrativo nativo do ecossistema OpenVCP.

OVSH é implementado em Rust e possui lexer, parser, AST e runtime próprios. O shell não interpreta comandos através de `sh -c` e não transforma Bash ou Ash em dependência do usuário. Programas externos são iniciados com argumentos estruturados e passam por uma política de segurança. A administração de infraestrutura permanece na OVC.

## Estado atual

Esta primeira entrega implementa uma base executável:

- Workspace Cargo para Linux x86_64 e musl
- Parser próprio com aspas e sequências separadas por ponto e vírgula
- Rejeição explícita de operadores ainda não implementados
- REPL e execução não interativa com `-c` e scripts `.ovsh`
- Comandos internos de sessão, variáveis, contexto e modo
- Integração direta com `ovc` sem shell intermediário
- Detecção segura de perfil e bloqueio de shells externas
- Histórico em memória com filtragem de segredos
- Testes unitários do parser e da política de segurança

Funcionalidades como PTY, jobs em foreground, configuração transacional persistente, SSH restrito e empacotamento APK completo estão no roadmap e não são declaradas como concluídas.

## Desenvolvimento

```text
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p ovsh -- --version
cargo run -p ovsh -- -c "echo OpenVCP; context"
```

O binário oficial é `ovsh`. A OVC continua sendo a CLI administrativa e pode ser chamada com `ovc sys health` ou através de `ovsh -c "ovc sys health"`.

O shell também possui `preflight` para observação segura de hardware e `install plan lab` para gerar um plano de instalação sem tocar em discos ou bootloader. Esses comandos não certificam boot físico. Consulte `docs/BOOT-INSTALLER-AUDIT.md`.

O binário `ovsh-installer` fornece uma TUI real em terminal usando Ratatui e Crossterm. A opção de instalação persistente lista discos físicos com `lsblk`, exige a confirmação literal `INSTALL OPENVCP OS`, valida o tamanho mínimo, cria GPT, formata EFI e raiz ext4, copia o rootfs, instala kernel e initramfs, cria o bootloader UEFI, grava a configuração de rede e define a senha do usuário `openvcp`. O fluxo recusa dispositivos não identificados como discos físicos e não executa sem confirmação explícita.

## Alpine Linux

O target principal é `x86_64-unknown-linux-musl`. O pacote não altera `/bin/sh` e não remove Ash, pois essas ferramentas continuam sendo necessárias para boot, APK e recuperação do Alpine. A ativação do OVSH como login shell será uma operação explícita do appliance.

## Repositórios relacionados

- OpenVCP: https://github.com/OpenVCP/openvcp
- OVC: https://github.com/OpenVCP/ovc
- OpenVNP: https://github.com/OpenVCP/openvnp
- OpenCCP: https://github.com/OpenVCP/openccp
- OpenDPP: https://github.com/OpenVCP/opendpp

