# Go 编译器语法分析器设计文档

**项目名称**：go-compiler-cpp  
**文档日期**：2026-08-16  
**文档版本**：v1.0  
**作者**：yhome  
**阶段**：Phase 1.2 - 语法分析器（Parser）

---

## 1. 概述

### 1.1 目标

实现 Go 语言编译器的语法分析器（Parser），消费词法分析器（Phase 1.1）生成的 Token 流，构建抽象语法树（AST），为后续的语义分析阶段提供输入。

### 1.2 功能范围

**包含的功能（最小可行Parser）：**

**表达式：**
- 字面量：整数、浮点、字符串、字符、布尔（true/false）
- 标识符引用
- 二元运算：算术（+, -, *, /, %）、比较（==, !=, <, >, <=, >=）、逻辑（&&, ||）、位运算（&, |, ^, <<, >>, &^）
- 一元运算：!, -, +, ^
- 函数调用：`f(a, b, c)`
- 括号表达式：`(expr)`
- 运算符优先级和结合性

**语句：**
- 表达式语句：`f()`
- 赋值语句：`x = expr`
- 短变量声明：`x := expr`
- Return语句：`return expr`
- 块语句：`{ stmt1; stmt2 }`

**声明：**
- 函数声明：`func name(param1 type1, param2 type2) returnType { body }`
- 变量声明：`var name type = value`
- Package声明：`package name`
- Import声明：`import "path"`（简化处理，单个import）

**顶层结构：**
- 源文件：package声明 + imports + 函数/变量声明列表

**不包含的功能（留给后续阶段）：**
- 复杂类型声明：struct, interface, type alias
- 控制流语句：if, for, switch, select
- 高级语句：go, defer, goto
- 复杂表达式：类型断言、类型转换、索引、切片、选择器（a.b）
- 泛型
- 多重赋值：`a, b = x, y`
- 复杂import：`import ( ... )`
- 常量声明

### 1.3 设计决策总结

| 决策点 | 选择 | 理由 |
|--------|------|------|
| 解析策略 | 递归下降（Recursive Descent） | 简单直观，适合LL(k)语法，易于调试 |
| 表达式优先级 | Pratt Parsing | 优雅处理运算符优先级，比纯递归下降更清晰 |
| AST设计 | 类型化枚举 + 外层包装 | rustc风格，平衡类型安全和便利性 |
| 错误处理 | Panic模式恢复 | 记录错误并继续，平衡实现简单性和用户体验 |
| 同步点 | `;`, `}`, 关键字 | 语句和声明边界，自然的恢复点 |
| Token消费 | Iterator + Peekable | 与Lexer对接良好，支持lookahead |

---

## 2. 架构设计

### 2.1 模块结构

```
crates/
├── ast/                    # AST节点定义
│   ├── src/
│   │   ├── lib.rs         # 模块导出
│   │   ├── expr.rs        # 表达式节点
│   │   ├── stmt.rs        # 语句节点
│   │   ├── decl.rs        # 声明节点
│   │   └── file.rs        # 顶层文件结构
│   └── Cargo.toml
│
├── parser/                 # Parser实现
│   ├── src/
│   │   ├── lib.rs         # 公共API
│   │   ├── parser.rs      # Parser主结构
│   │   ├── expr.rs        # 表达式解析
│   │   ├── stmt.rs        # 语句解析
│   │   ├── decl.rs        # 声明解析
│   │   └── error.rs       # 错误类型和恢复
│   └── Cargo.toml
│
└── lexer/                  # Phase 1.1 已完成
    └── ...
```

### 2.2 依赖关系

```
parser → ast       (Parser构建AST节点)
parser → lexer     (消费Token流)
ast    → lexer     (使用Span类型)
```

### 2.3 数据流

```
Source Code
    ↓
[Lexer] → Token Stream
    ↓
[Parser] → AST
    ↓
(Future: Semantic Analysis)
```

---

## 3. AST设计

### 3.1 核心设计模式

**类型化枚举 + 外层包装（rustc风格）：**

```rust
// 外层包装：统一携带位置信息
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

// 内层枚举：具体的表达式类型
pub enum ExprKind {
    Lit(Lit),
    Ident(String),
    Binary { left: Box<Expr>, op: BinOp, right: Box<Expr> },
    Unary { op: UnOp, expr: Box<Expr> },
    Call { func: Box<Expr>, args: Vec<Expr> },
    Paren(Box<Expr>),
}
```

**优点：**
- 位置信息统一在外层，避免重复
- 枚举提供类型安全和模式匹配
- 清晰的结构，易于扩展

### 3.2 表达式节点（Expr）

```rust
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

pub enum ExprKind {
    // 字面量
    Lit(Lit),
    
    // 标识符
    Ident(String),
    
    // 二元运算：left op right
    Binary {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
    },
    
    // 一元运算：op expr
    Unary {
        op: UnOp,
        expr: Box<Expr>,
    },
    
    // 函数调用：func(args)
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
    },
    
    // 括号表达式：(expr)
    Paren(Box<Expr>),
}

// 字面量类型
pub enum Lit {
    Int(String),      // 保留原始文本，包括前缀和下划线
    Float(String),
    Char(String),
    String(String),
    Bool(bool),
}

// 二元运算符
pub enum BinOp {
    // 算术
    Add, Sub, Mul, Div, Rem,
    
    // 位运算
    And, Or, Xor, Shl, Shr, AndNot,
    
    // 比较
    Eq, NotEq, Lt, LtEq, Gt, GtEq,
    
    // 逻辑
    LogicalAnd, LogicalOr,
}

// 一元运算符
pub enum UnOp {
    Not,    // !
    Neg,    // -
    Plus,   // +
    BitNot, // ^
}
```

### 3.3 语句节点（Stmt）

```rust
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

pub enum StmtKind {
    // 表达式语句
    Expr(Expr),
    
    // 赋值：name = value
    Assign {
        target: String,
        value: Expr,
    },
    
    // 短变量声明：name := value
    ShortVarDecl {
        name: String,
        value: Expr,
    },
    
    // Return语句
    Return {
        value: Option<Expr>,
    },
    
    // 块语句：{ stmts }
    Block {
        stmts: Vec<Stmt>,
    },
}
```

### 3.4 声明节点（Decl）

```rust
pub struct Decl {
    pub kind: DeclKind,
    pub span: Span,
}

pub enum DeclKind {
    // 函数声明
    Func {
        name: String,
        params: Vec<Param>,
        return_ty: Option<Type>,
        body: Stmt,  // 必定是Block
    },
    
    // 变量声明
    Var {
        name: String,
        ty: Option<Type>,
        init: Option<Expr>,
    },
}

// 函数参数
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

// 类型（Phase 1.2简化版）
pub enum Type {
    // 命名类型：int, string, bool等
    Named(String),
}
```

### 3.5 顶层文件结构

```rust
pub struct File {
    pub package: String,
    pub imports: Vec<Import>,
    pub decls: Vec<Decl>,
    pub span: Span,
}

pub struct Import {
    pub path: String,
    pub span: Span,
}
```

---

## 4. Parser实现

### 4.1 Parser结构

```rust
pub struct Parser<'src> {
    lexer: Peekable<Lexer<'src>>,
    current: Token,
    errors: Vec<ParseError>,
}

impl<'src> Parser<'src> {
    pub fn new(source: &'src str) -> Self {
        let lexer = Lexer::new(source).peekable();
        let current = Token { kind: TokenKind::Eof, span: Span { start: 0, end: 0 }, literal: None };
        let mut parser = Self { lexer, current, errors: Vec::new() };
        parser.bump(); // 初始化current为第一个token
        parser
    }
    
    pub fn parse_file(&mut self) -> File {
        // 解析整个源文件
    }
    
    pub fn errors(&self) -> &[ParseError] {
        &self.errors
    }
}
```

### 4.2 Token消费方法

```rust
impl<'src> Parser<'src> {
    // 前进到下一个token
    fn bump(&mut self) -> Token {
        let prev = std::mem::replace(&mut self.current, Token::eof());
        if let Some(token) = self.lexer.next() {
            self.current = token;
        }
        prev
    }
    
    // 检查当前token是否匹配
    fn check(&self, kind: TokenKind) -> bool {
        self.current.kind == kind
    }
    
    // 如果匹配则消费，返回是否成功
    fn eat(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.bump();
            true
        } else {
            false
        }
    }
    
    // 期望特定token，否则报错
    fn expect(&mut self, kind: TokenKind) -> Result<Token, ()> {
        if self.check(kind) {
            Ok(self.bump())
        } else {
            self.error(ParseErrorKind::UnexpectedToken {
                expected: vec![kind],
                found: self.current.kind,
            });
            Err(())
        }
    }
    
    // Peek下一个token（不消费）
    fn peek(&mut self) -> Option<&Token> {
        self.lexer.peek()
    }
}
```

### 4.3 表达式解析（Pratt Parsing）

**核心思想：** 每个运算符有绑定力（binding power），递归时只解析绑定力更高的子表达式。

```rust
impl<'src> Parser<'src> {
    // 解析表达式，min_bp是最小绑定力
    fn parse_expr_with_bp(&mut self, min_bp: u8) -> Result<Expr, ()> {
        let start = self.current.span.start;
        
        // 解析前缀（字面量、标识符、一元运算符、括号）
        let mut lhs = self.parse_prefix_expr()?;
        
        // 解析中缀（二元运算符、函数调用）
        loop {
            let op = match self.current.kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                TokenKind::Star => BinOp::Mul,
                // ... 其他运算符
                _ => break,
            };
            
            let (left_bp, right_bp) = infix_binding_power(op);
            if left_bp < min_bp {
                break;
            }
            
            self.bump(); // 消费运算符
            let rhs = self.parse_expr_with_bp(right_bp)?;
            
            let span = Span { start, end: rhs.span.end };
            lhs = Expr {
                kind: ExprKind::Binary {
                    left: Box::new(lhs),
                    op,
                    right: Box::new(rhs),
                },
                span,
            };
        }
        
        Ok(lhs)
    }
    
    // 解析前缀表达式
    fn parse_prefix_expr(&mut self) -> Result<Expr, ()> {
        let start = self.current.span.start;
        
        match self.current.kind {
            // 字面量
            TokenKind::IntLit | TokenKind::FloatLit | TokenKind::StringLit | TokenKind::CharLit => {
                self.parse_literal()
            }
            
            // 标识符或函数调用
            TokenKind::Ident => {
                let name = self.current.literal.clone().unwrap();
                let span = self.current.span;
                self.bump();
                
                // 检查是否是函数调用
                if self.check(TokenKind::LParen) {
                    self.parse_call_expr(name, start)
                } else {
                    Ok(Expr {
                        kind: ExprKind::Ident(name),
                        span,
                    })
                }
            }
            
            // 括号表达式
            TokenKind::LParen => {
                self.bump();
                let expr = self.parse_expr()?;
                self.expect(TokenKind::RParen)?;
                let end = self.current.span.end;
                Ok(Expr {
                    kind: ExprKind::Paren(Box::new(expr)),
                    span: Span { start, end },
                })
            }
            
            // 一元运算符
            TokenKind::Not | TokenKind::Minus | TokenKind::Plus | TokenKind::Caret => {
                let op = match self.current.kind {
                    TokenKind::Not => UnOp::Not,
                    TokenKind::Minus => UnOp::Neg,
                    TokenKind::Plus => UnOp::Plus,
                    TokenKind::Caret => UnOp::BitNot,
                    _ => unreachable!(),
                };
                self.bump();
                
                let expr = self.parse_expr_with_bp(PREFIX_BP)?;
                let end = expr.span.end;
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op,
                        expr: Box::new(expr),
                    },
                    span: Span { start, end },
                })
            }
            
            _ => {
                self.error(ParseErrorKind::InvalidExpression);
                Err(())
            }
        }
    }
    
    // 公共入口
    pub fn parse_expr(&mut self) -> Result<Expr, ()> {
        self.parse_expr_with_bp(0)
    }
}

// 运算符绑定力定义
fn infix_binding_power(op: BinOp) -> (u8, u8) {
    match op {
        BinOp::LogicalOr => (1, 2),
        BinOp::LogicalAnd => (3, 4),
        BinOp::Eq | BinOp::NotEq | BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => (5, 6),
        BinOp::Add | BinOp::Sub | BinOp::Or | BinOp::Xor => (7, 8),
        BinOp::Mul | BinOp::Div | BinOp::Rem | BinOp::And | BinOp::AndNot | BinOp::Shl | BinOp::Shr => (9, 10),
    }
}

const PREFIX_BP: u8 = 11; // 一元运算符绑定力最高
```

### 4.4 语句解析

```rust
impl<'src> Parser<'src> {
    fn parse_stmt(&mut self) -> Result<Stmt, ()> {
        let start = self.current.span.start;
        
        match self.current.kind {
            // Return语句
            TokenKind::Return => {
                self.bump();
                let value = if self.check(TokenKind::Semicolon) || self.check(TokenKind::RBrace) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.eat(TokenKind::Semicolon);
                
                let end = self.current.span.start;
                Ok(Stmt {
                    kind: StmtKind::Return { value },
                    span: Span { start, end },
                })
            }
            
            // 块语句
            TokenKind::LBrace => self.parse_block_stmt(),
            
            // 变量声明
            TokenKind::Var => self.parse_var_decl_stmt(),
            
            // 表达式语句、赋值、短声明（需要lookahead区分）
            _ => self.parse_simple_stmt(),
        }
    }
    
    fn parse_simple_stmt(&mut self) -> Result<Stmt, ()> {
        let start = self.current.span.start;
        
        // 先尝试解析为表达式或标识符
        if !self.check(TokenKind::Ident) {
            // 纯表达式语句
            let expr = self.parse_expr()?;
            self.eat(TokenKind::Semicolon);
            let end = expr.span.end;
            return Ok(Stmt {
                kind: StmtKind::Expr(expr),
                span: Span { start, end },
            });
        }
        
        // 保存标识符
        let name = self.current.literal.clone().unwrap();
        let ident_span = self.current.span;
        self.bump();
        
        // 检查后续token决定语句类型
        match self.current.kind {
            // 短变量声明: x := expr
            TokenKind::Define => {
                self.bump();
                let value = self.parse_expr()?;
                self.eat(TokenKind::Semicolon);
                let end = value.span.end;
                Ok(Stmt {
                    kind: StmtKind::ShortVarDecl { name, value },
                    span: Span { start, end },
                })
            }
            
            // 赋值: x = expr
            TokenKind::Assign => {
                self.bump();
                let value = self.parse_expr()?;
                self.eat(TokenKind::Semicolon);
                let end = value.span.end;
                Ok(Stmt {
                    kind: StmtKind::Assign {
                        target: name,
                        value,
                    },
                    span: Span { start, end },
                })
            }
            
            // 函数调用: f(...)
            TokenKind::LParen => {
                let call_expr = self.parse_call_expr(name, start)?;
                self.eat(TokenKind::Semicolon);
                let end = call_expr.span.end;
                Ok(Stmt {
                    kind: StmtKind::Expr(call_expr),
                    span: Span { start, end },
                })
            }
            
            // 纯标识符表达式
            _ => {
                self.eat(TokenKind::Semicolon);
                Ok(Stmt {
                    kind: StmtKind::Expr(Expr {
                        kind: ExprKind::Ident(name),
                        span: ident_span,
                    }),
                    span: Span { start, end: ident_span.end },
                })
            }
        }
    }
    
    fn parse_block_stmt(&mut self) -> Result<Stmt, ()> {
        let start = self.current.span.start;
        self.expect(TokenKind::LBrace)?;
        
        let mut stmts = Vec::new();
        while !self.check(TokenKind::RBrace) && !self.check(TokenKind::Eof) {
            match self.parse_stmt() {
                Ok(stmt) => stmts.push(stmt),
                Err(_) => self.synchronize(), // 错误恢复
            }
        }
        
        let end = self.current.span.end;
        self.expect(TokenKind::RBrace)?;
        
        Ok(Stmt {
            kind: StmtKind::Block { stmts },
            span: Span { start, end },
        })
    }
}
```

### 4.5 声明解析

```rust
impl<'src> Parser<'src> {
    fn parse_decl(&mut self) -> Result<Decl, ()> {
        match self.current.kind {
            TokenKind::Func => self.parse_func_decl(),
            TokenKind::Var => self.parse_var_decl(),
            _ => {
                self.error(ParseErrorKind::UnexpectedToken {
                    expected: vec![TokenKind::Func, TokenKind::Var],
                    found: self.current.kind,
                });
                Err(())
            }
        }
    }
    
    fn parse_func_decl(&mut self) -> Result<Decl, ()> {
        let start = self.current.span.start;
        self.expect(TokenKind::Func)?;
        
        // 函数名
        let name_token = self.expect(TokenKind::Ident)?;
        let name = name_token.literal.unwrap();
        
        // 参数列表
        self.expect(TokenKind::LParen)?;
        let params = self.parse_param_list()?;
        self.expect(TokenKind::RParen)?;
        
        // 返回类型（可选）
        let return_ty = if self.check(TokenKind::Ident) {
            Some(Type::Named(self.bump().literal.unwrap()))
        } else {
            None
        };
        
        // 函数体
        let body = self.parse_block_stmt()?;
        let end = body.span.end;
        
        Ok(Decl {
            kind: DeclKind::Func {
                name,
                params,
                return_ty,
                body,
            },
            span: Span { start, end },
        })
    }
    
    fn parse_param_list(&mut self) -> Result<Vec<Param>, ()> {
        let mut params = Vec::new();
        
        while !self.check(TokenKind::RParen) && !self.check(TokenKind::Eof) {
            let start = self.current.span.start;
            let name = self.expect(TokenKind::Ident)?.literal.unwrap();
            let ty_name = self.expect(TokenKind::Ident)?.literal.unwrap();
            let end = self.current.span.start;
            
            params.push(Param {
                name,
                ty: Type::Named(ty_name),
                span: Span { start, end },
            });
            
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        
        Ok(params)
    }
    
    fn parse_var_decl(&mut self) -> Result<Decl, ()> {
        let start = self.current.span.start;
        self.expect(TokenKind::Var)?;
        
        let name = self.expect(TokenKind::Ident)?.literal.unwrap();
        
        // 类型（可选）
        let ty = if self.check(TokenKind::Ident) {
            Some(Type::Named(self.bump().literal.unwrap()))
        } else {
            None
        };
        
        // 初始值（可选）
        let init = if self.eat(TokenKind::Assign) {
            Some(self.parse_expr()?)
        } else {
            None
        };
        
        self.eat(TokenKind::Semicolon);
        let end = self.current.span.start;
        
        Ok(Decl {
            kind: DeclKind::Var { name, ty, init },
            span: Span { start, end },
        })
    }
}
```

### 4.6 顶层文件解析

```rust
impl<'src> Parser<'src> {
    pub fn parse_file(&mut self) -> File {
        let start = self.current.span.start;
        
        // Package声明
        self.expect(TokenKind::Package).ok();
        let package = if self.check(TokenKind::Ident) {
            self.bump().literal.unwrap()
        } else {
            String::from("main") // 默认
        };
        self.eat(TokenKind::Semicolon);
        
        // Import声明
        let mut imports = Vec::new();
        while self.check(TokenKind::Import) {
            let import_start = self.current.span.start;
            self.bump();
            
            if self.check(TokenKind::StringLit) {
                let path = self.bump().literal.unwrap();
                let import_end = self.current.span.start;
                imports.push(Import {
                    path,
                    span: Span { start: import_start, end: import_end },
                });
            }
            self.eat(TokenKind::Semicolon);
        }
        
        // 声明列表
        let mut decls = Vec::new();
        while !self.check(TokenKind::Eof) {
            match self.parse_decl() {
                Ok(decl) => decls.push(decl),
                Err(_) => self.synchronize(),
            }
        }
        
        let end = self.current.span.end;
        
        File {
            package,
            imports,
            decls,
            span: Span { start, end },
        }
    }
}
```

---

## 5. 错误处理

### 5.1 错误类型定义

```rust
pub struct ParseError {
    pub span: Span,
    pub kind: ParseErrorKind,
}

pub enum ParseErrorKind {
    UnexpectedToken {
        expected: Vec<TokenKind>,
        found: TokenKind,
    },
    UnexpectedEof,
    InvalidExpression,
    InvalidStatement,
    InvalidDeclaration,
    Custom(String),
}

impl ParseError {
    pub fn message(&self) -> String {
        match &self.kind {
            ParseErrorKind::UnexpectedToken { expected, found } => {
                format!("expected {:?}, found {:?}", expected, found)
            }
            ParseErrorKind::UnexpectedEof => {
                "unexpected end of file".to_string()
            }
            ParseErrorKind::InvalidExpression => {
                "invalid expression".to_string()
            }
            ParseErrorKind::InvalidStatement => {
                "invalid statement".to_string()
            }
            ParseErrorKind::InvalidDeclaration => {
                "invalid declaration".to_string()
            }
            ParseErrorKind::Custom(msg) => msg.clone(),
        }
    }
}
```

### 5.2 错误恢复（Panic模式）

```rust
impl<'src> Parser<'src> {
    // 记录错误
    fn error(&mut self, kind: ParseErrorKind) {
        self.errors.push(ParseError {
            span: self.current.span,
            kind,
        });
    }
    
    // 同步到下一个安全点
    fn synchronize(&mut self) {
        self.bump();
        
        while !self.check(TokenKind::Eof) {
            // 语句结束标志
            if self.check(TokenKind::Semicolon) {
                self.bump();
                return;
            }
            
            // 块结束
            if self.check(TokenKind::RBrace) {
                return;
            }
            
            // 声明或语句开始关键字
            match self.current.kind {
                TokenKind::Func
                | TokenKind::Var
                | TokenKind::Return
                | TokenKind::If
                | TokenKind::For
                | TokenKind::Package
                | TokenKind::Import => return,
                _ => {}
            }
            
            self.bump();
        }
    }
    
    // 检查是否在同步点
    fn is_at_sync_point(&self) -> bool {
        matches!(
            self.current.kind,
            TokenKind::Semicolon
                | TokenKind::RBrace
                | TokenKind::Func
                | TokenKind::Var
                | TokenKind::Return
                | TokenKind::Eof
        )
    }
}
```

---

## 6. 测试策略

### 6.1 单元测试

**表达式解析测试：**
```rust
#[test]
fn test_parse_literal() {
    let source = "42";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    assert!(matches!(expr.kind, ExprKind::Lit(Lit::Int(_))));
    assert_eq!(parser.errors().len(), 0);
}

#[test]
fn test_parse_binary_expr() {
    let source = "1 + 2";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    if let ExprKind::Binary { left, op, right } = expr.kind {
        assert!(matches!(left.kind, ExprKind::Lit(Lit::Int(_))));
        assert!(matches!(op, BinOp::Add));
        assert!(matches!(right.kind, ExprKind::Lit(Lit::Int(_))));
    } else {
        panic!("Expected binary expression");
    }
}

#[test]
fn test_operator_precedence() {
    let source = "1 + 2 * 3";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    // 期望：1 + (2 * 3)
    if let ExprKind::Binary { left, op: BinOp::Add, right } = expr.kind {
        assert!(matches!(left.kind, ExprKind::Lit(_)));
        assert!(matches!(right.kind, ExprKind::Binary { op: BinOp::Mul, .. }));
    } else {
        panic!("Incorrect precedence");
    }
}
```

**语句解析测试：**
```rust
#[test]
fn test_parse_assignment() {
    let source = "x = 42;";
    let mut parser = Parser::new(source);
    let stmt = parser.parse_stmt().unwrap();
    
    assert!(matches!(stmt.kind, StmtKind::Assign { .. }));
}

#[test]
fn test_parse_short_var_decl() {
    let source = "x := 42;";
    let mut parser = Parser::new(source);
    let stmt = parser.parse_stmt().unwrap();
    
    assert!(matches!(stmt.kind, StmtKind::ShortVarDecl { .. }));
}
```

**声明解析测试：**
```rust
#[test]
fn test_parse_func_decl() {
    let source = "func add(a int, b int) int { return a + b; }";
    let mut parser = Parser::new(source);
    let decl = parser.parse_decl().unwrap();
    
    if let DeclKind::Func { name, params, return_ty, .. } = decl.kind {
        assert_eq!(name, "add");
        assert_eq!(params.len(), 2);
        assert!(return_ty.is_some());
    } else {
        panic!("Expected function declaration");
    }
}
```

### 6.2 集成测试

**完整程序测试：**
```rust
#[test]
fn test_parse_hello_world() {
    let source = r#"
        package main
        import "fmt"
        
        func main() {
            println("Hello, World!");
        }
    "#;
    
    let mut parser = Parser::new(source);
    let file = parser.parse_file();
    
    assert_eq!(file.package, "main");
    assert_eq!(file.imports.len(), 1);
    assert_eq!(file.decls.len(), 1);
    assert_eq!(parser.errors().len(), 0);
}
```

### 6.3 错误恢复测试

```rust
#[test]
fn test_error_recovery_multiple_errors() {
    let source = r#"
        func bad1() { x = ; }
        func good() { return 42; }
        func bad2() { y = }
    "#;
    
    let mut parser = Parser::new(source);
    let file = parser.parse_file();
    
    // 应该报告多个错误但继续解析
    assert!(parser.errors().len() >= 2);
    assert_eq!(file.decls.len(), 3); // 仍然解析出3个函数
}
```

---

## 7. 实现计划

### Task 1: AST定义 (1-2天)

**目标：** 定义所有AST节点类型

**文件：**
- `crates/ast/src/lib.rs`
- `crates/ast/src/expr.rs`
- `crates/ast/src/stmt.rs`
- `crates/ast/src/decl.rs`
- `crates/ast/src/file.rs`

**测试：**
- AST节点创建
- 基本结构验证

### Task 2: Parser基础设施 (1-2天)

**目标：** 建立Parser框架和token消费逻辑

**文件：**
- `crates/parser/src/lib.rs`
- `crates/parser/src/parser.rs`
- `crates/parser/src/error.rs`

**实现：**
- Parser结构
- Token消费方法（bump, check, eat, expect）
- 错误记录和恢复
- 基础测试

### Task 3: 表达式解析 (2-3天)

**目标：** 实现Pratt parsing和所有表达式类型

**文件：**
- `crates/parser/src/expr.rs`

**实现：**
- 字面量解析
- 标识符解析
- 二元运算符（带优先级）
- 一元运算符
- 函数调用
- 括号表达式
- 运算符优先级测试

### Task 4: 语句和声明解析 (2-3天)

**目标：** 完成语句、声明和顶层文件解析

**文件：**
- `crates/parser/src/stmt.rs`
- `crates/parser/src/decl.rs`

**实现：**
- 语句解析（赋值、return、块）
- 函数声明
- 变量声明
- Package/Import处理
- 完整程序测试

---

## 8. 性能考虑

**Phase 1.2 性能目标：**
- 解析速度：>1000 行/秒（合理但不激进）
- 内存使用：与AST大小线性相关
- 不过早优化，保持代码清晰

**后续优化方向（Phase 2+）：**
- Arena分配器减少Box开销
- 缓存token lookahead
- 并行解析多个文件
- 增量解析

---

## 9. 未来扩展

**Phase 1.3 及后续：**
- 控制流语句（if, for, switch）
- 复杂类型（struct, interface, slice, map）
- 方法声明
- 类型断言和转换
- 选择器表达式（a.b）
- 索引和切片表达式
- 泛型支持
- 更精确的错误消息和建议
- IDE集成（LSP支持）

---

## 10. 参考资料

### 10.1 Go语言规范
- [Go Language Specification 1.27](https://go.dev/ref/spec)
- [Go Grammar (EBNF)](https://go.dev/ref/spec#Notation)

### 10.2 解析技术
- *Crafting Interpreters* by Robert Nystrom - Pratt Parsing章节
- [Pratt Parsers: Expression Parsing Made Easy](https://journal.stuffwithstuff.com/2011/03/19/pratt-parsers-expression-parsing-made-easy/)
- *Engineering a Compiler* by Cooper & Torczon

### 10.3 参考实现
- [Go官方编译器](https://github.com/golang/go/tree/master/src/go/parser)
- [rustc Parser](https://github.com/rust-lang/rust/tree/master/compiler/rustc_parse)

---

## 11. 总结

本设计文档描述了 Go 编译器 Phase 1.2 语法分析器的完整实现方案，采用：

- **递归下降 + Pratt Parsing**：清晰的解析策略，自然处理优先级
- **类型化AST（rustc风格）**：类型安全，易于模式匹配
- **Panic模式错误恢复**：平衡简单性和用户体验
- **最小可行范围**：专注核心功能，快速迭代

**预计实现时间：** 6-10天

**下一步：** 使用 `writing-plans` skill 创建详细的实现计划。

---

**文档状态**：✅ 完成，待审核
