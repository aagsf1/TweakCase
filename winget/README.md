# Manifestos do Winget

> **Nome novo:** a partir da versão 0.5.0 o programa se chama TweakCase (identificador `ArySFilho.TweakCase`). Os manifestos do TweakCase 0.5.2 estão em `winget/manifests/a/ArySFilho/TweakCase/0.5.2/` (esquema 1.28.0, validados pelos esquemas JSON; validação pelo cliente Winget e teste no Windows pendentes). Os comandos abaixo descrevem o AlterCase 0.4.7: para o TweakCase, troque `AlterCase` por `TweakCase`, `0.4.7` por `0.5.0` e `altercase` por `tweakcase` nos caminhos, nas URLs e na chave de desinstalação (`TweakCase`).

Os manifestos do AlterCase para o repositório comunitário [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) usam o esquema 1.28.0. A proposta de publicação é a versão 0.4.7, em `winget/manifests/a/ArySFilho/AlterCase/0.4.7/`.

O instalador público está na [release v0.4.7](https://github.com/aagsf1/altercase/releases/tag/v0.4.7). O SHA-256 do arquivo baixado confere com o publicado na release e os quatro YAMLs passaram na validação pelos esquemas JSON oficiais. A validação pelo cliente Winget e os testes de instalação e desinstalação no Windows estão pendentes.

## Conferir e testar no Windows

1. A partir da raiz do repositório, baixe o instalador público e compare o SHA-256 com `InstallerSha256` no YAML e com o valor da release.

   ```powershell
   $Manifest = '.\winget\manifests\a\ArySFilho\AlterCase\0.4.7'
   $Installer = Join-Path $env:TEMP 'AlterCase-Setup-0.4.7.exe'
   $Url = 'https://github.com/aagsf1/altercase/releases/download/v0.4.7/AlterCase-Setup-0.4.7.exe'
   Invoke-WebRequest -Uri $Url -OutFile $Installer
   (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash
   winget validate --manifest $Manifest
   ```

2. Em uma máquina de teste Windows x64, habilite `LocalManifestFiles` em um terminal elevado com `winget settings --enable LocalManifestFiles`. Execute os testes a partir de um terminal comum, no usuário que receberá a instalação. Teste o fluxo interativo e o silencioso em sessões limpas separadas.

   ```powershell
   $Manifest = '.\winget\manifests\a\ArySFilho\AlterCase\0.4.7'
   winget install --manifest $Manifest --scope user --interactive
   ```

   ```powershell
   $Manifest = '.\winget\manifests\a\ArySFilho\AlterCase\0.4.7'
   winget install --manifest $Manifest --scope user --silent
   ```

3. No teste silencioso, verifique se o Winget resolve a dependência `Microsoft.EdgeWebView2Runtime` e se o instalador termina sem exibir diálogos. Em uma imagem sem o runtime, o instalador pode exibir um aviso caso não o detecte. Confira o registro de desinstalação, o funcionamento da paleta e a remoção pelo menu Aplicativos instalados do Windows.

   ```powershell
   $UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AlterCase'
   Get-ItemProperty -LiteralPath $UninstallKey | Select-Object DisplayName, DisplayVersion, Publisher
   ```

   A chave `AlterCase` corresponde ao `ProductCode`. Os valores esperados são `AlterCase`, `0.4.7` e `Ary S. Filho`. Se `LocalManifestFiles` foi habilitado apenas para o teste, restaure a configuração com `winget settings --disable LocalManifestFiles` em um terminal elevado.

## Enviar ao catálogo comunitário

Após os testes e a aprovação do envio, confira se `ArySFilho.AlterCase` continua ausente do catálogo. Use `winget search --id ArySFilho.AlterCase --exact --source winget` e confira os [pull requests do repositório comunitário](https://github.com/microsoft/winget-pkgs/pulls). Se for a primeira publicação, instale o [WingetCreate](https://github.com/microsoft/winget-create) e envie os YAMLs revisados a partir da raiz do repositório.

```powershell
winget install --id Microsoft.WingetCreate --exact --source winget
wingetcreate submit --prtitle 'New package: ArySFilho.AlterCase version 0.4.7' .\winget\manifests\a\ArySFilho\AlterCase\0.4.7
```

Para enviar manualmente, faça um fork de `microsoft/winget-pkgs`, copie os quatro YAMLs para `manifests/a/ArySFilho/AlterCase/0.4.7/` e abra um pull request com o mesmo título. Assine o CLA da Microsoft se solicitado.

## Preparar versões posteriores

1. Atualize o `Cargo.toml` e o `CHANGELOG.md`. Confirme que o workflow publicou a release `vX.Y.Z` e que o instalador pode ser baixado pela URL pública da versão.
2. Copie os quatro YAMLs da versão anterior para a nova pasta. Atualize `PackageVersion` em todos os arquivos, `ReleaseDate` no formato `AAAA-MM-DD`, `InstallerUrl`, `InstallerSha256` e as notas e os links da versão. Recalcule o SHA-256 do instalador baixado e grave-o em maiúsculas no manifesto.
3. Repita a validação e os testes no Windows. Quando o pacote já estiver no catálogo, use `wingetcreate submit` com o caminho da nova pasta e o título `Update: ArySFilho.AlterCase to X.Y.Z`.
