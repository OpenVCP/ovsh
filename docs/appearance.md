# Aparência e uso do OVSH

O OVSH apresenta identidade real do appliance no início da sessão:

```text
OVSH | OPENVCP-01
OpenVCP OS
Open Virtual Shell | OVSH
Hostname : OPENVCP-01
Kernel   : 6.18.68-openvcp
Shell    : OVSH
Cluster  : OPENVCP-DC01
Role     : Control Plane + Compute
Mode     : OPERATIONAL
Network  : 10.124.10.0/24

openvcp@OPENVCP-01[COMPUTE] ❯
```

Os valores são lidos do sistema. Quando um arquivo ou serviço ainda não fornece a informação, o OVSH mostra `UNKNOWN`.

## Comparação operacional

| Shell tradicional | OVSH |
| --- | --- |
| `/bin/bash` | `/usr/bin/ovsh` |
| `.bashrc` | `~/.config/ovsh/config.toml` |
| `.bash_history` | `~/.local/state/ovsh/history` |
| Scripts `.sh` | Scripts `.ovsh` |
| `bash -c` | `ovsh -c` |
| `bash --version` | `ovsh --version` |
| Autocompletar genérico | Autocompletar integrado à OVC |
| Shell de propósito geral | Shell especializada em appliances |

O OVSH não usa Bash ou Ash como interpretador oculto. A ativação como login shell será feita pelo appliance após validação de recuperação.

## Perfis oficiais

O prompt é testado para os cinco perfis oficiais: OpenVCP `COMPUTE`, OpenVNP `NETWORK`, OpenCCP `CLOUD`, OpenDPP `BACKUP` e Observability `OBSERVABILITY`.

