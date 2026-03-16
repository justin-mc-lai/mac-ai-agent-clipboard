# Placeholder 表单交互：AI Vibecode Workflow Clipboard（v0.2.0）

## 1. 目标

Placeholder 填空的目标不是做复杂参数后台，而是：

> **在复制前，用最小操作把关键变量稳定填进去。**

所以重点是：
- 快
- 清楚
- 可预览
- 不破坏模板结构

---

## 2. 基本交互流程

1. 用户选择一个 template step
2. 系统检查该 step 是否含 variables
3. 若没有 variables：直接复制
4. 若有 variables：打开 Fill Panel
5. 用户填写关键变量
6. 系统实时更新 rendered preview
7. 校验通过后允许复制

---

## 3. 表单设计原则

### 3.1 只收集关键变量
不要把 prompt 中所有可能变化的文字都抽成变量。

建议只抽：
- feature name
- repo path
- prd path
- ticket id
- branch name
- version
- service name

### 3.2 默认值优先
变量来源优先级建议：

1. 用户当前输入
2. active profile 默认值
3. template default_value
4. 空值

### 3.3 表单轻量
首版用简单字段：
- 单行输入
- 多行输入
- 路径输入
- 单选枚举
- true/false toggle

不做复杂嵌套对象表单。

---

## 4. 字段类型建议

### text
适合：
- feature_name
- service_name
- version
- branch_name

### textarea
适合：
- long context
- special instructions
- acceptance summary

### path
适合：
- repo_path
- prd_path
- docs_root

建议支持：
- 手工输入
- 最近使用路径建议
- profile 自动填充

### enum
适合：
- toolchain
- runtime mode
- environment
- copy mode

### boolean
适合：
- strict mode
- include closure
- run local validation

---

## 5. Fill Panel 页面结构

### Header
- 当前 step 名称
- 所属 bundle
- source（built_in / user）

### Body
字段列表：
- label
- input control
- help text
- example
- validation hint

### Footer
- Reset to defaults
- Preview only
- Copy rendered prompt

---

## 6. 实时预览规则

用户修改字段时：
- preview 实时刷新
- 高亮刚替换的变量
- 对未填变量做可见提示

未通过校验时：
- 允许看 preview
- 不允许复制最终 prompt

---

## 7. 校验规则建议

### 必填校验
- required 且值为空 -> block copy

### 类型校验
- path: 不做文件存在强校验，但可给格式提示
- enum: 必须来自 options
- boolean: 标准 true/false

### 结构校验
- 同名变量在一个 step 内必须替换一致
- 替换后不能破坏 markdown fence / shell quote 的基本结构

---

## 8. 常见 UX 优化

### 8.1 最近值记忆
对高频变量记住最近一次填写值：
- feature_name
- repo_path
- prd_path
- branch_name

### 8.2 一键恢复默认
- 支持恢复模板默认值
- 不影响 profile 默认值

### 8.3 Save as Profile Defaults
- 用户可把当前填写结果保存成某 profile 默认值（后续版本）

### 8.4 Copy Variants
对于同一个 step 可提供：
- Copy rendered prompt
- Copy rendered prompt + metadata header
- Copy only command block

---

## 9. 首版应避免的复杂度

v0.2.0 不建议做：
- 条件字段动态显隐逻辑过多
- 嵌套对象变量
- 数组型变量编辑器
- 拖拽重排表单字段
- 可编程表达式模板

先把核心路径做顺：

> 选 step -> 填关键变量 -> 预览 -> 复制

