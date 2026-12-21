# TUI do instalador

O executável `ovsh-installer` é uma interface de terminal Rust para o instalador do OpenVCP OS. A tela usa a paleta Mineral Iris, apresenta o nome oficial OpenVCP OS e oferece:

- Plano de instalação em modo LAB
- Preflight de hardware observado pelo kernel
- Diagnóstico de recovery não destrutivo
- Navegação por setas, Enter e Esc

O backend é compartilhado com `ovsh-installer::plan` e `ovsh-installer::hardware_preflight`. A TUI não formata discos, instala GRUB, altera rede ou modifica serviços. Essas ações exigem um executor do OpenVCP OS com confirmação e recuperação.

Build:

```text
cargo build --release --locked -p ovsh-installer
./target/release/ovsh-installer
```

