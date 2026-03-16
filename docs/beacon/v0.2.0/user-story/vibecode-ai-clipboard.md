# User Story：AI Vibecode Workflow Clipboard（v0.2.0）

**As a** 高频使用 AI coding / vibe coding workflow 的用户，  
**I want** 在一个本地工具里选择多步骤 workflow 模板、填写关键占位符、预览最终 prompt 并快速复制，  
**So that** 我可以稳定触发不同 toolchain / skill / custom workflow 的闭环流程，也可以定制自己的 workflow pack，而不是每次重新手工组织长 prompt。

## Acceptance Criteria

- AC-001 用户可以查看“工作流模板包（workflow bundles）”，一个 bundle 至少可包含多个 step
- AC-002 用户可以在同一个 bundle 中分别复制 preflight / planning / implementation / closure 等步骤模板
- AC-003 模板支持占位符定义，至少支持 `text | textarea | path | enum | boolean` 五种类型
- AC-004 复制模板前，用户可以填写关键占位符
- AC-005 复制前必须看到 rendered preview，且 preview 与最终复制文本一致
- AC-006 系统模板为只读，用户不能直接覆盖系统模板正文
- AC-007 用户可以把系统模板另存为自己的模板变体，并继续编辑
- AC-008 模板支持通用 toolchain / workflow 分类与标签过滤
- AC-008a 产品官方默认提供的应是一组通用建议 pack，而不是绑定某位开发者个人工作流的 pack
- AC-008b Beacon / OMX / OMC / rolo-dev 这类内容在当前项目中属于个人/团队示例 pack，用户可以创建、隐藏、替换自己的 custom toolchain / workflow 分类
- AC-009 用户可以在 30 秒内完成“选择模板 -> 填关键变量 -> 复制最终 prompt”
- AC-010 产品仍保持 local-first，不引入云同步、团队协作后端、LLM 直接调用
- AC-011 v0.2.0 不直接执行 shell / AI 命令，只负责稳定 prompt 生成与复制
- AC-012 用户可清楚区分系统模板、用户模板、bundle step 和最终复制内容
- AC-013 后续版本支持 project profile / import-export 的扩展空间，但不阻塞 v0.2.0 上线
- AC-014 workflow 数据模型允许表达分支关系，至少能表示主线、支线和推荐下一步
- AC-015 后续 UI 应支持 workflow 可视化阅读，不要求 v0.2.0 首版即上线完整拖拽编辑器
