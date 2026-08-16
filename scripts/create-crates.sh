#!/bin/bash
# 创建所有 crate 目录结构的脚本

set -e

CRATES=(
    "common"
    "lexer"
    "parser"
    "ast"
    "sema"
    "hir"
    "mir"
    "ssa"
    "codegen"
    "objfile"
    "linker"
    "runtime-glue"
    "driver"
)

for crate in "${CRATES[@]}"; do
    echo "创建 crate: $crate"
    mkdir -p "crates/$crate/src"

    # 创建 Cargo.toml
    cat > "crates/$crate/Cargo.toml" << EOF
[package]
name = "$crate"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]

[dev-dependencies]
EOF

    # 创建 lib.rs
    cat > "crates/$crate/src/lib.rs" << EOF
//! $crate crate
//!
//! TODO: Add crate documentation

#![warn(missing_docs)]
#![warn(clippy::all)]

pub fn placeholder() {
    // Placeholder function to make the crate compile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_placeholder() {
        placeholder();
    }
}
EOF

done

echo "所有 crate 创建完成！"
