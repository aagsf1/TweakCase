$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$temp = Join-Path $env:RUNNER_TEMP 'altercase-winget-test'
New-Item -ItemType Directory -Path $temp -Force | Out-Null
$installer = Join-Path $temp 'AlterCase-Setup-0.4.7.exe'
$url = 'https://github.com/aagsf1/altercase/releases/download/v0.4.7/AlterCase-Setup-0.4.7.exe'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AlterCase'
Invoke-WebRequest -Uri $url -OutFile $installer
if ((Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash -ne '9049CE2F0C5ED39BEA90AB8633A4F2AEAC076098B8B1BBA4D267DC30E827AAEC') {
    throw 'SHA-256 divergente.'
}
if (Test-Path -LiteralPath $key) { throw 'Já havia uma instalação do AlterCase.' }
$setup = Start-Process -FilePath $installer -ArgumentList '/S' -PassThru
if (-not $setup.WaitForExit(35000)) { throw 'O NSIS /S não concluiu em 35 segundos.' }
if ($setup.ExitCode -ne 0) { throw "O NSIS /S retornou $($setup.ExitCode)." }
$entry = Get-ItemProperty -LiteralPath $key
$binary = Join-Path $entry.InstallLocation 'altercase.exe'
if ($entry.DisplayVersion -ne '0.4.7' -or -not (Test-Path -LiteralPath $binary)) { throw 'Instalação direta incompleta.' }
Write-Host 'Instalação direta com NSIS /S concluída: 0.4.7, código 0, executável e registro presentes.'
$removal = Start-Process -FilePath (Join-Path $entry.InstallLocation 'Desinstalar.exe') -ArgumentList '/S' -PassThru
if (-not $removal.WaitForExit(25000) -or $removal.ExitCode -ne 0) { throw 'Falha ao iniciar a desinstalação direta.' }
$elapsed = [Diagnostics.Stopwatch]::StartNew()
while (((Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath $binary)) -and $elapsed.Elapsed.TotalSeconds -lt 20) {
    Start-Sleep -Milliseconds 500
}
if ((Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath $binary)) {
    throw 'Chave ou executável presente após aguardar a desinstalação.'
}
Write-Host 'Desinstalação direta com /S concluída: executável e registro removidos.'
