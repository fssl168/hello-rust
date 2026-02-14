@echo off
echo 初始化Git仓库...

REM 初始化Git仓库
git init

REM 添加所有文件
git add .

REM 创建初始提交
git commit -m "Initial commit: 冒泡排序可视化工具"

echo.
echo Git仓库已初始化
echo.
echo 接下来，请按照以下步骤操作：
echo 1. 在GitHub上创建一个新仓库
echo 2. 添加远程仓库：
echo    git remote add origin https://github.com/您的用户名/仓库名.git
echo 3. 推送到GitHub：
echo    git push -u origin main
echo 4. 创建发布标签：
echo    git tag v1.0.0
echo    git push origin v1.0.0
echo.
echo 完成后，GitHub Actions将自动构建并发布Linux和Windows版本
pause