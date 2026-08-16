# GitHub 上传指南

由于容器环境的权限限制，建议在本地终端手动执行以下步骤：

## 步骤 1：清理 git 锁文件

```bash
cd /Users/yhome/workspace/source_code/go_compiler_cpp
rm -f .git/index.lock .git/HEAD.lock
rm -rf .git.old
```

## 步骤 2：检查 git 状态

```bash
git status
```

应该看到以下文件准备提交：
- .gitignore
- COMPILER_ANALYSIS_METHOD.md
- docs/compiler/*.md
- docs/superpowers/specs/2026-08-16-go-compiler-rewrite-design.md

## 步骤 3：提交更改

```bash
git commit -m "Initial commit: Go compiler rewrite project

- Add requirements and design specification
- Add Go compiler analysis documents  
- Add .gitignore to exclude Go source code (go-go1.27rc3)"
```

## 步骤 4：创建 GitHub 仓库

使用 gh 命令创建仓库并推送：

```bash
# 创建 GitHub 仓库（公开）
gh repo create go-compiler-rust --public --source=. --remote=origin --push

# 或者如果想创建私有仓库
gh repo create go-compiler-rust --private --source=. --remote=origin --push
```

## 步骤 5：验证

```bash
# 查看远程仓库
git remote -v

# 查看 GitHub 仓库页面
gh repo view --web
```

## 注意事项

1. **仓库名称**：我建议使用 `go-compiler-rust` 作为仓库名
2. **分支名称**：如果你想使用 `main` 而不是 `master`，先执行：
   ```bash
   git branch -M main
   ```
3. **go-go1.27rc3 已排除**：.gitignore 已经配置排除此目录

## 完成后

仓库创建成功后，你可以：
- 在 GitHub 上查看项目
- 添加 README.md（可选）
- 设置 GitHub Actions（稍后配置）
