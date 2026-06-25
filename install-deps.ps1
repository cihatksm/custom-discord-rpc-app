# RNW bağımlılık kurulum scripti
# .NET 6.0 SDK + VS 2022 C++ eksik bileşenlerini yönetici olarak kurar

Write-Host "========================================" -ForegroundColor Cyan
Write-Host " RNW Dependencies Installer" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# 1. .NET 6.0 SDK - dotnet-install.ps1 ile
Write-Host "[1/2] .NET 6.0 SDK kuruluyor..." -ForegroundColor Yellow
$dotnetInstallScript = "$env:TEMP\dotnet-install.ps1"
Invoke-WebRequest -Uri "https://dot.net/v1/dotnet-install.ps1" -OutFile $dotnetInstallScript
& $dotnetInstallScript -Channel 6.0 -InstallDir "$env:ProgramFiles\dotnet" -Quality GA
if ($LASTEXITCODE -eq 0) {
    Write-Host "  .NET 6.0 SDK kuruldu!" -ForegroundColor Green
    
    # PATH'e ekle (mevcut oturum için)
    $env:Path = "$env:ProgramFiles\dotnet;$env:Path"
    
    # Kalıcı PATH için
    $currentPath = [Environment]::GetEnvironmentVariable("Path", "Machine")
    if ($currentPath -notlike "*$env:ProgramFiles\dotnet*") {
        [Environment]::SetEnvironmentVariable("Path", "$currentPath;$env:ProgramFiles\dotnet", "Machine")
    }
} else {
    Write-Host "  .NET SDK kurulum hatası! Çıkış kodu: $LASTEXITCODE" -ForegroundColor Red
}

# 2. VS 2022 eksik C++ bileşenleri
Write-Host ""
Write-Host "[2/2] VS 2022 C++ bileşenleri ekleniyor..." -ForegroundColor Yellow
$vsInstaller = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\setup.exe"

# RNW'nin ihtiyaç duyduğu tüm bileşenler
$components = @(
    "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",        # MSVC v143 x86/x64
    "Microsoft.VisualStudio.Component.Windows10SDK.19041",       # Win10 SDK 10.0.19041
    "Microsoft.VisualStudio.Component.VC.ATL",                   # ATL
    "Microsoft.VisualStudio.Component.VC.ATLMFC",                # MFC
    "Microsoft.VisualStudio.ComponentGroup.UWP.VC"               # UWP C++ araçları
)

$args = @(
    "modify",
    "--passive",
    "--norestart",
    "--channelId", "VisualStudio.17.Release",
    "--productId", "Microsoft.VisualStudio.Product.Community"
)

foreach ($comp in $components) {
    $args += "--add"
    $args += $comp
}

Write-Host "  VS Installer başlatılıyor (internet hızına bağlı 5-15 dk)..." -ForegroundColor Gray
$process = Start-Process -FilePath $vsInstaller -ArgumentList $args -Wait -PassThru

if ($process.ExitCode -eq 0) {
    Write-Host "  VS 2022 bileşenleri kuruldu!" -ForegroundColor Green
} elseif ($process.ExitCode -eq 3010) {
    Write-Host "  VS 2022 bileşenleri kuruldu (yeniden başlatma gerekli)" -ForegroundColor Yellow
} else {
    Write-Host "  VS kurulum hatası. Çıkış kodu: $($process.ExitCode)" -ForegroundColor Red
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Kurulum tamamlandı!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Devam etmek için bir tuşa basın..."
$null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")
