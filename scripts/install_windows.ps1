$ErrorActionPreference = "Stop"

Write-Host "hiiii welcome to the mellifluous installer :)"
Start-Sleep -Seconds 2

if (-not (Get-Command mpv -ErrorAction SilentlyContinue)) {
    Write-Host "mpv not found, installing via scoop"
    if (-not (Get-Command scoop -ErrorAction SilentlyContinue)) {
        Write-Host "scoop not found, installing"
        Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
        irm get.scoop.sh | iex

        if (-not (Get-Command scoop -ErrorAction SilentlyContinue)) {
            throw "scoop failed to install. consider installing it yourself and rerunning"
        }
        Write-Host "scoop installed successfully!"
    }
    scoop install git
    scoop bucket add extras
    scoop install mpv
    if (-not (Get-Command mpv -ErrorAction SilentlyContinue)) {
        throw "mpv failed to install. you will have to install it yourself."
    }
    Write-Host "mpv installed successfully!"
}
$dir = "$env:LOCALAPPDATA\mellifluous"

New-Item -ItemType Directory -Force -Path $dir | Out-Null

Invoke-WebRequest -Uri "https://github.com/tildeful/mellifluous/releases/latest/download/mellifluous.exe" -OutFile "$dir\mellifluous.exe"

$user_path = [Environment]::GetEnvironmentVariable("Path", "User")

if (($user_path -split ";") -notcontains $dir) {
    [Environment]::SetEnvironmentVariable("Path", "$user_path;$dir", "User")
}

Write-Host "--"
Write-Host "mellifluous installed :)"
Write-Host "tildeful corporation thanks you for your service"
Write-Host "see https://github.com/tildeful/mellifluous for further instruction"
Write-Host "and also you should close and reopen your terminal before running mellifluous"
Write-Host "--"