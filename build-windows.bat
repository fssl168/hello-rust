@echo off
chcp 65001 > nul
echo 正在构建Windows发布版本...

REM 清理之前的构建
echo 清理之前的构建...
cargo clean

REM 构建发布版本
echo 构建发布版本...
cargo build --release

REM 检查构建是否成功
if exist "target\release\untitled1.exe" (
    echo.
    echo 构建成功！
    echo 二进制文件位于: target\release\untitled1.exe
    echo.
    echo 您可以将此文件复制到其他Windows计算机上运行
    echo 无需安装Rust环境
) else (
    echo.
    echo 构建失败，请检查错误信息
)

pause