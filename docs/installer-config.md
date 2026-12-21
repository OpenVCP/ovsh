# Configuração do instalador

Todos os appliances usam o mesmo contrato de instalação Rust. O manifesto TOML pode definir hostname, FQDN, domínio local, Active Directory, domain controller, interface, IP, prefixo, gateway, DNS, VLAN, MTU, disco, tamanho e layout GPT.

Validar um manifesto sem alterar o sistema:

```text
ovsh-installer --manifest profiles/installer-openvcp.toml
```

O exemplo não contém senha. A senha do usuário `openvcp` deve ser digitada na TUI e persistida pelo backend apenas como hash seguro.

O instalador deve mostrar um resumo completo e exigir confirmação explícita antes de preparar o disco. LAB e PREVIEW sempre geram somente um plano.

