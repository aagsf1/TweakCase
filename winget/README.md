# Manifestos do Winget

Os manifestos do **TweakCase** (identificador `ArySFilho.TweakCase`) para o repositório comunitário [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) usam o esquema 1.28.0. A versão atual está em `winget/manifests/a/ArySFilho/TweakCase/0.6.2/`. Os quatro YAMLs passaram na validação pelos esquemas JSON oficiais e o SHA-256 confere com o instalador publicado na [release v0.6.2](https://github.com/aagsf1/tweakcase/releases/tag/v0.6.2). A validação pelo cliente Winget e os testes de instalação e desinstalação no Windows estão **pendentes**. O pacote ainda não foi enviado ao catálogo.

Antes do nome TweakCase (até a 0.4.7) o programa se chamava AlterCase. Os manifestos `winget/manifests/a/ArySFilho/AlterCase/0.4.7/` ficam só como histórico: o AlterCase não deve ser enviado ao catálogo, porque o nome foi abandonado.

Nos comandos abaixo, ajuste `$Versao` se a pasta mais nova for outra.

## Conferir e testar no Windows

1. A partir da raiz do repositório, baixe o instalador público e compare o SHA-256 com `InstallerSha256` no YAML e com o valor da release.

   ```powershell
   $Versao = '0.6.2'
   $Manifest = ".\winget\manifests\a\ArySFilho\TweakCase\$Versao"
   $Installer = Join-Path $env:TEMP "TweakCase-Setup-$Versao.exe"
   $Url = "https://github.com/aagsf1/tweakcase/releases/download/v$Versao/TweakCase-Setup-$Versao.exe"
   Invoke-WebRequest -Uri $Url -OutFile $Installer
   (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash
   winget validate --manifest $Manifest
   ```

2. Em uma máquina de teste Windows x64, habilite `LocalManifestFiles` em um terminal elevado com `winget settings --enable LocalManifestFiles`. Execute os testes a partir de um terminal comum, no usuário que receberá a instalação. Teste o fluxo interativo e o silencioso em sessões limpas separadas.

   ```powershell
   winget install --manifest $Manifest --scope user --interactive
   ```

   ```powershell
   winget install --manifest $Manifest --scope user --silent
   ```

3. No teste silencioso, verifique se o Winget resolve a dependência `Microsoft.EdgeWebView2Runtime` e se o instalador termina sem exibir diálogos. Em uma imagem sem o runtime, o instalador pode exibir um aviso caso não o detecte. Confira o registro de desinstalação, o funcionamento da paleta e a remoção pelo menu Aplicativos instalados do Windows.

   ```powershell
   $UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\TweakCase'
   Get-ItemProperty -LiteralPath $UninstallKey | Select-Object DisplayName, DisplayVersion, Publisher
   ```

   A chave `TweakCase` corresponde ao `ProductCode`. Os valores esperados são `TweakCase`, a versão testada e `Ary S. Filho`. Se `LocalManifestFiles` foi habilitado apenas para o teste, restaure a configuração com `winget settings --disable LocalManifestFiles` em um terminal elevado.

## Enviar ao catálogo comunitário

Após os testes e a aprovação do envio, confira se `ArySFilho.TweakCase` continua ausente do catálogo. Use `winget search --id ArySFilho.TweakCase --exact --source winget` e confira os [pull requests do repositório comunitário](https://github.com/microsoft/winget-pkgs/pulls). Se for a primeira publicação, instale o [WingetCreate](https://github.com/microsoft/winget-create) e envie os YAMLs revisados a partir da raiz do repositório. O envio pede um token do GitHub e a assinatura do CLA da Microsoft.

```powershell
winget install --id Microsoft.WingetCreate --exact --source winget
wingetcreate submit --prtitle "New package: ArySFilho.TweakCase version $Versao" $Manifest
```

Para enviar manualmente, faça um fork de `microsoft/winget-pkgs`, copie os quatro YAMLs para `manifests/a/ArySFilho/TweakCase/<versão>/` e abra um pull request com o mesmo título.

## Preparar versões posteriores

1. Atualize o `Cargo.toml` e o `CHANGELOG.md`. Confirme que o workflow publicou a release `vX.Y.Z` e que o instalador pode ser baixado pela URL pública da versão.
2. Copie os quatro YAMLs da versão anterior para a nova pasta. Atualize `PackageVersion` em todos os arquivos, `ReleaseDate` no formato `AAAA-MM-DD`, `InstallerUrl`, `InstallerSha256` (em maiúsculas, recalculado sobre o arquivo baixado), `ReleaseNotes` e `ReleaseNotesUrl`. Remova a pasta da versão anterior, se ela não tiver sido enviada ao catálogo.
3. Repita a validação e os testes no Windows. Quando o pacote já estiver no catálogo, use `wingetcreate submit` com o caminho da nova pasta e o título `Update: ArySFilho.TweakCase to X.Y.Z`.
