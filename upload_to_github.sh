#!/bin/bash

# GitHub 上传脚本
# 请将此脚本保存为 upload_to_github.sh 并运行

echo "=== GitHub 代码库上传脚本 ==="
echo

# 检查是否在正确的目录中
if [ ! -f "Cargo.toml" ]; then
    echo "错误: 请在项目根目录中运行此脚本"
    exit 1
fi

# 检查 Git 状态
echo "检查 Git 状态..."
git status

echo
echo "当前提交历史:"
git log --oneline -n 5

echo
echo "请确保你已经在 GitHub 上创建了名为 'sys_language' 的仓库"
echo "如果没有创建，请先访问 https://github.com 创建新仓库"
echo

# 提示输入 GitHub 用户名
read -p "请输入你的 GitHub 用户名: " username

if [ -z "$username" ]; then
    echo "错误: 用户名不能为空"
    exit 1
fi

# 构建远程仓库 URL
remote_url="https://github.com/${username}/sys_language.git"

echo
echo "将使用以下远程仓库地址: $remote_url"
echo

# 确认操作
read -p "确认要添加远程仓库并推送代码吗? (y/N): " confirm

if [[ $confirm == [yY] ]]; then
    echo "添加远程仓库..."
    git remote add origin "$remote_url"

    echo "推送代码到 GitHub..."
    git push -u origin main

    echo
    echo "✅ 上传完成!"
    echo "🔗 仓库地址: https://github.com/${username}/sys_language"
    echo
    echo "如果推送失败，请检查:"
    echo "1. GitHub 用户名是否正确"
    echo "2. 是否已在 GitHub 上创建了仓库"
    echo "3. 是否有正确的 GitHub 访问权限"
    echo "4. 网络连接是否正常"
else
    echo "操作已取消"
fi
