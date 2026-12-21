# Linguagem OVSH

A versão inicial possui comandos separados por espaços e sequências separadas por ponto e vírgula. Aspas simples e duplas preservam espaços dentro de um argumento.

```text
echo "OpenVCP"
set appliance OPENVCP-01
context
ovc sys health
```

Pipes, redirecionamentos, expansão de glob, substituição de comandos e operadores booleanos são rejeitados até que possuam implementação própria e testes de segurança.

