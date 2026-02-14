@echo off
echo 正在构建Linux AMD64版本...

REM 检查是否已安装WSL
wsl --list >nul 2>&1
if %errorlevel% neq 0 (
    echo WSL未安装，请先安装WSL
    echo 可以通过在管理员PowerShell中运行 'wsl --install' 来安装
    pause
    exit /b 1
)

REM 检查是否已安装Linux发行版
wsl --list --quiet | findstr /C:"Ubuntu" >nul
if %errorlevel% neq 0 (
    echo 未找到Ubuntu发行版，请先安装
    echo 可以通过Microsoft Store安装Ubuntu
    pause
    exit /b 1
)

REM 在WSL中安装Rust
echo 正在WSL中安装Rust...
wsl -e bash -c "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"

REM 在WSL中添加Linux目标
echo 正在添加Linux目标...
wsl -e bash -c "~/.cargo/bin/rustup target add x86_64-unknown-linux-gnu"

REM 将项目复制到WSL
echo 正在复制项目到WSL...
if not exist "\\wsl$\Ubuntu\home\untitled1" mkdir "\\wsl$\Ubuntu\home\untitled1"
xcopy /E /I /Y . "\\wsl$\Ubuntu\home\untitled1"

REM 在WSL中构建项目
echo 正在WSL中构建项目...
wsl -e bash -c "cd ~/untitled1 && ~/.cargo/bin/cargo build --release --target x86_64-unknown-linux-gnu"

REM 复制构建的二进制文件
echo 正在复制二进制文件...
copy "\\wsl$\Ubuntu\home\untitled1\target\x86_64-unknown-linux-gnu\release\untitled1" .\untitled1-linux-amd64

echo 构建完成！二进制文件已保存为 untitled1-linux-amd64
pause