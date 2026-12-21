# Backend do instalador

O crate `ovsh-installer` fornece tipos compartilhados para preflight, validação e plano de instalação. A primeira versão oferece os modos `Lab`, `Preview` e `Automated`, mas somente `Lab` e `Preview` geram plano não destrutivo pelo OVSH.

O comando `install plan lab` nunca prepara disco, cria filesystem, instala bootloader, modifica OpenRC ou altera rede. Um disco configurado em `InstallConfig` exige confirmação explícita e ainda não possui executor.

Todos os appliances usam inicialmente o usuário `openvcp`. A senha deve ser digitada no instalador, confirmada em memória e persistida somente como hash seguro pelo backend do appliance. Não existe senha padrão, senha hardcoded ou senha armazenada no manifesto.

As fases são representadas por `InstallPhase`, conforme o contrato de boot. A execução persistente de cada etapa será implementada no instalador do OpenVCP OS, com logs, estado e recuperação reais.

