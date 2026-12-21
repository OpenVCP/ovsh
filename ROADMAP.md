# Roadmap do OVSH

## Fase 1. Foundation

Status: em desenvolvimento.

- Workspace Rust e binário `ovsh` implementados
- Parser próprio com testes implementado
- Runtime de comandos internos implementado
- Detecção de perfil e integração básica com OVC implementadas
- Política inicial de execução externa implementada
- REPL e modo não interativo implementados
- CI, APK, PTY e persistência completa ainda pendentes

## Fase 2. Integração OVC

- Manifesto versionado de capacidades
- Autocompletar dinâmico
- Saída estruturada
- Preservação de sinais e sessões interativas
- Tratamento de indisponibilidade da OVC

## Fase 3. Runtime nativo

- AST completo com expressões, funções, condicionais e laços
- Pipelines de bytes e valores
- Processos, sinais, jobs e PTY
- Limites de recursos e encerramento de filhos

## Fase 4. Segurança do appliance

- Políticas persistentes
- Auditoria append-only
- Modos restritos por capacidade
- Integração SSH e console serial
- Threat model e testes de escape

## Fase 5. Configuração transacional

- Candidate configuration
- Validação, commit, discard e rollback
- Estado persistente no serviço oficial
- Commit confirmado com reversão real quando suportado

## Fase 6. Distribuição

- APKBUILD validado em Alpine real
- SBOM, assinatura e checksums
- Upgrade e remoção seguros
- Integração com OpenVCP OS, OpenVNP, OpenCCP e OpenDPP

## Fase 7. Production readiness

- Testes end to end
- Testes de recuperação
- Benchmarks reproduzíveis
- Auditoria de segurança independente
- Release candidata

