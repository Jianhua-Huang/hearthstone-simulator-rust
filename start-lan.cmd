@echo off
setlocal
set "lan_ip="
for /f "delims=" %%i in ('powershell.exe -NoProfile -Command "$ips = @(Get-NetIPConfiguration | Where-Object { $_.NetAdapter.HardwareInterface -and $_.IPv4DefaultGateway } | ForEach-Object { $_.IPv4Address.IPAddress }); if ($ips.Count -eq 1) { $ips[0] }"') do set "lan_ip=%%i"
if not defined lan_ip (
    echo Select a LAN address with start-web.cmd YOUR_IPV4
    pause
    exit /b 1
)
call "%~dp0start-web.cmd" "%lan_ip%"
