# AbutionGraph MVP - 原生本体数据库

基于《当图数据库遇见本体论，重新定义智能系统的数据底座》技术方案的实现原型。

## 🏗️ 系统架构

```
┌─────────────────────────────────────────────────────────────┐
│  应用层     数据可视化 | 数字孪生 | 知识图谱 | AI应用        │
├─────────────────────────────────────────────────────────────┤
│  端到端分析  图语义检索 | 时序聚合 | OLAP多维分析 | AI融合   │
├─────────────────────────────────────────────────────────────┤
│  本体模型层  本体模型 | 行动函数 | 因果推理 | 规则引擎      │
├─────────────────────────────────────────────────────────────┤
│  数据存取层  图存储 | 向量存储 | 时序存储 | 文档存储        │
├─────────────────────────────────────────────────────────────┤
│  全域融合引擎 ⭐ 全局时空索引 | 全局唯一事务 | 全局资源调度 │
├─────────────────────────────────────────────────────────────┤
│  数据导入层  ETL管道 | 向量化 | 数据校验                     │
└─────────────────────────────────────────────────────────────┘
```

## 🚀 快速开始

### 方式一：Web 界面展示（推荐）

```bash
cd abutiongraph-mvp/web
python3 server.py
```

然后在浏览器打开 `http://localhost:8080`

### 方式二：Rust 原型

```bash
cd abutiongraph-mvp
cargo build --release
cargo run
```

## 📺 功能演示

### 1. 架构图
- 7层完整架构可视化
- 点击组件查看详细技术规格
- 组件高亮显示核心新增模块

### 2. 本体配置 (Schema)
- 8个实体类：客户、账户、设备、套餐、基站、通话记录、流量使用、订单
- 7个关系：拥有账户、使用设备、订阅套餐、发起通话等
- 5个行动函数：余额检查、费用计算、风险评分、订单审批、风险告警
- 支持 Schema JSON 导出

### 3. 图数据
- 顶点/边统计
- 类分布可视化
- Cypher 查询
- 图可视化展示

### 4. 时序聚合
- 时间窗口聚合（分钟/小时/日/月/年）
- 多种聚合类型（SUM/AVG/MAX/MIN/COUNT）
- 实时图表展示

### 5. 行动函数
- 触发流程可视化
- LLM 决策函数
- 执行历史记录

### 6. 推演沙箱
- 秒级创建（<500ms）
- 场景假设模拟
- 状态差异对比

### 7. 因果追踪
- 因果链可视化
- LLM 因果解释
- 事件时间线

### 8. OLAP 多维分析
- 数据立方体
- Drill Down / Roll Up / Slice / Dice
- 多维分析结果表格

## 📁 项目结构

```
abutiongraph-mvp/
├── Cargo.toml              # Rust 项目配置
├── README.md               # 本文件
│
├── web/                    # Web 界面
│   ├── index.html          # 主页面
│   ├── css/
│   │   └── styles.css      # 样式
│   ├── js/
│   │   └── app.js         # 前端逻辑
│   └── server.py           # Python HTTP 服务器
│
├── src/                    # Rust 源代码
│   ├── main.rs             # 主程序 + 运营商业务演示
│   └── core/               # 核心引擎
│       ├── schema/         # 本体 Schema 定义与编译器
│       ├── graph/          # 图存储引擎
│       ├── temporal/        # 时序聚合引擎
│       ├── action/         # 行动函数引擎
│       ├── causal/         # 因果追踪引擎
│       ├── auth/           # 权限引擎
│       ├── fusion/         # 全域融合引擎
│       ├── olap/           # OLAP 多维分析引擎
│       └── ingest/         # 数据导入层
│
├── tests/                  # 测试
│   └── core_tests.rs       # 核心模块测试
│
└── schema-examples/        # Schema 示例
    └── telecom/
        └── schema.json     # 运营商业务 Schema
```

## 🏢 运营商业务本体

### 实体类

| 类名 | 名称 | 时序 | 关键属性 |
|------|------|------|----------|
| telecom.customer | 客户 | ❌ | name, phone, credit_score, balance, risk_score |
| telecom.account | 账户 | ❌ | account_number, account_type, status |
| telecom.device | 设备 | ✅ | imei, device_type |
| telecom.plan | 套餐 | ❌ | plan_name, monthly_fee, data_quota |
| telecom.cell_tower | 基站 | ✅ | tower_id, lat/lon, capacity |
| telecom.call_record | 通话记录 | ✅ | caller, callee, duration, call_type |
| telecom.data_usage | 流量使用 | ✅ | bytes_used, apn |
| telecom.order | 订单 | ✅ | order_type, amount, status |

### 关系

| 关系 | 源 → 目标 | 说明 |
|------|-----------|------|
| telecom.owns_account | 客户 → 账户 | 客户拥有账户 |
| telecom.uses_device | 客户 → 设备 | 客户使用设备 |
| telecom.subscribes_plan | 账户 → 套餐 | 账户订阅套餐 |
| telecom.makes_call | 客户 → 通话记录 | 客户发起通话 |
| telecom.uses_data | 客户 → 流量使用 | 客户使用流量 |
| telecom.places_order | 客户 → 订单 | 客户下单 |

### 行动函数

| 函数 | 类型 | 说明 |
|------|------|------|
| telecom.check_balance | Builtin | 检查余额是否充足 |
| telecom.calculate_charges | Builtin | 计算通话/流量费用 |
| telecom.risk_score | Builtin | 计算欺诈风险评分 |
| telecom.approve_order | LLM | 基于信用评分审批订单 |
| telecom.risk_alert | Builtin | 风险评分超过70触发告警 |

## 📊 性能指标

| 指标 | 目标 | 说明 |
|------|------|------|
| 沙箱创建 | <500ms | 行动级隔离，秒级创建 |
| 时序聚合 | <1s | 30天数据月度聚合 |
| 5跳查询 | <2s | 1亿节点规模 |
| 并发沙箱 | 1000+ | 支持千级并发推演 |
| 因果追踪 | <200ms | 10步因果链 |

## 🔧 技术栈

- **前端**: HTML5 + CSS3 + Vanilla JavaScript
- **后端**: Python HTTP Server (演示用)
- **核心**: Rust (生产版本)

## 📝 License

MIT
