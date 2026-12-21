# Backend do instalador

O crate `ovsh-installer` fornece tipos compartilhados para preflight, validação e plano de instalação. A primeira versão oferece os modos `Lab`, `Preview` e `Automated`, mas somente `Lab` e `Preview` geram plano não destrutivo pelo OVSH.

O comando `install plan lab` nunca prepara disco, cria filesystem, instala bootloader, modifica OpenRC ou altera rede. Um disco configurado em `InstallConfig` exige confirmação explícita e ainda não possui executor.

As fases são representadas por `InstallPhase`, conforme o contrato de boot. A execução persistente de cada etapa será implementada no instalador do OpenVCP OS, com logs, estado e recuperação reais.

