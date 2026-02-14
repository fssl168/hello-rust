# Linux AMD64应用程序构建指南

本指南提供了多种方法来构建适用于Linux AMD64架构的冒泡排序可视化工具。

## 方法1：使用GitHub Actions（推荐）

这是最简单的方法，无需在本地安装任何Linux环境。

1. 运行初始化脚本：
   ```bash
   .\init-git.bat
   ```

2. 按照脚本提示在GitHub上创建仓库并推送代码

3. 创建发布标签：
   ```bash
   git tag v1.0.0
   git push origin v1.0.0
   ```

4. 从GitHub发布页面下载 `untitled1-linux-amd64` 文件

## 方法2：使用WSL（Windows Subsystem for Linux）

如果您使用Windows 10/11，可以安装WSL来获取Linux环境。

1. 安装WSL和Ubuntu发行版：
   ```powershell
   # 在管理员PowerShell中运行
   wsl --install
   ```

2. 重启计算机后，运行构建脚本：
   ```bash
   .\build-linux-wsl.bat
   ```

3. 构建完成后，二进制文件将位于 `target/x86_64-unknown-linux-gnu/release/untitled1`

## 方法3：在Linux系统上直接构建

如果您有访问Linux系统的权限，可以直接在Linux上构建。

1. 安装Rust：
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   ```

2. 安装必要的依赖（Ubuntu/Debian）：
   ```bash
   sudo apt-get update
   sudo apt-get install build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
   ```

3. 克隆仓库并构建：
   ```bash
   git clone <your-repo-url>
   cd untitled1
   cargo build --release
   ```

4. 运行生成的二进制文件：
   ```bash
   ./target/release/untitled1
   ```

## 方法4：使用Docker

如果您有Docker环境，可以使用Docker来构建Linux版本。

1. 确保已安装Docker Desktop（Windows）或Docker Engine（Linux）

2. 运行构建脚本：
   - Windows:
     ```bash
     .\build-linux.bat
     ```
   - Linux/Mac:
     ```bash
     chmod +x build-linux.sh
     ./build-linux.sh
     ```

3. 构建完成后，Linux二进制文件将保存为 `untitled1-linux-amd64`

## 方法5：使用交叉编译（高级）

如果您想直接在Windows上交叉编译到Linux，可以尝试以下步骤：

1. 安装Linux目标：
   ```bash
   rustup target add x86_64-unknown-linux-gnu
   ```

2. 安装交叉编译工具链：
   ```bash
   rustup toolchain install stable-x86_64-unknown-linux-gnu --force-non-host
   ```

3. 尝试构建（可能需要额外的配置）：
   ```bash
   cargo build --target x86_64-unknown-linux-gnu --release
   ```

注意：交叉编译可能会遇到依赖问题，因此推荐使用上述其他方法之一。

## 部署和运行

无论使用哪种方法构建，最终您都会得到一个Linux二进制文件。要在Linux系统上运行它：

1. 将二进制文件复制到Linux系统
2. 添加执行权限（如果需要）：
   ```bash
   chmod +x untitled1
   ```
3. 运行程序：
   ```bash
   ./untitled1
   ```

## 故障排除

### 问题：运行时出现字体相关错误

解决方案：确保系统已安装中文字体，如文泉驿正黑或Noto Sans CJK。

```bash
# Ubuntu/Debian
sudo apt-get install fonts-wqy-zenhei fonts-noto-cjk

# CentOS/RHEL/Fedora
sudo yum install wqy-zenhei-fonts
```

### 问题：运行时出现图形界面相关错误

解决方案：确保系统已安装必要的图形库。

```bash
# Ubuntu/Debian
sudo apt-get install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev

# CentOS/RHEL/Fedora
sudo yum install libX11-devel libXkbcommon-devel mesa-libGL-devel wayland-devel
```

## 总结

对于大多数用户，推荐使用方法1（GitHub Actions）或方法2（WSL），因为它们最简单且不需要额外的Linux环境。如果您已经是Linux用户，方法3是最直接的选择。如果您熟悉Docker，方法4也是一个不错的选择。