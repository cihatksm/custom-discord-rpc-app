$installer = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\setup.exe"
Write-Host "Visual Studio 2022 Community kuruluyor..."
Write-Host "Bu işlem internet hızınıza bağlı olarak 10-30 dakika sürebilir."
Write-Host "Lütfen bu pencereyi kapatmayın."
Write-Host ""

$args = @(
    "install",
    "--add", "Microsoft.VisualStudio.Workload.NativeDesktop",
    "--add", "Microsoft.VisualStudio.Workload.Universal",
    "--productId", "Microsoft.VisualStudio.Product.Community",
    "--channelId", "VisualStudio.17.Release",
    "--includeRecommended",
    "--passive",
    "--norestart"
)

$process = Start-Process -FilePath $installer -ArgumentList $args -Wait -PassThru

if ($process.ExitCode -eq 0) {
    Write-Host "`n✅ Visual Studio 2022 Community başarıyla kuruldu!" -ForegroundColor Green
    Write-Host "Kurulum yolu: C:\Program Files\Microsoft Visual Studio\2022\Community" -ForegroundColor Green
} elseif ($process.ExitCode -eq 3010) {
    Write-Host "`n✅ Visual Studio 2022 Community kuruldu, yeniden başlatma gerekli." -ForegroundColor Yellow
} else {
    Write-Host "`n❌ Kurulum başarısız oldu. Çıkış kodu: $($process.ExitCode)" -ForegroundColor Red
}

Write-Host "`nDevam etmek için bir tuşa basın..."
$null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")
