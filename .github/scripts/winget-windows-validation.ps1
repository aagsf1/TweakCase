$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$ProgressPreference = 'SilentlyContinue'
$case = $env:WINGET_TEST_SCENARIO
$root = Join-Path $env:RUNNER_TEMP 'altercase-winget-test'
New-Item -ItemType Directory -Path $root -Force | Out-Null
$manifest = (Resolve-Path 'winget\manifests\a\ArySFilho\AlterCase\0.4.7').Path
$url = 'https://github.com/aagsf1/altercase/releases/download/v0.4.7/AlterCase-Setup-0.4.7.exe'
$expectedHash = '9049CE2F0C5ED39BEA90AB8633A4F2AEAC076098B8B1BBA4D267DC30E827AAEC'
$registryPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AlterCase'
$machineRegistryPath = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AlterCase'

function Invoke-WinGet {
    param([string[]]$Arguments)
    & $script:winGetPath @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "WinGet exit code $LASTEXITCODE for $($Arguments -join ' ')"
    }
}

function Get-WebViewVersion {
    $product = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    $paths = @(
        "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$product",
        "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$product",
        "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$product"
    )
    foreach ($path in $paths) {
        $version = Get-ItemPropertyValue -LiteralPath $path -Name pv -ErrorAction SilentlyContinue
        if ($version -and $version -ne '0.0.0.0') { $version }
    }
}

function Invoke-InteractiveInstallerButtons {
    param([System.Diagnostics.Process]$Client)
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $element = [System.Windows.Automation.AutomationElement]
    $scope = [System.Windows.Automation.TreeScope]
    $condition = [System.Windows.Automation.Condition]::TrueCondition
    $deadline = [DateTime]::UtcNow.AddSeconds(120)
    $verifiedProcess = 0
    $clicks = 0
    while (-not $Client.HasExited -and [DateTime]::UtcNow -lt $deadline) {
        foreach ($window in $element::RootElement.FindAll($scope::Children, $condition)) {
            if ($window.Current.ClassName -ne '#32770' -or $window.Current.Name -notmatch 'AlterCase') { continue }
            $processId = $window.Current.ProcessId
            if ($verifiedProcess -ne $processId) {
                $owner = Get-Process -Id $processId -ErrorAction SilentlyContinue
                if (-not $owner.Path -or (Get-FileHash -LiteralPath $owner.Path).Hash -ne $expectedHash) { continue }
                $verifiedProcess = $processId
            }
            $controls = $window.FindAll($scope::Descendants, $condition)
            foreach ($item in $controls) {
                if ($item.Current.Name -match 'Abrir o AlterCase agora') {
                    $toggle = $null
                    if ($item.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$toggle) -and
                        $toggle.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) { $toggle.Toggle() }
                }
            }
            foreach ($item in $controls) {
                if (-not $item.Current.IsEnabled -or $item.Current.ControlType -ne [System.Windows.Automation.ControlType]::Button) { continue }
                $caption = $item.Current.Name.Replace('&', '').Trim()
                if ($caption -notmatch '^(Próximo\s*>?|Avançar\s*>?|Instalar|Concluir)$') { continue }
                $invoke = $null
                if ($item.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$invoke)) {
                    Write-Host "NSIS UI: $caption"
                    $invoke.Invoke()
                    $clicks++
                    break
                }
            }
        }
        Start-Sleep -Milliseconds 500
    }
    if ($clicks -lt 3) { throw "Assistente interativo: $clicks botões acionados; eram esperadas as etapas de avanço, instalação e conclusão." }
}

$command = Get-Command winget.exe -ErrorAction SilentlyContinue
$version = if ($command) { (& $command.Source --version 2>$null | Out-String).Trim() }
$currentVersion = [regex]::Match([string]$version, '\d+\.\d+\.\d+').Value
Write-Host "WinGet inicial: $(if ($version) { $version } else { 'ausente' })"
if (-not $currentVersion -or ([version]$currentVersion -lt [version]'1.28.0')) {
    $source = 'https://github.com/microsoft/winget-cli/releases/download/v1.30.320'
    $assets = @{
        'Microsoft.DesktopAppInstaller_8wekyb3d8bbwe.msixbundle' = 'B2E5161A4E767B18965712A709DDB1B9C01E277A315DEB0E125637FA2E627A3C'
        'DesktopAppInstaller_Dependencies.zip' = '30201A7A84D2204EC2F22729794F86F726CDE5C6F33437D1E54A2BC113B500A0'
    }
    foreach ($asset in $assets.Keys) {
        $destination = Join-Path $root $asset
        Write-Host "Baixando $asset"
        Invoke-WebRequest -Uri "$source/$asset" -OutFile $destination -MaximumRetryCount 2 -RetryIntervalSec 5
        if ((Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash -ne $assets[$asset]) {
            throw "SHA-256 divergente: $asset"
        }
    }
    $dependencies = Join-Path $root 'dependencies'
    Expand-Archive -LiteralPath (Join-Path $root 'DesktopAppInstaller_Dependencies.zip') -DestinationPath $dependencies
    $architecture = Join-Path $dependencies 'x64'
    $env:ALTERCASE_WINGET_FRAMEWORK_PATH = $architecture
    $env:ALTERCASE_WINGET_APPINSTALLER_PATH = Join-Path $root 'Microsoft.DesktopAppInstaller_8wekyb3d8bbwe.msixbundle'
    $registerAppInstaller = {
        $ErrorActionPreference = 'Stop'
        $ProgressPreference = 'SilentlyContinue'
        Import-Module Appx
        [string[]]$packages = @(Get-ChildItem -LiteralPath $env:ALTERCASE_WINGET_FRAMEWORK_PATH -Recurse -File |
            Where-Object { $_.Extension -in '.appx', '.msix' } |
            ForEach-Object FullName)
        if ($packages.Count -eq 0) { throw 'O arquivo oficial não contém dependências x64.' }
        Write-Host "Instalando o App Installer oficial com $($packages.Count) dependências x64."
        Add-AppxPackage -Path $env:ALTERCASE_WINGET_APPINSTALLER_PATH -DependencyPath $packages
        $appInstaller = Get-AppxPackage -Name Microsoft.DesktopAppInstaller | Sort-Object Version -Descending | Select-Object -First 1
        if (-not $appInstaller) { throw 'Microsoft Desktop App Installer não está registrado.' }
        $path = Join-Path $appInstaller.InstallLocation 'winget.exe'
        [System.IO.File]::WriteAllText($env:ALTERCASE_WINGET_CLI_PATH_FILE, $path)
    }
    $env:ALTERCASE_WINGET_CLI_PATH_FILE = Join-Path $root 'winget-path.txt'
    & powershell.exe -NoProfile -NonInteractive -Command $registerAppInstaller
    if ($LASTEXITCODE -ne 0) { throw 'Falha ao registrar o App Installer oficial.' }
    $script:winGetPath = (Get-Content -LiteralPath $env:ALTERCASE_WINGET_CLI_PATH_FILE -Raw).Trim()
    if (-not (Test-Path -LiteralPath $script:winGetPath)) { throw 'O WinGet registrado não foi encontrado.' }
}
else {
    $script:winGetPath = $command.Source
}
Write-Host "Cenário: $case; Windows: $([Environment]::OSVersion.Version); arquitetura: $env:PROCESSOR_ARCHITECTURE"
Invoke-WinGet -Arguments @('--version')
Invoke-WinGet -Arguments @('validate', '--manifest', $manifest)
if ($case -eq 'validate') {
    $installer = Join-Path $root 'AlterCase-Setup-0.4.7.exe'
    Invoke-WebRequest -Uri $url -OutFile $installer
    $hash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash
    if ($hash -ne $expectedHash) { throw 'SHA-256 divergente.' }
    Write-Host "SHA-256: $hash"
    Write-Host "Authenticode: $((Get-AuthenticodeSignature -LiteralPath $installer).Status)"
    exit 0
}
Invoke-WinGet -Arguments @('settings', '--enable', 'LocalManifestFiles')
if ((Test-Path -LiteralPath $registryPath) -or (Test-Path -LiteralPath $machineRegistryPath)) {
    throw 'AlterCase já estava registrado antes do teste.'
}

$webViewBefore = @(Get-WebViewVersion | Sort-Object -Unique)
Write-Host "WebView2 antes: $(if ($webViewBefore) { $webViewBefore -join ', ' } else { 'ausente' })"
if ($case -eq 'silent-dependency' -and $webViewBefore) {
    Write-Host 'Removendo WebView2 apenas da máquina de teste descartável.'
    Invoke-WinGet -Arguments @('uninstall', '--id', 'Microsoft.EdgeWebView2Runtime', '--exact',
        '--source', 'winget', '--silent', '--disable-interactivity', '--accept-source-agreements')
}
if ($case -eq 'silent-dependency') {
    if (@(Get-WebViewVersion).Count -gt 0) { throw 'Não foi possível obter a condição inicial sem WebView2.' }
    Write-Host 'Condição inicial comprovada: WebView2 ausente.'
}

$arguments = @('install', '--manifest', ('"' + $manifest + '"'), '--scope', 'user',
               '--accept-source-agreements', '--accept-package-agreements', '--dependency-source', 'winget')
switch ($case) {
    'interactive' { $arguments += '--interactive' }
    'silent' { $arguments += @('--silent', '--disable-interactivity') }
    'silent-dependency' { $arguments += @('--silent', '--disable-interactivity') }
    'default' { $arguments += '--disable-interactivity' }
    default { throw "Cenário desconhecido: $case" }
}
$out = Join-Path $root 'install-stdout.txt'
$err = Join-Path $root 'install-stderr.txt'
Write-Host "Executando winget $($arguments -join ' ')"
$client = Start-Process -FilePath $script:winGetPath -ArgumentList $arguments -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
try {
    if ($case -eq 'interactive') { Invoke-InteractiveInstallerButtons -Client $client }
    if (-not $client.WaitForExit(60000)) { throw 'A instalação não concluiu em 60 segundos.' }
    if ($client.ExitCode -ne 0) { throw "A instalação retornou $($client.ExitCode)." }
}
finally {
    if (-not $client.HasExited) { & taskkill.exe /PID $client.Id /T /F | Out-Null }
    Get-Content -LiteralPath $out, $err -ErrorAction SilentlyContinue | Write-Host
}

$webViewAfter = @(Get-WebViewVersion | Sort-Object -Unique)
Write-Host "WebView2 após: $(if ($webViewAfter) { $webViewAfter -join ', ' } else { 'ausente' })"
if ($webViewAfter.Count -eq 0) { throw 'WebView2 ausente após a instalação.' }

$metadata = Get-ItemProperty -LiteralPath $registryPath
if ($metadata.DisplayName -ne 'AlterCase' -or $metadata.DisplayVersion -ne '0.4.7' -or
    $metadata.Publisher -ne 'Ary S. Filho' -or (Test-Path -LiteralPath $machineRegistryPath)) {
    throw 'Metadados ou escopo divergentes no registro de desinstalação.'
}
$binary = Join-Path $metadata.InstallLocation 'altercase.exe'
$binaryVersion = (Get-Item -LiteralPath $binary).VersionInfo.ProductVersion
if ($binaryVersion -notmatch '^0\.4\.7(?:\.0)?$') { throw "Versão do executável divergente: $binaryVersion." }
Write-Host "Instalado no HKCU: $($metadata.DisplayName) $($metadata.DisplayVersion); editor $($metadata.Publisher); binário $binaryVersion."
if ($case -eq 'silent') {
    $program = Start-Process -FilePath $binary -PassThru
    try {
        Start-Sleep -Seconds 4
        if ($program.HasExited) { throw "O AlterCase encerrou logo após iniciar: $($program.ExitCode)." }
        Write-Host 'O executável instalado iniciou e permaneceu em execução.'
    }
    finally {
        if (-not $program.HasExited) { Stop-Process -Id $program.Id }
    }
}
Invoke-WinGet -Arguments @('uninstall', '--name', 'AlterCase', '--exact', '--silent', '--disable-interactivity')
if ((Test-Path -LiteralPath $registryPath) -or (Test-Path -LiteralPath $binary)) {
    throw 'A desinstalação deixou o executável ou a chave de desinstalação.'
}
Write-Host 'Desinstalado: executável e chave do registro removidos.'
