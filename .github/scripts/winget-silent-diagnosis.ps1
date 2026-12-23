$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$ProgressPreference = 'SilentlyContinue'
$product = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
$edgeKey = "SOFTWARE\Microsoft\EdgeUpdate\Clients\$product"
$explicitWowKey = "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$product"
$userKey = "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$product"
$alterCaseKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AlterCase'
$root = Join-Path $env:RUNNER_TEMP 'altercase-winget-test'
New-Item -ItemType Directory -Path $root -Force | Out-Null

foreach ($key in @($edgeKey, $explicitWowKey)) {
    foreach ($view in 32,64) {
        Write-Host "HKLM\$key (visão $view bits)"
        & reg.exe query "HKLM\$key" /v pv "/reg:$view" 2>&1 | ForEach-Object { Write-Host $_ }
        Write-Host "Código da consulta: $LASTEXITCODE"
    }
}

$x86View = [Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::LocalMachine, [Microsoft.Win32.RegistryView]::Registry32)
$installerViewKey = $x86View.OpenSubKey($explicitWowKey)
$runtimeViewKey = $x86View.OpenSubKey($edgeKey)
$detectedByInstaller = if ($installerViewKey) { $installerViewKey.GetValue('pv') }
$registeredInTypicalKey = if ($runtimeViewKey) { $runtimeViewKey.GetValue('pv') }
$registeredByUser = Get-ItemPropertyValue -LiteralPath $userKey -Name pv -ErrorAction SilentlyContinue
Write-Host "WebView2 em WOW6432Node explícito na visão 32 bits: '$detectedByInstaller'"
Write-Host "WebView2 na chave padrão na visão 32 bits: '$registeredInTypicalKey'"
Write-Host "WebView2 sob HKCU: '$registeredByUser'"
$installer = Join-Path $root 'AlterCase-Setup-0.4.7.exe'
Invoke-WebRequest -Uri 'https://github.com/aagsf1/altercase/releases/download/v0.4.7/AlterCase-Setup-0.4.7.exe' -OutFile $installer
$expectedHash = '9049CE2F0C5ED39BEA90AB8633A4F2AEAC076098B8B1BBA4D267DC30E827AAEC'
if ((Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash -ne $expectedHash) { throw 'SHA-256 divergente.' }

Write-Host 'Controle sem alterar o Registro: instalador oficial diretamente com /S.'
$process = Start-Process -FilePath $installer -ArgumentList '/S' -PassThru
if (-not $process.WaitForExit(25000)) {
    $process.Refresh()
    Write-Host "NSIS oficial /S não terminou em 25 segundos. SessionId=$($process.SessionId); janela: '$($process.MainWindowTitle)'"
    try {
        Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
        $element = [System.Windows.Automation.AutomationElement]
        $scope = [System.Windows.Automation.TreeScope]
        $all = [System.Windows.Automation.Condition]::TrueCondition
        foreach ($window in $element::RootElement.FindAll($scope::Children,$all)) {
            if ($window.Current.ProcessId -ne $process.Id) { continue }
            Write-Host "Janela NSIS: '$($window.Current.Name)'"
            foreach ($item in $window.FindAll($scope::Descendants,$all)) {
                if ($item.Current.Name) { Write-Host "Conteúdo da janela NSIS: $($item.Current.Name)" }
            }
        }
    }
    catch { Write-Warning "UI Automation indisponível: $($_.Exception.Message)" }
    finally {
        if (-not $process.HasExited) { & taskkill.exe /PID $process.Id /T /F | Out-Host }
    }
}
else {
    Write-Host "NSIS oficial /S terminou com código $($process.ExitCode)."
}
if (Test-Path -LiteralPath $alterCaseKey) {
    $metadata = Get-ItemProperty -LiteralPath $alterCaseKey
    Write-Host "Instalação direta registrou a versão $($metadata.DisplayVersion)."
    $uninstaller = Join-Path $metadata.InstallLocation 'Desinstalar.exe'
    $removal = Start-Process -FilePath $uninstaller -ArgumentList '/S' -PassThru
    if (-not $removal.WaitForExit(25000) -or $removal.ExitCode -ne 0) { throw 'Falha ao limpar após a instalação direta.' }
    if (Test-Path -LiteralPath $alterCaseKey) { throw 'Registro da instalação direta persistiu.' }
}

if (-not $registeredInTypicalKey -or $registeredByUser) {
    throw 'O runner não apresentou a condição de controle (runtime presente em HKLM e chave de usuário vazia).'
}
$userKeyAlreadyExisted = Test-Path -LiteralPath $userKey
New-Item -Path $userKey -Force | Out-Null
New-ItemProperty -LiteralPath $userKey -Name pv -PropertyType String -Value $registeredInTypicalKey -Force | Out-Null
try {
    Write-Host "Controle de diagnóstico: expondo ao instalador, também em HKCU, a versão WebView2 realmente registrada em HKLM."
    $env:WINGET_TEST_SCENARIO = 'silent'
    & "$PSScriptRoot\winget-windows-validation.ps1"
}
finally {
    Remove-ItemProperty -LiteralPath $userKey -Name pv -ErrorAction SilentlyContinue
    if (-not $userKeyAlreadyExisted) { Remove-Item -LiteralPath $userKey -ErrorAction SilentlyContinue }
}
