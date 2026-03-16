# Boundaries：v0.2.0 AI Vibecode Clipboard

## In Scope

- 多工作流模板包（workflow bundles）
- 模板占位符 schema 与复制前填空
- 填空后 rendered preview
- 通用 toolchain / skill 分类（产品内置应以通用建议 pack 为主；Beacon / OMX / OMC / rolo-dev 仅作为开发者个人示例 pack）
- 系统模板只读 + 用户模板变体
- 模板收藏、搜索、最近使用、分类浏览
- 可视化工作流阅读视图（workflow map / 分支排版）
- 本地 profile 默认值（后续可渐进）
- 模板包导入导出（可作为 Should 设计进入 PRD）

## Out of Scope

- 直接执行 shell / AI 命令
- 内置 LLM 自动生成模板
- 云同步 / 团队协作后端
- 在线 marketplace
- MCP 暴露
- 自动读取所有仓库上下文并擅自改写模板

## Hard Constraints

- 仍保持 local-first
- 模板复制必须是核心动作
- 系统模板不能被用户直接破坏
- 用户自定义必须比系统模板更高自由度
- 占位符编辑必须轻量，不做复杂表单系统
- 先支持“稳定 prompt 生成”，再考虑执行编排
- 产品核心必须保持 **通用工作流引擎**，不能把 Beacon / OMX 写死为唯一使用方式
- 产品官方默认内置的，应优先是通用建议 pack（如 Feature Delivery、Bugfix、Review、Release、Research），而不是某位开发者个人工具链 pack
- Beacon / OMX / OMC / rolo-dev 在当前语境中属于开发者个人高频示例 pack，用户必须可以替换、隐藏或完全不使用
- v0.2.0 可以先提供“可视化阅读 + 分支排版”，但不强制上线完整拖拽式设计器

## Product Principle

先把产品做成：

> **稳定 prompt 的生成器**

而不是：

> prompt 管理后台 / AI 执行平台 / 多人协作系统

同时明确：

> 产品首先服务“通用 AI workflow 定义与复制”，其次才是承载某个开发者自己的示例工作流。
