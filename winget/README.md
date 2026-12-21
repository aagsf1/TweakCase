# Manifesto do Winget

Manifestos do AlterCase para o repositório comunitário [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs), esquema 1.28.0. Ficam em `manifests/a/ArySFilho/AlterCase/<versão>/`, a mesma estrutura do repositório da Microsoft.

**Estado:** preparado e validado contra os esquemas JSON do Winget; **não** validado com o `winget validate` nem instalado com `winget install --manifest`, que só rodam no Windows. Não foi enviado.

## Antes de enviar
1. O repositório precisa ser **público**, senão o Winget não baixa o instalador.
2. No Windows, valide e teste o manifesto (na pasta do repositório):
   ```
   winget settings --enable LocalManifestFiles
   winget validate --manifest winget\manifests\a\ArySFilho\AlterCase\0.4.3
   winget install --manifest winget\manifests\a\ArySFilho\AlterCase\0.4.3
   ```
3. Confira o item `ProductCode: AlterCase` (chave de desinstalação criada pelo instalador em `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\AlterCase`) e o `PackageIdentifier` (`ArySFilho.AlterCase`; o nome do editor sai do usuário do GitHub, troque se preferir).

## Enviar o primeiro pacote
Com o [`wingetcreate`](https://github.com/microsoft/winget-create) (`winget install wingetcreate`):
```
wingetcreate submit winget\manifests\a\ArySFilho\AlterCase\0.4.3
```
ou, à mão: faça um *fork* de `microsoft/winget-pkgs`, copie a pasta `manifests/a/ArySFilho/AlterCase/0.4.3` e abra um *pull request* com o título `New package: ArySFilho.AlterCase version 0.4.3`. É preciso assinar o CLA da Microsoft quando o robô pedir.

## Novas versões
1. Suba a versão no `Cargo.toml` e publique (o fluxo gera a release `vX.Y.Z`).
2. Copie a pasta da versão anterior para a nova, troque `PackageVersion`, `ReleaseDate` e a URL, e calcule o SHA-256 do instalador (`Get-FileHash`; em maiúsculas no manifesto). O SHA-256 também está nas notas da release.
3. Envie com `wingetcreate update ArySFilho.AlterCase --version X.Y.Z --urls <URL do instalador> --submit` (comando conforme minha lembrança; confira em `wingetcreate update --help`).
